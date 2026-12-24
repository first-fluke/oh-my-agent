//! Where names are declared.
//!
//! A place says a lot about itself: a name that is declared in its file needs nothing else, and an import only
//! the files that hand it on. What a member or a key means depends on types, and the walk knows which files
//! decide these, see `walk.rs`. So each place gets a small project of its own, first with the small library, then
//! with the real one and with the packages on the way, then also with what browsers have. Only for what is open
//! after that the whole project is loaded.
//!
//! What a small project says counts when nothing that is missing can change it. One thing it does not show:
//! other files can add to a type, with `declare module "./cart"` for example. They are looked for when that can
//! change the answer: a key stands only for itself, or an index signature allows the name, see
//! [`Search::is_added`]. When the place has a declaration without them, more of the same name are not looked for.
//!
//! Nothing declares a name that only a mapped type makes. The answer is the text or the key that it comes from, see
//! `made.rs`.

mod leads;
mod made;
mod place;

use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write;
use std::rc::Rc;
use std::slice;

use oma_code_core::{
    Answer, Context, Declaration, Found, Language, Location, Open, Place, Position, ProjectPath,
    Refusal, Why, name_at,
};

use crate::api::{Failure, Talk};
use crate::config::Configs;
use crate::disk::{Disk, folder, join};
use crate::graph::{
    self, Graph, described, fits, has_only_declarations, is_script, speaks_for_everyone,
};
use crate::names::Texts;
use crate::own::Own;
use crate::packages;
use crate::parts;
use crate::pinned::{self, Kind};
use crate::program::{Checker, Compiler, File, Handle, Level, Project, Reply};
use crate::role::{Role, is_import_path};
use crate::tree::{Node, Tree};
use crate::walk::{Behind, Lack, Walk};
use crate::ways::Ways;
use leads::{Doubt, Instead, Lead, Meaning, NO_NAME};
use place::Places;

/// So many places are looked at together. Each has a project of its own, and these take memory.
const TOGETHER: usize = 64;

/// When a place needs more than this, the whole project is not much more, and says all.
const MOST_ROUNDS: usize = 14;
const MOST_FILES: usize = 60;

/// # Errors
/// The question is over.
pub fn definition(context: &Context, places: &[Place]) -> Answer<Vec<Vec<Declaration>>> {
    let (disk, texts) = (Disk::new(context), Texts::new(context));
    let mut compiler = Compiler::start(context, &disk, Talk::InTurn)?;
    let own = Own::new(&disk);
    let configs = Configs::new(&disk, &own, compiler.is_exact());
    let ways = Ways::new(&disk, &own, &configs, &texts);
    let search = Search::new(context, &disk, &own, &configs, &ways);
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
        all.push(said.declared);
    }
    Ok(Found::new(all, open))
}

/// What is known about one place.
#[derive(Debug, Default)]
struct Said {
    declared: Vec<Declaration>,
    open: Option<Doubt>,
}

