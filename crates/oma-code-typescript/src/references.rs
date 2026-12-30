//! Every place that uses a declaration.
//!
//! The texts say where a name of it stands, and the compiler says what the name means there. What stays in its
//! file is answered from that file, see `alone.rs`. For all else the compiler gets at first only the files
//! with a name. What depends on types it is asked again with few others, see `narrow.rs`. For what is open then it
//! gets the whole project, but most files of that come only when the compiler asks for them, see `late.rs`.

use std::borrow::Cow;
use std::cell::{Cell, OnceCell};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::panic::resume_unwind;
use std::rc::Rc;
use std::{iter, mem};

use oma_code_core::{
    Answer, Context, Found, Language, Open, Place, ProjectPath, Refusal, Symbol, Use, UseKind, Why,
    Word, both,
};
use rustc_hash::FxHashSet as HashSet;

use crate::alone::{MISTAKE, Past};
use crate::class::{heir, is_class, is_made, makes_itself, selves, supers};
use crate::config::{Configs, Options};
use crate::demand::{Demand, Met};
use crate::disk::Disk;
use crate::doubt::MOVED;
use crate::engine::Failure;
use crate::graph::{self, Graph, Rivals, Share, Waiting, is_mixed};
use crate::judge::{Judge, MADE, Places, UNSEEN, Verdict, member};
use crate::kin::{can_be_overridden, can_override, declared_by};
use crate::kind::kind;
use crate::names::{Finder, Names, Reach, Texts};
use crate::narrow::Narrowed;
use crate::own::Own;
use crate::program::{Checker, Compiler, File, Handle, Level, Project};
use crate::statements::DEFAULT;
use crate::subject::{Source, Subject, passed_module};
use crate::tree::Node;
use crate::ways::{Followed, Ways};
use crate::{alone, packages, parts, templates};

mod additions;
mod components;
mod pages;
mod unimported;

/// What is loaded, one step after the other. A small project is there at once instead of [`Level::Late`].
const STEPS: [Level; 3] = [Level::Files, Level::Late, Level::Everything];

/// When more files than these have a place that is open, one of them needs the next step in any case.
const MOST_OPEN: usize = 10;

const SAME: &str = "the module behind this path is the same as this one, and it can have more uses";

const TAKEN: &str =
    "another file says what this import means, too, and here the compiler takes what that says";

/// Places to look at in each project, by its config. The nearest projects of the files have none here.
pub(crate) type Asked = BTreeMap<Option<Rc<str>>, Places>;

/// Every place that means one of these symbols. A name can stand for several at once.
///
/// # Errors
/// There is no answer at all.
pub fn references(context: &Context, symbols: &[Symbol]) -> Answer<Vec<Use>> {
    let (disk, texts) = (Disk::new(context), Texts::new(context));
    let mut guesses = Vec::new();
    for symbol in symbols {
        let path = &symbol.place.path;
        let text = context.read(path)?;
        let guess = alone::guess(symbol, text.as_str(), &texts.statements(path));
        guesses.push((guess, &symbol.own_name));
    }
    let named = |wanted: &[Reach]| {
        let mut guesses = guesses.iter();
        let found = guesses.find(|(guess, _)| wanted.contains(guess));
        found.map(|(_, name)| name.as_str())
    };
    let far = named(&[Reach::Importers, Reach::Renamed, Reach::Holders]);
    let private = named(&[Reach::Private]).filter(|_| far.is_none());
    let (begun, past) = std::thread::scope(|scope| {
        let past = private.map(|name| scope.spawn(move || alone::past(context, name)));
        let begun = Compiler::start(context, &disk).and_then(|compiler| {
            let files = symbols.iter().map(|symbol| &symbol.place.path);
            let files = files.map(|path| compiler.tree_of(path));
            let files = files.collect::<Result<Vec<_>, _>>()?;
            Ok((compiler, files))
        });
        (
            begun,
            past.map(|past| past.join().unwrap_or_else(|panic| resume_unwind(panic))),
        )
    });
    let (mut compiler, files) = begun?;
    let past = past.transpose()?;

    let known = Repository::default();
    let search = Search {
        context,
        disk: &disk,
        texts: &texts,
        name: far,
        past: Cell::new(past),
        known: match context.ends_with_question() {
            // To give it back piece by piece takes a while in a large repository, and the system does not need that.
            true => Box::leak(Box::default()),
            false => &known,
        },
    };
    let mut known = Known::default();
    for (symbol, file) in symbols.iter().zip(files) {
        known.join(search.symbol(&mut compiler, &symbol.place, &file)?);
    }
    Ok(search.answer(known))
}

/// What is known about the repository around the file of a declaration. Nothing of it is read before it is
/// needed.
#[derive(Default)]
pub(crate) struct Repository<'q> {
    own: OnceCell<Own<'q>>,
    configs: OnceCell<Configs<'q>>,
    graph: OnceCell<Graph<'q>>,
    ways: OnceCell<Ways<'q>>,
}

/// The same, once it is read.
#[derive(Clone, Copy)]
pub(crate) struct Around<'q> {
    pub(crate) own: &'q Own<'q>,
    pub(crate) configs: &'q Configs<'q>,
    /// Who imports whom.
    pub(crate) graph: &'q Graph<'q>,
    pub(crate) ways: &'q Ways<'q>,
    pub(crate) texts: &'q Texts<'q>,
}

/// A place that nobody can decide.
pub(crate) struct Doubt {
    file: ProjectPath,
    place: Range<u32>,
    why: Why,
    message: Cow<'static, str>,
    /// Nothing that is missing would help, see [`Verdict::Undecided`].
    pub(crate) is_final: bool,
}

impl Doubt {
    /// Does it only depend on the order in which the compiler reads the files? See [`Judge::is_moved`].
    pub(crate) fn is_moved(&self) -> bool {
        self.message == MOVED
    }
}

/// What is known about the uses of a symbol.
#[derive(Default)]
pub(crate) struct Known {
    /// Nobody has looked yet what happens there.
    uses: Places,
    /// The others, also those that name it although nobody gets it there, see [`Verdict::Named`].
    kinds: BTreeMap<UseKind, Places>,
    pub(crate) doubts: Vec<Doubt>,
    /// What else is open: files that nobody could read, and places that are not for this compiler.
    open: Vec<Open>,
    /// See [`Judge::unsettled`].
    pub(crate) unsettled: BTreeSet<ProjectPath>,
    /// The declarations of a member and those that it overrides.
    above: HashSet<Handle>,
}

impl Known {
    pub(crate) fn join(&mut self, other: Self) {
        for (file, places) in other.uses {
            self.uses.entry(file).or_default().extend(places);
        }
        for (kind, places) in other.kinds {
            let known = self.kinds.entry(kind).or_default();
            for (file, places) in places {
                known.entry(file).or_default().extend(places);
            }
        }
        self.doubts.extend(other.doubts);
        self.open.extend(other.open);
        self.unsettled.extend(other.unsettled);
        self.above.extend(other.above);
    }

    /// All places of which it is certain that they have to do with it.
    fn found(&self) -> impl Iterator<Item = &Places> {
        iter::once(&self.uses).chain(self.kinds.values())
    }

    /// Adds what the compiler says about these places.
    pub(crate) fn collect(&mut self, places: Places, verdicts: Vec<Verdict>) {
        let places = places.into_iter().flat_map(|(file, places)| {
            let places = places.into_iter();
            places.map(move |place| (file.clone(), place))
        });
        for ((file, place), verdict) in places.zip(verdicts) {
            let is_final = matches!(verdict, Verdict::Undecided(_) | Verdict::Itself(_));
            let (why, message) = match verdict {
                Verdict::Use => {
                    self.uses.entry(file).or_default().push(place);
                    continue;
                }
                Verdict::Named(kind) => {
                    self.add(kind, file, place);
                    continue;
                }
                Verdict::Other | Verdict::Undeclared(_) => continue,
                Verdict::Itself(itself) => {
                    self.above.extend(itself.above);
                    if !itself.is_built {
                        continue;
                    }
                    (Why::Undecided, MADE.into())
                }
                Verdict::Unsaid(_) => (Why::Missing, UNSEEN.into()),
                Verdict::Open(why, message) => (why, message.into()),
                Verdict::Undecided(message) => (Why::Undecided, message.into()),
                Verdict::Failed(message) => (Why::Undecided, message.into()),
            };
            self.doubts.push(Doubt {
                file,
                place,
                why,
                message,
                is_final,
            });
        }
    }

    fn add(&mut self, kind: UseKind, file: ProjectPath, place: Range<u32>) {
        let known = self.kinds.entry(kind).or_default();
        known.entry(file).or_default().push(place);
    }

    /// Adds words like `this` and `super`.
    fn add_words(&mut self, file: &ProjectPath, words: &[Node]) {
        if !words.is_empty() {
            let places = words.iter().map(|word| word.word());
            self.uses.entry(file.clone()).or_default().extend(places);
        }
    }
}

/// A declaration, and what is known about it before anything is loaded.
#[derive(Clone, Copy)]
struct Question<'n, 'q> {
    around: Around<'q>,
    subject: &'n Subject,
    names: &'n Names,
    turn: Option<Turn<'n>>,
}

/// Several files say what an import means, see [`Rivals`].
#[derive(Clone, Copy)]
struct Turn<'n> {
    /// The others.
    rivals: &'n BTreeSet<ProjectPath>,
    /// Does the file of the declaration come before them, whatever the project says?
    is_first: bool,
}

impl Question<'_, '_> {
    /// The order in which the compiler gets the files of a project. Not every project has the file of the declaration.
    fn in_turn(&self, mut order: Vec<ProjectPath>) -> Vec<ProjectPath> {
        let own = order.iter().position(|file| *file == self.subject.file);
        if let Some(own) = own.filter(|_| self.turn.is_some_and(|turn| turn.is_first)) {
            order[..=own].rotate_right(1);
        }
        order
    }
}

/// The files that get past `private`, and how.
type PastFiles = Found<Vec<(ProjectPath, Past)>>;

/// What all steps of a question share.
pub(crate) struct Search<'q> {
    context: &'q Context,
    pub(crate) disk: &'q Disk<'q>,
    texts: &'q Texts<'q>,
    /// The first name to look for when reading all files.
    name: Option<&'q str>,
    past: Cell<Option<PastFiles>>,
    known: &'q Repository<'q>,
}

