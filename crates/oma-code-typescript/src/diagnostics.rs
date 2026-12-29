//! What is wrong in some files, by the config of their project.
//!
//! The compiler gets a config that extends the real one and names only the files of the question. It reads what
//! they import by itself. What holds in the project without an import comes with them, see `everyone.rs`. Nothing
//! else in the project can change what is wrong in a file. In a large repository the first look takes only
//! declaration files alongside the imports. When a missing declaration can explain an error, a pass over the
//! other texts looks for scripts, declarations and imports of packages that make names available to everyone.
//!
//! There is one exception: about a file that should not be in the project the compiler complains only once, at the
//! first import of it. Which one that is depends on all files, so then the whole project is loaded, too.
//!
//! In a large project most of these files come only when the checker needs them, see `demand.rs`.
//!
//! When a name is missing then, a file deep in the packages can still declare it for everyone. Only for that
//! their texts are followed to the ends, and the compiler is asked once more with the files that have it.
//!
//! A file that no config above it lists can still have a project, see `projects.rs`. When it has none, nobody knows with
//! which settings somebody looks at it, see `guess.rs`.

mod demand;
mod everyone;
mod guess;
mod projects;

use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::mem::{self, replace};
use std::rc::Rc;
use std::sync::Arc;

use oma_code_core::{
    Answer, Checked, Context, Diagnostic, Found, Index, Language, Look, Next, Open, ProjectPath,
    Refusal, Severity, SourceText, Why,
};
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};
use serde_json::Value;

use crate::config::{Config, Configs, Options, Told};
use crate::defaults;
use crate::disk::{Disk, folder, inside, is_below, join, upward};
use crate::engine::{Each, Failure};
use crate::graph::{Part, has_only_declarations, is_script};
use crate::names::Texts;
use crate::own::Own;
use crate::program::{Compiler, Finding, Project};
use crate::trail::{Tools, Trail};
use crate::ways::Ways;

use everyone::Everyone;

/// `File '/shop/cart.ts' is not under 'rootDir'`
const NOT_UNDER_ROOT: u32 = 6059;

/// `File '/shop/cart.ts' is not listed within the file list of project`
const NOT_LISTED: u32 = 6307;

/// These are about a file that should not be in the project. The compiler says them once for each such file: at the
/// first import to which it comes.
const OUT_OF_PLACE: [u32; 2] = [NOT_UNDER_ROOT, NOT_LISTED];

/// These messages go on with the reasons why a file is there at all, and only the whole project knows them. The
/// first two are about names that differ in upper and lower case.
const EXPLAINED: [u32; 4] = [1149, 1261, NOT_UNDER_ROOT, NOT_LISTED];

/// From which size on a project is large.
#[derive(Debug, Clone, Copy)]
struct Large {
    /// So many files are in the repository. With fewer it costs less to read the project once than to risk asking the
    /// compiler twice.
    files: usize,
    /// When the question is about one file, a project with more files with code than this is large. With fewer the compiler has
    /// loaded all of them as soon as those that `demand.rs` needs.
    code: usize,
}

impl Large {
    /// The same when it is about so many files. Each needs other parts of a project, so a few of them need most of a small one.
    fn code_for(self, asked: usize) -> usize {
        self.code * asked.min(3)
    }
}

const LARGE: Large = Large {
    files: 1_000,
    code: 400,
};

/// So many files are remembered with what they import. Each needs about 500 bytes, and those of a question can lie in many projects,
/// which all have the same files.
const MOST_KNOWN: usize = 60_000;

/// When no config above a file has it, so many others are asked at most.
const MOST: usize = 4;

/// # Errors
/// The question is over.
pub fn diagnostics(context: &Context, first: Look, next: &mut Next) -> Answer<()> {
    find(context, first, next, LARGE)
}

fn find(context: &Context, first: Look, next: &mut Next, large: Large) -> Answer<()> {
    context.expect_a_walk();
    let disk = Disk::new(context);
    let mut compiler = Compiler::start(context, &disk)?;
    let own = Own::new(&disk).near(first.files.clone());
    let configs = Configs::new(&disk, &own, compiler.is_exact());
    let statements = Texts::new(context);
    let ways = Ways::new(&disk, &own, &configs, &statements);
    let mut check = Check {
        context,
        disk: &disk,
        own: &own,
        configs: &configs,
        ways: &ways,
        large,
        known: HashMap::default(),
        moves: 0,
        elsewhere: BTreeMap::new(),
        parts: RefCell::default(),
        texts: BTreeMap::new(),
        files: Vec::new(),
        sources: HashMap::default(),
        all: Vec::new(),
        open: Vec::new(),
    };
    let mut look = Some(first);
    while let Some(now) = look {
        look = next(check.check(&mut compiler, now)?)?;
    }
    Ok(Found::new((), Vec::new()))
}

