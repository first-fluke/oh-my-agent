//! Finds out what a question is about, and gives it to whoever can answer it.

use std::collections::BTreeMap;
use std::panic::{self, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use std::{fs, mem, slice};

use oma_code_core::question::{self, Target};
use oma_code_core::{
    Answer, Body, Checked, Context, Declaration, Diagnostic, Engine, Flag, Found, Language, Limits,
    Location, Look, Match, Open, Operation, Place, Position, ProjectPath, Question, Reason,
    Refusal, Reply, Severity, Shown, SourceText, Status, Symbol, SymbolKind, Use, Why, Word,
    name_at, search,
};
use serde::Serialize;

/// What a reply can have in it: one kind for each operation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum Results {
    Matches(Vec<Match>),
    Files(Vec<ProjectPath>),
    Symbols(Vec<Symbol>),
    Bodies(Vec<Body>),
    Declarations(Vec<Shown<Declaration>>),
    /// A list for each place of the question.
    Lists(Vec<Vec<Shown<Declaration>>>),
    Uses(Vec<Shown<Use>>),
    Diagnostics(Vec<Diagnostic>),
    Status(Status),
}

/// Who knows what: the engines about types, and the parser about what a file declares.
pub trait Experts {
    fn engine(&self, language: Language) -> &dyn Engine;
    fn outline(&self, context: &Context, path: &ProjectPath) -> Answer<Vec<Symbol>>;
    /// The declarations with one of these names.
    fn find(
        &self,
        context: &Context,
        names: &[String],
        within: Option<&ProjectPath>,
    ) -> Answer<Vec<Symbol>>;
    /// Those with one name in one file, for a question that needs only the places of the names.
    fn find_places(&self, context: &Context, name: &str, path: &ProjectPath)
    -> Answer<Vec<Symbol>>;
    /// A name that the file does not declare is open, unless it declares none of them.
    fn bodies(
        &self,
        context: &Context,
        path: &ProjectPath,
        names: &[String],
        line: Option<u32>,
    ) -> Answer<Vec<Body>>;
}

/// Answers a question. Whatever goes wrong is a reply with its reason, also a mistake in here. A time limit
/// given here counts in place of the usual one.
pub fn answer(
    question: &Question,
    context: &mut Context,
    experts: &dyn Experts,
    time: Option<Duration>,
) -> Reply<Results> {
    // Nothing of this is used any more after a panic.
    let work = AssertUnwindSafe(|| {
        let mut desk = Desk {
            context,
            experts,
            time,
            note: None,
            excluded: Vec::new(),
        };
        desk.set_limits(Limits::default());
        let answer = desk.answer(question);
        // An engine need not notice that its program was ended at a limit. Its answer can lack something.
        let answer = desk.context.over().map_or(answer, Err);
        Reply::new(desk.context, answer)
            .noting(desk.note)
            .excluding(desk.excluded)
    });
    panic::catch_unwind(work).unwrap_or_else(|panic| {
        let what = match panic.downcast_ref::<&str>() {
            Some(what) => *what,
            None => panic.downcast_ref::<String>().map_or("", String::as_str),
        };
        Refusal::new(Reason::Internal, format!("a mistake in oma-code: {what}")).into()
    })
}

struct Desk<'a> {
    context: &'a mut Context,
    experts: &'a dyn Experts,
    time: Option<Duration>,
    /// What the answer is about, when the question does not say it.
    note: Option<String>,
    /// Files of the question that the settings of the project leave out.
    excluded: Vec<ProjectPath>,
}

/// When a name stands for so many things at once, the uses of all are searched. For more it is refused, because each can
/// cost as much as a question of its own.
const MOST_SYMBOLS: usize = 8;

/// What a question about uses is about. Nearly always that is one symbol. In TypeScript `{ total }` in a pattern names a
/// property and makes a variable, and `cart.total` is a property of each class that `cart` can be.
#[derive(Default)]
struct Subject {
    /// The name that stands for all of it. A question about a file alone has none.
    name: String,
    symbols: Vec<Symbol>,
    /// These are meant as a whole.
    files: Vec<ProjectPath>,
    /// A file outside of the project that declares it, too. Nobody here lists the uses of that.
    elsewhere: Option<PathBuf>,
    /// Why nobody can tell whether it is more than that.
    unknown: Option<String>,
}

impl Subject {
    fn symbol(symbol: Symbol) -> Found<Self> {
        let subject = Self {
            symbols: vec![symbol],
            ..Self::default()
        };
        Found::new(subject, vec![])
    }

    fn file(path: ProjectPath) -> Found<Self> {
        let subject = Self {
            files: vec![path],
            ..Self::default()
        };
        Found::new(subject, vec![])
    }
}

