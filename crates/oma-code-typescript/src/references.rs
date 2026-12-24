//! Every place that uses a declaration.
//!
//! The texts say where a name of it stands, and the compiler says what the name means there. What stays in its
//! file is answered from that file, see `alone.rs`. For all else the compiler gets at first only the files
//! with a name. What is open then it is asked again with everything that these files import, and at last
//! with everything.

use std::borrow::Cow;
use std::cell::{Cell, OnceCell};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::ops::Range;
use std::panic::resume_unwind;
use std::rc::Rc;

use oma_code_core::{
    Answer, Context, Found, Language, Open, Place, ProjectPath, Refusal, Symbol, Use, UseKind, Why,
    Word,
};
use serde_json::{Map, Value};

use crate::alone::{MISTAKE, Past};
use crate::api::Failure;
use crate::class::{heir, is_class, is_made, makes_itself, selves, supers};
use crate::config::{Configs, Paths};
use crate::disk::Disk;
use crate::graph::{self, Graph, Scanned, is_mixed};
use crate::judge::{Judge, Places, Verdict};
use crate::names::{Finder, Names, Reach, Texts};
use crate::own::Own;
use crate::program::{Checker, Compiler, File, Level, Project};
use crate::subject::{Source, Subject};
use crate::tree::Node;
use crate::ways::Ways;
use crate::{alone, mixed, packages, parts};

/// What is loaded, one step after the other. The last one has also the packages that hold for everyone
/// although none of the files imports them.
const STEPS: [(Level, bool); 4] = [
    (Level::Files, false),
    (Level::Imports, false),
    (Level::Everything, false),
    (Level::Everything, true),
];

/// # Errors
/// There is no answer at all.
pub fn references(context: &Context, symbol: &Symbol) -> Answer<Vec<Use>> {
    let Place { path, at } = &symbol.place;
    let text = context.read(path)?;
    let (disk, texts) = (Disk::new(context), Texts::new(context));
    let statements = texts.statements(path);
    let guess = alone::guess(symbol, text.as_str(), &statements);
    let (begun, others) = std::thread::scope(|scope| {
        // Nearly every question needs the texts of all files. They are read while the compiler starts.
        let others = scope.spawn(|| match guess {
            Reach::File => Ok(Others::default()),
            Reach::Private => Others::past(context, &symbol.own_name),
            Reach::Importers | Reach::Holders => Others::scanned(context, Some(&symbol.own_name)),
        });
        let begun = Compiler::start(context, &disk).and_then(|mut compiler| {
            compiler.know(std::slice::from_ref(path));
            let trees = compiler.trees(BTreeSet::from([path.clone()]))?;
            Ok((compiler, trees))
        });
        (begun, others.join())
    });
    let (mut compiler, trees) = begun?;
    let others = others.unwrap_or_else(|panic| resume_unwind(panic))?;

    let known = Repository::default();
    let search = Search {
        context,
        disk: &disk,
        texts: &texts,
        others: Cell::new(others),
        known: &known,
    };
    let source = Source {
        path,
        text: &text,
        tree: &trees[0].tree,
        statements: &statements,
    };
    let asked = source.asked(*at)?;
    let known = if asked.is_constructor {
        search.constructor(&mut compiler, asked.subjects)?
    } else {
        let mut known = Known::default();
        for subject in &asked.subjects {
            known.join(search.follow(&mut compiler, subject)?);
            let class = source.tree.around(subject.begin).parent();
            if is_class(class) {
                known.add(path, &selves(class));
            }
        }
        known
    };
    Ok(search.answer(known))
}

/// What the texts of the other files say. Each part is there when somebody has looked for it.
#[derive(Default)]
struct Others {
    scanned: Option<Scanned>,
    /// The files that get past `private`, and how.
    past: Option<Found<Vec<(ProjectPath, Past)>>>,
}

impl Others {
    fn scanned(context: &Context, name: Option<&str>) -> Result<Self, Refusal> {
        Ok(Self {
            scanned: Some(graph::scan(context, name)?),
            past: None,
        })
    }