/// By which settings the compiler looks at some files together.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum By {
    /// Those of the projects with these configs, which have them.
    Projects(Vec<Rc<str>>),
    /// No project has this file. Its nearest config is only a guess. The compiler looks at it alone, because it knows nothing
    /// of others like it.
    Guess(Option<Rc<str>>, ProjectPath),
}

/// How the compiler looks at some files.
struct Settings {
    config: Option<Rc<str>>,
    /// What it does not read in the config by itself.
    options: Options,
    /// Does the project have these files?
    is_part: bool,
    /// Is it no error when a file lies beside the folder of the config?
    has_no_root: bool,
}

struct Check<'q> {
    context: &'q Context,
    disk: &'q Disk<'q>,
    own: &'q Own<'q>,
    configs: &'q Configs<'q>,
    ways: &'q Ways<'q>,
    large: Large,
    /// Who says what holds for everyone in a project, by its config, and whether that is for files that the project has.
    known: HashMap<(Rc<str>, bool), Everyone<'q>>,
    /// What [`Compiler::moves`] says since the last look has new texts.
    moves: usize,
    /// The projects of the files that no config above them lists, see [`projects::having`].
    elsewhere: BTreeMap<ProjectPath, Vec<Rc<str>>>,
    /// By what a config says about its files, see [`Config::choice`] and [`files_around`](Self::files_around). In a large
    /// repository most packages can take that from the same one.
    parts: RefCell<HashMap<usize, Rc<[ProjectPath]>>>,
    /// These count in place of the texts on the disk. A file with none is not there.
    texts: BTreeMap<ProjectPath, Option<Arc<SourceText>>>,
    /// The files at which the compiler looks now, and the texts of those that somebody can read, by their numbers.
    files: Vec<ProjectPath>,
    sources: HashMap<usize, Arc<SourceText>>,
    /// For each of these files.
    all: Vec<Checked>,
    open: Vec<Open>,
}

impl<'q> Check<'q> {
    fn check(&mut self, compiler: &mut Compiler, look: Look) -> Answer<Vec<Checked>> {
        let Look { files, texts, .. } = look;
        for (path, text) in &texts {
            match text {
                Some(text) => compiler.write(path, text.as_str()),
                None => compiler.hide(path),
            }
        }
        self.told(compiler.moves(), texts);
        self.sources.clear();
        self.all = files.iter().map(|_| Checked::Analysed(vec![])).collect();
        for (number, path) in files.iter().enumerate() {
            let text = match self.texts.get(path) {
                Some(text) => text.clone(),
                None => match self.context.read(path) {
                    Ok(text) => Some(text),
                    Err(unread) => {
                        self.open.push(unread.into());
                        None
                    }
                },
            };
            if let Some(text) = text {
                self.sources.insert(number, text);
            }
        }
        self.files = files;
        let asked = 0..self.files.len();
        let asked = asked.filter(|number| self.sources.contains_key(number));
        let asked: Vec<_> = asked.collect();
        let new = asked.iter().map(|number| &self.files[*number]);
        let new = new.filter(|path| !self.elsewhere.contains_key(*path));
        let new = new.filter(|path| !self.configs.covers(path)).collect();
        let new = projects::having(self.context, self.disk, self.own, self.configs, new)?;
        self.elsewhere.extend(new);

        let mut groups = BTreeMap::<_, Vec<usize>>::new();
        for number in asked {
            let by = self.by(&self.files[number].clone());
            groups.entry(by).or_default().push(number);
        }
        let mut guesses = Vec::new();
        for (by, numbers) in groups {
            match by {
                By::Projects(configs) => self.look_by(compiler, &configs, &numbers)?,
                By::Guess(config, path) => {
                    let settings = self.guessed(config.as_ref(), &path);
                    let (said, project) = self.look(compiler, settings, &numbers)?;
                    for (number, said) in numbers.into_iter().zip(said) {
                        self.keep(number, said);
                        guesses.push((number, project.clone()));
                    }
                }
            }
        }
        self.doubt(compiler, guesses)?;
        Ok(Found::new(
            mem::take(&mut self.all),
            mem::take(&mut self.open),
        ))
    }

