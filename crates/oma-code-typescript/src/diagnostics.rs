//! What is wrong in some files, by the config of their project.
//!
//! The compiler gets a config that extends the real one and names only the files of the question. It reads what
//! they import by itself. What holds in the project without an import comes with them, see `reach.rs`. Nothing
//! else in the project can change what is wrong in a file, so nobody has to load all of it.
//!
//! There is one exception: about a file that should not be in the project the compiler complains only once, at the
//! first import of it. Which one that is depends on all files, so then the whole project is loaded, too.
//!
//! When a name is missing then, a file deep in the packages can still declare it for everyone. Only for that
//! their texts are followed to the ends, and the compiler is asked once more with the files that have it.
//!
//! A file that belongs to no config is looked at with the nearest one.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;
use std::thread;

use oma_code_core::{
    Answer, Checked, Context, Diagnostic, Found, Language, Open, ProjectPath, Refusal, SourceText,
    TextToCheck, Why, Word,
};
use serde_json::{Map, Value, json};

use crate::api::{Each, Failure, Talk};
use crate::config::{Config, Configs, Paths};
use crate::defaults;
use crate::disk::{Disk, is_below, join, upward};
use crate::graph::{Part, has_only_declarations, is_script};
use crate::names::Texts;
use crate::own::Own;
use crate::program::{Checker, Compiler, Finding, Level, Project};
use crate::reach::Reach;
use crate::ways::Ways;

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

/// # Errors
/// The question is over.
pub fn diagnostics(context: &Context, texts: &[TextToCheck]) -> Answer<Vec<Checked>> {
    let disk = Disk::new(context);
    // Every question needs the list of all files. It is made while the compiler starts.
    let mut compiler = thread::scope(|scope| {
        scope.spawn(|| context.files());
        Compiler::start(context, &disk, Talk::Overlapping)
    })?;
    let own = Own::new(&disk);
    let configs = Configs::new(&disk, &own, compiler.is_exact());
    let statements = Texts::new(context);
    let ways = Ways::new(&disk, &own, &configs, &statements);
    let mut check = Check {
        context,
        disk: &disk,
        own: &own,
        configs: &configs,
        ways: &ways,
        reaches: HashMap::new(),
        texts,
        sources: HashMap::new(),
        all: texts.iter().map(|_| Checked::Analysed(vec![])).collect(),
        open: Vec::new(),
    };
    let mut asked = Vec::new();
    for (number, TextToCheck { path, text }) in texts.iter().enumerate() {
        let source = match text {
            Some(text) => Ok(Arc::new(SourceText::new(text.as_str()))),
            None => context.read(path),
        };
        match source {
            Ok(source) => {
                check.sources.insert(number, source);
                asked.push(number);
            }
            Err(unread) => check.open.push(unread.into()),
        }
    }
    let mut others = BTreeSet::new();
    for round in TextToCheck::rounds(texts, asked) {
        let mut groups = BTreeMap::<_, Vec<usize>>::new();
        for number in round {
            let TextToCheck { path, text } = &texts[number];
            if text.is_some() {
                compiler.write(path, check.sources[&number].as_str());
                others.insert(path.clone());
            }
            groups.entry(check.group(path)).or_default().push(number);
        }
        for (group, numbers) in groups {
            check.group_of(&mut compiler, group, numbers, &others)?;
        }
    }
    Ok(Found::new(check.all, check.open))
}

/// The texts that the compiler looks at together are those of one project, given by its config. A file that the
/// nearest config does not contain is looked at alone: it knows nothing of others like it.
type Group = (Option<Rc<str>>, Option<ProjectPath>);

struct Check<'q> {
    context: &'q Context,
    disk: &'q Disk<'q>,
    own: &'q Own<'q>,
    configs: &'q Configs<'q>,
    ways: &'q Ways<'q>,
    /// What holds for everyone in a project, by its config, and whether that is for files that the config
    /// contains.
    reaches: HashMap<(Rc<str>, bool), Reach<'q>>,
    texts: &'q [TextToCheck],
    /// The texts that somebody can look at, by their numbers.
    sources: HashMap<usize, Arc<SourceText>>,
    /// For each text.
    all: Vec<Checked>,
    open: Vec<Open>,
}

