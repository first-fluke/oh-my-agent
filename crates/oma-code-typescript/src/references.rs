//! Every place that uses a declaration.
//!
//! The texts say where a name of it stands, and the compiler says what the name means there. What stays in its
//! file is answered from that file, see `alone.rs`. For all else the compiler gets at first only the files
//! with a name. Places that are open then get what decides them, file by file, see `narrow.rs`, and at last
//! everything.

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
use crate::api::{Failure, Talk};
use crate::class::{heir, is_class, is_made, makes_itself, selves, supers};
use crate::config::{Configs, Paths};
use crate::disk::Disk;
use crate::doubt::MOVED;
use crate::graph::{self, Graph, Scanned, is_mixed};
use crate::judge::{Judge, Places, Verdict, spots};
use crate::names::{Finder, Names, Reach, Texts};
use crate::own::Own;
use crate::program::{Checker, Compiler, File, Level, Project};
use crate::subject::{Source, Subject};
use crate::tree::Node;
use crate::ways::Ways;
use crate::{alone, mixed, packages, parts};

/// What the compiler gets, one step after the other. Each is only for the places that are still open.
#[derive(Clone, Copy)]
enum Step {
    /// So much of each project with such a place.
    Load(Level),
    /// The files that decide these places.
    Follow,
}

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
        let begun = Compiler::start(context, &disk, Talk::InTurn).and_then(|mut compiler| {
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
pub(crate) struct Repository<'q> {
    own: OnceCell<Own<'q>>,
    configs: OnceCell<Configs<'q>>,
    graph: OnceCell<Graph<'q>>,
    ways: OnceCell<Ways<'q>>,
    paths: OnceCell<Paths>,
}

/// The same, once it is read.
#[derive(Clone, Copy)]
pub(crate) struct Around<'q> {
    pub(crate) own: &'q Own<'q>,
    pub(crate) configs: &'q Configs<'q>,
    /// Who imports whom.
    pub(crate) graph: &'q Graph<'q>,
    pub(crate) ways: &'q Ways<'q>,
}

/// A place that nobody can decide.
pub(crate) struct Doubt {
    file: ProjectPath,
    place: Range<u32>,
    why: Why,
    message: Cow<'static, str>,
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
    uses: Places,
    pub(crate) doubts: Vec<Doubt>,
    /// What else is open: files that nobody could read, and places that are not for this compiler.
    open: Vec<Open>,
}

impl Known {
    pub(crate) fn join(&mut self, other: Self) {
        for (file, places) in other.uses {
            self.uses.entry(file).or_default().extend(places);
        }
        self.doubts.extend(other.doubts);
        self.open.extend(other.open);
    }

    /// Adds what the compiler says about some places.
    pub(crate) fn collect(
        &mut self,
        said: impl IntoIterator<Item = ((ProjectPath, Range<u32>), Verdict)>,
    ) {
        for ((file, place), verdict) in said {
            let (why, message) = match verdict {
                Verdict::Use => {
                    self.uses.entry(file).or_default().push(place);
                    continue;
                }
                Verdict::Other | Verdict::Undeclared(_) => continue,
                Verdict::Open(why, message) => (why, message.into()),
                Verdict::Failed(message) => (Why::Undecided, message.into()),
            };
            self.doubts.push(Doubt {
                file,
                place,
                why,
                message,
            });
        }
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
pub(crate) struct Search<'q> {
    context: &'q Context,
    pub(crate) disk: &'q Disk<'q>,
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
        compiler.know(self.disk.files());
        let (own, configs) = self.configs(compiler);
        let new = || Graph::new(self.context, self.disk, own, configs, scanned);
        let graph = known.graph.get_or_init(new);
        let new = || Ways::new(self.disk, own, configs, self.texts).with_paths(graph.own_paths());
        let ways = known.ways.get_or_init(new);
        Ok(Around {
            own,
            configs,
            graph,
            ways,
        })
    }