impl<'q> Search<'q> {
    /// Reads what is around the file of the declaration.
    fn around(&self, compiler: &mut Compiler) -> Result<Around<'q>, Refusal> {
        let known = self.known;
        if let (Some(own), Some(configs), Some(graph), Some(ways)) = (
            known.own.get(),
            known.configs.get(),
            known.graph.get(),
            known.ways.get(),
        ) {
            return Ok(Around {
                own,
                configs,
                graph,
                ways,
                texts: self.texts,
            });
        }
        let (own, configs) = self.configs(compiler);
        // This needs the list of files, but only the imports have to wait for their texts.
        let (context, name) = (self.context, self.name);
        let prepare = || {
            compiler.know(self.disk.files());
            Graph::prepare(context, self.disk, own, configs)
        };
        let (scanned, finish) = both(|| graph::scan(context, name), prepare);
        let scanned = scanned?;
        // Later steps only read individual files. Windows can start reclaiming the pages of Git's packs.
        context.has_seen_all();
        let graph = known.graph.get_or_init(|| finish(scanned));
        let ways = known.ways.get_or_init(|| {
            let ways = Ways::new(self.disk, own, configs, self.texts);
            ways.add_told(graph.told());
            ways.add_built(graph.built());
            ways
        });
        Ok(Around {
            own,
            configs,
            graph,
            ways,
            texts: self.texts,
        })
    }

    /// The packages of the repository, and its configs.
    fn configs(&self, compiler: &Compiler) -> (&'q Own<'q>, &'q Configs<'q>) {
        let own = self.known.own.get_or_init(|| Own::new(self.disk));
        let new = || Configs::new(self.disk, own, compiler.is_exact());
        (own, self.known.configs.get_or_init(new))
    }

    /// `itself`: what [`itself`](Self::itself) says.
    fn names(
        &self,
        compiler: &Compiler,
        around: Around,
        subject: &Subject,
        past: &BTreeSet<ProjectPath>,
        itself: Option<&Known>,
    ) -> Result<Names, Refusal> {
        if subject.reach == Reach::File {
            return Ok(Names::alone(&subject.file, &subject.name));
        }
        let finder = Finder {
            graph: around.graph,
            configs: around.configs,
            texts: self.texts,
        };
        let above = itself.map(|itself| &itself.above);
        let files = above.into_iter().flatten();
        let files = files.filter_map(|one| compiler.path(one.file()));
        // Nobody uses what a build makes, see `Judge::is_built`.
        let files = files.filter(|file| !around.graph.is_made(file)).cloned();
        let files = files.collect();
        let names = finder.follow(&subject.file, &subject.name, subject.reach, past, &files)?;
        Ok(match above {
            Some(above) => names.with_kin(above.clone(), around.graph),
            None => names,
        })
    }

    /// Looks what a member overrides. Whoever uses one of these can use it, too, so this comes before all other places.
    /// Nothing when it has nothing to do with any other member.
    fn itself(
        &self,
        compiler: &mut Compiler,
        around: Around<'q>,
        subject: &Subject,
    ) -> Result<Option<Known>, Failure> {
        if !subject.is_member || subject.reach != Reach::Holders {
            return Ok(None);
        }
        let file = compiler.tree_of(&subject.file)?;
        let name = file.tree.name_at(subject.end);
        if !can_be_overridden(name) {
            return Ok(None);
        }
        let mut known = Known::default();
        if !can_override(declared_by(name), around.graph) {
            return Ok(Some(known));
        }
        let mut names = Names::alone(&subject.file, &subject.name);
        names.hiding = around.graph.hiding().cloned().collect();
        if !names.hiding.is_empty() {
            names.behind_hidden.insert(subject.file.clone());
        }
        let names = names.with_kin(HashSet::default(), around.graph);
        let own = std::iter::once(subject.begin..subject.end).collect();
        let own = Places::from([(subject.file.clone(), own)]);
        let narrowed = self.narrowly(compiler, around, subject, &names, &own)?;
        let left = narrowed.settle(&mut known);
        let question = Question {
            around,
            subject,
            names: &names,
            turn: None,
        };
        self.decide(compiler, question, Level::Late, left, &mut known)?;
        Ok(Some(known))
    }

    /// What the file with a declaration says by itself about the places in it.
    fn alone(&self, compiler: &mut Compiler, subject: &Subject) -> Result<Known, Failure> {
        let names = Names::alone(&subject.file, &subject.name);
        let mut places = self.places(subject, &names);
        if subject.is_hidden() {
            let file = compiler.tree_of(&subject.file)?;
            let home = |end| alone::home(file.tree.name_at(end));
            let own = home(subject.end);
            for places in places.values_mut() {
                places.retain(|place| !own.is_missing() && home(place.end) == own);
            }
            return Ok(Known {
                uses: places,
                ..Known::default()
            });
        }
        if places.is_empty() {
            return Ok(Known::default());
        }
        compiler.load_only(&subject.file)?;
        let mut known = judge(
            compiler,
            None,
            subject,
            &names,
            &places,
            &Places::new(),
            None,
        )?;
        let is_mistake = |doubt: &Doubt| doubt.message == MISTAKE;
        if known.doubts.iter().any(is_mistake) && self.configs(compiler).1.covers(&subject.file) {
            known.doubts.retain(|doubt| !is_mistake(doubt));
        }
        Ok(known)
    }

    /// The other files that get past `private`.
    fn past(&self, compiler: &mut Compiler, subject: &Subject) -> Answer<BTreeSet<ProjectPath>> {
        let past = match self.past.take() {
            Some(past) => past,
            None => alone::past(self.context, &subject.name)?,
        };
        let (past, open) = parts(past);
        let mut files = BTreeSet::new();
        for (file, how) in past {
            if file == subject.file || self.context.is_ignored(&file) {
                continue;
            }
            if how == Past::Quiet || !self.configs(compiler).1.covers(&file) {
                files.insert(file);
            }
        }
        Ok(Found::new(files, open))
    }

    /// Finds the uses of what is declared at a place.
    fn symbol(
        &self,
        compiler: &mut Compiler,
        Place { path, at }: &Place,
        file: &File,
    ) -> Result<Known, Refusal> {
        let (text, statements) = (self.texts.text(path), self.texts.statements(path));
        let source = Source {
            path,
            text: &text,
            tree: &file.tree,
            statements: &statements,
        };
        let asked = source.asked(*at)?;
        if asked.is_constructor {
            let mut known = self.constructor(compiler, asked.subjects)?;
            self.look(compiler, &mut known, false)?;
            return Ok(known);
        }
        let mut known = Known::default();
        for subject in &asked.subjects {
            let mut found = self.follow(compiler, subject)?;
            let class = source.tree.around(subject.begin).parent();
            if is_class(class) {
                found.add_words(path, &selves(class));
            }
            if let Some(uses) = found.uses.get_mut(path) {
                // In `exports.total = function total() {}` both names are the declaration.
                let is_own = |begin| asked.subjects.iter().any(|one| one.begin == begin);
                uses.retain(|place| !is_own(place.start));
            }
            self.look(compiler, &mut found, subject.is_member)?;
            known.join(found);
        }
        // `module.exports = require("./cart")`: who asks for this module gets no uses of the other one.
        let assignments = asked.subjects.iter();
        let assignments = assignments.map(|one| source.tree.name_at(one.end).parent().parent());
        if let Some(same) = assignments.filter_map(passed_module).next() {
            let graph = self.around(compiler)?.graph;
            if !graph.targets(&same.text(), path).is_empty() {
                known.doubts.push(Doubt {
                    file: path.clone(),
                    place: same.word(),
                    why: Why::Undecided,
                    message: SAME.into(),
                    is_final: true,
                });
            }
        }
        Ok(known)
    }

    /// Looks what happens in the places that use it, right behind the search, because then the compiler has most of these
    /// files.
    fn look(&self, compiler: &Compiler, known: &mut Known, is_member: bool) -> Result<(), Failure> {
        for (file, places) in std::mem::take(&mut known.uses) {
            let (text, statements) = (self.texts.text(&file), self.texts.statements(&file));
            let loaded = compiler.tree_of(&file)?;
            for place in places {
                let kind = if statements.passes(text.from_utf16(place.start)) {
                    UseKind::Import
                } else {
                    // `this` and `super` are no names.
                    let name = Some(loaded.tree.name_at(place.end));
                    let name = name.filter(|name| !name.is_missing());
                    let name = name.unwrap_or_else(|| loaded.tree.around(place.start));
                    kind(name, is_member)
                };
                known.add(kind, file.clone(), place);
            }
        }
        Ok(())
    }

    /// Finds the uses of a declaration by its names.
    fn follow(&self, compiler: &mut Compiler, subject: &Subject) -> Result<Known, Failure> {
        let mut known = Known::default();
        let mut past = BTreeSet::new();
        let stays = matches!(subject.reach, Reach::File | Reach::Private);
        if stays {
            known = self.alone(compiler, subject)?;
            let mut open = Vec::new();
            if subject.reach == Reach::Private {
                (past, open) = parts(self.past(compiler, subject)?);
            }
            if known.doubts.is_empty() && past.is_empty() {
                known.open.extend(open);
                return Ok(known);
            }
        }

        let around = self.around(compiler)?;
        let itself = self.itself(compiler, around, subject)?;
        let mut names = self.names(compiler, around, subject, &past, itself.as_ref())?;
        let mut wanted = self.places(subject, &names);
        let pages = self.pages(compiler, around, &names, subject)?;
        let mut mixed = pages.open;
        mixed.extend(self.unimported(compiler, &names)?);
        if subject.is_member && subject.reach == Reach::Holders {
            // What a template says is not for this compiler. A look at a long file needs much memory for a moment, so it comes
            // before the compiler has anything.
            let graph = around.graph;
            let open = templates::open(
                self.context,
                &graph.templates(&subject.name),
                graph.components(),
                &subject.name,
            );
            mixed.extend(open);
        }
        wanted.extend(pages.known);
        names.pages = pages.scripts;
        if stays {
            // What the file says by itself is certain.
            wanted.remove(&subject.file);
            wanted.extend(places_of(known.doubts.iter()));
        }
        // What a member means depends on types, and they come from what the files import.
        let mut first = if subject.adds || subject.is_member || stays {
            Level::Late
        } else {
            Level::Files
        };
        let question = Question {
            around,
            subject,
            names: &names,
            turn: None,
        };
        let rivals = match &subject.pattern {
            Some(pattern) => {
                let own = &subject.file;
                let files = wanted.keys();
                let files = files.filter(|file| *file != own && !names.is_apart(file, own));
                around.graph.rivals(own, pattern, files)?
            }
            None => None,
        };
        if let Some(rivals) = &rivals {
            self.in_turns(compiler, question, first, rivals, wanted, &mut known)?;
        } else {
            let mut asked = Asked::new();
            if subject.is_member && !subject.adds {
                known.doubts.clear();
                let narrowed = self.narrowly(compiler, around, subject, &names, &wanted)?;
                asked = narrowed.settle(&mut known);
                first = Level::Late;
            } else {
                asked.insert(None, wanted);
            }
            self.decide(compiler, question, first, asked, &mut known)?;
        }
        known.join(itself.unwrap_or_default());
        known.open.extend(names.open);
        // A place that is open itself can be so because of the config, and then it says why.
        let mut unsettled = std::mem::take(&mut known.unsettled);
        if subject.adds && around.graph.adds_blindly(&subject.file) {
            unsettled.insert(subject.file.clone());
        }
        let lacking = known.doubts.iter();
        let lacking = lacking.filter(|doubt| doubt.why == Why::Missing);
        let lacking = lacking.filter(|doubt| names.gaps.contains_key(&doubt.file));
        unsettled.extend(lacking.map(|doubt| doubt.file.clone()));
        for file in &unsettled {
            let own = || around.configs.open(file);
            for gap in names.gaps.get(file).cloned().unwrap_or_else(own) {
                if !known.open.contains(&gap) {
                    known.open.push(gap);
                }
            }
        }
        pages.positions.restore(&mut known);
        known.open.extend(mixed);
        Ok(known)
    }

    /// Several files say what an import means. Each place is asked about in the order of its project. Where that has
    /// another file in front, the compiler gets the one with the declaration first, too. What is a use only then stays
    /// open, unless another project says that it is one: it is one as soon as somebody changes the config, or opens the
    /// files in another order.
    fn in_turns(
        &self,
        compiler: &mut Compiler,
        question: Question<'_, 'q>,
        first: Level,
        rivals: &Rivals,
        mut wanted: Places,
        known: &mut Known,
    ) -> Result<(), Failure> {
        let turn = |is_first| {
            let rivals = &rivals.files;
            let turn = Some(Turn { rivals, is_first });
            Question { turn, ..question }
        };
        let near = |places| Asked::from([(None, places)]);
        let mut behind = wanted.clone();
        behind.retain(|file, _| rivals.behind.contains_key(file));
        // Where a project lacks the declaration, the compiler has it only because we ask.
        wanted.retain(|file, _| rivals.behind.get(file).is_none_or(|one| one.is_inside));
        self.decide(compiler, turn(false), first, near(wanted), known)?;

        let open = places_of(known.doubts.iter());
        let left = without(&behind, &[&known.uses, &open]);
        let mut found = Known::default();
        self.decide(compiler, turn(true), first, near(left), &mut found)?;

        let (mut ours, mut asked) = (Places::new(), Asked::new());
        for (file, places) in std::mem::take(&mut found.uses) {
            let Some(projects) = &rivals.behind[&file].elsewhere else {
                known.uses.entry(file).or_default().extend(places);
                continue;
            };
            for config in projects {
                let there = asked.entry(Some(config.clone())).or_default();
                there.insert(file.clone(), places.clone());
            }
            ours.insert(file, places);
        }
        known.join(found);
        let mut found = Known::default();
        self.decide(compiler, turn(false), first, asked, &mut found)?;
        let taken = without(&ours, &[&found.uses]);
        known.join(found);
        for (file, places) in taken {
            known.doubts.extend(places.into_iter().map(|place| Doubt {
                file: file.clone(),
                place,
                why: Why::Undecided,
                message: TAKEN.into(),
                is_final: true,
            }));
        }
        Ok(())
    }

    /// Asks the compiler about these places, with more of the projects in each step, until nothing is open any more.
    fn decide(
        &self,
        compiler: &mut Compiler,
        question: Question<'_, 'q>,
        first: Level,
        mut asked: Asked,
        known: &mut Known,
    ) -> Result<(), Failure> {
        let Question {
            around,
            subject,
            names,
            ..
        } = question;
        let mut moved = Places::new();
        for level in STEPS {
            asked.retain(|_, places| !places.is_empty());
            if level < first || asked.is_empty() {
                continue;
            }
            let mut found = Known::default();
            let mut left = Asked::new();
            let now = places_of(known.doubts.iter().filter(|doubt| doubt.is_moved()));
            let before = mem::replace(&mut moved, now);
            if level == Level::Everything {
                // Where files on demand say nothing, this still counts.
                for (file, places) in before {
                    moved.entry(file).or_default().extend(places);
                }
            }
            for (config, places) in &asked {
                // What is a use in one project, or open, needs no answer from another one.
                let open = places_of(found.doubts.iter());
                let settled = known.found().chain(found.found()).chain([&open]);
                let places = &without(places, &Vec::from_iter(settled));
                if places.is_empty() {
                    continue;
                }
                let before = found.doubts.len();
                let files = places.keys().map(|file| {
                    let nearest = || around.configs.of(file);
                    (config.clone().or_else(nearest), file)
                });
                if level == Level::Late {
                    let (open, known) = self.late(compiler, question, files, places, &moved)?;
                    left.insert(config.clone(), open);
                    found.join(known);
                    continue;
                }
                let projects = self.projects(question, level, files)?;
                let check = |compiler: &Compiler, places: &Places, later: Option<&mut Places>| {
                    judge(
                        compiler,
                        Some(around),
                        subject,
                        names,
                        places,
                        &moved,
                        later,
                    )
                };
                let (mut pending, mut waiting) = (Vec::new(), &projects[..]);
                while !waiting.is_empty() {
                    let many = match level {
                        // One whole project after the other, because each can need nearly all the memory there is.
                        Level::Everything => 1,
                        _ => {
                            let graph = around.graph;
                            graph.how_many(waiting.iter(), compiler.at_a_time)
                        }
                    };
                    let (projects, rest) = waiting.split_at(many);
                    waiting = rest;
                    compiler.load(level, projects.to_vec())?;
                    if let [project] = projects
                        && project.separate
                        && project.files.len() > 1
                    {
                        let mut later = Places::new();
                        found.join(check(compiler, places, Some(&mut later))?);
                        if !later.is_empty() {
                            pending.push((project, later));
                        }
                    } else {
                        found.join(check(compiler, places, None)?);
                    }
                }
                // A single key can lead through thousands of members of conditional types. Give the
                // walk its own compiler with just those roots, after the other groups have finished.
                for (project, places) in pending {
                    let files = places.keys().cloned().collect();
                    let order =
                        around
                            .graph
                            .arrange(project.elsewhere(), &files, &project.others, true)?;
                    around.graph.release_traversals();
                    let smaller = Project {
                        files,
                        order: question.in_turn(order),
                        ..project.clone()
                    };
                    compiler.load(level, vec![smaller])?;
                    found.join(check(compiler, &places, None)?);
                }
                let doubts = found.doubts[before..].iter();
                left.insert(
                    config.clone(),
                    places_of(doubts.filter(|doubt| !doubt.is_final)),
                );
            }
            if level == Level::Files
                && let Some(narrowed) = self.by_types(compiler, question, &found)?
            {
                found.doubts.retain(|doubt| doubt.is_final);
                known.join(found);
                asked = narrowed.settle(known);
                continue;
            }
            asked = left;
            known.doubts.retain(|doubt| doubt.is_final);
            known.join(found);
        }
        Ok(())
    }

    /// Asks about places in these files, while most others of a project come only when the checker asks for them. Which places
    /// need the whole project, and what is known about the rest?
    fn late<'f>(
        &self,
        compiler: &mut Compiler,
        question: Question<'_, 'q>,
        files: impl Iterator<Item = (Option<Rc<str>>, &'f ProjectPath)>,
        places: &Places,
        moved: &Places,
    ) -> Result<(Places, Known), Failure> {
        let Question {
            around, subject, ..
        } = question;
        let mut waiting = Waiting::new(files);
        let (mut left, mut known) = (Places::new(), Known::default());
        // The orders of a hundred projects are too much to keep, so one project comes after the other.
        loop {
            let together = around.graph.together(&mut waiting, &subject.file)?;
            if together.is_empty() {
                return Ok((left, known));
            }
            let (open, more) = self.as_one(compiler, question, &together, places, moved)?;
            left.extend(open);
            known.join(more);
        }
    }

    /// The same for files of projects that can be asked together, see [`Graph::together`].
    fn as_one(
        &self,
        compiler: &mut Compiler,
        question: Question<'_, 'q>,
        projects: &[Share],
        places: &Places,
        moved: &Places,
    ) -> Result<(Places, Known), Failure> {
        let files = projects.iter().flat_map(|(_, files)| files.iter().copied());
        let files = files.filter(|file| places.contains_key(file));
        let files = files.map(|file| (projects[0].0.clone(), file));
        let (mut left, mut known) = (Places::new(), Known::default());
        for mut project in self.projects(question, Level::Late, files)? {
            let mut places = places.clone();
            places.retain(|file, _| project.files.contains(file));
            project.places = places.values().map(Vec::len).sum();
            if let Some(whole) = self.at_once(compiler, question, &project, &places, moved)? {
                known.join(whole);
                continue;
            }
            for part in divided(question, project, compiler.at_a_time)? {
                let mut places = places.clone();
                places.retain(|file, _| part.files.contains(file));
                if let Some(more) = self.on_demand(compiler, question, part, &places, moved)? {
                    let doubts = more.doubts.iter();
                    left.extend(places_of(doubts.filter(|doubt| !doubt.is_final)));
                    known.join(more);
                } else if projects.len() == 1 {
                    left.extend(places);
                } else {
                    // Perhaps only one of them needs all of its files.
                    for project in projects.chunks(1) {
                        let (open, more) =
                            self.as_one(compiler, question, project, &places, moved)?;
                        left.extend(open);
                        known.join(more);
                    }
                }
            }
        }
        Ok((left, known))
    }

    /// Asks about places in a whole project that is there at once. Nothing when it is too large for that, see
    /// [`Compiler::room`].
    fn at_once(
        &self,
        compiler: &mut Compiler,
        question: Question<'_, 'q>,
        project: &Project,
        places: &Places,
        moved: &Places,
    ) -> Result<Option<Known>, Failure> {
        let Question {
            around,
            subject,
            names,
            ..
        } = question;
        let graph = around.graph;
        if graph.length_behind(project)? > compiler.room(project) {
            return Ok(None);
        }
        // No file comes later, so each of them has its place by the way of the compiler.
        let Project { files, others, .. } = project;
        let order = graph.arrange(project.elsewhere(), files, others, true)?;
        let project = Project {
            order: question.in_turn(order),
            ..project.clone()
        };
        if !compiler.load(Level::Small, vec![project])? {
            return Ok(None);
        }
        let mut known = judge(compiler, Some(around), subject, names, places, moved, None)?;
        // Nothing else can come.
        for doubt in &mut known.doubts {
            doubt.is_final = true;
        }
        Ok(Some(known))
    }

    /// Asks about places in a project whose files come when the checker asks for them, until it has all that it wants, see
    /// [`crate::demand`]. Nothing when only the whole project can answer.
    fn on_demand(
        &self,
        compiler: &mut Compiler,
        question: Question<'_, 'q>,
        mut project: Project,
        places: &Places,
        moved: &Places,
    ) -> Result<Option<Known>, Failure> {
        let Question {
            around,
            subject,
            names,
            ..
        } = question;
        let Around {
            configs,
            graph,
            ways,
            ..
        } = around;
        let mut demand = Demand::new(self.context, self.disk, configs, ways, graph);
        loop {
            compiler.load(Level::Late, vec![project.clone()])?;
            let mut known = judge(compiler, Some(around), subject, names, places, moved, None)?;
            let checker = Checker::new(compiler, &compiler.programs()[0]);
            let is_open = known.doubts.iter().any(|doubt| !doubt.is_final);
            match demand.meet(&mut project, checker, Vec::new(), is_open)? {
                Met::All => {
                    for doubt in &mut known.doubts {
                        doubt.is_final |= !doubt.is_moved();
                    }
                    return Ok(Some(known));
                }
                Met::More => project.order = question.in_turn(mem::take(&mut project.order)),
                Met::Never => return Ok(None),
            }
        }
    }

    /// Looks with few files at what only types leave open, like the key in `mock("kit", () => ({ default: load }))`. Mostly
    /// a package says what is expected there, and then nothing that the files import would help. Nothing when a place is
    /// open for another reason, or when so many files have one that these do not get by without the next step.
    fn by_types(
        &self,
        compiler: &mut Compiler,
        question: Question<'_, 'q>,
        found: &Known,
    ) -> Result<Option<Narrowed>, Failure> {
        let Question {
            around,
            subject,
            names,
            turn,
        } = question;
        let open = places_of(found.doubts.iter().filter(|doubt| !doubt.is_final));
        if turn.is_some() || subject.adds || open.is_empty() || open.len() > MOST_OPEN {
            return Ok(None);
        }
        for (path, places) in &open {
            let file = compiler.tree_of(path)?;
            if places
                .iter()
                .any(|place| member(&file, place, None).is_none())
            {
                return Ok(None);
            }
        }
        let narrowed = self.narrowly(compiler, around, subject, names, &open)?;
        Ok(Some(narrowed))
    }

    /// All places with one of the names, except for the declaration itself, and those that load its module. For those
    /// in files of frameworks see [`pages`](Self::pages).
    fn places(&self, subject: &Subject, names: &Names) -> Places {
        let mut places = Places::new();
        for file in names.files.iter().filter(|file| !is_mixed(file)) {
            let text = self.texts.text(file);
            let loads = names.loads.get(file).into_iter().flatten();
            let mut found: Vec<_> = loads.map(|load| load.path.clone()).collect();
            for name in names.of(file) {
                let units = u32::try_from(name.encode_utf16().count()).unwrap_or(u32::MAX);
                let word = Word::new(name, Language::TypeScript);
                let all = match name {
                    DEFAULT => names.defaults(file, text.as_str()),
                    _ => word.places(text.as_str()).collect(),
                };
                for at in all {
                    let (before, behind) = text.as_str().split_at(at);
                    let begin = text.to_utf16(at);
                    let is_own = *file == subject.file && begin == subject.begin;
                    if !is_own && !is_end_of_text(before, &behind[name.len()..]) {
                        found.push(begin..begin + units);
                    }
                }
            }
            if !found.is_empty() {
                places.insert(file.clone(), found);
            }
        }
        places
    }

    /// The projects with these configs and files, with as much of each as this step needs.
    fn projects<'f>(
        &self,
        question: Question<'_, 'q>,
        level: Level,
        wanted: impl Iterator<Item = (Option<Rc<str>>, &'f ProjectPath)>,
    ) -> Result<Vec<Project>, Refusal> {
        let Question {
            around,
            subject,
            names,
            turn,
        } = question;
        let Around {
            configs,
            graph,
            ways,
            ..
        } = around;
        // Without what is declared for everyone, projects in which imports lead to the same are one.
        let by_meaning = level < Level::Late && !names.for_everyone;
        let mut groups = BTreeMap::new();
        for (config, file) in wanted {
            let key = config.as_ref().map(|config| match by_meaning {
                true => configs.read(config).meaning().to_owned(),
                false => config.to_string(),
            });
            // For a file beside a project can hold more than for those in it.
            let ambient = match level >= Level::Late {
                true => Some(graph.around_in(config.as_deref(), file)?),
                false => None,
            };
            let is_stray = graph.is_stray(config.as_deref(), file)?;
            let apart = names.apart.get(file);
            let is_elsewhere = config != configs.of(file);
            // When all files have the same config, it does not matter for which of them another one is nearer.
            let key = (key, ambient, apart, is_stray, by_meaning && is_elsewhere);
            let group = groups.entry(key);
            let (_, files, is_one_elsewhere) = group.or_insert((config, BTreeSet::new(), false));
            files.insert(file.clone());
            *is_one_elsewhere |= is_elsewhere;
        }

        let mut large = Vec::new();
        let mut projects = Vec::new();
        for ((_, ambient, apart, ..), (config, files, is_elsewhere)) in groups {
            let mut others = BTreeSet::from([subject.file.clone()]);
            let mut packages = Vec::new();
            if level == Level::Files {
                others.extend(names.through.files().iter().cloned());
            }
            if let Some(apart) = apart {
                others.retain(|file| !apart.contains(file));
            }
            if let Some(ambient) = ambient {
                others.extend(ambient.files.iter().cloned());
                // Those that hold for everyone, although none of these files imports them.
                packages = packages::speaking(graph, config.as_deref());
            }
            if let Some(Turn { rivals, .. }) = turn {
                for file in &files {
                    let there = graph.around_in(config.as_deref(), file)?;
                    others.extend(there.speaking.intersection(rivals).cloned());
                }
            }
            let mut project = Project {
                options: self.options(around, config.as_deref()),
                config,
                is_elsewhere,
                files,
                others,
                packages,
                ..Project::default()
            };
            let followed = match level {
                Level::Files => Followed::default(),
                _ => graph.guests(project.elsewhere(), &project.files)?,
            };
            project.guests = ways.guests(&project, followed);
            let config = project.elsewhere();
            // Where it counts in a step before, the whole project is asked, too, see [`Judge::is_moved`].
            if level == Level::Everything {
                let memory = self.context.limits().memory_mb;
                let groups = graph.groups(config, &project.files, &project.others, memory)?;
                if !groups.is_empty() {
                    project.files.clear();
                    for group in groups {
                        let into = if group.large {
                            &mut large
                        } else {
                            &mut projects
                        };
                        into.push(Project {
                            files: group.files,
                            order: question.in_turn(group.order),
                            separate: true,
                            ..project.clone()
                        });
                    }
                    continue;
                }
            }
            if level >= Level::Late || turn.is_some() {
                // Only the first files stay where they are when the others come later.
                let follows = level != Level::Late;
                let order = graph.arrange(config, &project.files, &project.others, follows)?;
                project.order = question.in_turn(order);
            }
            projects.push(project);
        }
        if large.is_empty() {
            return Ok(projects);
        }
        graph.release_traversals();
        // Ask the largest groups first, before the compiler has seen files from any other project.
        large.sort_by_key(|project| std::cmp::Reverse(project.files.len()));
        large.extend(projects);
        Ok(large)
    }

    pub(crate) fn full(&self, file: &ProjectPath) -> String {
        self.disk.full(file)
    }

    /// The options that count more than those that the compiler reads in the config.
    fn options(&self, around: Around<'q>, config: Option<&str>) -> Options {
        // Where the packages of the repository are. Also the first step needs it: an import leads to a file
        // that is loaded because it has the name.
        around.configs.told(config, around.graph.told())
    }

    /// Finds `new Cart()` and `super()`, also those of classes that take over the constructor.
    fn constructor(
        &self,
        compiler: &mut Compiler,
        classes: Vec<Subject>,
    ) -> Result<Known, Failure> {
        let mut known = Known::default();
        let (mut queue, mut seen) = (classes, Vec::new());
        while let Some(class) = queue.pop() {
            if seen.contains(&class) {
                continue;
            }
            let found = self.follow(compiler, &class)?;
            known.open.extend(found.open);
            let own = compiler.tree_of(&class.file)?;
            let own = own.tree.around(class.begin).parent();
            known.add_words(&class.file, &makes_itself(own));
            for (file, places) in found.uses {
                let loaded = compiler.tree_of(&file)?;
                let tree = &loaded.tree;
                for place in places {
                    let name = tree.name_at(place.end);
                    let heir = heir(name);
                    if is_made(name) {
                        known.uses.entry(file.clone()).or_default().push(place);
                    } else if heir.is_missing() {
                        continue;
                    } else if let Some(supers) = supers(heir) {
                        known.add_words(&file, &supers);
                    } else {
                        // Whoever makes this one calls the same constructor.
                        let (text, statements) =
                            (self.texts.text(&file), self.texts.statements(&file));
                        let source = Source {
                            path: &file,
                            text: &text,
                            tree,
                            statements: &statements,
                        };
                        let names = source.class(heir);
                        if names.is_empty() {
                            let at = text.position(text.from_utf16(place.start));
                            let message = "the class that extends it here has no name";
                            let open = Open::at(file.clone(), at, Why::NoName, message);
                            known.open.push(open);
                        }
                        queue.extend(names);
                    }
                }
            }
            for doubt in found.doubts {
                let file = compiler.tree_of(&doubt.file)?;
                let name = file.tree.name_at(doubt.place.end);
                if is_made(name) || !heir(name).is_missing() {
                    known.doubts.push(doubt);
                }
            }
            seen.push(class);
        }
        Ok(known)
    }

    fn answer(&self, mut known: Known) -> Found<Vec<Use>> {
        // What is a use in one project needs no answer from the others.
        let found: Vec<_> = known.found().cloned().collect();
        let is_found = |Doubt { file, place, .. }: &Doubt| {
            let mut places = found.iter().filter_map(|found| found.get(file));
            places.any(|places| places.contains(place))
        };
        // And several projects can have the same place.
        let mut named = HashSet::default();
        let mut is_new = |doubt: &Doubt| named.insert((doubt.file.clone(), doubt.place.start));
        known
            .doubts
            .retain(|doubt| !is_found(doubt) && is_new(doubt));
        let mut uses = BTreeMap::new();
        for (kind, places) in known.kinds {
            for (path, places) in places {
                let text = self.texts.text(&path);
                for place in places {
                    let at = text.position(text.from_utf16(place.start));
                    let path = path.clone();
                    // Where it is several things at once the first kind counts, and a text comes behind all real uses.
                    uses.entry(Place { path, at }).or_insert(kind);
                }
            }
        }
        let uses = uses.into_iter().map(|(place, kind)| Use { place, kind });
        let mut open = known.open;
        for doubt in known.doubts {
            let text = self.texts.text(&doubt.file);
            let at = text.position(text.from_utf16(doubt.place.start));
            open.push(Open::at(doubt.file, at, doubt.why, doubt.message));
        }
        // They come in the order in which somebody has looked at them, and that says nothing.
        open.sort_by(|a, b| {
            let (one, other) = ((&a.path, a.at, a.why), (&b.path, b.at, b.why));
            one.cmp(&other).then_with(|| a.message.cmp(&b.message))
        });
        Found::new(uses.collect(), open)
    }
}

