//! Where names are declared.
//!
//! A place says a lot about itself: a name that is declared in its file needs nothing else, and an import only
//! the files that hand it on. What a member or a key means depends on types, and the walk knows which files
//! decide these, see `walk.rs`. So each place gets a small project of its own, first with the small library, then
//! with the real one and with the packages on the way, then also with what browsers have. Only for what is open
//! after that the whole project is loaded.
//!
//! What a small project says counts when nothing that is missing can change it. One thing it does not show: another
//! file can add to a type, with `declare module "./cart"` for example. To find these files all are read, and that costs
//! more than most answers. It happens for the name of an interface, a class, an enum or a namespace. It also happens
//! when a type on the way asks for all that the cart has, like `Cart extends { total: number } ? Full : Empty`, or
//! when nothing else declares the name, see [`Search::grown`]. For a member or a function, one declaration is usually
//! enough.
//!
//! Nothing declares a name that only a mapped type makes. The answer is the text or the key that it comes from, see
//! `made.rs`.

mod leads;
pub(crate) mod made;
mod place;

use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::slice;

use oma_code_core::{
    Answer, Context, Declaration, Found, Language, Location, Open, Place, Position, ProjectPath,
    Refusal, Why, Word, name_at,
};

use crate::built_in;
use crate::config::Configs;
use crate::disk::{Disk, folder, join};
use crate::doubt::{MOVED, can_change_places};
use crate::engine::Failure;
use crate::graph::{
    self, Graph, Speaking, can_count, described, fits, has_only_declarations, modules_in,
};
use crate::names::{Reach, Texts};
use crate::own::Own;
use crate::packages;
use crate::pinned::{self, Kind, Part};
use crate::program::{Checker, Compiler, File, Handle, Level, Project, Reply};
use crate::reach::Tour;
use crate::role::{Role, is_import_path};
use crate::subject::Source;
use crate::tree::{Node, Tree};
use crate::walk::{Behind, Lack, Ordered, Shared, Walk, holds_for_everyone};
use crate::ways::{Followed, Import, Ways};
use leads::{Doubt, Instead, Lead, Meaning, NO_NAME};
use made::{Unseen, Unseens};
use place::Places;

/// These declarations can have parts in other modules. Extra overloads of a function are left out.
const GROWING: [Kind; 4] = [
    Kind::CLASS_DECLARATION,
    Kind::ENUM_DECLARATION,
    Kind::INTERFACE_DECLARATION,
    Kind::MODULE_DECLARATION,
];

/// So many places are looked at together. Each has a project of its own, and these take memory.
const TOGETHER: usize = 64;

const UNSEEN: &str =
    "the type from which this name is taken is not known, so what declares it there is missing";

/// When a place needs more than this, the whole project is not much more, and says all.
const MOST_ROUNDS: usize = 14;
const MOST_FILES: usize = 60;

/// # Errors
/// The question is over.
pub fn definition(context: &Context, places: &[Place]) -> Answer<Vec<Vec<Declaration>>> {
    declared(context, places, false)
}

/// The same for a question about uses. There one declaration of each symbol is enough. But `{ total }` declares
/// something itself: in a pattern the variable, and in an object the property when nothing else says what it is.
///
/// # Errors
/// The question is over.
pub fn meanings(context: &Context, places: &[Place]) -> Answer<Vec<Vec<Declaration>>> {
    declared(context, places, true)
}

fn declared(context: &Context, places: &[Place], for_uses: bool) -> Answer<Vec<Vec<Declaration>>> {
    let (disk, texts) = (Disk::new(context), Texts::new(context));
    let mut compiler = Compiler::start(context, &disk)?;
    let own = Own::new(&disk).near(if for_uses {
        Vec::new()
    } else {
        places.iter().map(|place| place.path.clone()).collect()
    });
    let configs = Configs::new(&disk, &own, compiler.is_exact());
    let ways = Ways::new(&disk, &own, &configs, &texts);
    let search = Search {
        for_uses,
        ..Search::new(context, &disk, &own, &configs, &ways, &texts)
    };
    let (mut all, mut open) = (Vec::new(), Vec::new());
    for (place, said) in places.iter().zip(search.all(&mut compiler, places)?) {
        if let Some(doubt) = said.open {
            // Without its config nobody knows where the imports of a file lead.
            let gaps = configs.open(&place.path).into_iter();
            open.extend(gaps.filter(|gap| !open.contains(gap)).collect::<Vec<_>>());
            open.push(Open::at(
                place.path.clone(),
                place.at,
                doubt.why,
                doubt.message,
            ));
        }
        let mut declared = said.declared;
        let shown = declared.iter_mut().map(|one| built_in::show(context, one));
        // One place can have several declarations in the library, and the reason is the same for all of them.
        if let Some(why) = shown.filter_map(Result::err).last() {
            open.push(Open::at(place.path.clone(), place.at, Why::Unread, why));
        }
        all.push(declared);
    }
    Ok(Found::new(all, open))
}

/// What is known about one place.
#[derive(Debug, Default)]
struct Said {
    declared: Vec<Declaration>,
    open: Option<Doubt>,
    /// Which of two files the compiler reads first decides this, and one of them is in the repository.
    needs_order: bool,
    /// The names of those that can go on in other files, each with the path of its own file, see [`Search::growing`].
    growing: BTreeSet<(String, String)>,
    /// What those that add to a module declare more of.
    added_to: Vec<Import>,
    /// The import paths on the way of which a file of the repository says what they mean, with `declare module "cart"`
    /// for example. A package can say the same. With everything loaded also those of which nobody says it.
    modules: BTreeSet<String>,
}