    /// These texts count from now on. `moves`: do the imports of others still lead where they did?
    fn told(&mut self, moves: usize, texts: BTreeMap<ProjectPath, Option<Arc<SourceText>>>) {
        let changed: Vec<_> = texts.keys().map(|path| self.disk.full(path)).collect();
        self.texts.extend(texts);
        let is_same = replace(&mut self.moves, moves) == moves;
        for everyone in self.known.values_mut() {
            match is_same {
                true => everyone.trail.forget(&changed),
                false => everyone.start_again(),
            }
        }
    }

    /// By which settings the compiler looks at a file. What nobody can know about them is open.
    fn by(&mut self, path: &ProjectPath) -> By {
        let nearest = self.configs.of(path);
        let mut gaps = self.configs.open(path);
        let by = match self.elsewhere.get(path) {
            None => By::Projects(Vec::from_iter(nearest)),
            Some(none) if none.is_empty() => By::Guess(nearest, path.clone()),
            Some(having) => {
                let (asked, more) = having.split_at(having.len().min(MOST));
                let configs = asked.iter().map(|config| self.configs.read(config));
                gaps.extend(configs.flat_map(|config| config.gaps().to_vec()));
                gaps.extend(more.first().map(|config| {
                    let (count, name) = (having.len(), self.name(config));
                    let message = format!(
                        "{count} projects have this file, and only the closest {MOST} were asked, so not that of {name}"
                    );
                    Open::file(path.clone(), Why::Undecided, message)
                }));
                By::Projects(asked.to_vec())
            }
        };
        for gap in gaps.into_iter().chain(self.not_installed(path)) {
            if !self.open.contains(&gap) {
                self.open.push(gap);
            }
        }
        by
    }

    /// Does this file belong to something that asks for packages, and nobody has installed any?
    fn not_installed(&self, path: &ProjectPath) -> Option<Open> {
        let full = self.disk.full(path);
        // A workspace can install packages above the root of the question.
        let installed = self.disk.has_packages(&full);
        missing_packages(self.disk.root(), &full, installed, |folder| {
            !self.own.about(folder).dependencies.is_empty()
        })
    }

    /// What a config is called in a message.
    fn name(&self, config: &str) -> String {
        let inside = self.disk.inside(config);
        inside.map_or_else(|| config.to_owned(), |path| path.to_string())
    }

    /// What the compiler is told about the files of a project.
    fn settings(&self, config: &Rc<str>) -> Settings {
        let about = self.configs.read(config);
        let mut options = match about.is_pieced() {
            true => self.configs.told(Some(config), &Told::default()),
            false => Options::default(),
        };
        let version = defaults::version(self.disk, config);
        if let Some(version) = version {
            options.add(defaults::older(version, &about));
        }
        Settings {
            config: Some(config.clone()),
            options,
            is_part: true,
            has_no_root: version.is_some_and(|version| defaults::has_no_root(version, &about)),
        }
    }

    /// The same for a file that no project has.
    fn guessed(&self, nearest: Option<&Rc<str>>, path: &ProjectPath) -> Settings {
        let mut settings = nearest.map_or_else(
            || Settings {
                config: None,
                options: guess::usual(defaults::version(self.disk, &self.disk.full(path))).into(),
                is_part: false,
                has_no_root: true,
            },
            |config| self.settings(config),
        );
        settings.is_part = false;
        if is_script(path.as_str()) {
            let options = &mut settings.options.others;
            options.insert("allowJs".to_owned(), true.into());
        }
        settings
    }

    /// Looks at some files with the settings of each of these projects.
    fn look_by(
        &mut self,
        compiler: &mut Compiler,
        configs: &[Rc<str>],
        numbers: &[usize],
    ) -> Result<(), Failure> {
        let mut looks = Vec::new();
        for config in configs {
            let settings = self.settings(config);
            let (said, _) = self.look(compiler, settings, numbers)?;
            looks.push((self.name(config), said.into_iter()));
        }
        for number in numbers {
            let said = looks.iter_mut();
            let said = said.filter_map(|(name, said)| Some((name.as_str(), said.next()?)));
            let said = agreed(said.collect());
            self.keep(*number, said);
        }
        Ok(())
    }

    fn keep(&mut self, number: usize, said: Result<Checked, String>) {
        match said {
            Ok(checked) => self.all[number] = checked,
            Err(why) => {
                let path = self.files[number].clone();
                self.open.push(Open::file(path, Why::Undecided, why));
            }
        }
    }

