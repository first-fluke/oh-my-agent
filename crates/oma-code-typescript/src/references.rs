//! Every place that uses a declaration.
//!
//! The texts say where a name of it stands, and the compiler says what the name means there. At first the
//! compiler gets only the files with a name. What is open then it is asked again with everything that these
//! files import, and at last with everything.

use std::borrow::Cow;
use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::ops::Range;
use std::panic::resume_unwind;
use std::rc::Rc;

use oma_code_core::{
    Answer, Context, Flag, Found, Language, Open, Place, ProjectPath, Refusal, Symbol, Use,
    UseKind, Why, Word,
};
use serde_json::{Map, Value, json};

use crate::api::Failure;
use crate::class::{heir, is_class, is_made, makes_itself, selves, supers};
use crate::config::{Configs, Paths};
use crate::disk::Disk;
use crate::graph::{self, Graph, is_mixed};
use crate::judge::{Judge, Places, Verdict};
use crate::names::{Finder, Names, Reach, Texts};
use crate::own::Own;
use crate::program::{Checker, Compiler, File, Level, Project};
use crate::subject::{Source, Subject};
use crate::tree::Node;
use crate::{mixed, packages, parts};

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
    let disk = Disk::new(context);
    let is_local = symbol.flags.contains(&Flag::Local);
    let (begun, scanned) = std::thread::scope(|scope| {
        // Nearly every question needs the texts of all files. They are read while the compiler starts.
        let scanned = scope.spawn(|| match is_local {
            true => context.files().map(|_| None),
            false => graph::scan(context, Some(&symbol.own_name)).map(Some),
        });
        let begun = Compiler::start(context, &disk).and_then(|mut compiler| {
            let trees = compiler.trees(BTreeSet::from([path.clone()]))?;
            Ok((compiler, trees))
        });
        (begun, scanned.join())
    });
    let (mut compiler, trees) = begun?;
    let scanned = scanned.unwrap_or_else(|panic| resume_unwind(panic))?;

    let (files, _) = parts(context.files()?);
    compiler.know(&files);
    let own = Own::new(&disk, &files);
    let configs = Configs::new(&disk, &own, compiler.is_exact(), &files);
    let texts = Texts::new(context);
    let search = Search {
        context,
        disk: &disk,
        own: &own,
        configs: &configs,
        texts: &texts,
        graph: OnceCell::new(),
        paths: OnceCell::new(),
    };
    if let Some(scanned) = scanned {
        search.draw(scanned);
    }

    let statements = texts.statements(path);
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
    own: &'q Own<'q>,
    configs: &'q Configs<'q>,
    texts: &'q Texts<'q>,
    graph: OnceCell<Graph<'q>>,
    paths: OnceCell<Paths>,
}