    /// The packages of the repository, and its configs.
    fn configs(&self, compiler: &Compiler) -> (&'q Own<'q>, &'q Configs<'q>) {
        let own = self.known.own.get_or_init(|| Own::new(self.disk));
        let new = || Configs::new(self.disk, own, compiler.is_exact());
        (own, self.known.configs.get_or_init(new))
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
        let mut known = judge(compiler, None, subject, &names, &places, &Places::new())?;
        let is_mistake = |doubt: &Doubt| doubt.message == MISTAKE;
        if known.doubts.iter().any(is_mistake) && self.configs(compiler).1.covers(&subject.file) {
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
            if how == Past::Quiet || !self.configs(compiler).1.covers(&file) {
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
            wanted.extend(places_of(known.doubts.iter()));
        }
        let steps: &[Step] = if subject.adds || stays && !subject.is_member {
            &[Step::Load(Level::Imports), Step::Load(Level::Everything)]
        } else if subject.is_member {
            &[Step::Follow, Step::Load(Level::Everything)]
        } else {
            // What a name on the top level means does not depend on a type, unless it stands behind a dot.
            &[
                Step::Load(Level::Files),
                Step::Follow,
                Step::Load(Level::Everything),
            ]
        };
        // Those that the next step decides.
        let mut doubts = std::mem::take(&mut known.doubts);
        for step in steps.iter().copied() {
            if wanted.is_empty() {
                break;
            }
            match step {
                Step::Load(level) => {
                    let mut found =
                        self.load(compiler, level, around, (subject, &names), &wanted, &doubts)?;
                    doubts = std::mem::take(&mut found.doubts);
                    wanted = places_of(doubts.iter());
                    known.join(found);
                }
                Step::Follow => {
                    let found = self.narrowly(compiler, around, subject, &names, &wanted)?;
                    doubts = found.moved.doubts;
                    wanted = found.open;
                    known.join(found.known);
                }
            }
        }
        known.doubts.extend(doubts);
        known.open.extend(names.open);
        known.open.extend(mixed);
        Ok(known)
    }

    /// What the compiler says about these places with this much of their projects. `doubts`: what it has said before.
    fn load(
        &self,
        compiler: &mut Compiler,
        level: Level,
        around: Around<'q>,
        (subject, names): (&Subject, &Names),
        wanted: &Places,
        doubts: &[Doubt],
    ) -> Result<Known, Failure> {
        let moved = places_of(doubts.iter().filter(|doubt| doubt.is_moved()));
        let projects = self.projects(around, level, subject, names, wanted)?;
        // One whole project after the other, because each can need nearly all the memory there is.
        let at_once = match level {
            Level::Everything => 1,
            _ => projects.len(),
        };
        let mut found = Known::default();
        for projects in projects.chunks(at_once) {
            compiler.load(level, projects.to_vec())?;
            let judged = judge(compiler, Some(around), subject, names, wanted, &moved);
            found.join(judged?);
        }
        Ok(found)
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
    pub(crate) fn projects(
        &self,
        around: Around<'q>,
        level: Level,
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
            // For a file beside a project can hold more than for those in it.
            let ambient = match level {
                Level::Everything | Level::Errors => Some(graph.around(file)?),
                _ => None,
            };
            let is_stray = graph.is_stray(config.as_deref(), file)?;
            let group = groups.entry((key, ambient, names.apart.get(file), is_stray));
            let (_, files) = group.or_insert((config, BTreeSet::new()));
            files.insert(file.clone());
        }

        let mut projects = Vec::new();
        for ((_, ambient, apart, _), (config, files)) in groups {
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
                packages = packages::speaking(self.disk, configs, graph, config.as_deref());
            }
            // Where it counts in a step before, the whole project is asked, too, see [`Judge::is_moved`].
            let order = match level {
                Level::Everything => graph.arrange(&files, &others, true)?,
                _ => Vec::new(),
            };
            projects.push(Project {
                options: self.options(around, config.as_deref()),
                config,
                files,
                others,
                order,
                packages,
                ..Project::default()
            });
        }
        Ok(projects)
    }

    pub(crate) fn full(&self, file: &ProjectPath) -> String {
        self.disk.full(file)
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

/// Asks about the places in the projects that are loaded. `around`: not when it is the own file alone. `moved`: see
/// [`Judge::doubt`].
fn judge<'q>(
    compiler: &'q Compiler,
    around: Option<Around<'q>>,
    subject: &'q Subject,
    names: &'q Names,
    wanted: &Places,
    moved: &Places,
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
                if let Some(Around { graph, ways, .. }) = around {
                    judge.doubt((graph, ways), &places, moved, &mut verdicts)?;
                }
                verdicts
            }
            None => {
                let message = "the compiler knows nothing at the declaration";
                let count = places.values().map(Vec::len).sum();
                vec![Verdict::Open(Why::Undecided, message); count]
            }
        };
        known.collect(spots(places).zip(verdicts));
    }
    Ok(known)
}