    /// Looks at some files of one project, and says which one the compiler had for them.
    fn look(
        &mut self,
        compiler: &mut Compiler,
        settings: Settings,
        numbers: &[usize],
    ) -> Result<(Each<Checked>, Project), Failure> {
        let Settings {
            config,
            options,
            is_part,
            has_no_root,
        } = settings;
        let about = config.as_deref().map(|config| self.configs.read(config));
        let is_on = |name| {
            let options = about.as_ref().map(|about| about.options());
            options.and_then(|options| options.get(name)) == Some(&Value::Bool(true))
        };
        let is_declared = is_on("declaration") || is_on("composite");
        let (no_library, no_types) = (is_on("skipLibCheck"), is_on("noCheck"));

        let paths = numbers.iter().map(|number| &self.files[*number]);
        let paths: Vec<_> = paths.collect();
        let key = config.clone().map(|config| (config, is_part));
        let known = key.as_ref().and_then(|key| self.known.remove(key));
        let mut everyone = known.unwrap_or_default();
        let near = self.texts.iter().filter(|(_, text)| text.is_some());
        let near = near.map(|(file, _)| file);
        let near = near.filter(|file| self.configs.has(config.as_deref(), file));
        let mut project = Project {
            files: paths.iter().copied().cloned().collect(),
            others: near.cloned().collect(),
            references: about
                .as_ref()
                .map_or(Vec::new(), |about| about.references().to_vec()),
            config: config.clone(),
            options,
            ..Project::default()
        };
        let configs = self.configs;
        // Can this one be a file that should not be in the project?
        let is_strange = |file: &str| match (config.as_deref(), &about) {
            (Some(config), Some(about)) if is_part => {
                let root = about.root().filter(|_| !has_no_root);
                is_strange(configs, config, about, root, file)
            }
            _ => false,
        };
        let mut is_one_out = false;
        let mut parts = Vec::new();
        for (number, path) in numbers.iter().zip(&paths) {
            let full = self.disk.full(path);
            let part = Part::new(path.as_str(), self.sources[number].as_str());
            if let Some(about) = about.as_ref().filter(|_| is_part) {
                is_one_out |= self.leads_out(about, &full, &part.leads, is_strange);
            }
            // The compiler complains about a wrong spelling only when it has the file with the right one, too.
            project
                .others
                .extend(self.ways.misspelled(&full, &part.leads));
            parts.push((full, part));
        }
        // Nobody says where a file has to lie that no project has.
        let holds = |one: &Finding| match one.code {
            NOT_UNDER_ROOT => is_part && !has_no_root,
            NOT_LISTED => is_part && !is_listed(configs, config.as_deref(), one),
            _ => true,
        };
        // A script can conflict with another script even when either alone has no errors.
        // isolatedModules does not make a file a module, and even moduleDetection force
        // allows explicit additions to another module and declarations for everyone.
        let ordinary = parts.iter().all(|(_, part)| !part.for_everyone);
        let first = config
            .as_deref()
            .filter(|_| !everyone.is_all && is_part && ordinary && self.texts.is_empty())
            .and_then(|config| self.declarations(config, &paths));
        let mut answer = None;
        if let Some(files) = first {
            everyone.begin(files, false);
            let files = everyone.files(self, compiler, &project, &parts)?;
            self.add(&mut project, &files);
            let trail = &mut everyone.trail;
            answer = Some(self.ask(compiler, &project, &paths, is_declared, trail)?);
        }
        let needs_more =
            |one: &Finding| one.severity() == Severity::Error && holds(one) && can_change(one);
        let done = answer.as_ref().is_some_and(|said| {
            said.iter().all(|one| {
                one.as_ref()
                    .is_ok_and(|found| !found.iter().any(needs_more))
            })
        });
        let mut said = match answer {
            Some(said) if done => said,
            first => {
                if !everyone.is_all {
                    let files = self.can_speak(config.as_deref(), is_part, &paths)?;
                    everyone.begin(files, true);
                }
                let count = |project: &Project| project.others.len() + project.outside.len();
                let before = count(&project);
                let files = everyone.files(self, compiler, &project, &parts)?;
                self.add(&mut project, &files);
                let trail = &mut everyone.trail;
                let mut said = match first.filter(|_| before == count(&project)) {
                    Some(said) => said,
                    None => self.ask(compiler, &project, &paths, is_declared, trail)?,
                };
                let more = everyone.explaining(self, compiler, &project, &said)?;
                if !more.is_empty() {
                    self.add(&mut project, &more);
                    let trail = &mut everyone.trail;
                    said = self.ask(compiler, &project, &paths, is_declared, trail)?;
                }
                said
            }
        };
        let is_out = |one: &Finding| OUT_OF_PLACE.contains(&one.code) && holds(one);
        let is_any_out = match everyone.is_special() {
            true => is_one_out || said.iter().flatten().flatten().any(is_out),
            // The compiler says nothing about it when it has not gone where these files lead.
            false => {
                let mut leads = paths.iter().map(|path| self.disk.full(path));
                leads.any(|file| everyone.trail.leads(&file).any(is_strange))
            }
        };
        if is_any_out {
            // Only the whole project knows which import comes first.
            let whole = self.whole(&project, &paths)?;
            let trail = &mut everyone.trail;
            let all =
                self.out_of_place(compiler, &whole, &paths, is_declared, is_strange, trail)?;
            take_over(&mut said, all, is_out);
        }
        if let Some(key) = key {
            keep_known(&mut self.known, key, everyone);
        }
        let said = numbers.iter().zip(paths).zip(said);
        let said = said.map(|((number, path), said)| {
            let said = said?.into_iter().filter(holds);
            let found = said.map(|one| self.shown(*number, &one, message(&one)));
            let mut found: Vec<_> = found.collect();
            found.sort_by(by_place);
            found.dedup();
            // The compiler looks only at the syntax of these.
            let is_left_out = no_types || no_library && has_only_declarations(path.as_str());
            Ok(match is_left_out && found.is_empty() {
                true => Checked::Excluded,
                false => Checked::Analysed(found),
            })
        });
        Ok((said.collect(), project))
    }