impl Said {
    fn unknown(why: Why, message: impl Into<String>) -> Self {
        Self {
            open: Some(Doubt::new(why, message)),
            ..Self::default()
        }
    }
}

/// A place that has no answer yet.
struct Asked<'q> {
    /// Its number in the question.
    number: usize,
    file: ProjectPath,
    /// The place itself, and where the name there ends, in UTF-16 units.
    at: u32,
    end: u32,
    /// What it needs, as far as that is known.
    project: Project,
    walk: Walk<'q>,
}

impl Asked<'_> {
    /// The name as the tree has it. A comment and a word of the language are none.
    fn name<'t>(&self, tree: &'t Tree) -> Node<'t> {
        let name = tree.name_at(self.end);
        if !name.is_missing() {
            return name;
        }
        // `this`, or a word inside of a longer name like "data-total".
        let words = [Kind::THIS_KEYWORD, Kind::THIS_TYPE, Kind::SUPER_KEYWORD];
        let around = tree.around(self.at);
        let is_name = around.is_word() || around.is_quoted() || words.contains(&around.kind());
        match is_name && around.word().contains(&self.at) {
            true => around,
            false => around.missing(),
        }
    }
}

/// What a look at a small project says about a place.
enum Step {
    Done(Said),
    /// With these files more, it can say more.
    Again,
    /// A package can help, or more of the library.
    Next,
    /// Only the whole project can.
    Whole,
}

/// What all places of a question share.
struct Search<'q> {
    context: &'q Context,
    disk: &'q Disk<'q>,
    own: &'q Own<'q>,
    configs: &'q Configs<'q>,
    ways: &'q Ways<'q>,
    texts: &'q Texts<'q>,
    /// See [`meanings`].
    for_uses: bool,
    described: OnceCell<Vec<String>>,
    speaking: OnceCell<Vec<Speaking>>,
    graph: OnceCell<Graph<'q>>,
}

impl<'q> Search<'q> {
    fn new(
        context: &'q Context,
        disk: &'q Disk<'q>,
        own: &'q Own<'q>,
        configs: &'q Configs<'q>,
        ways: &'q Ways<'q>,
        texts: &'q Texts<'q>,
    ) -> Self {
        Self {
            context,
            disk,
            own,
            configs,
            ways,
            texts,
            for_uses: false,
            described: OnceCell::new(),
            speaking: OnceCell::new(),
            graph: OnceCell::new(),
        }
    }

    /// The files that can add to a type although nothing imports them. For this all texts are read.
    fn speaking(&self) -> Result<&[Speaking], Refusal> {
        if let Some(speaking) = self.speaking.get() {
            return Ok(speaking);
        }
        let speaking = graph::speaking(self.context)?;
        Ok(self.speaking.get_or_init(|| speaking))
    }