impl Said {
    fn unknown(why: Why, message: impl Into<String>) -> Self {
        Self {
            declared: Vec::new(),
            open: Some(Doubt::new(why, message)),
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
    described: OnceCell<Vec<String>>,
    /// See [`Search::is_added`].
    adding: RefCell<HashMap<String, Rc<[ProjectPath]>>>,
}

impl<'q> Search<'q> {
    fn new(
        context: &'q Context,
        disk: &'q Disk<'q>,
        own: &'q Own<'q>,
        configs: &'q Configs<'q>,
        ways: &'q Ways<'q>,
    ) -> Self {
        Self {
            context,
            disk,
            own,
            configs,
            ways,
            described: OnceCell::new(),
            adding: RefCell::default(),
        }
    }

    fn all(&self, compiler: &mut Compiler<'q>, places: &[Place]) -> Result<Vec<Said>, Failure> {
        let mut said: Vec<_> = places.iter().map(|_| Said::default()).collect();
        let mut left = Vec::new();
        for (number, place) in places.iter().enumerate() {
            match self.asked(number, place) {
                Ok(asked) => left.push(asked),
                Err(none) => said[number] = none,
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

    fn asked(&self, number: usize, place: &Place) -> Result<Asked<'q>, Said> {
        let text = self.context.read(&place.path);
        let text = text.map_err(|unread| Said::unknown(Why::Unread, unread.message))?;
        let name = name_at(&text, place.at);
        let (Some(name), Some(at)) = (name, text.offset(place.at)) else {
            return Err(Said::unknown(Why::NoName, "no name stands here"));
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
        compiler: &mut Compiler<'q>,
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
            for one in &open {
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
                open: None,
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
        };
        let found = checker.find(|| self.say(lead, &behind, false))?;
        if let Ok(Some(said)) = found {
            return Ok(Step::Done(said));
        }
        // For a name that is imported it does not matter which types there are.
        let is_plain = matches!(Role::of(name), Role::Name | Role::Value);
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
            return Ok(Step::Whole);
        }
        one.walk.extend(&mut one.project, true);
        Ok(Step::Next)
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
                    open: None,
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
        for mut meaning in lead.meanings()? {
            let is_found = !meaning.declared.is_empty();
            let is_enough = match is_found {
                true => self.is_certain(lead, &mut meaning, behind)?,
                false => self.is_lost(lead, &mut meaning, behind, is_last)?,
            };
            if !is_enough && !is_last {
                return Ok(None);
            }
            let doubt = meaning.doubt.take();
            let doubt = doubt.map(|doubt| self.explained(doubt, lead, behind));
            let doubt = doubt.or(add_alike(lead, &mut meaning, behind));
            said.open = said.open.or(doubt);
            for one in &meaning.declared {
                said.declared.push(places.of(one)?);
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
        // Where the small library knows no type, the compiler says `any`, and its `Window` has nothing.
        let mut files = behind.files();
        let is_all_there = lead.checker.has_library()
            && !files.any(|file| lead.checker.is_small_library(file))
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
        let known = self.adding.borrow().get(&*name).cloned();
        let files = known.unwrap_or_else(|| {
            // Without them the question is over, and whoever checks that next says so.
            let named = self.context.files_with(Language::TypeScript, &[&*name]);
            let named = named.map_or(Vec::new(), |named| parts(named).0);
            let files = named.into_iter().map(|(file, _)| file);
            let adds = |file: &ProjectPath| {
                let text = self.context.read(file);
                let speaks = |text: &str| speaks_for_everyone(file.as_str(), text);
                !is_script(file.as_str()) && text.is_ok_and(|text| speaks(text.as_str()))
            };
            let files: Rc<[_]> = files.filter(adds).collect();
            let mut adding = self.adding.borrow_mut();
            adding.insert(name.into_owned(), files.clone());
            files
        });
        let Project {
            files: asked,
            others,
            ..
        } = lead.checker.project();
        let mut files = files.iter();
        files.any(|file| !asked.contains(file) && !others.contains(file))
    }

    /// Does what is found here stay when more is loaded? Says why there can be more.
    fn is_certain(&self, lead: Lead, meaning: &mut Meaning, behind: &Behind) -> Reply<bool> {
        if behind.is_chosen {
            meaning.doubt = Some(chosen(lead, behind));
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
        let Some(missing) = missing(behind).filter(|_| !doubt.is_none()) else {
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
        let mut gone = BTreeSet::new();
        for lack in behind.lacks() {
            match lack {
                Lack::Property(_) | Lack::Absent(_) => {}
                Lack::Package(import) => drop(gone.insert(import.path.clone())),
                Lack::File(import) => {
                    let way = self.ways.follow(import);
                    if way.lost.is_empty() {
                        return false;
                    }
                    let lost = way.lost.iter().chain(&way.foreign);
                    gone.extend(lost.map(|import| import.path.clone()));
                }
                _ => return false,
            }
        }
        let is_described = |spec: &String| {
            let mut described = self.described().iter();
            described.any(|name| fits(name, spec))
        };
        !gone.is_empty() && !self.has_packages(file) && !gone.iter().any(is_described)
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

    /// Answers places with everything that their project has, and what holds for everyone there.
    fn wholly(
        &self,
        compiler: &mut Compiler<'q>,
        left: Vec<Asked<'q>>,
        said: &mut [Said],
    ) -> Result<(), Failure> {
        let scanned = graph::scan(self.context, None)?;
        compiler.know(self.disk.files());
        let graph = Graph::new(self.context, self.disk, self.own, self.configs, scanned);
        let paths = self.own.paths(&graph.own_paths());
        let mut groups: BTreeMap<Option<Rc<str>>, Vec<Asked>> = BTreeMap::new();
        for one in left {
            let config = one.project.config.clone();
            groups.entry(config).or_default().push(one);
        }
        for (config, mut open) in groups {
            let ambient = graph.ambient().iter();
            let ambient = ambient.filter(|file| self.configs.has(config.as_deref(), file));
            // What a place needs is not always imported: `declare module "./cart"` does not load that file.
            let needed = open.iter().flat_map(|one| &one.project.others);
            let outside = open.iter().flat_map(|one| &one.project.outside);
            let mut project = Project {
                files: open.iter().map(|one| one.file.clone()).collect(),
                others: ambient.chain(needed).cloned().collect(),
                outside: outside.cloned().collect(),
                options: self.configs.told(config.as_deref(), paths.clone()),
                config,
                ..Project::default()
            };
            let speaking =
                packages::speaking(self.disk, self.configs, &graph, project.config.as_deref());
            loop {
                let is_last = project.packages == speaking;
                compiler.load(Level::Everything, vec![project.clone()])?;
                let checker = Checker::new(compiler, &compiler.programs()[0]);
                let mut again = Vec::new();
                for mut one in open {
                    match self.look_wholly(checker, &mut one, is_last)? {
                        Some(answer) => said[one.number] = answer,
                        None => again.push(one),
                    }
                }
                if again.is_empty() {
                    break;
                }
                open = again;
                project.packages.clone_from(&speaking);
            }
        }
        Ok(())
    }

    fn look_wholly(
        &self,
        checker: Checker,
        one: &mut Asked<'q>,
        is_last: bool,
    ) -> Result<Option<Said>, Refusal> {
        let file = match checker.find(|| checker.file(&one.file))? {
            Ok(file) => file,
            Err(why) => return Ok(Some(Said::unknown(Why::Undecided, why))),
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
        };
        if !is_last {
            // The packages that speak for everyone can only add to what is found already.
            let meanings = checker.find(|| lead.meanings())?;
            let is_found = meanings.is_ok_and(|meanings| {
                let mut declared = meanings.iter().map(|meaning| &meaning.declared);
                declared.all(|declared| !declared.is_empty())
            });
            if !is_found || behind.is_chosen {
                return Ok(None);
            }
        }
        let found = checker.find(|| self.say(lead, &behind, true))?;
        Ok(Some(match found {
            Ok(said) => said.unwrap_or_default(),
            Err(why) => Said::unknown(Why::Undecided, why),
        }))
    }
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
    let is_lost = |meaning: &Meaning| lacks_nothing && meaning.declared.is_empty();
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

/// Can other files add to this declaration without a word about it? Those of an interface and of a namespace are
/// one when both hold for everyone.
fn holds_for_everyone(checker: Checker, declared: &Handle) -> Reply<bool> {
    if ![Kind::INTERFACE_DECLARATION, Kind::MODULE_DECLARATION].contains(&declared.kind()) {
        return Ok(false);
    }
    let file = checker.file_by(declared.file())?;
    let node = file.tree.node(declared.index());
    let mut above = node.above();
    let holder = above.find(|outer| outer.kind() != Kind::MODULE_BLOCK);
    let holder = holder.unwrap_or(node.missing());
    Ok(match holder.kind() {
        Kind::SOURCE_FILE => !file.tree.is_module(),
        Kind::MODULE_DECLARATION => holder.child(pinned::Part::Name).text() == "global",
        _ => false,
    })
}

fn is_package(lack: &Lack) -> bool {
    matches!(lack, Lack::Package(_))
}

/// Something that is still missing when everything is loaded.
fn missing<'b>(behind: &'b Behind) -> Option<&'b str> {
    let named = |lack: &'b Lack| match lack {
        Lack::File(import) | Lack::Package(import) => Some(import.path.as_str()),
        Lack::Global(name) | Lack::Tag(name) => Some(name.as_str()),
        _ => None,
    };
    let all = behind.lacks().filter_map(|lack| Some((lack, named(lack)?)));
    all.min().map(|(_, name)| name)
}

/// The compiler had a choice that something missing decides.
fn chosen(lead: Lead, behind: &Behind) -> Doubt {
    let missing = missing(behind).map_or("something".to_owned(), |name| format!("`{name}`"));
    let name = lead.name.text();
    let message = format!("{missing} decides what `{name}` means here, and nobody finds it");
    Doubt::new(Why::Missing, message)
}

/// Adds the declarations that the compiler can have taken for one of these, see [`Behind::alike`].
fn add_alike(lead: Lead, meaning: &mut Meaning, behind: &Behind) -> Option<Doubt> {
    let pairs = behind.alike();
    let pairs = pairs.flat_map(|[one, other]| [(one, other), (other, one)]);
    let is_known = |one: &Handle| meaning.declared.contains(one);
    let others = pairs.filter(|(one, other)| is_known(one) && !is_known(other));
    // Of those in one file it can only be the first.
    let mut first = BTreeMap::new();
    for (_, other) in others {
        let first = first.entry(other.file()).or_insert(other);
        if other.index() < first.index() {
            *first = other;
        }
    }
    if first.is_empty() {
        return None;
    }
    meaning.declared.extend(first.into_values().cloned());
    let message = format!(
        "two files declare `{}` in types that are alike, and the compiler names the one that it reads first",
        lead.name.text()
    );
    Some(Doubt::new(Why::Undecided, message))
}

#[cfg(test)]
mod tests;