    /// What the compiler finds in one of the files, as the answer has it.
    fn shown(&self, number: usize, one: &Finding, message: String) -> Diagnostic {
        let text = &self.sources[&number];
        Diagnostic {
            path: self.files[number].clone(),
            span: text.span(text.from_utf16(one.pos), text.from_utf16(one.end)),
            severity: one.severity(),
            code: Some(one.code.to_string()),
            message,
            doubt: None,
        }
    }

    /// For files with guessed settings: what is an error only because of these is in doubt. The compiler looks at such files
    /// once more, at all with the same config together. `guesses` has with each file the project that the compiler had for it.
    fn doubt(
        &mut self,
        compiler: &mut Compiler,
        guesses: Vec<(usize, Project)>,
    ) -> Result<(), Failure> {
        let mut unsure = BTreeMap::<_, (Vec<usize>, Project)>::new();
        for (number, project) in guesses {
            let config = project.config.clone();
            let doubt = self.doubt_about(config.as_deref());
            let full = self.disk.full(&self.files[number]);
            let home = folder(&full).unwrap_or_default();
            let (mut is_sure, mut has_runtime) = (true, true);
            for error in errors_in(&mut self.all[number]) {
                if guess::can_be_there(self.disk, home, error) {
                    error.doubt = Some(doubt.clone());
                } else {
                    is_sure = false;
                    has_runtime &= error.code.as_deref() != Some(guess::NO_RUNTIME);
                }
            }
            if is_sure {
                continue;
            }
            let (numbers, all) = unsure.entry((config, has_runtime)).or_default();
            numbers.push(number);
            all.files.extend(project.files);
            all.others.extend(project.others);
            all.outside.extend(project.outside);
            all.options.others.extend(project.options.others);
            all.options.paths = project.options.paths;
            all.references = project.references;
        }
        for ((config, has_runtime), (numbers, mut project)) in unsure {
            let doubt = self.doubt_about(config.as_deref());
            let about = config.as_deref().map(|config| self.configs.read(config));
            let paths = numbers.iter().map(|number| &self.files[*number]);
            let paths: Vec<_> = paths.collect();
            let files: Vec<_> = paths.iter().map(|path| self.disk.full(path)).collect();
            let guessed = &project.options.others;
            let mild = guess::mild(self.disk, guessed, about.as_deref(), has_runtime, &files);
            project.options.others = mild;
            project.config = config;
            let trail = &mut Trail::default();
            let said = self.ask(compiler, &project, &paths, false, trail)?;
            for (number, said) in numbers.into_iter().zip(said) {
                // When the compiler fails at it, nothing is sure.
                let said = said.unwrap_or_default().into_iter();
                let said = said.map(|one| self.shown(number, &one, String::new()));
                let said: Vec<_> = said.collect();
                for error in errors_in(&mut self.all[number]) {
                    if !said.iter().any(|one| guess::is_same(one, error)) {
                        error.doubt = Some(doubt.clone());
                    }
                }
            }
        }
        Ok(())
    }