/// Asks about the places in the projects that are loaded. `around`: not when it is the own file alone. `moved`: see
/// [`Judge::doubt`].
fn judge<'q>(
    compiler: &'q Compiler,
    around: Option<Around<'q>>,
    subject: &'q Subject,
    names: &'q Names,
    wanted: &Places,
    moved: &Places,
    mut later: Option<&mut Places>,
) -> Result<Known, Refusal> {
    let with_imports = around.filter(|_| subject.reach != Reach::File);
    let mut known = Known::default();
    for program in compiler.programs() {
        let checker = Checker::new(compiler, program);
        let is_complete = checker.has_everything();
        let files = &checker.project().files;
        let places = wanted.iter().filter(|(file, _)| files.contains(file));
        let mut places: Places = places
            .map(|(file, places)| (file.clone(), places.clone()))
            .collect();
        let judge = Judge::new(checker, subject, names, with_imports, is_complete)?;
        let verdicts = match judge {
            Some(judge) => {
                let mut verdicts = judge.verdicts(&places)?;
                if checker.has_come() {
                    // Somebody asks again when these files have their places, see `on_demand`.
                    continue;
                }
                if let Some(later) = later.as_deref_mut() {
                    set_aside(&mut places, &mut verdicts, moved, later);
                }
                if let Some(Around { graph, ways, .. }) = around {
                    judge.doubt((graph, ways), &places, moved, &mut verdicts)?;
                }
                if is_complete {
                    judge.leave_texts(&places, &mut verdicts)?;
                }
                let unsettled = judge.unsettled(&places, &verdicts, None)?;
                known.unsettled.extend(unsettled);
                verdicts
            }
            None => {
                let message = "the compiler knows nothing at the declaration";
                let count = places.values().map(Vec::len).sum();
                vec![Verdict::Open(Why::Undecided, message); count]
            }
        };
        known.collect(places, verdicts);
    }
    Ok(known)
}