impl<'q> Check<'q> {
    fn group(&mut self, path: &ProjectPath) -> Group {
        let config = self.configs.of(path);
        let gaps = self.configs.open(path);
        for gap in gaps.into_iter().chain(self.not_installed(path)) {
            if !self.open.contains(&gap) {
                self.open.push(gap);
            }
        }
        let alone = (!self.configs.covers(path)).then(|| path.clone());
        (config, alone)
    }

    /// Does this file belong to something that asks for packages, and nobody has installed any?
    fn not_installed(&self, path: &ProjectPath) -> Option<Open> {
        let full = self.disk.full(path);
        if self.disk.has_packages(&full) {
            return None;
        }
        let folders = upward(&full).skip(1);
        let asks = |folder: &&str| !self.own.about(folder).dependencies.is_empty();
        let package = join(folders.filter(asks).last()?, "package.json");
        let package = self.disk.inside(&package)?;
        let message = "its packages are not installed, so nobody knows what files import from them";
        Some(Open::file(package, Why::Missing, message))
    }

    /// Looks at some texts of one project. `others` are the files of which another text than that on the disk
    /// counts.
    fn group_of(
        &mut self,
        compiler: &mut Compiler,
        (config, alone): Group,
        numbers: Vec<usize>,
        others: &BTreeSet<ProjectPath>,
    ) -> Result<(), Failure> {
        let about = config.as_deref().map(|config| self.configs.read(config));
        let version = config.as_deref();
        let version = version.and_then(|config| defaults::version(self.disk, config));
        let mut options = self.options(config.as_deref(), about.as_deref());
        let mut has_no_root = false;
        if let (Some(version), Some(about)) = (version, &about) {
            options.extend(defaults::older(version, about));
            has_no_root = defaults::has_no_root(version, about);
        }
        if alone.as_ref().is_some_and(|path| is_script(path.as_str())) {
            options.insert("allowJs".to_owned(), true.into());
        }
        let is_on = |name| {
            let options = about.as_ref().map(|about| about.options());
            options.and_then(|options| options.get(name)) == Some(&Value::Bool(true))
        };
        let is_declared = is_on("declaration") || is_on("composite");
        let (no_library, no_types) = (is_on("skipLibCheck"), is_on("noCheck"));

        let paths = numbers.iter().map(|number| &self.texts[*number].path);
        let paths: Vec<_> = paths.collect();
        let is_part = alone.is_none();
        let key = config.clone().map(|config| (config, is_part));
        let mut reach = match key.as_ref().and_then(|key| self.reaches.remove(key)) {
            Some(known) => known,
            None => self.reach(config.as_deref(), is_part)?,
        };
        let near = others.iter();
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
        let mut is_one_out = false;
        for (number, path) in numbers.iter().zip(&paths) {
            let full = self.disk.full(path);
            let part = Part::new(path.as_str(), self.sources[number].as_str());
            if let (Some(config), Some(about), true) = (config.as_deref(), &about, is_part) {
                let root = about.root().filter(|_| !has_no_root);
                is_one_out |= self.leads_out(config, root, &full, &part.leads);
            }
            // The compiler complains about a wrong spelling only when it has the file with the right one, too.
            project
                .others
                .extend(self.ways.misspelled(&full, &part.leads));
            reach.remember(&full, &part);
        }
        self.add(&mut project, &reach.added_to()?);
        self.add(&mut project, reach.speaking());
        let mut said = ask(compiler, &project, &paths, is_declared)?;
        let more = explaining(self.context, compiler, &said, &mut reach)?;
        if !more.is_empty() {
            self.add(&mut project, &more);
            said = ask(compiler, &project, &paths, is_declared)?;
        }
        if let Some(key) = key {
            self.reaches.insert(key, reach);
        }
        let configs = self.configs;
        let holds = |one: &Finding| match one.code {
            NOT_UNDER_ROOT => !has_no_root,
            NOT_LISTED => !is_listed(configs, config.as_deref(), one),
            _ => true,
        };
        let is_out = |one: &Finding| OUT_OF_PLACE.contains(&one.code) && holds(one);
        if is_one_out || said.iter().flatten().flatten().any(is_out) {
            // Only the whole project knows which import comes first.
            let whole = self.whole(&project, others);
            let all = ask(compiler, &whole, &paths, is_declared)?;
            take_over(&mut said, all, is_part, is_out);
        }
        let checker = Checker::new(compiler, &compiler.programs()[0]);
        for ((number, path), said) in numbers.into_iter().zip(paths).zip(said) {
            let said = match said {
                Ok(said) => said,
                Err(why) => {
                    let open = Open::file(path.clone(), Why::Undecided, why);
                    self.open.push(open);
                    continue;
                }
            };
            let text = &self.sources[&number];
            let said = said.into_iter().filter(holds);
            let found = said.map(|one| Diagnostic {
                path: path.clone(),
                span: text.span(text.from_utf16(one.pos), text.from_utf16(one.end)),
                severity: one.severity(),
                code: Some(one.code.to_string()),
                message: message(checker, &one),
            });
            let mut found: Vec<_> = found.collect();
            found.sort_by(|a, b| {
                let key = |one: &Diagnostic| (one.span.from, one.span.to, one.severity);
                (key(a), &a.code, &a.message).cmp(&(key(b), &b.code, &b.message))
            });
            found.dedup();
            // The compiler looks only at the syntax of these.
            let is_left_out = no_types || no_library && has_only_declarations(path.as_str());
            self.all[number] = match is_left_out && found.is_empty() {
                true => Checked::Excluded,
                false => Checked::Analysed(found),
            };
        }
        Ok(())
    }