    fn doubt_about(&self, config: Option<&str>) -> String {
        let whose = config.map_or("an editor".to_owned(), |config| self.name(config));
        format!("no config has this file, and with the settings of {whose} this is an error")
    }

    /// All files that are named in a project, by their absolute paths.
    fn roots(&self, project: &Project) -> Vec<String> {
        let files = project.files.iter().chain(&project.others);
        let files = files.map(|file| self.disk.full(file));
        files.chain(project.outside.iter().cloned()).collect()
    }

    /// Those that the question is about.
    fn asked(&self, project: &Project) -> HashSet<String> {
        let files = project.files.iter();
        files.map(|file| self.disk.full(file)).collect()
    }

    /// Lets somebody go through files with the options of a project, see [`Trail`]. `asked`: those that the question is about.
    fn walk(
        &self,
        compiler: &mut Compiler,
        project: &Project,
        asked: &HashSet<String>,
        go: impl FnOnce(&mut Tools) -> Result<bool, Refusal>,
    ) -> Result<bool, Failure> {
        compiler.walk(project, asked, &mut self.ways.parts().borrow_mut(), go)
    }

    /// The declarations in Git, plus new and generated declarations along the way to the files.
    /// For small projects reading everything costs less than checking twice.
    fn declarations(&self, config: &str, paths: &[&ProjectPath]) -> Option<Vec<ProjectPath>> {
        let contains = |file: &ProjectPath| self.configs.contains(config, &self.disk.full(file));
        if let Some(files) = self.disk.listing(self.disk.root()) {
            let declarations = files
                .iter()
                .filter(|path| has_only_declarations(path.as_str()));
            let files_in_project = declarations.filter(|path| contains(path)).cloned();
            return (files.len() >= self.large.files).then(|| files_in_project.collect());
        }
        if self.context.is_listed() {
            return None;
        }
        let index = self.large_index(paths)?;
        let tracked = index.paths().filter(|path| has_only_declarations(path));
        let mut files: BTreeSet<_> = tracked.flat_map(ProjectPath::new).collect();
        let root = self.context.root();
        let mut seen = BTreeSet::new();
        for file in paths {
            let mut folder = file.folder();
            while seen.insert(folder.clone()) {
                for entry in std::fs::read_dir(root.absolute(&folder)).ok()? {
                    let entry = entry.ok()?;
                    let name = entry.file_name();
                    if let Some(name) = name.to_str()
                        && has_only_declarations(name)
                        && entry.file_type().ok()?.is_file()
                    {
                        files.insert(folder.join(name).ok()?);
                    }
                }
                if folder.is_root() {
                    break;
                }
                folder = folder.folder();
            }
        }
        let is_there = |file: &ProjectPath| self.disk.is_file(&self.disk.full(file));
        files.retain(|file| contains(file) && is_there(file));
        Some(files.into_iter().collect())
    }

    /// What Git tracks in the repository around these files, when that is large.
    fn large_index(&self, near: &[&ProjectPath]) -> Option<Arc<Index>> {
        let near: Vec<_> = near.iter().copied().cloned().collect();
        let index = self.context.index(&near)?;
        let count = index.paths().take(self.large.files).count();
        (count == self.large.files).then_some(index)
    }

    /// The files that can say what holds for everyone in the project with this config. For a file that is no part of it, others
    /// that are none either count, too, when the same config is the nearest: a test knows what the setup of the tests
    /// brings. Without a config nobody knows what belongs together.
    fn can_speak(
        &self,
        config: Option<&str>,
        is_part: bool,
        near: &[&ProjectPath],
    ) -> Result<Vec<ProjectPath>, Refusal> {
        let Some(config) = config else {
            return Ok(Vec::new());
        };
        let belongs = |file: &&ProjectPath| {
            let is_it = || match is_part {
                true => self.configs.contains(config, &self.disk.full(file)),
                false => self.configs.has(Some(config), file),
            };
            Language::of(file) == Some(Language::TypeScript) && is_it()
        };
        // Somebody has listed all files to know that no project has this one.
        let part = is_part.then(|| self.files_around(config, near));
        let part = part.transpose()?.flatten();
        let files = part.as_deref().unwrap_or_else(|| self.disk.files());
        Ok(files.iter().filter(belongs).cloned().collect())
    }