impl<'q> Search<'q> {
    fn draw(&self, scanned: graph::Scanned) -> &Graph<'q> {
        self.graph
            .get_or_init(|| Graph::new(self.context, self.disk, self.own, self.configs, scanned))
    }

    /// Who imports whom. A question about a name that stays in its file can do without.
    fn graph(&self) -> Result<&Graph<'q>, Refusal> {
        match self.graph.get() {
            Some(graph) => Ok(graph),
            None => Ok(self.draw(graph::scan(self.context, None)?)),
        }
    }

    /// Where the packages of the repository are, for the compiler.
    fn paths(&self) -> Result<&Paths, Refusal> {
        let graph = self.graph()?;
        let paths = || self.own.paths(&graph.own_paths());
        Ok(self.paths.get_or_init(paths))
    }

    fn names(&self, subject: &Subject) -> Result<Names, Refusal> {
        if subject.reach == Reach::File {
            return Ok(Names::alone(&subject.file, &subject.name));
        }
        let finder = Finder {
            graph: self.graph()?,
            configs: self.configs,
            disk: self.disk,
            texts: self.texts,
        };
        finder.follow(&subject.file, &subject.name, subject.reach)
    }

    /// Finds the uses of a declaration by its names.
    fn follow(&self, compiler: &mut Compiler, subject: &Subject) -> Result<Known, Failure> {
        let names = self.names(subject)?;
        let (mut wanted, mixed) = self.places(subject, &names);
        let mut known = Known::default();
        // What a member means depends on types, and they come from what the files import.
        let first = if subject.adds || subject.is_member && subject.reach != Reach::File {
            Level::Imports
        } else {
            Level::Files
        };
        for (level, with_packages) in STEPS {
            if level < first || wanted.is_empty() {
                continue;
            }
            let projects = self.projects(level, with_packages, subject, &names, &wanted)?;
            if with_packages && projects.iter().all(|project| project.packages.is_empty()) {
                break;
            }
            compiler.load(level, projects)?;
            let found = self.judge(compiler, level, subject, &names, &wanted)?;
            if level == Level::Files && !found.doubts.is_empty() {
                // Then what the files import is needed, and all places are looked at again with it.
                continue;
            }
            wanted.clear();
            for doubt in &found.doubts {
                let places = wanted.entry(doubt.file.clone()).or_default();
                places.push(doubt.place.clone());
            }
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
        level: Level,
        with_packages: bool,
        subject: &Subject,
        names: &Names,
        wanted: &Places,
    ) -> Result<Vec<Project>, Refusal> {
        let is_alone = level == Level::Files && subject.reach == Reach::File;
        let graph = if is_alone { None } else { Some(self.graph()?) };
        // Without what is declared for everyone, projects in which imports lead to the same are one.
        let by_meaning = level < Level::Everything && !names.for_everyone;
        let mut groups = BTreeMap::new();
        for file in wanted.keys() {
            let config = self.configs.of(file);
            let key = config.as_ref().map(|config| match by_meaning {
                true => self.configs.read(config).meaning().to_owned(),
                false => config.to_string(),
            });
            let (_, files) = groups.entry(key).or_insert((config, BTreeSet::new()));
            files.insert(file.clone());
        }

        let mut projects = Vec::new();
        for (config, files) in groups.into_values() {
            let mut others = BTreeSet::from([subject.file.clone()]);
            let mut packages = Vec::new();
            match (level, graph) {
                (Level::Files, _) => others.extend(names.through.files().iter().cloned()),
                (Level::Everything, Some(graph)) => {
                    let ambient = graph.ambient().iter();
                    others.extend(ambient.filter(|file| self.has(&config, file)).cloned());
                    if with_packages {
                        let config = config.as_deref();
                        packages = packages::speaking(self.disk, self.configs, graph, config);
                    }
                }
                _ => {}
            }
            projects.push(Project {
                options: self.options(config.as_deref(), graph.is_some())?,
                config,
                files,
                others,
                packages,
            });
        }
        Ok(projects)
    }

    /// Does the project with this config have the file?
    fn has(&self, config: &Option<Rc<str>>, file: &ProjectPath) -> bool {
        let listed = |config: &Rc<str>| self.configs.contains(config, &self.disk.full(file));
        self.configs.of(file) == *config || config.as_ref().is_some_and(listed)
    }

    /// The options that count more than those that the compiler reads in the config.
    fn options(
        &self,
        config: Option<&str>,
        with_imports: bool,
    ) -> Result<Map<String, Value>, Refusal> {
        let mut options = Map::new();
        let mut paths = match with_imports {
            true => self.paths()?.clone(),
            false => Paths::new(),
        };
        if let Some(config) = config {
            let config = self.configs.read(config);
            if config.is_pieced() {
                options.extend(config.options().clone());
            }
            paths.extend(config.paths().clone());
        } else {
            let usual = [
                ("jsx", "preserve"),
                ("module", "esnext"),
                ("moduleResolution", "bundler"),
            ];
            options.extend(usual.map(|(name, value)| (name.to_owned(), value.into())));
        }
        if !paths.is_empty() {
            options.insert("paths".to_owned(), json!(paths));
        }
        Ok(options)
    }

    /// Asks about the places in the projects that are loaded.
    fn judge(
        &self,
        compiler: &Compiler,
        level: Level,
        subject: &Subject,
        names: &Names,
        wanted: &Places,
    ) -> Result<Known, Refusal> {
        let imports = match subject.reach {
            Reach::File => None,
            _ => Some((self.graph()?, self.own)),
        };
        let mut known = Known::default();
        for program in compiler.programs() {
            let checker = Checker::new(compiler, program);
            let files = &checker.project().files;
            let places = wanted.iter().filter(|(file, _)| files.contains(file));
            let places: Places = places
                .map(|(file, places)| (file.clone(), places.clone()))
                .collect();
            let is_complete = level == Level::Everything;
            let judge = Judge::new(checker, subject, names, imports, is_complete)?;
            let verdicts = match judge {
                Some(judge) => judge.verdicts(&places)?,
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

/// `"the total"`: only the whole text can be a name.
fn is_end_of_text(text: &str, at: usize, name: &str) -> bool {
    let (before, behind) = (&text[..at], &text[at + name.len()..]);
    ['"', '\'']
        .iter()
        .any(|mark| behind.starts_with(*mark) && !before.ends_with(*mark))
}