    fn past(context: &Context, name: &str) -> Result<Self, Refusal> {
        Ok(Self {
            scanned: None,
            past: Some(alone::past(context, name)?),
        })
    }
}

/// What is known about the repository around the file of a declaration. Nothing of it is read before it is
/// needed.
#[derive(Default)]
struct Repository<'q> {
    files: OnceCell<Vec<ProjectPath>>,
    own: OnceCell<Own<'q>>,
    configs: OnceCell<Configs<'q>>,
    graph: OnceCell<Graph<'q>>,
    ways: OnceCell<Ways<'q>>,
    paths: OnceCell<Paths>,
}

/// The same, once it is read.
#[derive(Clone, Copy)]
struct Around<'q> {
    own: &'q Own<'q>,
    configs: &'q Configs<'q>,
    /// Who imports whom.
    graph: &'q Graph<'q>,
    ways: &'q Ways<'q>,
}

/// A place that nobody can decide.
struct Doubt {
    file: ProjectPath,
    place: Range<u32>,
    why: Why,
    message: Cow<'static, str>,
}

/// What is known about the uses of a symbol.
#[derive(Default)]
struct Known {
    uses: Places,
    doubts: Vec<Doubt>,
    /// What else is open: files that nobody could read, and places that are not for this compiler.
    open: Vec<Open>,
}

impl Known {
    fn join(&mut self, other: Self) {
        for (file, places) in other.uses {
            self.uses.entry(file).or_default().extend(places);
        }
        self.doubts.extend(other.doubts);
        self.open.extend(other.open);
    }

    /// Adds words like `this` and `super`.
    fn add(&mut self, file: &ProjectPath, words: &[Node]) {
        if !words.is_empty() {
            let places = words.iter().map(|word| word.word());
            self.uses.entry(file.clone()).or_default().extend(places);
        }
    }
}