    /// The files among which are all that a config lists, also when nobody has added them to Git yet. Nothing when these can be
    /// all files, or most of them.
    ///
    /// In a large repository nobody looks into folders of which the config says nothing. Often the project is only one package.
    fn files_around(
        &self,
        config: &str,
        near: &[&ProjectPath],
    ) -> Result<Option<Rc<[ProjectPath]>>, Refusal> {
        if self.context.is_listed() || self.large_index(near).is_none() {
            return Ok(None);
        }
        let choice = self.configs.read(config).choice();
        if let Some(known) = self.parts.borrow().get(&choice) {
            return Ok(Some(known.clone()));
        }
        let area = self.configs.area(config);
        let places = area.folders.iter().chain(&area.files);
        let places: Vec<_> = places.flat_map(|path| ProjectPath::new(path)).collect();
        let found = self.context.files_at(&places)?;
        let found = found.map(|found| Rc::<[_]>::from(crate::parts(found).0));
        let mut parts = self.parts.borrow_mut();
        parts.extend(found.clone().map(|found| (choice, found)));
        Ok(found)
    }

    /// Adds files to a project by their absolute paths.
    fn add(&self, project: &mut Project, files: &[String]) {
        for file in files {
            match self.ways.inside(file) {
                Some(path) => project.others.insert(path),
                None => project.outside.insert(file.clone()),
            };
        }
    }

    /// Does one of these paths in a file lead to one that should not be in the project? The compiler can say so at
    /// another file that comes with this one, when the imports of both go in a circle.
    fn leads_out(
        &self,
        about: &Config,
        file: &str,
        leads: &[String],
        is_strange: impl Fn(&str) -> bool,
    ) -> bool {
        // What another package brings is all right, also when that is a link to a folder of the repository.
        let module = |path: &String| match path.starts_with(['.', '#']) {
            true => self.ways.module(file, path),
            false => self.ways.by_paths(about, path),
        };
        let mut leads = leads.iter().filter_map(module);
        leads.any(|file| is_strange(&file))
    }

    /// The same project with all files that its config lists, and with nothing else. One with another text can be a new file.
    fn whole(&self, project: &Project, near: &[&ProjectPath]) -> Result<Project, Refusal> {
        let config = project.config.as_deref();
        let part = config.map(|config| self.files_around(config, near));
        let part = part.transpose()?.flatten();
        let files = part.as_deref().unwrap_or_else(|| self.disk.files());
        let files: BTreeSet<_> = files.iter().chain(self.texts.keys()).collect();
        let is_there = |file: &&ProjectPath| !matches!(self.texts.get(*file), Some(None));
        let files = files.into_iter().filter(is_there);
        let files = files.map(|file| (file.clone(), file));
        let listed = config.map(|config| self.configs.listed(config, files));
        let order = listed.unwrap_or_default();
        Ok(Project {
            files: BTreeSet::new(),
            others: order.iter().cloned().collect(),
            order,
            outside: BTreeSet::new(),
            ..project.clone()
        })
    }
}

/// The next look can ask about the same project.
fn keep_known<'q>(
    known: &mut HashMap<(Rc<str>, bool), Everyone<'q>>,
    key: (Rc<str>, bool),
    everyone: Everyone<'q>,
) {
    let mut count = everyone.trail.count();
    for other in known.values_mut() {
        match count + other.trail.count() {
            more if more > MOST_KNOWN => other.start_again(),
            more => count = more,
        }
    }
    known.insert(key, everyone);
}

/// Report the outermost package that asks for dependencies inside the project. A manifest
/// above the root cannot be named in the answer and must not hide one inside it.
fn missing_packages(
    root: &str,
    file: &str,
    installed: bool,
    asks: impl Fn(&str) -> bool,
) -> Option<Open> {
    if installed {
        return None;
    }
    let folders = upward(file).skip(1);
    let here = folders.take_while(|at| *at == root || is_below(at, root));
    let folder = here.filter(|at| asks(at)).last()?;
    let package = inside(root, &join(folder, "package.json"))?;
    let message = "its packages are not installed, so nobody knows what files import from them";
    Some(Open::file(package, Why::Missing, message))
}

/// Syntax and project layout do not change when another file adds a name or a type.
fn can_change(finding: &Finding) -> bool {
    !matches!(finding.code, 1000..=1199 | NOT_UNDER_ROOT | NOT_LISTED)
}