    /// Who imports whom. Only few questions need it.
    fn graph(&self) -> Result<&Graph<'q>, Refusal> {
        if let Some(graph) = self.graph.get() {
            return Ok(graph);
        }
        let scanned = graph::scan(self.context, None)?;
        let new = || Graph::new(self.context, self.disk, self.own, self.configs, scanned);
        Ok(self.graph.get_or_init(new))
    }

    fn all(&self, compiler: &mut Compiler<'_>, places: &[Place]) -> Result<Vec<Said>, Failure> {
        let mut said: Vec<_> = places.iter().map(|_| Said::default()).collect();
        let mut left = Vec::new();
        for (number, place) in places.iter().enumerate() {
            match self.asked(number, place) {
                Ok(asked) => left.push(asked),
                Err(doubt) => said[number].open = Some(doubt),
            }
        }
        let mut whole = Vec::new();
        while !left.is_empty() {
            let rest = left.split_off(left.len().min(TOGETHER));
            for level in [Level::Files, Level::Library, Level::Browser] {
                left = self.narrowly(compiler, level, left, &mut said, &mut whole)?;
            }
            left = rest;
        }
        if !whole.is_empty() {
            self.wholly(compiler, whole, &mut said)?;
        }
        for one in &mut said {
            one.declared.sort();
            one.declared.dedup();
        }
        Ok(said)
    }

    fn asked(&self, number: usize, place: &Place) -> Result<Asked<'q>, Doubt> {
        let text = self.context.read(&place.path);
        let text = text.map_err(|unread| Doubt::new(Why::Unread, unread.message))?;
        let name = name_at(&text, place.at);
        let (Some(name), Some(at)) = (name, text.offset(place.at)) else {
            return Err(Doubt::new(Why::NoName, "no name stands here"));
        };
        let config = self.configs.of(&place.path);
        Ok(Asked {
            number,
            file: place.path.clone(),
            at: text.to_utf16(at),
            end: text.to_utf16(name.end),
            project: Project {
                files: [place.path.clone()].into(),
                options: self.ways.options(config.as_deref()),
                config,
                ..Project::default()
            },
            walk: Walk::new(self.ways),
        })
    }

    /// Answers places by what they need themselves. Those that need more than this level has come back, and those
    /// for which only everything helps go to `whole`.
    fn narrowly(
        &self,
        compiler: &mut Compiler<'_>,
        level: Level,
        mut open: Vec<Asked<'q>>,
        said: &mut [Said],
        whole: &mut Vec<Asked<'q>>,
    ) -> Result<Vec<Asked<'q>>, Failure> {
        let mut next = Vec::new();
        for one in &mut open {
            one.walk = Walk::new(self.ways);
        }
        for round in 1.. {
            if open.is_empty() {
                break;
            }
            let mut projects: Vec<Project> = Vec::new();
            for one in &mut open {
                one.project.guests = self.ways.guests(&one.project, Followed::default());
                if !projects.contains(&one.project) {
                    projects.push(one.project.clone());
                }
            }
            compiler.load(level, projects)?;
            let mut again = Vec::new();
            for mut one in open {
                let mut programs = compiler.programs().iter();
                let program = programs.find(|program| *program.project() == one.project);
                let checker = Checker::new(compiler, program.expect("it was loaded"));
                match self.look(checker, level, &mut one)? {
                    Step::Done(answer) => said[one.number] = answer,
                    Step::Again if round < MOST_ROUNDS => again.push(one),
                    Step::Next => next.push(one),
                    Step::Again | Step::Whole => whole.push(one),
                }
            }
            open = again;
        }
        Ok(next)
    }

    fn look(&self, checker: Checker, level: Level, one: &mut Asked<'q>) -> Result<Step, Refusal> {
        let file = match checker.find(|| checker.file(&one.file))? {
            Ok(file) => file,
            Err(why) => return Ok(Step::Done(Said::unknown(Why::Undecided, why))),
        };
        let name = one.name(&file.tree);
        if name.is_missing() {
            return Ok(Step::Done(self.nameless(checker, &file, one)?));
        }
        if let Some(found) = self.other_file(&one.file, name) {
            return Ok(Step::Done(Said {
                declared: vec![found],
                ..Said::default()
            }));
        }
        let place = Handle::new(&file, name);
        one.walk.go(checker, slice::from_ref(&place))?;
        let behind = one.walk.behind(&place);
        let lead = Lead {
            checker,
            file: &file,
            name,
            walk: &one.walk,
            unseens: &Unseens::default(),
        };
        // For a name that is imported it does not matter which types there are.
        let is_plain = matches!(Role::of(name), Role::Name | Role::Value | Role::Told(_));
        let found = checker.find(|| self.say(lead, &behind, false))?;
        if let Ok(Some(said)) = found {
            // Nobody expects this key of an object, or knows the type of what stands in front of the name.
            let is_free = match &said.open {
                Some(doubt) => doubt.why == Why::Untyped,
                None => {
                    let itself = checker.find(|| self.places(checker).of(&place))?;
                    itself.is_ok_and(|itself| said.declared == [itself])
                }
            };
            if self.ways.extend(&mut one.project, said.added_to.iter()) {
                one.walk = Walk::new(self.ways);
                return Ok(Step::Again);
            }
            let names = self.added_as(&said.growing)?;
            if let Some(step) = self.grown(one, &names, true)? {
                return Ok(step);
            }
            if !is_plain && (is_free || one.walk.takes_all()) {
                let names = one.walk.declares().map(str::to_owned).collect();
                if let Some(step) = self.grown(one, &names, false)? {
                    return Ok(step);
                }
            }
            return Ok(match said.needs_order || !said.modules.is_empty() {
                true => Step::Whole,
                false => Step::Done(said),
            });
        }
        let with_packages = is_plain || level > Level::Files;
        let is_small = |one: &Asked| {
            let Project {
                others, outside, ..
            } = &one.project;
            one.walk.is_whole() && others.len() + outside.len() <= MOST_FILES
        };
        if is_small(one) && one.walk.extend(&mut one.project, with_packages) && is_small(one) {
            return Ok(Step::Again);
        }
        let can_help = match level {
            Level::Files => checker.find(|| helps(lead, &behind, with_packages))?,
            Level::Library => {
                let config = one.project.config.as_deref();
                let has_browser = |config: &str| self.configs.read(config).has_browser();
                match config.is_none_or(has_browser) {
                    true => checker.find(|| browser_helps(lead, &behind))?,
                    false => Ok(false),
                }
            }
            _ => Ok(false),
        };
        if !is_small(one) || !can_help.unwrap_or(false) {
            // The whole project needs the graph, too, and with that no file has to be read once more.
            self.graph()?;
            let grown = match is_plain {
                true => None,
                false => {
                    let names = one.walk.declares().map(str::to_owned).collect();
                    self.grown(one, &names, false)?
                }
            };
            return Ok(grown.unwrap_or(Step::Whole));
        }
        one.walk.extend(&mut one.project, true);
        Ok(Step::Next)
    }

    /// All names by which other files can add to these declarations. With `export { Inner as Outer } from "./inner"` in
    /// the shop `declare module "./shop" { interface Outer { … } }` adds to `Inner`. Whether it does is for the
    /// compiler to say.
    fn added_as(&self, growing: &BTreeSet<(String, String)>) -> Result<BTreeSet<String>, Refusal> {
        let own = growing.iter().map(|(name, _)| name.clone());
        let mut names: BTreeSet<_> = own.collect();
        if names.is_empty() {
            return Ok(names);
        }
        let mut all: BTreeMap<_, Vec<_>> = BTreeMap::new();
        if let Some(graph) = self.graph.get() {
            for (name, file) in graph.declaring() {
                all.entry(file).or_default().push(name);
            }
        } else {
            for (file, names) in self.speaking()? {
                let names = names.iter().map(String::as_str);
                all.entry(file).or_default().extend(names);
            }
        }
        for (file, declared) in all {
            let (full, text) = (self.disk.full(file), self.texts.text(file));
            let modules: Vec<_> = modules_in(text.as_str()).collect();
            for name in declared {
                if names.contains(name) {
                    continue;
                }
                let mut imports = modules.iter().map(|path| Import::new(&full, path, name));
                let leads = imports.any(|import| {
                    let is_home = |(_, home): &(String, String)| {
                        self.ways.follow(&import).files.contains(home)
                    };
                    !self.ways.is_elsewhere(&import) && growing.iter().any(is_home)
                });
                if leads {
                    names.insert(name.to_owned());
                }
            }
        }
        Ok(names)
    }

    /// What to do when files of the same project declare more under these names. Nothing has to import them.
    fn grown(
        &self,
        one: &mut Asked<'q>,
        names: &BTreeSet<String>,
        in_any: bool,
    ) -> Result<Option<Step>, Refusal> {
        let adding = self.adding(one, names, in_any)?;
        if adding.is_empty() {
            return Ok(None);
        }
        if adding.len() > MOST_FILES {
            return Ok(Some(Step::Whole));
        }
        for (file, names) in adding {
            let names = names.iter().map(String::as_str);
            self.ways.grow(&mut one.project, file, names);
        }
        // With them it can lead elsewhere, so everything is looked at again.
        one.walk = Walk::new(self.ways);
        Ok(Some(Step::Again))
    }

    /// The files of the same project that declare more under these names, and that are not loaded yet. No config lists
    /// some files: only what others import brings them into a project, and that can be several. `in_any`: what one of
    /// these has counts, too. For a type that would mix what holds in two of them, but a declaration is one in each.
    fn adding(
        &self,
        one: &Asked,
        names: &BTreeSet<String>,
        in_any: bool,
    ) -> Result<BTreeMap<&ProjectPath, BTreeSet<String>>, Refusal> {
        let mut adding: BTreeMap<_, BTreeSet<_>> = BTreeMap::new();
        let mut add = |file, name: &str| {
            let names = adding.entry(file).or_default();
            names.insert(name.to_owned());
        };
        if let Some(graph) = self.graph.get() {
            for name in names {
                let files = graph.adding_to(name).iter();
                files.for_each(|file| add(file, name));
            }
        } else if !names.is_empty() {
            for (file, declared) in self.speaking()? {
                let more = declared.iter().filter(|name| names.contains(*name));
                more.for_each(|name| add(file, name));
            }
        }
        let Project {
            files,
            others,
            config,
            ..
        } = &one.project;
        adding.retain(|file, _| !files.contains(file) && !others.contains(file));
        let is_listed = |file: &ProjectPath| match config {
            Some(config) => self.configs.contains(config, &self.disk.full(file)),
            None => self.configs.of(file).is_none(),
        };
        if !adding.keys().all(|file| is_listed(file)) {
            let graph = self.graph()?;
            let mut around = vec![graph.around(&one.file)?];
            let is_own = |config: &str| self.configs.contains(config, &self.disk.full(&one.file));
            if in_any && !config.as_deref().is_some_and(is_own) {
                let files = slice::from_ref(&one.file);
                let leading = graph.loading(files.iter().cloned())?;
                for config in graph.projects(files, &leading)? {
                    around.push(graph.around_in(Some(&config), &one.file)?);
                }
            }
            let holds = |file: &ProjectPath| around.iter().any(|one| one.speaking.contains(file));
            adding.retain(|file, _| is_listed(file) || holds(file));
        }
        Ok(adding)
    }

    /// Those of these declarations that can have more parts, as with
    /// `declare module "./cart" { interface Cart { … } }`: the names by which other files can add some, and what the
    /// parts that stand in such a module add to. One that its module keeps for itself has no more.
    fn growing(&self, checker: Checker, declared: &[Handle], said: &mut Said) -> Reply<()> {
        for one in declared.iter().filter(|one| GROWING.contains(&one.kind())) {
            let file = checker.file_by(one.file())?;
            let node = file.node(one);
            let name = node.child(Part::Name);
            if !name.is_word() {
                continue;
            }
            if self.is_passed_on(&file, name) {
                let name = name.text().into_owned();
                said.growing.insert((name, checker.full(&file)));
            }
            // `declare module "./shop" { namespace Shop { namespace Tags { … } } }` adds to the `Shop` of that module.
            let mut outer = name;
            for above in node.above().filter(|_| file.tree.is_module()) {
                let module = above.child(Part::Name);
                if above.kind() == Kind::MODULE_DECLARATION && module.is_quoted() {
                    let import = Import::new(&checker.full(&file), &module.text(), &outer.text());
                    said.added_to.push(import);
                } else if above.kind() == Kind::MODULE_DECLARATION {
                    outer = module;
                }
            }
        }
        Ok(())
    }

    /// Can others get what has its name here? That of a package can always be.
    fn is_passed_on(&self, file: &File, name: Node) -> bool {
        let Some(path) = &file.path else {
            return true;
        };
        let text = self.texts.text(path);
        let source = Source {
            path,
            text: &text,
            tree: &file.tree,
            statements: &self.texts.statements(path),
        };
        let asked = source.asked(text.position(text.from_utf16(name.word().start)));
        let own = [Reach::File, Reach::Renamed];
        asked.is_ok_and(|asked| asked.subjects.iter().any(|one| !own.contains(&one.reach)))
    }

    /// `import "./cart.css"` names a file that is no module for the compiler, `./cart.svg?url` one for a bundler.
    fn other_file(&self, file: &ProjectPath, name: Node) -> Option<Declaration> {
        let written = name.text();
        if !is_import_path(name) || !written.starts_with('.') {
            return None;
        }
        let bare = written.split('?').next()?;
        let full = join(folder(&self.disk.full(file))?, bare);
        let path = self.disk.inside(&full)?;
        let is_module = Language::of(&path) == Some(Language::TypeScript) && bare == written;
        let described = path.extension().map(|ending| {
            let stem = &full[..full.len() - ending.len()];
            [format!("{full}.d.ts"), format!("{stem}d.{ending}.ts")]
        });
        let mut described = described.iter().flatten();
        if is_module || !self.disk.is_file(&full) || described.any(|path| self.disk.is_file(path)) {
            return None;
        }
        let spelled = self.context.root().locate(path.as_str());
        Some(Declaration {
            path: Location::Project(spelled.unwrap_or(path)),
            at: Position::START,
        })
    }

    /// What stands at a place without a name.
    fn nameless(&self, checker: Checker, file: &File, one: &Asked) -> Result<Said, Refusal> {
        let around = file.tree.around(one.at);
        if around.kind() == Kind::CONSTRUCTOR {
            let places = self.places(checker);
            let found = checker.find(|| places.of(&Handle::new(file, around)))?;
            let word = one.at..=one.end;
            let text = checker.text(&one.file);
            if let Ok(found) = found
                && let Some(begin) = text.offset(found.at)
                && word.contains(&text.to_utf16(begin))
            {
                return Ok(Said {
                    declared: vec![found],
                    ..Said::default()
                });
            }
        }
        Ok(Said::unknown(Why::NoName, NO_NAME))
    }

    fn places<'l>(&'l self, checker: Checker<'l>) -> Places<'l> {
        Places {
            context: self.context,
            ways: self.ways,
            checker,
        }
    }

    /// What can be said about a name by what is loaded. Nothing as long as more files can change it.
    /// `is_last`: there are no more.
    fn say(&self, lead: Lead, behind: &Behind, is_last: bool) -> Reply<Option<Said>> {
        let places = self.places(lead.checker);
        let mut said = Said::default();
        let mut way: BTreeSet<_> = lead.walk.places().cloned().collect();
        for mut meaning in lead.meanings()? {
            let is_found = !meaning.declared.is_empty();
            let is_enough = match is_found {
                true => self.is_certain(lead, &mut meaning, behind, is_last)?,
                false => self.is_lost(lead, &mut meaning, behind, is_last)?,
            };
            if !is_enough && !is_last {
                return Ok(None);
            }
            let doubt = meaning.doubt.take();
            let doubt = doubt.map(|doubt| self.explained(doubt, lead, behind));
            let is_declared = |one: &Handle| meaning.declared.contains(one);
            let has_declared = |member: &Shared| member.both.iter().any(is_declared);
            let ordered = behind.ordered().filter(|one| one.counts(has_declared));
            let ordered: Vec<_> = ordered.collect();
            let mut files = ordered.iter().flat_map(|one| &one.both).map(Handle::file);
            said.needs_order |= files.any(|file| lead.checker.path(file).is_some());
            let doubt = doubt.or(add_others(lead, &mut meaning, &ordered)?);
            said.open = said.open.or(doubt);
            let declared = match self.for_uses {
                true => one_of_each(lead.checker, &meaning.declared)?,
                false => {
                    self.growing(lead.checker, &meaning.declared, &mut said)?;
                    meaning.declared.iter().collect()
                }
            };
            for one in declared {
                said.declared.push(places.of(one)?);
            }
            let is_new = match &meaning.instead {
                Instead::Variable => !is_found,
                _ => meaning.is_new,
            };
            if self.for_uses && is_new && !lead.is_import()? {
                said.declared.push(places.of_name(lead.file, lead.name)?);
            }
            match &meaning.instead {
                Instead::Itself if !is_found => {
                    said.declared.push(places.of_name(lead.file, lead.name)?);
                }
                Instead::Import(lines) if !is_found => {
                    for line in lines {
                        said.declared.push(places.of(line)?);
                    }
                }
                _ => {}
            }
            way.extend(meaning.declared);
        }
        said.modules = modules(lead, &Vec::from_iter(way))?;
        if is_last && said.open.is_some() {
            // A package that comes in with another one can say what a missing import means.
            said.modules.append(&mut self.gone(behind));
        }
        Ok(Some(said))
    }

    /// Nothing declares the name. Does that stay so when more is loaded? Says why it is so, when that is not clear.
    fn is_lost(
        &self,
        lead: Lead,
        meaning: &mut Meaning,
        behind: &Behind,
        is_last: bool,
    ) -> Reply<bool> {
        let is_key = matches!(meaning.instead, Instead::Itself | Instead::Variable);
        if is_key && behind.is_free {
            return Ok(true);
        }
        let own = lead.name.text();
        let is_unsaid = meaning.doubt.is_some();
        let follows = |lack: &Lack| match lack {
            Lack::Property(name) | Lack::Absent(name) => *name == own,
            lack => is_unsaid && *lack == Lack::Unknown,
        };
        let is_all_there = behind.has_library(lead.checker)
            && !behind.is_conditional
            && behind.lacks().all(follows);
        let is_known = is_last || self.is_absent(lead.file, behind);
        if !is_known && !is_all_there && behind.lacks().next().is_some() {
            return Ok(false);
        }
        if meaning.doubt.is_none() {
            meaning.doubt = lead.doubt(&meaning.instead)?;
        }
        let is_final = match &meaning.doubt {
            Some(doubt) => doubt.is_none() || is_all_there && doubt.is_final,
            None => is_all_there && !(lead.can_grow(behind)? && self.is_added(lead)),
        };
        Ok(is_known || is_final)
    }

    /// Can a file that is not loaded declare this name in a type of another one? For that it needs
    /// `declare global` or `declare module "./cart"`, or it is no module.
    fn is_added(&self, lead: Lead) -> bool {
        let name = lead.name.text();
        let word = Word::new(&name, Language::TypeScript);
        let Project { files, others, .. } = lead.checker.project();
        // When nobody can read these texts the question is over, and whoever checks that next says so.
        let speaking = self.speaking().unwrap_or_default().iter();
        let mut absent = speaking
            .map(|(file, _)| file)
            .filter(|file| !files.contains(file) && !others.contains(file));
        absent.any(|file| {
            let text = self.context.read(file);
            text.is_ok_and(|text| word.is_in(text.as_str()))
        })
    }

    /// Does what is found here stay when more is loaded? Says why there can be more.
    fn is_certain(
        &self,
        lead: Lead,
        meaning: &mut Meaning,
        behind: &Behind,
        is_last: bool,
    ) -> Reply<bool> {
        if behind.is_chosen {
            meaning.doubt = Some(chosen(lead, behind));
        }
        let is_unseen =
            |unseen: Unseen| !unseen.is_mild() || behind.has_more(lead.checker, is_last);
        if meaning.unseen.is_some_and(is_unseen) {
            meaning.doubt = Some(Doubt::new(Why::Missing, UNSEEN));
            // Without the package the whole project does not know more.
            return Ok(self.is_absent(lead.file, behind));
        }
        let has_gap = behind.lacks().any(Lack::is_gap);
        if meaning.doubt.is_some() || !behind.is_certain() || meaning.is_mixed && has_gap {
            return Ok(false);
        }
        for one in &meaning.declared {
            if lead.checker.is_small_library(one.file()) || holds_for_everyone(lead.checker, one)? {
                return Ok(false);
            }
        }
        // `[name: string]: number` is only for names that nobody declares.
        let mut declared = meaning.declared.iter();
        let is_any = meaning.is_any || declared.any(|one| one.kind() == Kind::INDEX_SIGNATURE);
        let is_number = lead.name.kind() == Kind::NUMERIC_LITERAL;
        if !is_any || is_number {
            return Ok(true);
        }
        Ok(behind.is_undeclared() && !(lead.can_grow(behind)? && self.is_added(lead)))
    }

    /// A doubt with what is missing on the way.
    fn explained(&self, mut doubt: Doubt, lead: Lead, behind: &Behind) -> Doubt {
        let Some(missing) = behind.missing().filter(|_| !doubt.is_none()) else {
            return doubt;
        };
        doubt.why = Why::Missing;
        if !doubt.message.contains(&format!("`{missing}`")) {
            write!(doubt.message, "; nobody finds `{missing}`").expect("a text takes it");
        }
        let is_near = missing.starts_with('.') && !behind.lacks().any(is_package);
        if !is_near && !self.has_packages(lead.file) {
            doubt.message += "; there is no `node_modules` here";
        }
        doubt
    }

    fn has_packages(&self, file: &File) -> bool {
        let path = file.path.as_ref();
        path.is_some_and(|path| self.disk.has_packages(&self.disk.full(path)))
    }

    /// Are packages and files that are not there all that is missing, and does no file say what they have? Then
    /// without a `node_modules` the whole project does not know more.
    fn is_absent(&self, file: &File, behind: &Behind) -> bool {
        let is_gone = |lack: &Lack| match lack {
            Lack::Property(_) | Lack::Absent(_) | Lack::Package(_) => true,
            Lack::File(import) => !self.ways.follow(import).lost.is_empty(),
            _ => false,
        };
        if !behind.lacks().all(is_gone) {
            return false;
        }
        let gone = self.gone(behind);
        let is_described = |spec: &String| {
            let mut described = self.described().iter();
            described.any(|name| fits(name, spec))
        };
        !gone.is_empty() && !self.has_packages(file) && !gone.iter().any(is_described)
    }

    /// The import paths that are missing on the way.
    fn gone(&self, behind: &Behind) -> BTreeSet<String> {
        let mut gone = BTreeSet::new();
        for lack in behind.lacks() {
            match lack {
                Lack::Package(import) => drop(gone.insert(import.path.clone())),
                Lack::File(import) => {
                    let way = self.ways.follow(import);
                    let lost = way.lost.iter().chain(&way.foreign);
                    gone.extend(lost.map(|import| import.path.clone()));
                }
                _ => {}
            }
        }
        gone
    }

    /// The import paths of which the declarations of the repository say what they mean, see [`described`].
    fn described(&self) -> &[String] {
        self.described.get_or_init(|| {
            let files = self.disk.files().iter();
            let files = files.filter(|file| has_only_declarations(file.as_str()));
            let texts = files.filter_map(|file| Some((file, self.context.read(file).ok()?)));
            let all = texts.flat_map(|(file, text)| described(file.as_str(), text.as_str()));
            all.collect()
        })
    }

    /// The files with which those of packages come into a project that say what one of these import paths means.
    fn describing<'g>(
        &self,
        graph: &'g Graph,
        config: Option<&str>,
        files: &BTreeSet<ProjectPath>,
        modules: &BTreeSet<String>,
    ) -> Result<BTreeSet<&'g ProjectPath>, Refusal> {
        if modules.is_empty() {
            return Ok(BTreeSet::new());
        }
        let config = config.map(|config| self.configs.read(config));
        let counts = |path: &String| modules.iter().any(|module| can_count(path, module));
        let is_wanted = |part: &graph::Part| part.describes.iter().any(counts);
        Tour::new(self.context, self.disk, self.ways, config).first(graph, files, is_wanted)
    }

    /// Answers places with everything that their project has, and what holds for everyone there.
    fn wholly(
        &self,
        compiler: &mut Compiler<'_>,
        left: Vec<Asked<'q>>,
        said: &mut [Said],
    ) -> Result<(), Failure> {
        let graph = self.graph()?;
        compiler.know(self.disk.files());
        self.ways.add_paths(graph.own_paths());
        self.ways.add_built(graph.built());
        let mut groups: BTreeMap<_, Vec<Asked>> = BTreeMap::new();
        for one in left {
            let group = (one.project.config.clone(), graph.around(&one.file)?);
            groups.entry(group).or_default().push(one);
        }
        for ((config, ambient), mut open) in groups {
            // What a place needs is not always imported: `declare module "./cart"` does not load that file.
            let needed = open.iter().flat_map(|one| &one.project.others);
            let outside = open.iter().flat_map(|one| &one.project.outside);
            let mut project = Project {
                files: open.iter().map(|one| one.file.clone()).collect(),
                others: ambient.files.iter().chain(needed).cloned().collect(),
                outside: outside.cloned().collect(),
                options: self.ways.options(config.as_deref()),
                packages: packages::speaking(self.disk, self.configs, graph, config.as_deref()),
                config,
                ..Project::default()
            };
            let mut known = BTreeSet::new();
            loop {
                let Project { files, others, .. } = &project;
                let followed = graph.guests(None, files)?;
                project.order = graph.arrange(None, files, others, true)?;
                project.guests = self.ways.guests(&project, followed);
                compiler.load(Level::Everything, vec![project.clone()])?;
                let checker = Checker::new(compiler, &compiler.programs()[0]);
                let mut modules = BTreeSet::new();
                for one in &mut open {
                    said[one.number] = self.look_wholly(checker, one)?;
                    modules.append(&mut said[one.number].modules);
                }
                modules.retain(|module| known.insert(module.clone()));
                let config = project.config.as_deref();
                let mut new = Vec::new();
                for file in self.describing(graph, config, &project.files, &modules)? {
                    if checker.find(|| checker.has_own(file))? != Ok(true) {
                        new.push(file.clone());
                    }
                }
                if new.is_empty() {
                    break;
                }
                // With it the package comes at its turn.
                project.others.extend(new);
            }
        }
        Ok(())
    }

    fn look_wholly(&self, checker: Checker, one: &mut Asked<'q>) -> Result<Said, Refusal> {
        let file = match checker.find(|| checker.file(&one.file))? {
            Ok(file) => file,
            Err(why) => return Ok(Said::unknown(Why::Undecided, why)),
        };
        let name = one.name(&file.tree);
        let place = Handle::new(&file, name);
        one.walk = Walk::new(self.ways);
        one.walk.go(checker, slice::from_ref(&place))?;
        let behind = one.walk.behind(&place);
        let lead = Lead {
            checker,
            file: &file,
            name,
            walk: &one.walk,
            unseens: &Unseens::default(),
        };
        let found = checker.find(|| self.say(lead, &behind, true))?;
        Ok(match found {
            Ok(said) => said.unwrap_or_default(),
            Err(why) => Said::unknown(Why::Undecided, why),
        })
    }
}