/// Keep the walk together, including places that depend on the file order (see `Judge::doubt`).
/// Leave each other place with its verdict.
fn set_aside(places: &mut Places, verdicts: &mut Vec<Verdict>, moved: &Places, later: &mut Places) {
    if !verdicts.iter().any(|one| matches!(one, Verdict::Unsaid(_))) {
        return;
    }
    let mut all = std::mem::take(verdicts).into_iter();
    places.retain(|file, here| {
        let moved = moved.get(file);
        here.retain(|at| {
            let verdict = all.next().expect("one verdict for each place");
            let ordered = !verdict.is_open() && moved.is_some_and(|all| all.contains(at));
            if matches!(verdict, Verdict::Unsaid(_)) || ordered {
                later.entry(file.clone()).or_default().push(at.clone());
                return false;
            }
            verdicts.push(verdict);
            true
        });
        !here.is_empty()
    });
}

/// A project in parts, so that the asked files of none have more text than this. The checker asks for what else it needs.
fn divided(
    question: Question<'_, '_>,
    project: Project,
    most: usize,
) -> Result<Vec<Project>, Refusal> {
    let Around { graph, ways, .. } = question.around;
    let mut parts = vec![BTreeSet::new()];
    let mut length = 0;
    for file in &project.files {
        let own = graph.length(file);
        length += own;
        if length > most && !parts.last().unwrap().is_empty() {
            parts.push(BTreeSet::new());
            length = own;
        }
        parts.last_mut().unwrap().insert(file.clone());
    }
    if parts.len() == 1 {
        return Ok(vec![project]);
    }
    let config = project.elsewhere();
    let part = |files| {
        let order = graph.arrange(config, &files, &project.others, false)?;
        let mut part = Project {
            files,
            order: question.in_turn(order),
            ..project.clone()
        };
        let followed = graph.guests(config, &part.files)?;
        part.guests = ways.guests(&part, followed);
        Ok(part)
    };
    parts.into_iter().map(part).collect()
}