impl<'a> Desk<'a> {
    fn answer(&mut self, question: &Question) -> Answer<Results> {
        Ok(match question {
            Question::Search(asked) => search::search(self.context, asked)?.map(Results::Matches),
            Question::Files(asked) => search::files(self.context, asked)?.map(Results::Files),
            Question::Symbols(asked) => self.symbols(asked)?.map(Results::Symbols),
            Question::Body(asked) => self.bodies(asked)?.map(Results::Bodies),
            Question::Definition(asked) => self.definition(asked)?.map(Results::Declarations),
            Question::Definitions(asked) => self.definitions(asked)?.map(Results::Lists),
            Question::References(asked) => self.references(asked)?.map(Results::Uses),
            Question::Diagnostics(asked) => self.diagnostics(asked)?.map(Results::Diagnostics),
            Question::Status(_) => Found::new(Results::Status(self.status()), vec![]),
        })
    }

    fn engine(&self, language: Language) -> &'a dyn Engine {
        self.experts.engine(language)
    }

    /// From here on the question may use what the most demanding of these engines needs.
    fn allow(&mut self, operation: Operation, languages: impl IntoIterator<Item = Language>) {
        let limits = languages
            .into_iter()
            .map(|language| self.engine(language).limits(operation));
        let most = limits.reduce(|one, other| Limits {
            memory_mb: one.memory_mb.max(other.memory_mb),
            time: one.time.max(other.time),
        });
        if let Some(most) = most {
            self.set_limits(most);
        }
    }

    fn set_limits(&mut self, usual: Limits) {
        let time = self.time.unwrap_or(usual.time);
        self.context.set_limits(Limits { time, ..usual });
    }

    /// A file whose types somebody here knows.
    fn source(&self, written: &str) -> Result<(ProjectPath, Language), Refusal> {
        let path = self.context.root().locate(written)?;
        match Language::of(&path) {
            Some(language) => Ok((path, language)),
            None if self.context.root().absolute(&path).is_dir() => Err(invalid(format!(
                "{written} is a folder, and this question needs a file"
            ))),
            None => Err(unsupported(&path)),
        }
    }

    fn symbols(&mut self, asked: &question::Symbols) -> Answer<Vec<Symbol>> {
        let names = asked.names()?;
        let within = asked.path.as_deref().map(|written| self.source(written));
        let within = within.transpose()?.map(|(path, _)| path);
        let found = match (names, &within) {
            ([], Some(path)) => self.experts.outline(self.context, path),
            (names, within) => self.experts.find(self.context, names, within.as_ref()),
        }?;
        let is_there = |name: &&String| {
            let mut found = items(&found).iter();
            found.any(|symbol| symbol.is_called(name))
        };
        let (known, unknown): (Vec<_>, Vec<_>) = names.iter().partition(is_there);
        if !known.is_empty() && !unknown.is_empty() {
            let unknown: Vec<_> = unknown.iter().map(|name| format!("`{name}`")).collect();
            self.note = Some(format!("None of them is called {}", unknown.join(" or ")));
        }
        Ok(found.cut(asked.limit.unwrap_or(usize::MAX)))
    }

    fn bodies(&self, asked: &question::Body) -> Answer<Vec<Body>> {
        let names = asked.names()?;
        let (path, _) = self.source(&asked.path)?;
        self.experts.bodies(self.context, &path, names, asked.line)
    }

    fn definition(&mut self, asked: &question::Definition) -> Answer<Vec<Shown<Declaration>>> {
        let target = asked.target()?;
        let (path, language) = self.source(&asked.path)?;
        let places = match target {
            Target::Place(at) => vec![Place { path, at }],
            Target::Name { name, .. } => self.in_line(&path, language, name, asked.line)?,
        };
        self.name(&places[0])?;
        self.allow(Operation::Definition, [language]);
        let lists = self.declarations(language, &places)?;
        Ok(lists.map(|lists| self.show_all(lists.concat())))
    }

    fn definitions(
        &mut self,
        asked: &question::Definitions,
    ) -> Answer<Vec<Vec<Shown<Declaration>>>> {
        let asked = asked.places()?;
        let mut open = Vec::new();
        let mut of_language = BTreeMap::<_, (Vec<usize>, Vec<Place>)>::new();
        for (number, (written, at)) in asked.iter().enumerate() {
            let place = self.source(written).and_then(|(path, language)| {
                let place = Place { path, at: *at };
                self.name(&place)?;
                Ok((place, language))
            });
            match place {
                Ok((place, language)) => {
                    let (numbers, places) = of_language.entry(language).or_default();
                    numbers.push(number);
                    places.push(place);
                }
                Err(refusal) => open.push(self.leave_open(written, *at, refusal)?),
            }
        }
        self.allow(Operation::Definitions, of_language.keys().copied());
        let found = Found::new((), open).and_then(|()| {
            self.ask_each(
                of_language,
                |desk, language, (numbers, places)| {
                    let lists = desk.declarations(language, places)?;
                    Ok(lists.map(|lists| numbers.iter().copied().zip(lists).collect()))
                },
                |(_, places)| {
                    let places = places.into_iter();
                    places.map(|place| (place.path, Some(place.at))).collect()
                },
            )
        })?;
        Ok(found.map(|found| {
            let mut all = vec![Vec::new(); asked.len()];
            for (number, list) in found {
                all[number] = self.show_all(list);
            }
            all
        }))
    }

    /// Asks one engine after the other, each for its part of the question. One that has no answer takes nothing away from
    /// the others: `places` says what is open then.
    ///
    /// # Errors
    /// None of them has an answer, or something ends the whole question.
    fn ask_each<P, T>(
        &mut self,
        mut parts: BTreeMap<Language, P>,
        mut ask: impl FnMut(&mut Self, Language, &P) -> Answer<Vec<T>>,
        places: impl Fn(P) -> Vec<(ProjectPath, Option<Position>)>,
    ) -> Answer<Vec<T>> {
        let (mut all, mut open, mut refused) = (Vec::new(), Vec::new(), None);
        while let Some((language, part)) = parts.pop_first() {
            self.context.set_followed(!parts.is_empty());
            match ask(self, language, &part) {
                Ok(found) => all.push(found),
                Err(refusal) => {
                    let Some(why) = leaves_open(refusal.reason) else {
                        return Err(refusal);
                    };
                    open.extend(places(part).into_iter().map(|(path, at)| Open {
                        path,
                        at,
                        why,
                        message: refusal.message.clone(),
                    }));
                    refused.get_or_insert(refusal);
                }
            }
        }
        match refused {
            Some(refusal) if all.is_empty() => Err(refusal),
            _ => {
                let all = all.into_iter().reduce(Found::join);
                Ok(all.unwrap_or(Found::new(vec![], vec![])).with_open(open))
            }
        }
    }

    /// One place among many that nobody can answer does not spoil the others.
    fn leave_open(&self, written: &str, at: Position, refusal: Refusal) -> Result<Open, Refusal> {
        // Outside of the project a place has no name for the reply.
        let path = self.context.root().name_of(written);
        match leaves_open(refusal.reason).zip(path) {
            Some((why, path)) => Ok(Open::at(path, at, why, refusal.message)),
            None => Err(refusal),
        }
    }

    fn references(&mut self, asked: &question::References) -> Answer<Vec<Shown<Use>>> {
        let target = asked.target()?;
        let source = self.source(&asked.path);
        let (path, language) = source.map_err(|refusal| match target {
            None => self.about_folder(&asked.path, refusal),
            Some(_) => refusal,
        })?;
        self.allow(Operation::References, [language]);
        // The engine can be asked twice: what the name means, and for its uses.
        self.context.set_followed(true);
        let subject = match target {
            Some(Target::Name { name, line }) => self.by_name(&path, language, name, line)?,
            Some(Target::Place(at)) => {
                let path = path.clone();
                self.by_place(language, Place { path, at })?
            }
            None => Subject::file(path.clone()),
        };
        let uses = subject.and_then(|subject| self.uses(&path, language, subject))?;
        let uses = uses.map(unique).cut(asked.limit.unwrap_or(usize::MAX));
        Ok(uses.map(|uses| {
            let show = |found: Use| Shown {
                text: self.context.line(&found.place.path, found.place.at),
                item: found,
            };
            uses.into_iter().map(show).collect()
        }))
    }

    /// Whoever asks for the uses of the folder `shop` means the package, and that has a file: `shop/__init__.py`.
    fn about_folder(&self, written: &str, mut refusal: Refusal) -> Refusal {
        let root = self.context.root();
        let folder = root
            .locate(written)
            .map(|path| (root.absolute(&path), path));
        let Ok((folder, path)) = folder else {
            return refusal;
        };
        let packages = ["__init__.py", "__init__.pyi"];
        let mut files = packages.iter().filter(|name| folder.join(name).is_file());
        if let Some(name) = files.next() {
            let file = Path::new(path.as_str()).join(name);
            let file = file.display().to_string().replace('\\', "/");
            refusal.message += &format!(": {file} is that of the package");
        } else if is_of_python(&folder) {
            refusal.message += ". It has no `__init__.py`, so no file stands for it";
        }
        refusal
    }

    /// Every use of what a question in this file is about.
    fn uses(
        &mut self,
        path: &ProjectPath,
        language: Language,
        mut subject: Subject,
    ) -> Answer<Vec<Use>> {
        let engine = self.engine(language);
        let mut unlisted = Vec::new();
        if !engine.lists_uses_of_files() {
            let nobody = self.nobody_lists_files(language);
            // The uses of the others are an answer, too.
            unlisted = mem::take(&mut subject.files);
            if let ([], [file, ..]) = (&subject.symbols[..], &unlisted[..]) {
                let message = match &*subject.name {
                    "" => format!(
                        "{nobody}. Say which symbol: with `name`, or with `line` and `column`"
                    ),
                    name => format!(
                        "`{name}` stands for the whole file {file}, and {nobody}. `search` finds its places in {path}"
                    ),
                };
                return Err(Refusal::new(Reason::Unsupported, message));
            }
        }
        let Subject { symbols, files, .. } = &subject;
        // An engine can start anew for each of several.
        self.context
            .set_followed(symbols.len() > 1 || !files.is_empty());
        let mut uses = match &symbols[..] {
            [] => Found::new(vec![], vec![]),
            [symbol] => engine.references(self.context, symbol)?,
            symbols => engine.references_of_all(self.context, symbols)?,
        };
        if !files.is_empty() {
            self.context.set_followed(false);
            let more = engine.references_of_files(self.context, files)?;
            uses = uses.join(more).settled();
        }
        self.note = self.note_about(&subject, language, &unlisted);
        Ok(uses)
    }

    /// The uses alone do not say that they are those of several things, or that something more is meant whose uses are
    /// not among them.
    fn note_about(
        &self,
        subject: &Subject,
        language: Language,
        unlisted: &[ProjectPath],
    ) -> Option<String> {
        let Subject {
            name,
            symbols,
            files,
            elsewhere,
            unknown,
        } = subject;
        let symbols = symbols.iter();
        let symbols = symbols.map(|symbol| format!("{} ({})", symbol.name, symbol.place));
        let whole = files.iter().map(|path| format!("the whole file {path}"));
        let all: Vec<_> = symbols.chain(whole).collect();
        let mut said = vec![match &all[..] {
            [one] => format!("These are the uses of {one}"),
            _ => format!(
                "`{name}` stands for several things at once, and these are the uses of all: {}",
                all.join(", ")
            ),
        }];
        said.extend(elsewhere.iter().map(|path| {
            format!(
                "`{name}` is also declared outside of the project, in {}, and nobody here lists the uses of that",
                path.display()
            )
        }));
        said.extend(unlisted.iter().map(|path| {
            let nobody = self.nobody_lists_files(language);
            format!("`{name}` also stands for the whole file {path}, and {nobody}")
        }));
        said.extend(unknown.clone());
        // Of one symbol the question itself says that.
        let is_plain = said.len() == 1 && all.len() == 1 && files.is_empty();
        (!is_plain).then(|| said.join("; "))
    }

    /// Why there are no uses of a whole file in this language, for a sentence.
    fn nobody_lists_files(&self, language: Language) -> String {
        let able = Language::ALL.into_iter();
        let able = able.filter(|one| self.engine(*one).lists_uses_of_files());
        let able: Vec<_> = able.map(|one| one.to_string()).collect();
        let only = match &able[..] {
            [] => String::new(),
            able => format!(", only in {}", able.join(" and ")),
        };
        format!("nobody here lists the uses of a whole file in {language}{only}")
    }

    /// The symbol that a file declares. A name that is not declared in the line that the question gives, but
    /// stands there, means what it means at that place.
    fn by_name(
        &mut self,
        path: &ProjectPath,
        language: Language,
        name: &str,
        line: Option<u32>,
    ) -> Answer<Subject> {
        let found = match language {
            // Its engine takes from the parser also in what a name lies, and behind a mistake that can be wrong.
            Language::Python => {
                let names = [name.to_owned()];
                self.experts.find(self.context, &names, Some(path))
            }
            // Theirs read the file themselves.
            Language::TypeScript | Language::Dart => {
                self.experts.find_places(self.context, name, path)
            }
        }?;
        if let Some(line) = line
            && !items(&found)
                .iter()
                .any(|symbol| symbol.place.at.line() == line)
            && let Ok(places) = self.in_line(path, language, name, line)
        {
            return self.meant_by(language, name, &places);
        }
        if let Found::Incomplete(some) = &found
            && some.items().is_empty()
            && let Some(gap) = some.open().first()
        {
            // It can stand there all the same.
            let mut refusal = not_declared(path, name);
            refusal.message += &format!(" ({})", gap.message);
            return Err(refusal);
        }
        found.and_then(|found| {
            let symbol = choose(found, path, name, line)?;
            Ok(Subject::symbol(symbol))
        })
    }

    fn by_place(&self, language: Language, place: Place) -> Answer<Subject> {
        let name = self.name(&place)?;
        let text = self.context.read(&place.path)?;
        let begin = name_at(&text, place.at).map_or(place.at, |name| text.position(name.start));
        // The declaration itself needs no engine, unless its name takes a property at the same time.
        let declared = self.experts.outline(self.context, &place.path)?;
        let mut declared = items(&declared).iter();
        match declared.find(|symbol| symbol.place.at == begin) {
            Some(symbol) if !symbol.flags.contains(&Flag::Shorthand) => {
                Ok(Subject::symbol(symbol.clone()))
            }
            _ => {
                let path = place.path;
                self.meant_by(language, &name, &[Place { path, at: begin }])
            }
        }
    }

    /// What a name means at these places of a line. In `{ total: total }` it is a property and a variable, and nobody
    /// knows which of them is asked for, so it is both.
    fn meant_by(&self, language: Language, name: &str, places: &[Place]) -> Answer<Subject> {
        let lists = self.engine(language).meanings(self.context, places)?;
        let lists = one_each(lists, places.len())?;
        let open = match &lists {
            Found::Complete(_) => Vec::new(),
            Found::Incomplete(some) => some.open().to_vec(),
        };
        let mut subject = self.meant(language, places, items(&lists))?;
        let Subject { symbols, files, .. } = &subject;
        let refuse = |reason, message| Err(Refusal::new(reason, message));
        if symbols.len() + files.len() > MOST_SYMBOLS {
            let names = symbols.iter().map(|symbol| symbol.name.as_str());
            let names: Vec<_> = names.chain(files.iter().map(ProjectPath::as_str)).collect();
            let message = format!("`{name}` can mean several symbols: {}", names.join(", "));
            let at = Position::START;
            let files = files.iter().cloned().map(|path| Place { path, at });
            let places = symbols.iter().map(|symbol| symbol.place.clone());
            let places = places.chain(files).collect();
            return Err(Refusal::new(Reason::AmbiguousSymbol, message).with_places(places));
        }
        if symbols.len() + files.len() > 0 {
            // Of `const { total } = gone()` the variable is known, and which property it takes is not. No place of the
            // answer is in doubt because of that.
            let is_declared = |open: &Open| {
                let mut places = symbols.iter().map(|symbol| &symbol.place);
                places.any(|place| place.path == open.path && Some(place.at) == open.at)
            };
            let (unknown, open): (Vec<_>, Vec<_>) = open.into_iter().partition(is_declared);
            name.clone_into(&mut subject.name);
            subject.unknown = unknown.into_iter().next().map(|open| open.message);
            return Ok(Found::new(subject, open));
        }
        if let Some(path) = subject.elsewhere {
            let path = path.display();
            let message = format!(
                "`{name}` is declared outside of the project, in {path}, and nobody here lists \
                 the uses of such a symbol. `search` finds the lines with its name"
            );
            return refuse(Reason::Unsupported, message);
        }
        let message = match open.first() {
            Some(open) => format!("nobody can tell which `{name}` this is: {}", open.message),
            None => format!("`{name}` is declared nowhere"),
        };
        refuse(Reason::NoSymbol, message)
    }

    /// What a name means at these places, by where it is declared for each of them.
    fn meant(
        &self,
        language: Language,
        places: &[Place],
        declared: &[Vec<Declaration>],
    ) -> Result<Subject, Refusal> {
        let is_local = |symbol: &Symbol| symbol.flags.contains(&Flag::Local);
        let engine = self.engine(language);
        let mut meant = Subject::default();
        for declaration in unique(declared.concat()) {
            let path = match &declaration.path {
                Location::Project(path) => path.clone(),
                Location::Outside(path) => {
                    meant.elsewhere = Some(path.clone());
                    continue;
                }
            };
            let at = declaration.at;
            let place = Place { path, at };
            let symbol = self.symbol_at(&place)?;
            if at == Position::START && symbol.is_some() {
                // It can be that this only stands first in the file that is meant. In `from total import total` one name
                // means the file, and the other what stands first in it.
                let leading = places.iter().zip(declared);
                let leading = leading.filter(|(_, list)| list.contains(&declaration));
                let means = leading.map(|(from, _)| {
                    engine.means_file(self.context, slice::from_ref(from), &place.path)
                });
                let means = means.collect::<Result<Vec<_>, _>>()?;
                if means.contains(&true) {
                    meant.files.push(place.path.clone());
                }
                if !means.contains(&false) {
                    continue;
                }
            }
            let Some(symbol) = symbol else {
                meant.files.push(place.path);
                continue;
            };
            // Overloads are one symbol. The names inside of functions do not say where they belong, and there the
            // compiler of TypeScript has named only one place for each symbol.
            let is_own = |one: &Symbol| language == Language::TypeScript && is_local(one);
            let is_same = |known: &Symbol| {
                let has_same_name = known.name == symbol.name;
                has_same_name && known.place.path == symbol.place.path && !is_own(known)
            };
            if is_own(&symbol) || !meant.symbols.iter().any(is_same) {
                meant.symbols.push(symbol);
            }
        }
        if language == Language::Python {
            // `if new: self.total = 0`, `else: self.total = 1` declares one attribute. The outline has it
            // where it stands first, and the other place is no symbol of its own.
            let name = |symbol: &Symbol| (symbol.place.path.clone(), symbol.own_name.clone());
            let known = meant.symbols.iter().filter(|symbol| !is_local(symbol));
            let known: Vec<_> = known.map(name).collect();
            let is_known = |symbol: &Symbol| known.contains(&name(symbol));
            meant
                .symbols
                .retain(|symbol| !is_local(symbol) || !is_known(symbol));
        }
        Ok(meant)
    }

    /// What is declared at a place. The outline of a file does not have the names inside of functions; about these the
    /// place says all there is to know. Nothing for the beginning of a file where nothing is declared: there the whole
    /// file is meant, as with `import * as cart from "./cart"`. Only `export = cart` in TypeScript begins there and has no
    /// name of its own.
    fn symbol_at(&self, place: &Place) -> Result<Option<Symbol>, Refusal> {
        let outline = self.experts.outline(self.context, &place.path)?;
        if let Some(symbol) = items(&outline).iter().find(|symbol| symbol.place == *place) {
            return Ok(Some(symbol.clone()));
        }
        if place.at == Position::START {
            let line = self.context.line(&place.path, place.at);
            let value = line.as_deref().and_then(|line| line.strip_prefix("export"));
            if !value.is_some_and(|value| value.trim_start().starts_with('=')) {
                return Ok(None);
            }
        }
        let name = self.name(place)?;
        Ok(Some(Symbol {
            name: name.clone(),
            own_name: name,
            kind: SymbolKind::Variable,
            start_line: place.at.line(),
            end_line: place.at.line(),
            place: place.clone(),
            flags: [Flag::Local].into(),
        }))
    }

    /// The name that stands at a place.
    fn name(&self, place: &Place) -> Result<String, Refusal> {
        let text = self.context.read(&place.path)?;
        let name = name_at(&text, place.at).map(|name| text.as_str()[name].to_owned());
        name.ok_or_else(|| {
            let message = format!("no name stands at {place}");
            nothing_there(&text, &place.path, place.at.line(), &message)
        })
    }

    /// Where a name stands in a line, at least once.
    fn in_line(
        &self,
        path: &ProjectPath,
        language: Language,
        name: &str,
        line: u32,
    ) -> Result<Vec<Place>, Refusal> {
        let text = self.context.read(path)?;
        let range = text.line_range(line).unwrap_or_default();
        let word = Word::new(name, language);
        let places = word.places(&text.as_str()[range.clone()]).map(|at| Place {
            path: path.clone(),
            at: text.position(range.start + at),
        });
        let places: Vec<_> = places.collect();
        if places.is_empty() {
            let message = format!("line {line} of {path} has no `{name}`");
            return Err(nothing_there(&text, path, line, &message));
        }
        Ok(places)
    }

    fn declarations(&self, language: Language, places: &[Place]) -> Answer<Vec<Vec<Declaration>>> {
        let engine = self.engine(language);
        let found = engine.definition(self.context, places)?;
        one_each(found, places.len())
    }

    fn show_all(&self, declarations: Vec<Declaration>) -> Vec<Shown<Declaration>> {
        let show = |declaration: Declaration| Shown {
            text: match &declaration.path {
                Location::Project(path) => self.context.line(path, declaration.at),
                Location::Outside(path) => self.context.line_outside(path, declaration.at),
            },
            item: declaration,
        };
        unique(declarations).into_iter().map(show).collect()
    }

    fn diagnostics(&mut self, asked: &question::Diagnostics) -> Answer<Vec<Diagnostic>> {
        let mut earlier = BTreeMap::new();
        for old in &asked.baseline {
            match self.context.root().locate(&old.path) {
                Ok(path) => {
                    earlier.insert(path, Arc::new(SourceText::new(&*old.text)));
                }
                // It is gone, and the answer says so because of `paths`.
                Err(refusal)
                    if refusal.reason == Reason::NoSuchFile && asked.paths.contains(&old.path) => {}
                Err(refusal) => return Err(refusal),
            }
        }
        let severity = asked.severity.unwrap_or(Severity::Error);
        let found = self.to_check(&asked.paths)?.and_then(|files| {
            let mut paths = earlier.keys();
            if let Some(path) = paths.find(|path| !files.values().any(|files| files.contains(path)))
            {
                return Err(invalid(format!(
                    "`baseline` has {path}, and `paths` does not"
                )));
            }
            self.allow(Operation::Diagnostics, files.keys().copied());
            self.ask_each(
                files,
                |desk, language, files| desk.check(language, files, &earlier, severity),
                |files| files.into_iter().map(|path| (path, None)).collect(),
            )
        })?;
        let found = found.map(|mut all| {
            all.sort_by(|a, b| {
                (&a.path, a.span.from, a.severity).cmp(&(&b.path, b.span.from, b.severity))
            });
            all
        });
        Ok(found.cut(asked.limit.unwrap_or(usize::MAX)))
    }

    /// What the compiler of a language says about its files; where there is an earlier text, only what it
    /// did not say about that one. What nobody can be sure of is open.
    fn check(
        &mut self,
        language: Language,
        files: &[ProjectPath],
        earlier: &BTreeMap<ProjectPath, Arc<SourceText>>,
        severity: Severity,
    ) -> Answer<Vec<Diagnostic>> {
        let earlier = earlier.iter().filter(|(path, _)| files.contains(path));
        let earlier: BTreeMap<_, _> = earlier
            .map(|(path, text)| (path.clone(), text.clone()))
            .collect();
        let first = Look {
            files: files.to_vec(),
            texts: BTreeMap::new(),
            is_compared: !earlier.is_empty(),
        };
        let (mut now, mut before) = (Vec::new(), BTreeMap::new());
        let mut open = Vec::new();
        let mut asked = first.files.clone();
        let mut is_first = true;
        let mut next = |found| {
            let (checked, gaps) = parts(one_each(found, asked.len())?);
            if !mem::take(&mut is_first) {
                before.extend(asked.drain(..).zip(checked));
                // Most of it is true for both texts. A place in the earlier one is none in that of today.
                for mut gap in gaps {
                    let what = |one: &Open| (one.path.clone(), one.why, one.message.clone());
                    if !open.iter().any(|known| what(known) == what(&gap)) {
                        gap.at = gap.at.filter(|_| !earlier.contains_key(&gap.path));
                        open.push(gap);
                    }
                }
                return Ok(None);
            }
            open = gaps;
            now = checked;
            // Where nothing is wrong now, nothing is new.
            let mut worth = Vec::new();
            for (path, checked) in asked.drain(..).zip(&mut now) {
                if let Checked::Analysed(found) = checked {
                    found.retain(|one| one.severity <= severity);
                    if !found.is_empty() && earlier.contains_key(&path) {
                        worth.push(path);
                    }
                }
            }
            asked = worth;
            Ok((!asked.is_empty()).then(|| Look {
                files: asked.clone(),
                texts: earlier.clone(),
                is_compared: true,
            }))
        };
        let engine = self.engine(language);
        let end = engine.diagnostics(self.context, first, &mut next)?;
        let mut all = Vec::new();
        for (path, now) in files.iter().zip(now) {
            let Checked::Analysed(now) = now else {
                self.excluded.push(path.clone());
                continue;
            };
            let now = match before.remove(path) {
                Some(Checked::Analysed(before)) => {
                    self.new_since(path, now, &earlier[path], &before)
                }
                Some(Checked::Excluded) | None => now,
            };
            for found in now {
                match in_doubt(&found) {
                    Some(doubt) => open.push(doubt),
                    None => all.push(found),
                }
            }
        }
        Found::new(all, open).and_then(|all| Ok(end.map(|()| all)))
    }

    /// The files of the question that a compiler looks at, by language.
    fn to_check(&self, written: &[String]) -> Answer<BTreeMap<Language, Vec<ProjectPath>>> {
        if written.is_empty() {
            return Err(invalid("say which files or folders: with `paths`"));
        }
        let files = search::select(self.context, written, None, false)?;
        // In a folder there can be anything. A file that the question names itself has to have a compiler.
        let root = self.context.root();
        let named = written.iter().filter_map(|path| root.locate(path).ok());
        let strange = named
            .filter(|path| Language::checking(path).is_none() && root.absolute(path).is_file());
        let strange: Vec<_> = strange.collect();
        files.and_then(|files| {
            let mut of_language = BTreeMap::<_, Vec<_>>::new();
            for file in files {
                if let Some(language) = Language::checking(&file) {
                    of_language.entry(language).or_default().push(file);
                }
            }
            if let (true, Some(path)) = (of_language.is_empty(), strange.first()) {
                return Err(unsupported(path));
            }
            if of_language.is_empty() {
                let message = format!("no compiler here looks at a file in {}", written.join(", "));
                return Err(Refusal::new(Reason::Unsupported, message));
            }
            let open = strange.into_iter().map(|path| {
                let message = format!("no compiler here looks at {path}");
                Open::file(path, Why::Undecided, message)
            });
            Ok(Found::new(of_language, open.collect()))
        })
    }

    /// What a compiler says now and did not say before. An edit moves lines, so the places say nothing:
    /// the same message counts as often as it came before. Of several equal ones the new are those in a
    /// line that is new.
    fn new_since(
        &self,
        path: &ProjectPath,
        now: Vec<Diagnostic>,
        old_text: &SourceText,
        old: &[Diagnostic],
    ) -> Vec<Diagnostic> {
        type Kind<'a> = (Severity, Option<&'a str>, &'a str);
        fn kind(found: &Diagnostic) -> Kind<'_> {
            (found.severity, found.code.as_deref(), &found.message)
        }
        let mut known = BTreeMap::<Kind<'_>, Vec<&str>>::new();
        for found in old {
            let line = old_text.line(found.span.from.line()).unwrap_or_default();
            known.entry(kind(found)).or_default().push(line.trim());
        }
        // First those with the same line take their counterpart away, then the others take what is left.
        let mut rest = Vec::new();
        for (number, found) in now.iter().enumerate() {
            let line = self.context.line(path, found.span.from).unwrap_or_default();
            let lines = known.get_mut(&kind(found));
            let same = lines.and_then(|lines| {
                let at = lines.iter().position(|known| *known == line.trim())?;
                Some(lines.swap_remove(at))
            });
            if same.is_none() {
                rest.push(number);
            }
        }
        rest.retain(|number| {
            let lines = known.get_mut(&kind(&now[*number]));
            lines.and_then(Vec::pop).is_none()
        });
        let is_new = |number: usize| rest.binary_search(&number).is_ok();
        let now = now.iter().enumerate();
        now.filter(|(number, _)| is_new(*number))
            .map(|(_, found)| found.clone())
            .collect()
    }

    fn status(&self) -> Status {
        let engines = Language::ALL.into_iter();
        Status {
            version: crate::VERSION.to_owned(),
            project: self.context.root().path().to_path_buf(),
            engines: engines
                .map(|language| self.engine(language).status(self.context))
                .collect(),
            memory: self.context.memory(),
        }
    }
}