/// One declaration of each symbol, in the repository when there is one. Forms of a function are one symbol, and so is an
/// interface to which other files add something.
fn one_of_each<'d>(checker: Checker, declared: &'d [Handle]) -> Reply<Vec<&'d Handle>> {
    let mut left: Vec<_> = declared.iter().collect();
    left.sort_by_key(|one| checker.path(one.file()).is_none());
    let mut found = Vec::new();
    while !left.is_empty() {
        let first = left.remove(0);
        if !left.is_empty() {
            let file = checker.file_by(first.file())?;
            let name = file.node(first).child(Part::Name);
            let symbol = match name.is_missing() {
                true => None,
                false => checker.symbol_at(&file, name.end() - 1)?,
            };
            let others = symbol.map_or(Vec::new(), |symbol| symbol.declarations);
            left.retain(|one| !others.contains(one));
        }
        found.push(first);
    }
    Ok(found)
}

/// The import paths of which files of the repository say at these places what they mean. `places`: in their order.
fn modules(lead: Lead, places: &[Handle]) -> Reply<BTreeSet<String>> {
    let mut modules = BTreeSet::new();
    for places in places.chunk_by(|one, other| one.file() == other.file()) {
        let key = places[0].file();
        if lead.checker.path(key).is_none() {
            continue;
        }
        let file = lead.checker.file_by(key)?;
        // A module only adds to what there is already.
        if file.tree.is_module() {
            continue;
        }
        let is_here = file.key == lead.file.key;
        for place in places {
            let node = file.node(place);
            let module = match node.is_named_module() {
                true => Some(node),
                false => node.named_module(),
            };
            // What stands in the same one counts in any order.
            let is_around = |module: &Node| {
                is_here && (module.begin()..module.end()).contains(&lead.name.begin())
            };
            let module = module.filter(|module| !is_around(module));
            modules.extend(module.map(|module| module.child(Part::Name).text().into_owned()));
        }
    }
    Ok(modules)
}