/// What all steps of a question share.
struct Search<'q> {
    context: &'q Context,
    disk: &'q Disk<'q>,
    texts: &'q Texts<'q>,
    others: Cell<Others>,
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
            });
        }
        let scanned = match self.others.take().scanned {
            Some(scanned) => scanned,
            None => graph::scan(self.context, None)?,
        };
        let (own, configs) = self.configs(compiler)?;
        let new = || Graph::new(self.context, self.disk, own, configs, scanned);
        let graph = known.graph.get_or_init(new);
        let new = || Ways::new(self.disk, own, configs, self.texts);
        let ways = known.ways.get_or_init(new);
        Ok(Around {
            own,
            configs,
            graph,
            ways,
        })
    }

    /// The packages of the repository, and its configs.
    fn configs(&self, compiler: &mut Compiler) -> Result<(&'q Own<'q>, &'q Configs<'q>), Refusal> {
        let known = self.known;
        let files = match known.files.get() {
            Some(files) => files,
            None => {
                let (files, _) = parts(self.context.files()?);
                compiler.know(&files);
                known.files.get_or_init(|| files)
            }
        };
        let own = known.own.get_or_init(|| Own::new(self.disk, files));
        let new = || Configs::new(self.disk, own, compiler.is_exact(), files);
        Ok((own, known.configs.get_or_init(new)))
    }

    fn names(
        &self,
        around: Around,
        subject: &Subject,
        past: &BTreeSet<ProjectPath>,
    ) -> Result<Names, Refusal> {
        if subject.reach == Reach::File {
            return Ok(Names::alone(&subject.file, &subject.name));
        }
        let finder = Finder {
            graph: around.graph,
            configs: around.configs,
            disk: self.disk,
            texts: self.texts,
        };
        finder.follow(&subject.file, &subject.name, subject.reach, past)
    }

    /// What the file with a declaration says by itself about the places in it.
    fn alone(&self, compiler: &mut Compiler, subject: &Subject) -> Result<Known, Failure> {
        let names = Names::alone(&subject.file, &subject.name);
        let (mut places, _) = self.places(subject, &names);
        if subject.is_hidden() {
            let trees = compiler.trees(BTreeSet::from([subject.file.clone()]))?;
            let home = |end| alone::home(trees[0].tree.name_at(end));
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
        let mut known = judge(compiler, None, subject, &names, &places)?;
        let is_mistake = |doubt: &Doubt| doubt.message == MISTAKE;
        if known.doubts.iter().any(is_mistake) && self.configs(compiler)?.1.covers(&subject.file) {
            known.doubts.retain(|doubt| !is_mistake(doubt));
        }
        Ok(known)
    }

    /// The other files that get past `private`.
    fn past(&self, compiler: &mut Compiler, subject: &Subject) -> Answer<BTreeSet<ProjectPath>> {
        let mut others = self.others.take();
        let past = match others.past.take() {
            Some(past) => past,
            None => alone::past(self.context, &subject.name)?,
        };
        self.others.set(others);
        let (past, open) = parts(past);
        let mut files = BTreeSet::new();
        for (file, how) in past {
            if file == subject.file || self.context.is_ignored(&file) {
                continue;
            }
            if how == Past::Quiet || !self.configs(compiler)?.1.covers(&file) {
                files.insert(file);
            }
        }
        Ok(Found::new(files, open))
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
        let names = self.names(around, subject, &past)?;
        let (mut wanted, mixed) = self.places(subject, &names);
        if stays {
            // What the file says by itself is certain.
            wanted.remove(&subject.file);
            wanted.extend(places_of(&known.doubts));
        }
        // What a member means depends on types, and they come from what the files import.
        let first = if subject.adds || subject.is_member || stays {
            Level::Imports
        } else {
            Level::Files
        };
        for (level, with_packages) in STEPS {
            if level < first || wanted.is_empty() {
                continue;
            }
            let projects = self.projects(around, level, with_packages, subject, &names, &wanted)?;
            if with_packages && projects.iter().all(|project| project.packages.is_empty()) {
                break;
            }
            compiler.load(level, projects)?;
            let found = judge(compiler, Some(around), subject, &names, &wanted)?;
            if level == Level::Files && !found.doubts.is_empty() {
                // Then what the files import is needed, and all places are looked at again with it.
                continue;
            }
            wanted = places_of(&found.doubts);
            known.doubts.clear();
            known.join(found);
        }
        known.open.extend(names.open);
        known.open.extend(mixed);
        Ok(known)
    }

    /// All places with one of the names, except for the declaration itself. Those in files of frameworks are
    /// open.
    fn places(&self, subject: &Subject, names: &Names) -> (Places, Vec<Open>) {
        let (mut places, mut open) = (Places::new(), Vec::new());
        for file in &names.files {
            let text = self.texts.text(file);
            let code = is_mixed(file).then(|| mixed::code(file, text.as_str()));
            for name in names.of(file) {
                let units = u32::try_from(name.encode_utf16().count()).unwrap_or(u32::MAX);
                for at in Word::new(name, Language::TypeScript).places(text.as_str()) {
                    if is_end_of_text(text.as_str(), at, name) {
                        continue;
                    }
                    let begin = text.to_utf16(at);
                    if let Some(code) = &code {
                        if code.iter().any(|part| part.contains(&at)) {
                            let message =
                                "only the compiler of the framework understands this file";
                            let at = text.position(at);
                            open.push(Open::at(file.clone(), at, Why::Undecided, message));
                        }
                    } else if *file != subject.file || begin != subject.begin {
                        let places = places.entry(file.clone()).or_insert_with(Vec::new);
                        places.push(begin..begin + units);
                    }
                }
            }
        }
        (places, open)
    }

    /// The projects of the files with these places, with as much of each as this step needs.
    fn projects(
        &self,
        around: Around<'q>,
        level: Level,
        with_packages: bool,
        subject: &Subject,
        names: &Names,
        wanted: &Places,
    ) -> Result<Vec<Project>, Refusal> {
        let Around { configs, graph, .. } = around;
        // Without what is declared for everyone, projects in which imports lead to the same are one.
        let by_meaning = level < Level::Everything && !names.for_everyone;
        let mut groups = BTreeMap::new();
        for file in wanted.keys() {
            let config = configs.of(file);
            let key = config.as_ref().map(|config| match by_meaning {
                true => configs.read(config).meaning().to_owned(),
                false => config.to_string(),
            });
            let (_, files) = groups.entry(key).or_insert((config, BTreeSet::new()));
            files.insert(file.clone());
        }

        let mut projects = Vec::new();
        for (config, files) in groups.into_values() {
            let mut others = BTreeSet::from([subject.file.clone()]);
            let mut packages = Vec::new();
            match level {
                Level::Files => others.extend(names.through.files().iter().cloned()),
                Level::Library | Level::Imports => {}
                Level::Everything => {
                    let ambient = graph.ambient().iter();
                    let ambient = ambient.filter(|file| self.has(configs, &config, file));
                    others.extend(ambient.cloned());
                    if with_packages {
                        let config = config.as_deref();
                        packages = packages::speaking(self.disk, configs, graph, config);
                    }
                }
            }
            projects.push(Project {
                options: self.options(around, config.as_deref()),
                config,
                files,
                others,
                outside: BTreeSet::new(),
                packages,
            });
        }
        Ok(projects)
    }

    /// Does the project with this config have the file?
    fn has(&self, configs: &Configs, config: &Option<Rc<str>>, file: &ProjectPath) -> bool {
        let listed = |config: &Rc<str>| configs.contains(config, &self.disk.full(file));
        configs.of(file) == *config || config.as_ref().is_some_and(listed)
    }

    /// The options that count more than those that the compiler reads in the config.
    fn options(&self, around: Around<'q>, config: Option<&str>) -> Map<String, Value> {
        // Where the packages of the repository are. Also the first step needs it: an import leads to a file
        // that is loaded because it has the name.
        let paths = || around.own.paths(&around.graph.own_paths());
        let paths = self.known.paths.get_or_init(paths).clone();
        around.configs.told(config, paths)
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
            let files = found.uses.keys();
            let files = files.chain(found.doubts.iter().map(|doubt| &doubt.file));
            let files: BTreeSet<_> = files.chain([&class.file]).cloned().collect();
            let trees = files.iter().cloned().zip(compiler.trees(files.clone())?);
            let trees: HashMap<ProjectPath, Rc<File>> = trees.collect();

            let own = trees[&class.file].tree.around(class.begin).parent();
            known.add(&class.file, &makes_itself(own));
            for (file, places) in found.uses {
                let tree = &trees[&file].tree;
                for place in places {
                    let name = tree.name_at(place.end);
                    let heir = heir(name);
                    if is_made(name) {
                        known.uses.entry(file.clone()).or_default().push(place);
                    } else if heir.is_missing() {
                        continue;
                    } else if let Some(supers) = supers(heir) {
                        known.add(&file, &supers);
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
            known
                .doubts
                .extend(found.doubts.into_iter().filter(|doubt| {
                    let name = trees[&doubt.file].tree.name_at(doubt.place.end);
                    is_made(name) || !heir(name).is_missing()
                }));
            seen.push(class);
        }
        Ok(known)
    }

    fn answer(&self, known: Known) -> Found<Vec<Use>> {
        let mut uses = BTreeSet::new();
        for (file, places) in known.uses {
            let (text, statements) = (self.texts.text(&file), self.texts.statements(&file));
            for place in places {
                let at = text.from_utf16(place.start);
                let kind = match statements.passes(at) {
                    true => UseKind::Import,
                    false => UseKind::Use,
                };
                let (path, at) = (file.clone(), text.position(at));
                uses.insert(Use {
                    place: Place { path, at },
                    kind,
                });
            }
        }
        let mut open = known.open;
        for doubt in known.doubts {
            let text = self.texts.text(&doubt.file);
            let at = text.position(text.from_utf16(doubt.place.start));
            open.push(Open::at(doubt.file, at, doubt.why, doubt.message));
        }
        Found::new(uses.into_iter().collect(), open)
    }
}

/// Asks about the places in the projects that are loaded. `around`: not when it is the own file alone.
fn judge<'q>(
    compiler: &'q Compiler,
    around: Option<Around<'q>>,
    subject: &'q Subject,
    names: &'q Names,
    wanted: &Places,
) -> Result<Known, Refusal> {
    let imports = around.filter(|_| subject.reach != Reach::File);
    let imports = imports.map(|around| (around.graph, around.own));
    let mut known = Known::default();
    for program in compiler.programs() {
        let is_complete = program.level == Level::Everything;
        let checker = Checker::new(compiler, program);
        let files = &checker.project().files;
        let places = wanted.iter().filter(|(file, _)| files.contains(file));
        let places: Places = places
            .map(|(file, places)| (file.clone(), places.clone()))
            .collect();
        let judge = Judge::new(checker, subject, names, imports, is_complete)?;
        let verdicts = match judge {
            Some(judge) => {
                let mut verdicts = judge.verdicts(&places)?;
                if let Some(around) = around
                    && !is_complete
                {
                    judge.doubt(around.ways, &places, &mut verdicts)?;
                }
                verdicts
            }
            None => {
                let message = "the compiler knows nothing at the declaration";
                let count = places.values().map(Vec::len).sum();
                vec![Verdict::Open(Why::Undecided, message); count]
            }
        };
        let places = places.into_iter().flat_map(|(file, places)| {
            let places = places.into_iter();
            places.map(move |place| (file.clone(), place))
        });
        for ((file, place), verdict) in places.zip(verdicts) {
            let (why, message) = match verdict {
                Verdict::Use => {
                    known.uses.entry(file).or_default().push(place);
                    continue;
                }
                Verdict::Other => continue,
                Verdict::Open(why, message) => (why, message.into()),
                Verdict::Failed(message) => (Why::Undecided, message.into()),
            };
            known.doubts.push(Doubt {
                file,
                place,
                why,
                message,
            });
        }
    }
    Ok(known)
}

fn places_of(doubts: &[Doubt]) -> Places {
    let mut places = Places::new();
    for doubt in doubts {
        let places = places.entry(doubt.file.clone()).or_default();
        places.push(doubt.place.clone());
    }
    places
}

/// `"the total"`: only the whole text can be a name.
fn is_end_of_text(text: &str, at: usize, name: &str) -> bool {
    let (before, behind) = (&text[..at], &text[at + name.len()..]);
    ['"', '\'']
        .iter()
        .any(|mark| behind.starts_with(*mark) && !before.ends_with(*mark))
}

#[cfg(test)]
mod tests {
    use oma_code_core::testing::Project as Folder;

    use super::*;

    /// Follows what the first of these files declares by each of these names. How many uses are there, was
    /// anything read about who imports whom, and how much was loaded at last?
    fn follow(files: &[(&str, &str)], names: &[&str]) -> Vec<(usize, bool, Level)> {
        let folder = Folder::new(files);
        let context = folder.context();
        let (disk, texts) = (Disk::new(&context), Texts::new(&context));
        let path = ProjectPath::new(files[0].0).unwrap();
        let (text, statements) = (texts.text(&path), texts.statements(&path));
        let mut compiler = Compiler::start(&context, &disk).unwrap();
        let follow = |name: &&str| {
            compiler.know(std::slice::from_ref(&path));
            let trees = compiler.trees(BTreeSet::from([path.clone()])).unwrap();
            let source = Source {
                path: &path,
                text: &text,
                tree: &trees[0].tree,
                statements: &statements,
            };
            let known = Repository::default();
            let search = Search {
                context: &context,
                disk: &disk,
                texts: &texts,
                others: Cell::default(),
                known: &known,
            };
            let at = text.position(text.as_str().find(name).unwrap());
            let subject = &source.asked(at).unwrap().subjects[0];
            let found = search.follow(&mut compiler, subject).unwrap();
            assert!(found.doubts.is_empty() && found.open.is_empty(), "{name}");
            let uses = found.uses.values().map(Vec::len).sum::<usize>();
            let is_read = known.files.get().is_some() || known.graph.get().is_some();
            (uses, is_read, compiler.programs()[0].level)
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
            (2, true, Level::Imports),
            (1, true, Level::Imports),
            (1, true, Level::Files),
        ];
        assert_eq!(found, wanted);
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
}