/// What was found, for a step in which the rest does not matter.
fn items<T>(found: &Found<T>) -> &T {
    match found {
        Found::Complete(all) => all.items(),
        Found::Incomplete(some) => some.items(),
    }
}

/// The same with what is open, for an answer that is put together from several.
fn parts<T>(found: Found<T>) -> (T, Vec<Open>) {
    match found {
        Found::Complete(all) => (all.into_items(), Vec::new()),
        Found::Incomplete(some) => {
            let open = some.open().to_vec();
            (some.into_items(), open)
        }
    }
}

/// What stays open when one part of a question has no answer for this reason. Nothing: it is a reason for all of it, like a
/// limit.
fn leaves_open(reason: Reason) -> Option<Why> {
    match reason {
        Reason::NoSymbol => Some(Why::NoName),
        Reason::NoSuchFile | Reason::Unreadable => Some(Why::Unread),
        Reason::NotInstalled => Some(Why::Missing),
        Reason::Unsupported | Reason::EngineFailed => Some(Why::Undecided),
        _ => None,
    }
}

/// The place that is open when only some settings make a problem of what was found there, and nobody knows whether these
/// count.
fn in_doubt(found: &Diagnostic) -> Option<Open> {
    let doubt = found.doubt.as_ref()?;
    let message = found.message.lines().next().unwrap_or_default();
    let message = message.trim_end_matches('.');
    let code = found.code.iter().map(|code| format!("{code} "));
    let message = format!("{doubt}: {}{message}", code.collect::<String>());
    let (path, at) = (found.path.clone(), found.span.from);
    Some(Open::at(path, at, Why::Undecided, message))
}