/// Can the real library help, or a package?
fn helps(lead: Lead, behind: &Behind, has_packages: bool) -> Reply<bool> {
    let helps = |lack: &Lack| match lack {
        Lack::Package(_) => !has_packages,
        Lack::Plain(_) | Lack::StandIn(_) | Lack::Tag(_) => true,
        Lack::Property(_) | Lack::Absent(_) => true,
        lack => is_in_library(lack),
    };
    // Or does the name lead nowhere, although nothing seems to be missing?
    let lacks_nothing = behind.lacks().next().is_none();
    let is_nowhere = |meaning: &Meaning| meaning.declared.is_empty() || meaning.unseen.is_some();
    let is_lost = |meaning: &Meaning| lacks_nothing && is_nowhere(meaning);
    Ok(behind.lacks().any(helps) || lead.meanings()?.iter().any(is_lost) || stands_in(lead)?)
}

/// Can the browser's part of the library help? Then it has to have all that is missing.
fn browser_helps(lead: Lead, behind: &Behind) -> Reply<bool> {
    let gaps: Vec<_> = behind.lacks().filter(|lack| lack.is_gap()).collect();
    // `document.title`: the small library has only an empty `Document`.
    let mut files = behind.files();
    let is_empty = files.any(|file| lead.checker.is_small_library(file));
    let helps = |lack: &Lack| is_in_library(lack) || is_empty && matches!(lack, Lack::Absent(_));
    Ok(gaps.iter().all(|lack| helps(lack)) && (!gaps.is_empty() || is_empty || stands_in(lead)?))
}