/// Is this file one that should not be in the project of a config? `root`: the folder in which all files have to lie.
fn is_strange(
    configs: &Configs,
    config: &str,
    about: &Config,
    root: Option<&str>,
    file: &str,
) -> bool {
    let is_composite = about.options().get("composite") == Some(&Value::Bool(true));
    let is_listed = |config: &str| configs.contains(config, file);
    let is_outside = root.is_some_and(|root| !is_below(file, root));
    let can_be_written = !has_only_declarations(file)
        && (about.has_scripts() || !is_script(file))
        && !about.references().iter().any(|config| is_listed(config));
    can_be_written && (is_outside || is_composite && !is_listed(config))
}

/// Does this say that a file is not one of the project, only because the compiler was not told of it?
fn is_listed(configs: &Configs, config: Option<&str>, finding: &Finding) -> bool {
    let file = misplaced(&finding.message.text);
    let has = |config| file.is_some_and(|file| configs.contains(config, file));
    config.is_some_and(has)
}

/// The file about which the compiler says this, see [`OUT_OF_PLACE`].
fn misplaced(message: &str) -> Option<&str> {
    let rest = message.strip_prefix("File '")?;
    let mut ends = ["' is not listed", "' is not under"].iter();
    ends.find_map(|end| Some(rest.rsplit_once(end)?.0))
}

/// Of what the whole project says about some files, only that counts which `is_out` means.
fn take_over(
    said: &mut Each<Vec<Finding>>,
    whole: Each<Vec<Finding>>,
    is_out: impl Fn(&Finding) -> bool,
) {
    for (said, whole) in said.iter_mut().zip(whole) {
        match (said, whole) {
            (Ok(said), Ok(whole)) => {
                said.retain(|one| !is_out(one));
                said.extend(whole.into_iter().filter(&is_out));
            }
            (said, whole) => *said = whole,
        }
    }
}

/// What several projects say about one file, each with the name of its config. An error that not all of them find is in
/// doubt, because nobody knows which one counts. One that leaves the file out says nothing about it.
fn agreed(said: Vec<(&str, Result<Checked, String>)>) -> Result<Checked, String> {
    let mut looks = Vec::new();
    for (name, said) in said {
        if let Checked::Analysed(found) = said? {
            looks.push((name, found));
        }
    }
    let Some((_, mut all)) = looks.first().cloned() else {
        return Ok(Checked::Excluded);
    };
    let has = |found: &[Diagnostic], one: &Diagnostic| {
        let mut found = found.iter();
        found.any(|other| guess::is_same(one, other))
    };
    for (_, found) in looks.iter().skip(1) {
        let new = found.iter().filter(|one| one.severity == Severity::Error);
        let new: Vec<_> = new.filter(|one| !has(&all, one)).cloned().collect();
        all.extend(new);
    }
    all.sort_by(by_place);
    let mut all = Checked::Analysed(all);
    for error in errors_in(&mut all) {
        let names = |finds: bool| {
            let looks = looks.iter().filter(|(_, found)| has(found, error) == finds);
            let names: Vec<_> = looks.map(|(name, _)| *name).collect();
            names.join(", ")
        };
        let (with, without) = (names(true), names(false));
        if !without.is_empty() {
            error.doubt = Some(format!("an error by {with}, and none by {without}"));
        }
    }
    Ok(all)
}

/// The errors in a file about which nobody has a doubt yet.
fn errors_in(checked: &mut Checked) -> impl Iterator<Item = &mut Diagnostic> {
    let found = match checked {
        Checked::Analysed(found) => found.as_mut_slice(),
        Checked::Excluded => &mut [],
    };
    let is_sure = |one: &&mut Diagnostic| one.severity == Severity::Error && one.doubt.is_none();
    found.iter_mut().filter(is_sure)
}

fn by_place(one: &Diagnostic, other: &Diagnostic) -> Ordering {
    let key = |one: &Diagnostic| (one.span.from, one.span.to, one.severity);
    let texts = |one: &Diagnostic| (one.code.clone(), one.message.clone());
    let by_text = || texts(one).cmp(&texts(other));
    key(one).cmp(&key(other)).then_with(by_text)
}

/// What it says, without what nobody can know here.
fn message(finding: &Finding) -> String {
    let message = finding.message.whole();
    match EXPLAINED.contains(&finding.code) {
        true => message.lines().next().unwrap_or_default().to_owned(),
        false => message,
    }
}

#[cfg(test)]
mod tests;