/// Those of these places that are not among the others.
fn without(places: &Places, others: &[&Places]) -> Places {
    let mut left = places.clone();
    for (file, places) in &mut left {
        let known = others.iter().filter_map(|others| others.get(file));
        let known: Vec<_> = known.collect();
        places.retain(|place| !known.iter().any(|known| known.contains(place)));
    }
    left.retain(|_, places| !places.is_empty());
    left
}

fn places_of<'d>(doubts: impl Iterator<Item = &'d Doubt>) -> Places {
    let mut places = Places::new();
    for doubt in doubts {
        let places = places.entry(doubt.file.clone()).or_default();
        places.push(doubt.place.clone());
    }
    places
}

/// Does a text end behind the name between these two, as in `"the total"`? Only the whole text can be a name.
pub(crate) fn is_end_of_text(before: &str, behind: &str) -> bool {
    let mut marks = ['"', '\''].iter();
    marks.any(|mark| behind.starts_with(*mark) && !before.ends_with(*mark))
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use oma_code_core::testing::{Project as Folder, helper, work};
    use oma_code_core::{Limits, with_room};

    use super::*;

    #[test]
    fn only_the_places_that_need_the_walk_go_to_the_last_group() {
        let a = ProjectPath::new("a.tsx").unwrap();
        let b = ProjectPath::new("b.tsx").unwrap();
        let mut places = Places::from([
            (a.clone(), vec![0..2, 4..6, 8..10, 12..14]),
            (b.clone(), vec![2..4, 6..8, 9..11, 14..16]),
        ]);
        let mut verdicts = vec![
            Verdict::Use,
            Verdict::Unsaid(Vec::new()),
            Verdict::Other,
            Verdict::Unsaid(Vec::new()),
            Verdict::Use,
            Verdict::Other,
            Verdict::Open(Why::Missing, UNSEEN),
            Verdict::Failed("unknown".to_owned()),
        ];
        let moved = Places::from([(b.clone(), places[&b].clone())]);
        let mut later = Places::new();
        set_aside(&mut places, &mut verdicts, &moved, &mut later);
        assert_eq!(
            places,
            Places::from([
                (a.clone(), vec![0..2, 8..10]),
                (b.clone(), vec![9..11, 14..16])
            ])
        );
        assert_eq!(
            verdicts,
            [
                Verdict::Use,
                Verdict::Other,
                Verdict::Open(Why::Missing, UNSEEN),
                Verdict::Failed("unknown".to_owned())
            ]
        );
        assert_eq!(
            later,
            Places::from([(a, vec![4..6, 12..14]), (b, vec![2..4, 6..8])])
        );
    }

    /// How many uses are there, was any config read, and how much was loaded at last?
    type Followed = (usize, bool, Level);

    /// Follows what the first of these files declares by each of these names. No project is too small here for files on demand.
    fn follow(files: &[(&str, &str)], names: &[&str]) -> Vec<Followed> {
        let found = follow_with(files, names, |compiler| compiler.at_once = 0);
        found.into_iter().map(|(found, _)| found).collect()
    }

    /// The same with these limits. How many projects were loaded at last, and how many files did somebody ask in the first of
    /// them?
    fn follow_with(
        files: &[(&str, &str)],
        names: &[&str],
        limit: impl Fn(&mut Compiler),
    ) -> Vec<(Followed, (usize, usize))> {
        let folder = Folder::new(files);
        let context = folder.context();
        let (disk, texts) = (Disk::new(&context), Texts::new(&context));
        let path = ProjectPath::new(files[0].0).unwrap();
        let (text, statements) = (texts.text(&path), texts.statements(&path));
        let mut compiler = Compiler::start(&context, &disk).unwrap();
        limit(&mut compiler);
        let follow = |name: &&str| {
            let file = compiler.tree_of(&path).unwrap();
            let source = Source {
                path: &path,
                text: &text,
                tree: &file.tree,
                statements: &statements,
            };
            let known = Repository::default();
            let search = Search {
                context: &context,
                disk: &disk,
                texts: &texts,
                name: None,
                past: Cell::default(),
                known: &known,
            };
            let at = text.position(text.as_str().find(name).unwrap());
            let subject = &source.asked(at).unwrap().subjects[0];
            let found = search.follow(&mut compiler, subject).unwrap();
            let is_open = !found.doubts.is_empty() || !found.open.is_empty();
            assert!(!is_open, "{name} in {files:?}");
            let uses = found.uses.values().map(Vec::len).sum::<usize>();
            let is_read = known.configs.get().is_some();
            let programs = compiler.programs();
            let level = programs[0].level;
            // A whole project can need nearly all the memory there is.
            assert!(level < Level::Small || programs.len() == 1);
            let loaded = (programs.len(), programs[0].project().files.len());
            ((uses, is_read, level), loaded)
        };
        names.iter().map(follow).collect()
    }

    /// What stays in its file is answered without a word about the others: neither who imports whom nor any
    /// config is read. As soon as one file gets past `private`, or the type of a value comes from elsewhere,
    /// all of that is. When only a mistake could be a use, the config says whether somebody sees it.
    #[test]
    fn a_question_about_one_file() {
        let cart = "import { far } from \"./b\";\n\
                    export class Cart {\n\
                    #size = 1; get size() { return this.#size + far.#size; }\n\
                    private total = 1; sum() { return this.total; }\n\
                    private price = 1; cut() { return this.price; }\n\
                    private name = 1; call() { return far.name; }\n\
                    private kind = 1; type() { return this.kind; }\n\
                    }\n\
                    const own = 1; own; ({ kind: 1 });";
        let far = "import { Cart } from \"./a\";\n\
                   export const far = new Cart(); const own = 1; own;\n\
                   far[\"price\"];";
        let files = [("a.ts", cart), ("b.ts", far), ("tsconfig.json", "{}")];
        let names = ["own", "#size", "total", "price", "name", "kind"];
        let found = follow(&files, &names);
        let wanted = [
            (1, false, Level::Files),
            (2, false, Level::Files),
            (1, false, Level::Files),
            (2, true, Level::Files),
            (1, true, Level::Files),
            (1, true, Level::Files),
        ];
        assert_eq!(found, wanted);
    }

    /// Most members need only a few files: those with the name, and what the types there go through. Then come the
    /// real library and the packages on the way, then what other packages declare for everyone, then the browser,
    /// and at last the whole project.
    #[test]
    fn as_little_as_a_member_needs() {
        let config = r#"{"compilerOptions": {"types": ["shared", "deep"], "module": "esnext", "moduleResolution": "bundler"}}"#;
        let cart =
            "export interface Cart { total: number } export interface Order { total: string }";
        let boxes = "import type { Cart, Order } from \"./cart\";
            export interface Box { cart: Cart; order: Order }
            declare global { interface Window { cart: Cart } }";
        let shelf = "import type { Inner } from \"./inner\"; export interface Shelf { box: Inner }
            export declare function get<K extends keyof Shelf>(from: Shelf, name: K): Shelf[K];
            export declare function either(from: Shelf, by: 1): Shelf[\"box\"];
            export declare function either(from: Shelf, by: 2): number;";
        let kit = "export declare function pick<T>(one: T, other: { total: string }): T;
            export declare function hold<T>(one: T): Held<T>;";
        // One of them needs the other one.
        let shared = "declare function clone<T>(one: T): T; interface Held<T> { held: Deep<T> }";
        for (code, wanted) in [
            ("(box: Box) => box.cart.total;", Level::Files),
            (
                "(all: Box[]) => all.map((one) => one.cart.total);",
                Level::Files,
            ),
            ("() => window.cart.total;", Level::Files),
            (
                "(all: Box[]) => Object.values(all)[0].cart.total;",
                Level::Library,
            ),
            // What lists have says nothing about them or about what they are given, also when the small library does
            // not know it.
            (
                "(box: Box, all: Box[]) => { all.push(box); return all.includes(box) ? all[0].cart.total : 0; };",
                Level::Files,
            ),
            // The key of this object is decided long before the last name.
            (
                "(box: Box) => { const one = { total: 1 }; return box.cart.total + clone(one).total; };",
                Level::Library,
            ),
            (
                "(box: Box, all: Box[]) => { all.push(box); return box.cart.total; };",
                Level::Files,
            ),
            (
                "(box: Box) => pick(box.cart, box.order).total;",
                Level::Library,
            ),
            ("(box: Box) => clone(box.cart).total;", Level::Library),
            // The reason stands in front of the property, behind the pattern, and around the object.
            ("(box: Box) => hold(box.cart).held.total;", Level::Library),
            (
                "(box: Box) => { const { held: { total: sum } } = hold(box.cart); return sum; };",
                Level::Library,
            ),
            (
                "(): Held<Box[\"cart\"]> => ({ held: { total: 1 } });",
                Level::Library,
            ),
            ("() => document.defaultView!.cart.total;", Level::Browser),
            (
                "(shelf: Shelf) => get(shelf, \"box\").cart.total;",
                Level::Files,
            ),
            // Nobody knows which of the two the compiler takes.
            (
                "(shelf: Shelf) => either(shelf, null! as any).cart.total;",
                Level::Late,
            ),
        ] {
            let uses = format!(
                "import {{ hold, pick }} from \"kit\";
                import type {{ Box }} from \"./boxes\"; import {{ either, get, type Shelf }} from \"./shelf\";
                export const sum = {code}"
            );
            let files = [
                ("cart.ts", cart),
                ("tsconfig.json", config),
                ("boxes.ts", boxes),
                ("shelf.ts", shelf),
                (
                    "inner.ts",
                    "import type { Cart } from \"./cart\"; export interface Inner { cart: Cart }",
                ),
                ("node_modules/kit/index.d.ts", kit),
                ("node_modules/shared/index.d.ts", shared),
                ("node_modules/deep/index.d.ts", "type Deep<T> = T;"),
                ("uses.ts", &uses),
            ];
            assert_eq!(follow(&files, &["total"]), [(1, true, wanted)], "{code}");
        }
    }

    /// Nobody can ask for the type of the value that is not there.
    #[test]
    fn an_attribute_without_a_value() {
        let config = r#"{"compilerOptions": {"types": [], "jsx": "preserve"}}"#;
        let cart = "export interface Cart { total: number } export declare const cart: Cart;";
        let list = "import { cart } from \"./cart\";
            interface Props<T> { is_full?: boolean; one: T; show: (one: T) => void }
            declare function List<T>(props: Props<T>): { tag: string };
            export const list = <List is_full one={cart} show={(one) => one.total} />;";
        let files = [
            ("cart.ts", cart),
            ("list.tsx", list),
            ("tsconfig.json", config),
        ];
        assert_eq!(follow(&files, &["total"]), [(1, true, Level::Files)]);
    }

    /// A key can also mean what a module or a namespace exports. What its object has to fit leads through other files, too.
    #[test]
    fn a_key_for_what_a_module_exports() {
        let held = "export declare function held<T>(of: T): { of: T };";
        let boxes = "import type { Shop } from \"./shops\"; export interface Box { of: Shop }";
        let uses = "import { held } from \"./held\"; import type { Box } from \"./box\";
            export const box: Box = held({ total: () => 1 });";
        for (shop, shops) in [
            (
                "export function total() { return 1; }",
                "export type Shop = typeof import(\"./shop\");",
            ),
            (
                "export namespace Own { export function total() { return 1; } }",
                "import type { Own } from \"./shop\"; export type Shop = typeof Own;",
            ),
        ] {
            let files = [
                ("shop.ts", shop),
                ("shops.ts", shops),
                ("box.ts", boxes),
                ("held.ts", held),
                ("uses.ts", uses),
                ("tsconfig.json", r#"{"compilerOptions": {"types": []}}"#),
            ];
            let found = follow(&files, &["total"]);
            assert_eq!(found, [(1, true, Level::Files)], "{shop}");
        }
    }

    /// All files of a small project are there from the beginning. It does not count who has the text of a large one, the
    /// repository or a package, but only what the asked files import counts.
    #[test]
    fn a_project_that_is_there_at_once() {
        const MOST: usize = 512 << 10;
        let config = r#"{"compilerOptions": {"lib": ["es5"], "types": []}}"#;
        let shelf = "import type { Inner } from \"./inner\"; export interface Shelf { box: Inner }
            export declare function get(from: Shelf, by: 1): Shelf[\"box\"];
            export declare function get(from: Shelf, by: 2): number;";
        let inner = "import type { Cart } from \"./cart\"; import type { Held } from \"kit\";
            export interface Inner { cart: Held<Cart> }";
        let uses = "import { get, type Shelf } from \"./shelf\";
            export const sum = (shelf: Shelf) => get(shelf, null! as any).cart.total;";
        for (large, at_once, level) in [
            ("", Some(MOST), Level::Small),
            ("beside.ts", Some(MOST), Level::Small),
            ("inner.ts", Some(MOST), Level::Late),
            ("node_modules/kit/index.d.ts", Some(MOST), Level::Late),
            ("node_modules/kit/index.d.ts", None, Level::Small),
        ] {
            let files = [
                ("cart.ts", "export interface Cart { total: number }"),
                ("tsconfig.json", config),
                ("shelf.ts", shelf),
                ("inner.ts", inner),
                ("beside.ts", "import \"./cart\";"),
                ("uses.ts", uses),
                ("node_modules/kit/index.d.ts", "export type Held<T> = T;"),
            ];
            let files = files.map(|(path, text)| {
                let more = if path == large { MOST } else { 0 };
                (path, format!("{text}\n/*{}*/", " ".repeat(more)))
            });
            let files = files.each_ref();
            let files = files.map(|(path, text)| (*path, text.as_str()));
            let found = follow_with(&files, &["total"], |compiler| {
                compiler.at_once = at_once.unwrap_or(compiler.at_once);
            });
            assert_eq!(found[0].0, (1, true, level), "{large} {at_once:?}");
        }
    }

    /// When many files have the name, only some are looked at at a time, those of one project as well as those of several.
    /// They find the same as all together.
    #[test]
    fn many_files_a_few_at_a_time() {
        let shelf = "import type { Inner } from \"./inner\"; export interface Shelf { box: Inner }
            export declare function get(from: Shelf, by: 1): Shelf[\"box\"];
            export declare function get(from: Shelf, by: 2): number;";
        let inner = "import type { Cart } from \"./cart\"; export interface Inner { cart: Cart }";
        let near =
            "import type { Cart } from \"../cart\"; export const sum = (cart: Cart) => cart.total;";
        let far = "import { get, type Shelf } from \"../shelf\";
            export const sum = (shelf: Shelf) => get(shelf, null! as any).cart.total;";
        // These say something else about imports in each folder. Otherwise all projects would be one here.
        let options = r#"{"compilerOptions": {"paths": {"own/*": ["./*"]}}}"#;
        for (name, uses, is_one, at_a_time, loaded, level) in [
            ("total", near, false, 0, (1, 1), Level::Files),
            ("total", near, false, usize::MAX, (5, 1), Level::Files),
            ("total", far, true, 0, (1, 1), Level::Late),
            ("total", far, true, 2 * far.len(), (1, 1), Level::Late),
            ("total", far, true, usize::MAX, (1, 5), Level::Late),
            // The first of these six is that of `inner.ts`, which has no config.
            ("Cart", near, false, 0, (1, 1), Level::Files),
            ("Cart", near, false, usize::MAX, (6, 1), Level::Files),
        ] {
            let folder = |one| format!("app{}", if is_one { 0 } else { one });
            let path = |one| format!("{}/uses{one}.ts", folder(one));
            let config = |one| format!("{}/tsconfig.json", folder(one));
            let paths: Vec<_> = (0..5).map(|one| (path(one), config(one))).collect();
            let mut files = vec![
                ("cart.ts", "export interface Cart { total: number }"),
                ("shelf.ts", shelf),
                ("inner.ts", inner),
            ];
            for (path, config) in &paths {
                files.extend([(path.as_str(), uses), (config, options)]);
            }
            let found = follow_with(&files, &[name], |compiler| {
                (compiler.at_once, compiler.at_a_time) = (0, at_a_time);
            });
            let count = if name == "Cart" { 12 } else { 5 };
            assert_eq!(
                found,
                [((count, true, level), loaded)],
                "{name} {uses} {at_a_time}"
            );
        }
    }

    /// Only the type of `take` says what the key in `take({ cart: 2 })` means, and the file with that comes in the last step.
    /// What is certain before, nobody asks again there, however many places are open.
    #[test]
    fn only_open_places_go_on() {
        let takes = "import type * as shop from \"./shop\";
            export declare function take(from: Partial<typeof shop>): void;";
        let mut files = vec![
            ("shop.ts".to_owned(), "export const cart = 1;"),
            ("takes.ts".to_owned(), takes),
        ];
        let open = "import { take } from \"./takes\"; take({ cart: 2 });";
        files.extend((0..=MOST_OPEN).map(|one| (format!("open{one}.ts"), open)));
        let certain = "import { cart } from \"./shop\"; export const sum = cart;";
        files.extend((0..3).map(|one| (format!("certain{one}.ts"), certain)));
        let files: Vec<_> = files.iter().map(|(path, text)| (&**path, *text)).collect();
        let found = follow_with(&files, &["cart"], |compiler| compiler.at_once = 0);
        let open = MOST_OPEN + 1;
        assert_eq!(found, [((open + 6, true, Level::Late), (1, open))]);
    }

    /// The first lines of each program in `traps/ways.txt`, and two types without a name when it has none of its own.
    const HEAD: &str =
        "import type { Base } from \"./base\"; export interface Register extends Base {}\n";
    const HELD: &str = "export type Held = Register extends { rich: true } ? { total: number } : { total: number; };\n";

    /// Only `base.ts` decides which of two types without a name a value has, and nobody names that file on the way. So when
    /// the walk does not see how the value gets its type, the other one counts, and the answer has no word about it.
    #[test]
    fn types_that_nobody_names() {
        let cases = include_str!("../traps/ways.txt");
        let cases: Vec<_> = cases.split("##### ").skip(1).collect();
        let wrong: String = std::thread::scope(|scope| {
            let parts = cases.chunks(cases.len().div_ceil(4));
            let parts =
                parts.map(|part| scope.spawn(|| part.iter().map(|case| wrong_in(case)).collect()));
            let parts: Vec<_> = parts.collect();
            let parts = parts.into_iter().map(|part| part.join().unwrap());
            parts.collect::<Vec<String>>().concat()
        });
        assert!(wrong.is_empty(), "{wrong}");
    }

    /// What is wrong in the answers about both types of a program? The first one has a use, or two of them with `[two]`, and
    /// the other one has none. With `[whole]` nobody can follow the way, and the whole project has to decide.
    fn wrong_in(case: &str) -> String {
        let title = case.lines().next().unwrap();
        let mut parts = case[title.len()..].split("\n=== ");
        let shelf = parts.next().unwrap();
        let held = [HELD, ""][usize::from(shelf.contains("{ total: number }"))];
        let shelf = format!("{HEAD}{held}{shelf}");
        let mut files = vec![
            ("shelf.ts", shelf.as_str()),
            ("base.ts", "export interface Base { rich: true }"),
        ];
        files.extend(parts.map(|part| part.split_once('\n').unwrap()));
        if files.iter().all(|(path, _)| *path != "tsconfig.json") {
            let options = r#"{"compilerOptions": {"strict": true, "types": [], "jsx": "preserve", "allowJs": true}}"#;
            files.push(("tsconfig.json", options));
        }
        let found = follow(&files, &["total: number }", "total: number; }"]);
        let uses: Vec<_> = found.iter().map(|(uses, ..)| *uses).collect();
        let is_whole = found.iter().any(|(.., level)| *level >= Level::Small);
        let count = 1 + usize::from(title.starts_with("[two]"));
        match uses == [count, 0] && is_whole == title.starts_with("[whole]") {
            true => String::new(),
            false => format!("{title}: {found:?}\n"),
        }
    }

    /// Which of two declarations counts depends on the order of the files in the config. Each part of a project keeps it.
    #[test]
    fn the_order_of_files_that_come_a_few_at_a_time() {
        let two = "export interface Shop { total: string } export interface Cart { total: number }";
        let opened = |name: &str| {
            format!(
                "import type {{ {name} }} from \"./two\"; declare global {{ var opened: {name} }}"
            )
        };
        let (shop, cart) = (opened("Shop"), opened("Cart"));
        let uses = "interface Shelf { box: typeof opened }
            declare function get(from: Shelf, by: 1): Shelf[\"box\"];
            declare function get(from: Shelf, by: 2): number;
            export const sum = (shelf: Shelf) => get(shelf, null! as any).total;";
        for (first, second, count) in [("shop.ts", "cart.ts", 2), ("cart.ts", "shop.ts", 0)] {
            let config =
                format!(r#"{{"files": ["two.ts", "{first}", "{second}", "one.ts", "other.ts"]}}"#);
            let files = [
                ("two.ts", two),
                ("tsconfig.json", &config),
                ("shop.ts", &shop),
                ("cart.ts", &cart),
                ("one.ts", uses),
                ("other.ts", uses),
            ];
            for (at_a_time, asked) in [(0, 1), (usize::MAX, 2)] {
                let found = follow_with(&files, &["total"], |compiler| {
                    (compiler.at_once, compiler.at_a_time) = (0, at_a_time);
                });
                let expected = ((count, true, Level::Late), (1, asked));
                assert_eq!(found, [expected], "{first} {at_a_time}");
            }
        }
    }

    /// `declare module "./index"` does not make the compiler load that file, but the project has it. What it only passes on gets more
    /// by that, also for those who import it from elsewhere. That counts when all files are there at once, too.
    #[test]
    fn a_module_that_passes_on_what_another_file_adds_to() {
        let shelf = "import type { Rich } from \"./rich\"; import type { Plain } from \"./plain\";
            import type { Register } from \"./register\";
            export interface Shelf { box: Register extends { rich: true } ? Rich : Plain }
            export declare function get(from: Shelf, by: 1): Shelf[\"box\"];
            export declare function get(from: Shelf, by: 2): number;";
        let uses = "import { get, type Shelf } from \"./shelf\";
            export const sum = (shelf: Shelf) => get(shelf, null! as any).total;";
        let more = "export {}; declare module \"./index\" { interface Register { rich: true } }";
        for (index, uses_of_rich) in [
            ("export { Register } from \"./register\";", 1),
            ("export * from \"./register\";", 1),
            (
                "import { Register } from \"./register\"; export { Register };",
                1,
            ),
            ("export interface Register {}", 0),
        ] {
            for (at_once, level) in [(0, Level::Late), (usize::MAX, Level::Small)] {
                let files = [
                    ("rich.ts", "export interface Rich { total: number }"),
                    ("plain.ts", "export interface Plain { total: number }"),
                    (
                        "tsconfig.json",
                        r#"{"compilerOptions": {"lib": ["es5"], "types": []}}"#,
                    ),
                    ("register.ts", "export interface Register {}"),
                    ("index.ts", index),
                    ("more.ts", more),
                    ("shelf.ts", shelf),
                    ("uses.ts", uses),
                ];
                let found = follow_with(&files, &["total"], |compiler| compiler.at_once = at_once);
                assert_eq!(found[0].0, (uses_of_rich, true, level), "{index}");
            }
        }
    }

    /// Each link hides the type in one more file, and each alias behind one more name. Both make the way longer, and
    /// behind a long one the whole project is asked. That must keep the use and leave out the unrelated property of the
    /// same name.
    #[test]
    fn a_member_behind_a_long_way() {
        for (links, aliases, level) in [
            (3, 1, Level::Files),
            (40, 1, Level::Files),
            (80, 1, Level::Late),
            (3, 200, Level::Files),
            (40, 200, Level::Late),
            (3, 400, Level::Late),
        ] {
            let link = |number| match number > links {
                true => "cart".to_owned(),
                false => format!("link{number}"),
            };
            let passes = |number| {
                let text = format!("export type {{ Cart }} from './{}';", link(number + 1));
                (format!("{}.ts", link(number)), text)
            };
            let links: Vec<_> = (1..=links).map(passes).collect();
            let alias = |number| format!("type A{number} = A{};\n", number + 1);
            let shop = format!(
                "import type {{ Cart }} from './link1';
                {}type A{aliases} = Cart;
                export const price = (cart: A1) => cart.total;
                const other = {{ total: 0 }}; other.total;",
                (1..aliases).map(alias).collect::<String>()
            );
            let mut files = vec![
                ("cart.ts", "export interface Cart { total: number }"),
                ("tsconfig.json", "{}"),
                ("shop.ts", &shop),
            ];
            let links = links.iter();
            files.extend(links.map(|(path, text)| (path.as_str(), text.as_str())));
            let found = follow(&files, &["total"]);
            assert_eq!(
                found,
                [(1, true, level)],
                "{} files, {aliases} aliases",
                files.len()
            );
        }
    }

    /// A module can be an object, too, and then its names are keys and properties. For a few of these it is enough to know
    /// the types there, also when a file hands the module to everyone. When many files have one, everything that these
    /// import is asked next, and packages come last.
    #[test]
    fn as_little_as_a_name_of_a_module_needs() {
        let option = "export declare function option(all: { [name: string]: unknown }): void;";
        for (path, count, level) in [
            ("./option", MOST_OPEN, Level::Files),
            ("./option", MOST_OPEN + 1, Level::Late),
            ("kit", MOST_OPEN, Level::Library),
            ("kit", MOST_OPEN + 1, Level::Late),
        ] {
            let text = format!(
                "import {{ option }} from \"{path}\";
                option({{ cart: opened.cart() }});"
            );
            let uses: Vec<_> = (0..count).map(|one| format!("uses{one}.ts")).collect();
            let mut files = vec![
                ("cart.ts", "export const cart = () => 1;"),
                ("tsconfig.json", "{}"),
                (
                    "opened.ts",
                    "import * as all from \"./cart\"; declare global { var opened: typeof all }",
                ),
                ("option.ts", option),
                ("node_modules/kit/index.d.ts", option),
            ];
            files.extend(uses.iter().map(|path| (path.as_str(), text.as_str())));
            let found = follow(&files, &["cart"]);
            assert_eq!(found, [(count, true, level)], "{path} in {count} files");
        }
    }

    /// The places can be in several projects. One after the other is loaded as a whole, with the packages that
    /// hold for everyone in it.
    #[test]
    fn a_member_in_two_whole_projects() {
        let shelf = "import type { Inner } from \"./inner\"; export interface Shelf { box: Inner }
            export declare function get(from: Shelf, by: 1): Shelf[\"box\"];
            export declare function get(from: Shelf, by: 2): number;";
        let inner = "import type { Cart } from \"./cart\"; export interface Inner { cart: Cart }";
        let uses = "import { get, type Shelf } from \"../shelf\";
            export const sum = (shelf: Shelf) => get(shelf, null! as any).cart.total;";
        let copy = "import { get, type Shelf } from \"../shelf\";
            export const sum = (shelf: Shelf) => clone(get(shelf, null! as any)).cart.total;";
        let kit = "export {}; declare global { function clone<T>(one: T): T }";
        let files = [
            ("cart.ts", "export interface Cart { total: number }"),
            ("shelf.ts", shelf),
            ("inner.ts", inner),
            ("app/tsconfig.json", "{}"),
            ("app/uses.ts", uses),
            ("web/tsconfig.json", "{}"),
            ("web/uses.ts", copy),
            ("web/begin.ts", "import \"kit\";"),
            ("node_modules/kit/index.d.ts", kit),
        ];
        let wanted = [(2, true, Level::Late)];
        assert_eq!(follow(&files, &["total"]), wanted);
    }

    /// Which of two declarations counts depends on the file that comes first. `b.ts` refers back to `a.ts`, so with files on
    /// demand the compiler reads that one first. In the whole project `a.ts` leads to `b.ts`, and that one comes first.
    #[test]
    fn an_order_that_only_the_whole_project_has() {
        let two = "export interface Shop { total: string } export interface Cart { total: number }";
        let shelf = "import type { Inner } from \"./inner\"; export interface Shelf { box: Inner }
            export declare function get(from: Shelf, by: 1): Shelf[\"box\"];
            export declare function get(from: Shelf, by: 2): number;";
        let uses = "import { get, type Shelf } from \"./shelf\";
            export const sum = (shelf: Shelf) => get(shelf, null! as any).total;";
        let a = "import \"./b\"; import type { Cart } from \"./two\";
            declare global { var opened: Cart }";
        for (refers, level) in [
            ("", Level::Late),
            ("/// <reference path=\"./a.ts\" />", Level::Everything),
        ] {
            let b = format!(
                "{refers}
                import type {{ Shop }} from \"./two\";
                declare global {{ var opened: Shop }}"
            );
            let files = [
                ("two.ts", two),
                ("tsconfig.json", "{}"),
                ("a.ts", a),
                ("b.ts", &b),
                ("shelf.ts", shelf),
                ("inner.ts", "export type Inner = typeof opened;"),
                ("uses.ts", uses),
            ];
            assert_eq!(follow(&files, &["total"]), [(1, true, level)], "{refers}");
        }
    }

    /// Two apps take what they say from one config, and the compiler goes the same way behind their files. So one project answers
    /// for both, as long as not all of its files are needed.
    #[test]
    fn projects_that_are_asked_as_one() {
        let two = "export interface Shop { total: string } export interface Cart { total: number }";
        let shelf = "import type { Inner } from \"./inner\"; export interface Shelf { box: Inner }
            export declare function get(from: Shelf, by: 1): Shelf[\"box\"];
            export declare function get(from: Shelf, by: 2): number;";
        let uses = "import { get, type Shelf } from \"../shelf\";
            export const sum = (shelf: Shelf) => get(shelf, null! as any).total;";
        let a = "import \"./b\"; import type { Cart } from \"./two\";
            declare global { var opened: Cart }";
        let refers = "/// <reference path=\"./a.ts\" />";
        let strict = r#", "compilerOptions": {"strict": true}"#;
        for (refers, more, level, asked) in [
            ("", "", Level::Late, 2),
            ("", strict, Level::Late, 1),
            (refers, "", Level::Everything, 1),
        ] {
            let b = format!(
                "{refers}
                import type {{ Shop }} from \"./two\";
                declare global {{ var opened: Shop }}"
            );
            let web = format!(r#"{{"extends": "../base.json"{more}}}"#);
            let files = [
                ("two.ts", two),
                (
                    "base.json",
                    r#"{"include": ["*", "*/*"], "compilerOptions": {"types": []}}"#,
                ),
                ("a.ts", a),
                ("b.ts", &b),
                ("shelf.ts", shelf),
                ("inner.ts", "export type Inner = typeof opened;"),
                ("app/tsconfig.json", r#"{"extends": "../base.json"}"#),
                ("app/uses.ts", uses),
                ("web/tsconfig.json", &web),
                ("web/uses.ts", uses),
            ];
            let found = follow_with(&files, &["total"], |compiler| compiler.at_once = 0);
            assert_eq!(found, [((2, true, level), (1, asked))], "{refers} {more}");
        }
    }

    /// Each file of the package needs one more, and none imports the next one. So only one comes with each look.
    #[test]
    fn a_member_behind_many_looks() {
        let shelf =
            "import type { Cart } from \"./cart\"; export interface Shelf { box: Kit1<Cart> }
            export declare function get<K extends keyof Shelf>(from: Shelf, name: K): Shelf[K];";
        for (count, level) in [(1, Level::Late), (3, Level::Late), (8, Level::Everything)] {
            let kits: Vec<_> = (1..=count)
                .map(|kit| {
                    let next = match kit == count {
                        true => "T".to_owned(),
                        false => format!("Kit{}<T>", kit + 1),
                    };
                    let path = format!("node_modules/kit/kit{kit}.d.ts");
                    (path, format!("interface Kit{kit}<T> {{ next: {next} }}"))
                })
                .collect();
            let imports: String = (1..=count)
                .map(|kit| format!("import \"./kit{kit}\";\n"))
                .collect();
            let uses = format!(
                "import {{ get, type Shelf }} from \"./shelf\"; import \"kit\";
                export const sum = (shelf: Shelf) => get(shelf, \"box\"){}.total;",
                ".next".repeat(count)
            );
            let mut files = vec![
                ("cart.ts", "export interface Cart { total: number }"),
                ("tsconfig.json", "{}"),
                ("shelf.ts", shelf),
                ("uses.ts", &uses),
                ("node_modules/kit/index.d.ts", &imports),
            ];
            files.extend(
                kits.iter()
                    .map(|(path, text)| (path.as_str(), text.as_str())),
            );
            assert_eq!(follow(&files, &["total"]), [(1, true, level)], "{count}");
        }
    }

    /// What packages say for everyone, and nobody asks for by its path. Here a member that they add decides which form of a
    /// function is meant, and a name is that of a package and not one that Nuxt can bring in. The compiler only says that both
    /// are missing.
    #[test]
    fn what_a_package_says_for_everyone() {
        let config = r#"{"compilerOptions": {"types": []}}"#;
        let get = "import type { Cart } from \"./cart\";
            export declare function get(size: string): { total: number };
            export declare function get(size: number): Cart;";
        let uses = "import { get } from \"./get\"; import { kit } from \"kit\"; import \"./begin\";
            export const sum = get(kit.size).total;";
        let kit = "export interface Kit { count: number } export declare const kit: Kit;";
        let more = "import \"kit\"; declare module \"kit\" { interface Kit { size: number } }";
        let member = [
            ("cart.ts", "export interface Cart { total: number }"),
            ("tsconfig.json", config),
            ("get.ts", get),
            ("begin.ts", "import \"more\";"),
            ("uses.ts", uses),
            ("node_modules/kit/index.d.ts", kit),
            ("node_modules/more/index.d.ts", "import \"./deep\";"),
            ("node_modules/more/deep.d.ts", more),
        ];
        let everyone = "declare global { var total: string } export {};";
        let name = [
            ("cart.ts", "export const total = 1; total;"),
            ("tsconfig.json", config),
            ("package.json", "{ \"dependencies\": { \"nuxt\": \"4\" } }"),
            ("begin.ts", "import \"more\";"),
            ("uses.ts", "import \"./begin\"; total;"),
            ("node_modules/more/index.d.ts", "import \"./deep\";"),
            ("node_modules/more/deep.d.ts", everyone),
        ];
        for files in [&member[..], &name] {
            let found = follow(files, &["total"]);
            assert_eq!(found, [(1, true, Level::Late)], "{}", files[0].1);
        }
    }

    /// Here a question needs most of the memory that it may use. When a change makes it need more, it has no answer.
    #[test]
    fn a_question_close_to_its_limit() {
        const FILES: usize = 60;
        // With the trees of all files at once it needs 218 MB on Linux and 232 on macOS. Windows counts more.
        let memory_mb = match std::env::consts::OS {
            "linux" => 190,
            "macos" => 205,
            _ => 305,
        };
        let test = "references::tests::a_question_close_to_its_limit";
        if work().is_none() {
            let output = helper(test, "ask").output().unwrap();
            let said = String::from_utf8(output.stdout).unwrap();
            assert!(said.contains("60 uses and 0 open places"), "{said}");
            return;
        }
        let row = |row| format!("export const x{row} = {{ a: {row}, b: true }};\n");
        let rows: String = (0..2000).map(row).collect();
        let text = format!(
            "import type {{ Cart }} from \"./cart\";\nexport const f = (a: Cart) => a.total;\n{rows}"
        );
        let folder = Folder::new(&[
            ("tsconfig.json", "{}"),
            ("cart.ts", "export interface Cart { total: number }"),
        ]);
        for number in 0..FILES {
            folder.write(&format!("uses{number}.ts"), &text);
        }
        // Only the memory decides here, and a busy computer needs long.
        let context = folder.context_with(Limits {
            memory_mb,
            time: Duration::from_secs(3600),
        });
        context.guard(|refusal| {
            println!("{refusal}");
            std::process::exit(7);
        });
        let file = ProjectPath::new("cart.ts").unwrap();
        let (symbols, _) = parts(oma_code_syntax::outline(&context, &file).unwrap());
        let total = symbols.iter().find(|one| one.own_name == "total").unwrap();
        let found = with_room(|| references(&context, std::slice::from_ref(total))).unwrap();
        let (uses, open) = parts(found);
        println!("{} uses and {} open places", uses.len(), open.len());
    }

    /// It counts only for some places that a config is not there. Each of these stands in the only file that can have
    /// one.
    #[test]
    fn where_it_counts_that_a_config_is_not_there() {
        let base = [
            ("tsconfig.json", r#"{"extends": "./.made/tsconfig.json"}"#),
            (
                "package.json",
                r#"{"name": "shop", "dependencies": {"zod": "4"}}"#,
            ),
            (
                "src/cart.ts",
                "export interface Cart { total: number }\nexport const limit = 1;",
            ),
            (
                "src/box.ts",
                "class Box { static weight = 1; }\nexport = Box;",
            ),
            (
                "src/bill.ts",
                "export interface Bill { total: number }\nexport interface Note { text: string }\nexport interface Free { [key: string]: unknown }\nexport const limit = 2;",
            ),
            ("src/passed.ts", "export * from \"$lib/cart\";"),
            (
                "src/wide.ts",
                "import type { Cart } from \"$lib/cart\"; export interface Wide extends Cart { [key: string]: unknown }",
            ),
            (
                "src/kit.d.ts",
                "declare module \"$kit/*\" { export const limit: number; export interface Kit { [key: string]: unknown } }",
            ),
        ];
        for (name, text, counts) in [
            // Something says what each of these is.
            ("limit", "import { limit } from './bill'; limit;", false),
            ("limit", "const limit = 3; limit;", false),
            (
                "limit",
                "import * as bill from './bill'; bill.limit;",
                false,
            ),
            (
                "total",
                "import type { Bill } from './bill'; (bill: Bill) => bill.total;",
                false,
            ),
            (
                "total",
                "import type { Bill } from './bill'; const bill: Bill = { total: 1 };",
                false,
            ),
            (
                "total",
                "import type { Bill } from './bill'; ({ total }: Bill) => total;",
                false,
            ),
            (
                "total",
                "import type { Free } from './bill'; (free: Free) => free.total;",
                false,
            ),
            (
                "total",
                "import { is } from '$lib/is'; import type { Bill } from './bill'; (bill: Bill) => is && bill.total;",
                false,
            ),
            ("total", "const { total } = { total: 1 };", false),
            ("total", "import { z } from 'zod'; z.total;", false),
            ("total", "// Not a word about the total.", false),
            // Only the config can say where these lead.
            ("limit", "import { limit } from '$lib/cart'; limit;", true),
            ("limit", "import { limit } from './passed'; limit;", true),
            ("limit", "import { limit } from '$kit/cart'; limit;", true),
            (
                "total",
                "import { cart } from '$lib/shelf'; cart.total;",
                true,
            ),
            ("weight", "import { weight } from '$lib/box'; weight;", true),
            // The other import can bring in a file that adds to the note.
            (
                "total",
                "import type { Note } from './bill'; (note: Note) => note.total;",
                true,
            ),
            // These have a declaration, but with the config there can be another one in front of it, or beside it.
            (
                "Cart",
                "declare module '$lib/cart' { interface Cart { count: 1 } }",
                true,
            ),
            (
                "total",
                "declare module '$lib/cart' { interface Cart { total: number } }",
                true,
            ),
            (
                "total",
                "import type { Cart } from '$lib/cart'; interface Big extends Cart { [key: string]: unknown } (big: Big) => big.total;",
                true,
            ),
            (
                "total",
                "import type { Wide } from './wide'; (wide: Wide) => wide.total;",
                true,
            ),
            (
                "total",
                "import type { Cart } from '$lib/cart'; import type { Bill } from './bill'; interface Big extends Cart, Bill {} (big: Big) => big.total;",
                true,
            ),
            (
                "total",
                "import type { Cart } from '$lib/cart'; type Big = { [K in keyof Cart]?: string }; const big: Big = { total: '' };",
                true,
            ),
            (
                "total",
                "import { isCart } from '$lib/cart'; import type { Bill } from './bill'; (bill: Bill) => isCart(bill) && bill.total;",
                true,
            ),
            (
                "total",
                "import type { Cart } from './cart'; import type { Free } from './bill'; declare module '$lib/bill' { interface Free extends Cart {} } (free: Free) => free.total;",
                true,
            ),
            (
                "total",
                "import type { Kit } from '$kit/cart'; (kit: Kit) => kit.total;",
                true,
            ),
        ] {
            let text = format!("import '$lib/more'; {text}");
            let folder = Folder::new(&[&base[..], &[("src/a.ts", &text)]].concat());
            let context = folder.context();
            let file = match name {
                "weight" => "src/box.ts",
                _ => "src/cart.ts",
            };
            let file = ProjectPath::new(file).unwrap();
            let (symbols, _) = parts(oma_code_syntax::outline(&context, &file).unwrap());
            let symbol = symbols.iter().find(|one| one.own_name == name).unwrap();
            let found = references(&context, std::slice::from_ref(symbol)).unwrap();
            let (uses, open) = parts(found);
            assert_eq!(uses.len(), 0, "{name}: {text}");
            let is_named = open.iter().any(|one| one.path.as_str() == "tsconfig.json");
            assert_eq!(is_named, counts, "{name}: {text}");
        }
    }

    /// For a name of another package of the repository the files with the name are enough, whether that is
    /// installed or not: the compiler is told where it lies.
    #[test]
    fn a_name_from_an_own_package() {
        let files = [
            (
                "packages/cart/src/index.ts",
                "export interface Cart { total: number }",
            ),
            (
                "packages/cart/package.json",
                r#"{"name": "@acme/cart", "exports": "./dist/index.js"}"#,
            ),
            (
                "apps/shop/src/a.ts",
                "import type { Cart } from \"@acme/cart\"; export let cart: Cart;",
            ),
        ];
        assert_eq!(follow(&files, &["Cart"]), [(2, true, Level::Files)]);
    }

    /// The same when a file of another project imports it, where the paths of its own config count.
    #[test]
    fn an_own_package_behind_a_file_of_another_project() {
        let files = [
            (
                "packages/cart/src/index.ts",
                "export interface Cart { total: number }",
            ),
            (
                "packages/cart/package.json",
                r#"{"name": "@acme/cart", "exports": "./dist/index.js"}"#,
            ),
            (
                "packages/shelf/tsconfig.json",
                r#"{"compilerOptions": {"paths": {"~/*": ["./src/*"]}}}"#,
            ),
            (
                "packages/shelf/src/index.ts",
                "import type { Cart } from \"@acme/cart\"; import type { Box } from \"~/box\"; \
                 export declare const shelf: Box<Cart>;",
            ),
            (
                "packages/shelf/src/box.ts",
                "export interface Box<T> { inner: T }",
            ),
            (
                "apps/shop/tsconfig.json",
                r#"{"references": [{"path": "../../packages/shelf"}]}"#,
            ),
            (
                "apps/shop/a.ts",
                "import { shelf } from \"../../packages/shelf/src\"; shelf.inner.total;",
            ),
        ];
        assert_eq!(follow(&files, &["total"]), [(1, true, Level::Files)]);
    }
}