fn places_of<'d>(doubts: impl Iterator<Item = &'d Doubt>) -> Places {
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

    /// What it took to follow a name.
    struct Course {
        uses: usize,
        doubts: usize,
        /// Was any config read?
        is_read: bool,
        /// How much was loaded at last, and which files with a place were in it?
        level: Level,
        files: Vec<String>,
    }

    /// Follows what the first of these files declares by each of these names.
    fn courses(files: &[(&str, &str)], names: &[&str]) -> Vec<Course> {
        let folder = Folder::new(files);
        let context = folder.context();
        let (disk, texts) = (Disk::new(&context), Texts::new(&context));
        let path = ProjectPath::new(files[0].0).unwrap();
        let (text, statements) = (texts.text(&path), texts.statements(&path));
        let mut compiler = Compiler::start(&context, &disk, Talk::InTurn).unwrap();
        let follow = |name: &&str| {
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
            assert!(found.open.is_empty(), "{name}");
            let loaded = compiler.programs();
            let level = loaded[0].level;
            // A whole project can need nearly all the memory there is.
            assert!(level < Level::Everything || loaded.len() == 1);
            let files = loaded.iter().flat_map(|one| &one.project().files);
            Course {
                uses: found.uses.values().map(Vec::len).sum(),
                doubts: found.doubts.len(),
                is_read: known.configs.get().is_some(),
                level,
                files: files.map(ToString::to_string).collect(),
            }
        };
        names.iter().map(follow).collect()
    }

    /// The same for names of which every place is decided: the uses, whether any config was read, and how much was
    /// loaded at last.
    fn follow(files: &[(&str, &str)], names: &[&str]) -> Vec<(usize, bool, Level)> {
        let courses = courses(files, names).into_iter();
        let courses = courses.inspect(|one| assert_eq!(one.doubts, 0));
        courses
            .map(|one| (one.uses, one.is_read, one.level))
            .collect()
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
            export declare function get<K extends keyof Shelf>(from: Shelf, name: K): Shelf[K];";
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
                Level::Everything,
            ),
        ] {
            let uses = format!(
                "import {{ hold, pick }} from \"kit\";
                import type {{ Box }} from \"./boxes\"; import {{ get, type Shelf }} from \"./shelf\";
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

    /// What an import brings in means the same whatever types there are. Only a name behind a module can depend on them.
    /// Then nothing but its file is looked at again, with what decides it. Where somebody has written `any`, that is
    /// all there is to know.
    #[test]
    fn as_little_as_a_name_needs() {
        let shelf = "import * as cart from \"./cart\"; import type { Rack } from \"./rack\";
            export const shelf = { cart, shim: {} as any };
            export declare function get<K extends keyof Rack>(name: K): Rack[K];";
        let user = "import { total } from \"./cart\"; export const sum = total + total;";
        for (code, doubts, wanted) in [
            ("cart.total", 0, Level::Files),
            ("shelf.cart.total", 0, Level::Files),
            ("clone(shelf.cart).total", 0, Level::Library),
            ("shelf.shim.total", 1, Level::Library),
            ("get(\"held\").cart.total", 0, Level::Everything),
        ] {
            let uses = format!(
                "import {{ clone }} from \"kit\"; import * as cart from \"./cart\";
                import {{ get, shelf }} from \"./shelf\"; export const one = {code};"
            );
            let files = [
                ("cart.ts", "export const total = 1;"),
                ("tsconfig.json", "{}"),
                ("shelf.ts", shelf),
                (
                    "rack.ts",
                    "import type { Held } from \"./held\"; export interface Rack { held: Held }",
                ),
                (
                    "held.ts",
                    "export interface Held { cart: typeof import(\"./cart\") }",
                ),
                (
                    "node_modules/kit/index.d.ts",
                    "export declare function clone<T>(one: T): T;",
                ),
                ("user.ts", user),
                ("uses.ts", &uses),
            ];
            let course = &courses(&files, &["total"])[0];
            let found = (course.uses, course.doubts, course.level);
            assert_eq!(found, (4 - doubts, doubts, wanted), "{code}");
            let last = match code {
                "cart.total" => &["user.ts", "uses.ts"][..],
                _ => &["uses.ts"],
            };
            assert_eq!(course.files, last, "{code}");
        }
    }

    /// The places can be in several projects. One after the other is loaded as a whole, with the packages that
    /// hold for everyone in it.
    #[test]
    fn a_member_in_two_whole_projects() {
        let shelf = "import type { Inner } from \"./inner\"; export interface Shelf { box: Inner }
            export declare function get<K extends keyof Shelf>(from: Shelf, name: K): Shelf[K];";
        let inner = "import type { Cart } from \"./cart\"; export interface Inner { cart: Cart }";
        let uses = "import { get, type Shelf } from \"../shelf\";
            export const sum = (shelf: Shelf) => get(shelf, \"box\").cart.total;";
        let copy = "import { get, type Shelf } from \"../shelf\";
            export const sum = (shelf: Shelf) => clone(get(shelf, \"box\")).cart.total;";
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
        let wanted = [(2, true, Level::Everything)];
        assert_eq!(follow(&files, &["total"]), wanted);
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