    /// What holds for everyone in the project with this config. For a file that is no part of it, others that are
    /// none either count, too, when the same config is the nearest: a test knows what the setup of the tests
    /// brings. Without a config nobody knows what belongs together.
    fn reach(&self, config: Option<&str>, is_part: bool) -> Result<Reach<'q>, Refusal> {
        let belongs = |file: &&ProjectPath| match config {
            Some(_) if Language::of(file) != Some(Language::TypeScript) => false,
            Some(config) if is_part => self.configs.contains(config, &self.disk.full(file)),
            Some(_) => self.configs.has(config, file),
            None => false,
        };
        let files = self.disk.files().iter().filter(belongs);
        let files = files.map(|file| self.disk.full(file)).collect();
        let config = config.map(|config| self.configs.read(config));
        Reach::new(self.context, self.disk, self.ways, config, files)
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

    /// What the compiler does not read in the config by itself.
    fn options(&self, config: Option<&str>, about: Option<&Config>) -> Map<String, Value> {
        match about {
            Some(about) if about.is_pieced() => self.configs.told(config, Paths::new()),
            Some(_) => Map::new(),
            // What an editor takes for files without a config.
            None => {
                let usual = json!({
                    "allowImportingTsExtensions": true,
                    "allowJs": true,
                    "jsx": "react-jsx",
                    "module": "esnext",
                    "moduleResolution": "bundler",
                    "resolveJsonModule": true,
                });
                usual.as_object().cloned().unwrap_or_default()
            }
        }
    }

    /// Does one of these paths in a file lead to one that should not be in the project? The compiler can say so at
    /// another file that comes with this one, when the imports of both go in a circle. `root`: the folder in which
    /// all files have to lie.
    fn leads_out(&self, config: &str, root: Option<&str>, file: &str, leads: &[String]) -> bool {
        let about = self.configs.read(config);
        let is_composite = about.options().get("composite") == Some(&Value::Bool(true));
        // What another package brings is all right, also when that is a link to a folder of the repository.
        let module = |path: &String| match path.starts_with(['.', '#']) {
            true => self.ways.module(file, path),
            false => self.ways.by_paths(&about, path),
        };
        let is_out = |file: String| {
            let is_listed = |config: &str| self.configs.contains(config, &file);
            let is_outside = root.is_some_and(|root| !is_below(&file, root));
            let can_be_written = !has_only_declarations(&file)
                && (about.has_scripts() || !is_script(&file))
                && !about.references().iter().any(|config| is_listed(config));
            can_be_written && (is_outside || is_composite && !is_listed(config))
        };
        leads.iter().filter_map(module).any(is_out)
    }