/// Does the name lead to something of the small library, for which there is a real one?
fn stands_in(lead: Lead) -> Reply<bool> {
    let meanings = lead.meanings()?;
    let mut declared = meanings.iter().flat_map(|meaning| &meaning.declared);
    Ok(declared.any(|one| lead.checker.is_small_library(one.file())))
}

/// Is it a name that the library of the language or of the browser has?
fn is_in_library(lack: &Lack) -> bool {
    matches!(lack, Lack::Global(name) | Lack::Plain(name) if pinned::in_library(name))
}

fn is_package(lack: &Lack) -> bool {
    matches!(lack, Lack::Package(_))
}

/// The compiler had a choice that something missing decides.
fn chosen(lead: Lead, behind: &Behind) -> Doubt {
    let missing = behind.missing();
    let missing = missing.map_or("something".to_owned(), |name| format!("`{name}`"));
    let name = lead.name.text();
    let message = format!("{missing} decides what `{name}` means here, and nobody finds it");
    Doubt::new(Why::Missing, message)
}

/// Adds what the compiler can find instead when it reads the files in another order. Those of the repository have the
/// right one here, but for a file of a package nobody knows it.
fn add_others(lead: Lead, meaning: &mut Meaning, ordered: &[&Ordered]) -> Reply<Option<Doubt>> {
    let is_own = |one: &Handle| lead.checker.path(one.file()).is_some();
    let (mut pairs, mut is_open) = (Vec::new(), false);
    for one in ordered {
        let is_unsure = can_change_places(lead.checker, &one.both)?;
        is_open |= is_unsure;
        if is_unsure || !one.both.iter().any(is_own) {
            for Shared { both, .. } in one.members() {
                let [one, other] = both;
                pairs.extend([(one, other), (other, one)]);
            }
        }
    }
    let is_known = |one: &Handle| meaning.declared.contains(one);
    let others = pairs.into_iter();
    let others = others.filter(|(one, other)| is_known(one) && !is_known(other));
    // Of those in one file it can only be the first.
    let mut first = BTreeMap::new();
    for (_, other) in others {
        let first = first.entry(other.file()).or_insert(other);
        if other < *first {
            *first = other;
        }
    }
    if first.is_empty() && !is_open {
        return Ok(None);
    }
    meaning.declared.extend(first.into_values().cloned());
    Ok(Some(Doubt::new(Why::Undecided, MOVED)))
}

#[cfg(test)]
mod tests;