/// An engine gives one result for each place or text. Any other number would mix them up in silence.
fn one_each<T>(found: Found<Vec<T>>, asked: usize) -> Answer<Vec<T>> {
    found.and_then(|items| {
        if items.len() == asked {
            return Ok(Found::new(items, vec![]));
        }
        let message = format!("a mistake in oma-code: {} results for {asked}", items.len());
        Err(Refusal::new(Reason::Internal, message))
    })
}

fn unique<T: Ord>(mut items: Vec<T>) -> Vec<T> {
    items.sort();
    items.dedup();
    items
}

/// The one symbol that a question names. Several declarations with the same full name are one symbol,
/// like overloads, and the first stands for all of them.
fn choose(
    mut found: Vec<Symbol>,
    path: &ProjectPath,
    name: &str,
    line: Option<u32>,
) -> Result<Symbol, Refusal> {
    if let Some(line) = line {
        let begins = |symbol: &Symbol| symbol.place.at.line() == line;
        let any = found.iter().any(begins);
        // The line of a decorator belongs to the declaration, too.
        found.retain(|symbol| {
            begins(symbol) || !any && (symbol.start_line..=symbol.end_line).contains(&line)
        });
    }
    // `total` is the function with this name, and a method of a class only when there is no such function.
    if found.iter().any(|symbol| symbol.name == name) {
        found.retain(|symbol| symbol.name == name);
    }
    let Some(first) = found.first() else {
        return Err(not_declared(path, name));
    };
    if found.iter().all(|symbol| symbol.name == first.name) {
        return Ok(found.swap_remove(0));
    }
    let message = format!("{path} declares several `{name}`: {}", names(&found));
    let places = found.into_iter().map(|symbol| symbol.place).collect();
    Err(Refusal::new(Reason::AmbiguousSymbol, message).with_places(places))
}