    /// The same project with all files that its config lists, and with nothing else. `others` can be new files.
    fn whole(&self, project: &Project, others: &BTreeSet<ProjectPath>) -> Project {
        let files: BTreeSet<_> = self.disk.files().iter().chain(others).collect();
        let files = files.into_iter().map(|file| (file.clone(), file));
        let config = project.config.as_deref();
        let listed = config.map(|config| self.configs.listed(config, files));
        let order = listed.unwrap_or_default();
        Project {
            files: BTreeSet::new(),
            others: order.iter().cloned().collect(),
            order,
            outside: BTreeSet::new(),
            ..project.clone()
        }
    }
}

/// Does this say that a file is not one of the project, only because the compiler was not told of it?
fn is_listed(configs: &Configs, config: Option<&str>, finding: &Finding) -> bool {
    let file = unlisted_file(&finding.message.text);
    let has = |config| file.is_some_and(|file| configs.contains(config, file));
    config.is_some_and(has)
}

fn unlisted_file(message: &str) -> Option<&str> {
    let rest = message.strip_prefix("File '")?;
    let (file, _) = rest.rsplit_once("' is not listed")?;
    Some(file)
}

/// Of what the whole project says about some files, only that counts which `is_out` means. `is_part`: the project
/// has to have them.
fn take_over(
    said: &mut Each<Vec<Finding>>,
    whole: Each<Vec<Finding>>,
    is_part: bool,
    is_out: impl Fn(&Finding) -> bool,
) {
    for (said, whole) in said.iter_mut().zip(whole) {
        match (said, whole) {
            (Ok(said), Ok(whole)) => {
                said.retain(|one| !is_out(one));
                said.extend(whole.into_iter().filter(&is_out));
            }
            (Ok(said), Err(_)) if !is_part => said.retain(|one| !is_out(one)),
            (said, whole) => *said = whole,
        }
    }
}

/// What the compiler says about these files of a project.
fn ask(
    compiler: &mut Compiler,
    project: &Project,
    files: &[&ProjectPath],
    is_declared: bool,
) -> Result<Each<Vec<Finding>>, Failure> {
    compiler.load(Level::Errors, vec![project.clone()])?;
    let checker = Checker::new(compiler, &compiler.programs()[0]);
    Ok(checker.decide(files, |file| checker.findings(file, is_declared))?)
}

/// The files that are not loaded and declare for everyone something with a name that is missing.
fn explaining(
    context: &Context,
    compiler: &Compiler,
    said: &Each<Vec<Finding>>,
    reach: &mut Reach,
) -> Result<Vec<String>, Refusal> {
    let said = said.iter().flatten().flatten();
    let missing = said.flat_map(|one| one.message.missing());
    let missing: BTreeSet<_> = missing.collect();
    if missing.is_empty() {
        return Ok(Vec::new());
    }
    let known = reach.speaking().len();
    reach.finish()?;
    let words = missing
        .iter()
        .map(|name| Word::new(name, Language::TypeScript));
    let words: Vec<_> = words.collect();
    let has_one = |file: &&String| {
        let text = context.read_outside(Path::new(file.as_str()));
        text.is_ok_and(|text| words.iter().any(|word| word.is_in(text.as_str())))
    };
    let files: Vec<_> = reach.speaking()[known..].iter().filter(has_one).collect();
    let checker = Checker::new(compiler, &compiler.programs()[0]);
    let loaded = checker.decide(&files, |file| checker.has(file))?;
    let files = files.into_iter().zip(loaded);
    let files = files.filter(|(_, loaded)| *loaded != Ok(true));
    Ok(files.map(|(file, _)| file.clone()).collect())
}

/// What it says, without what nobody can know here.
fn message(checker: Checker, finding: &Finding) -> String {
    let message = checker.message(finding);
    match EXPLAINED.contains(&finding.code) {
        true => message.lines().next().unwrap_or_default().to_owned(),
        false => message,
    }
}

#[cfg(test)]
mod tests;