fn names(symbols: &[Symbol]) -> String {
    let names: Vec<_> = symbols.iter().map(|symbol| symbol.name.as_str()).collect();
    names.join(", ")
}

/// Does a module of Python lie in this folder?
fn is_of_python(folder: &Path) -> bool {
    let files = fs::read_dir(folder).into_iter().flatten().flatten();
    let mut names = files.map(|file| file.file_name());
    names.any(|name| {
        let ending = Path::new(&name).extension();
        ending.is_some_and(|ending| ending == "py" || ending == "pyi")
    })
}

fn invalid(message: impl Into<String>) -> Refusal {
    Refusal::new(Reason::InvalidQuestion, message)
}

fn not_declared(path: &ProjectPath, name: &str) -> Refusal {
    Refusal::new(
        Reason::NoSymbol,
        format!("{path} does not declare `{name}`"),
    )
}

fn unsupported(path: &ProjectPath) -> Refusal {
    let message = format!(
        "nobody here knows the types in {path}, only those of TypeScript, JavaScript, Python and Dart. \
         `search` looks into every text file"
    );
    Refusal::new(Reason::Unsupported, message)
}

/// With what stands there instead, because that often shows what is wrong.
fn nothing_there(text: &SourceText, path: &ProjectPath, line: u32, message: &str) -> Refusal {
    let shown = match text.line(line) {
        Some(shown) => format!("{message}. That line is: {}", shown.trim()),
        None => format!("{message}: {path} has {} lines", text.line_count()),
    };
    Refusal::new(Reason::NoSymbol, shown)
}

#[cfg(test)]
mod tests;
