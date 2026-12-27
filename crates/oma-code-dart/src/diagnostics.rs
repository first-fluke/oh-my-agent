//! What is wrong in some files, by the analyzer of the SDK that the project runs with.

use std::collections::{BTreeMap, BTreeSet};
use std::mem;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use oma_code_core::{
    Answer, Checked, Context, Diagnostic, Found, Look, Next, Open, Process, ProjectPath, Reason,
    Refusal, Severity, SourceText, Why,
};
use rustc_hash::FxHashMap;

use crate::analyzer::{Analyzer, Finding, Said};
use crate::paths;
use crate::reads::Reads;
use crate::sdk::Sdk;
use crate::settings::Settings;
use crate::state::State;
use crate::syntax::arena::Arena;
use crate::syntax::ast::DirectiveKind;
use crate::world::{F, World};

/// The packages and the options that count for a file. The server can work with one of each at a time.
type Setup<'a> = [Option<&'a str>; 2];

/// From so many files on, the server looks at their folder as a whole.
const MANY: usize = 100;

/// At most so many servers do that one after the other, when one alone needs more memory than there is for all questions.
/// Each of them has to read the packages again.
const PORTIONS: usize = 4;

/// A file that is not there, beside an asked one. As the root it brings the settings of its folder and nothing else. The
/// asked one would be worked on because it is a root, and once more because we ask about it.
const NOTHING: &str = "oma-code-is-asking";

pub fn diagnostics(context: &Context, first: Look, next: &mut Next) -> Answer<()> {
    context.set_lasting("the analyzer still reads the SDK and the packages of this project");
    let sdk = Sdk::of(context)?;
    let arena = Arena::default();
    let mut check = Check {
        context,
        texts: BTreeMap::new(),
        files: Vec::new(),
        all: Vec::new(),
        open: Vec::new(),
        bare: Vec::new(),
        has_said: false,
        read: BTreeSet::new(),
        absent: BTreeSet::new(),
    };
    let mut server = Server {
        sdk: &sdk,
        arena: &arena,
        started: None,
        begun: None,
        overlaid: BTreeSet::new(),
    };
    let mut look = Some(first);
    while let Some(mut now) = look {
        // An empty overlay would make a deleted library importable in the next batch.
        // Only a file still on disk needs an empty text to stand in for its absence.
        now.texts.retain(|path, text| {
            if text.is_some() || context.root().absolute(path).is_file() {
                return true;
            }
            check.texts.remove(path);
            false
        });
        check.texts.extend(now.take_texts());
        check.all = now.files.iter().map(|_| Checked::Excluded).collect();
        check.files = now.files;
        server.look(&mut check)?;
        look = next(check.said()?)?;
    }
    if let Some(analyzer) = server.started {
        analyzer.finish(context);
    }
    Ok(Found::new((), check.changed()))
}

/// The server, and what it knows of the project from one look to the next.
struct Server<'a> {
    sdk: &'a Sdk,
    arena: &'a Arena,
    started: Option<Analyzer>,
    begun: Option<Setup<'a>>,
    /// Earlier texts and the files made for packages that nobody has installed.
    overlaid: BTreeSet<&'a str>,
}

impl<'a> Server<'a> {
    fn look(&mut self, check: &mut Check<'a>) -> Result<(), Refusal> {
        let (context, sdk) = (check.context, self.sdk);
        let others = check.texts.clone();
        let world = World::new(self.arena, context, None, Some(sdk.folder()));
        let changed = others.iter().map(|(path, text)| {
            world.put(path, text.clone());
            (world.own_file(path).path, text.as_str())
        });
        let changed: Vec<_> = changed.collect();
        let mut settings = Settings::new(&world, sdk.number());
        let mut reads = Reads::new(&world);
        let (yaml, dart) = check.sort(&world, &mut settings);
        if yaml.is_empty() && dart.is_empty() {
            check.saw(world.looked_at());
            return Ok(());
        }
        let mut analyzer = match self.started.take() {
            Some(analyzer) => analyzer,
            None => Analyzer::start(context, sdk, State::of(sdk.number()))?,
        };
        let made = settings.made.iter();
        let made: Vec<_> = made.map(|file| (file.path, world.text(file))).collect();
        let overlaid = changed.iter().chain(&made).map(|(path, _)| *path).collect();
        let removed: Vec<_> = self.overlaid.difference(&overlaid).copied().collect();
        if !removed.is_empty() {
            analyzer.remove_texts(&removed)?;
        }
        if !changed.is_empty() {
            analyzer.set_texts(&changed)?;
        }
        if !made.is_empty() {
            analyzer.set_texts(&made)?;
        }
        self.overlaid = overlaid;
        // The server reads settings only when it begins.
        let setup = self
            .overlaid
            .iter()
            .chain(&removed)
            .any(|path| !path.ends_with(".dart"));
        if !yaml.is_empty() || setup {
            analyzer.set_roots(&[])?;
            self.begun = None;
        }
        if !yaml.is_empty() {
            let files = yaml.iter().map(|(_, file)| (file.path, world.text(file)));
            let said = analyzer.check_yaml(&files.collect::<Vec<_>>())?;
            check.judge(&world, yaml, said);
        }
        let mut said = FxHashMap::default();
        for (folder, files) in wholes(&world, &mut settings, &dart) {
            self.begun = None;
            // So many has one server to do before the next one starts, and so many have to be left for it.
            let least = files.div_ceil(PORTIONS);
            let all = said.len() + files;
            // One that needs longer for that goes on: there may be no time for another one.
            let most = context.limits().time / 6;
            loop {
                let (begin, before) = (Instant::now(), said.len());
                let is_enough = |server: &Process, said: usize| {
                    let is_part = before + least <= said && said + least <= all;
                    is_part && !server.fits() && begin.elapsed() < most
                };
                if analyzer.check_folder(folder, &mut said, is_enough)? {
                    break;
                }
                analyzer = analyzer.renewed(context, sdk)?;
            }
        }
        for (setup, files) in dart {
            let folder = settings.folder(paths::folder(files[0].1.path));
            let project = settings.project(folder.config);
            let mut all: Vec<F> = files.iter().map(|&(_, file)| file).collect();
            let (known, files): (Files, Files) = files
                .into_iter()
                .partition(|&(_, file)| is_alone(&world, file) && said.contains_key(file.path));
            let found = known.iter().map(|(_, file)| said.remove(file.path));
            let found = found.map(|found| Ok(found.unwrap_or_default()));
            let found = found.collect();
            check.judge(&world, known, found);
            if files.is_empty() {
                check.saw(reads.of(project, &all)?);
                continue;
            }
            if self.begun != Some(setup) {
                let mut roots = files.iter().map(|(_, file)| file.path);
                let on_disk = roots.clone().find(|path| Path::new(path).is_file());
                let mut root = on_disk.or(roots.next()).unwrap_or_default();
                let nothing = paths::join(paths::folder(root), NOTHING);
                // Before Dart 3.3 the server waits for ever on Windows for a root that is not there.
                if !cfg!(windows) || sdk.number() >= (3, 3) {
                    root = &nothing;
                }
                analyzer.set_roots(&[root])?;
                self.begun = Some(setup);
            }
            // The server has to know the library of a part that says only its name.
            let libraries = files
                .iter()
                .filter_map(|(_, file)| project.library_by_name(file));
            let libraries: Vec<F> = libraries.collect();
            let paths: Vec<_> = libraries.iter().map(|library| library.path).collect();
            analyzer.check(&paths)?;

            let paths: Vec<_> = files.iter().map(|(_, file)| file.path).collect();
            let asked = analyzer.ask(&paths)?;
            // It works on them meanwhile.
            all.extend(libraries);
            check.saw(reads.of(project, &all)?);
            let said = analyzer.answers(asked)?;
            check.judge(&world, files, said);
        }
        check.saw(world.looked_at());
        check.failed(&analyzer.failures());
        self.started = Some(analyzer);
        Ok(())
    }
}

/// The folders at which the server looks as a whole: for each package configuration the one that holds its asked files,
/// if there are many, and if they are at least half of what the server would look at there. Each with the number of these.
fn wholes<'a>(
    world: &World<'a>,
    settings: &mut Settings<'_, 'a>,
    dart: &BTreeMap<Setup<'a>, Files<'a>>,
) -> Vec<(&'a str, usize)> {
    // An older server also runs plugins there. And until Dart 3.10 its cache is out of date for a file when only
    // another file of the same library has changed.
    if settings.dart < (3, 12) {
        return Vec::new();
    }
    let mut folders = BTreeMap::<Option<&str>, (&str, usize)>::new();
    for ([config, _], files) in dart {
        for (_, file) in files {
            let folder = paths::folder(file.path);
            let (whole, asked) = folders.entry(*config).or_insert((folder, 0));
            *whole = paths::common(whole, folder);
            *asked += 1;
        }
    }
    let mut wholes = Vec::<(&str, usize)>::new();
    for (folder, asked) in folders.into_values() {
        let is_known = wholes
            .iter()
            .any(|(whole, _)| paths::is_within(folder, whole));
        // It cannot watch a folder that is only in the question.
        if asked < MANY || is_known || !Path::new(folder).is_dir() {
            continue;
        }
        let dart = |path: &&ProjectPath| path.extension() == Some("dart");
        let files = world.files().iter().filter(dart);
        let files = files.map(|path| world.own_file(path));
        let files = files.filter(|file| paths::is_within(file.path, folder));
        let files = files.filter(|file| !settings.leaves_out(file)).count();
        if files <= 2 * asked {
            wholes.push((folder, files));
        }
    }
    wholes
}

/// Is what the server takes from its cache about this file never out of date? It does not see that something inside of
/// a function has changed in another file of the same library, or in one that is imported only for a comment.
fn is_alone<'a>(world: &World<'a>, file: F<'a>) -> bool {
    let mut others = world.directives(file, &[DirectiveKind::Part, DirectiveKind::PartOf]);
    others.next().is_none()
        && !world.header(file).broken
        && !world.text(file).contains("@docImport")
}

/// What is known so far.
struct Check<'c> {
    context: &'c Context,
    /// These count in place of the texts on the disk.
    texts: BTreeMap<ProjectPath, Arc<SourceText>>,
    /// The files of this look.
    files: Vec<ProjectPath>,
    /// For each of them.
    all: Vec<Checked>,
    open: Vec<Open>,
    /// About those whose packages are not installed. Nobody can say anything about these.
    bare: Vec<Open>,
    /// Did the server say something about any file so far?
    has_said: bool,
    /// The files of the project from which the answer comes, and those that were not there when they were looked for.
    read: BTreeSet<ProjectPath>,
    absent: BTreeSet<ProjectPath>,
}

type Files<'a> = Vec<(usize, F<'a>)>;

impl Check<'_> {
    /// Which of the files the server is asked about: first those in YAML, then those in Dart.
    fn sort<'a>(
        &mut self,
        world: &World<'a>,
        settings: &mut Settings<'_, 'a>,
    ) -> (Files<'a>, BTreeMap<Setup<'a>, Files<'a>>) {
        let mut yaml = Vec::new();
        let mut dart = BTreeMap::<_, Vec<_>>::new();
        for (number, path) in self.files.iter().enumerate() {
            let file = world.own_file(path);
            if settings.leaves_out(file) {
                continue;
            }
            self.all[number] = Checked::Analysed(Vec::new());
            if !self.texts.contains_key(path)
                && let Err(unread) = self.context.read(path)
            {
                self.open.push(unread.into());
                continue;
            }
            let folder = settings.folder(paths::folder(file.path));
            let mut lacking = folder.is_closed.as_deref().map(str::to_owned);
            if let (None, Some(message)) = (&lacking, folder.is_bare.as_deref()) {
                // The analyzer needs no installed package for a file that leads to none, and for none of the
                // files that set up a package.
                let mut missing = folder.options_lack.clone();
                if path.extension() == Some("dart") {
                    let project = settings.project(folder.config);
                    missing.extend(project.lacks_packages(file).into_iter().map(str::to_owned));
                }
                if !missing.is_empty() {
                    missing.sort_unstable();
                    missing.dedup();
                    let names = missing.join("`, `");
                    lacking = Some(format!("{message} (`{names}`)"));
                }
            }
            if let Some(message) = lacking {
                let open = Open::file(path.clone(), Why::Missing, message);
                self.bare.push(open);
                continue;
            }
            if let Some((options, at, names)) = settings.plugins(&folder) {
                let message = format!(
                    "`dart analyze` also runs plugins here, and this answer is without them: {names}"
                );
                let options = options.own.and_then(|own| ProjectPath::new(own).ok());
                let open = match options {
                    Some(options) => Open::at(options, at, Why::Undecided, message),
                    None => Open::file(path.clone(), Why::Undecided, message),
                };
                if !self.open.contains(&open) {
                    self.open.push(open);
                }
            }
            let files = if path.extension() == Some("dart") {
                let setup = [folder.config, folder.options].map(|file| Some(file?.path));
                dart.entry(setup).or_default()
            } else {
                &mut yaml
            };
            files.push((number, file));
        }
        (yaml, dart)
    }

    /// These files matter for the answer. For each: was it there?
    fn saw(&mut self, files: Vec<(ProjectPath, bool)>) {
        for (path, was_there) in files {
            let known = if was_there {
                &mut self.read
            } else {
                &mut self.absent
            };
            known.insert(path);
        }
    }

    fn judge<'a>(&mut self, world: &World<'a>, files: Files<'a>, said: Vec<Said>) {
        for ((number, file), said) in files.into_iter().zip(said) {
            let path = &self.files[number];
            let (said, text) = match (said, world.source(file)) {
                (Ok(said), Some(text)) => (said, text),
                (said, _) => {
                    let why = said.err().unwrap_or_default();
                    let open = Open::file(path.clone(), Why::Undecided, why);
                    self.open.push(open);
                    continue;
                }
            };
            // A note for later is no problem, unless the options say that it is one.
            let is_note = |one: &Finding| one.kind == "TODO" && one.severity == Severity::Info;
            let said = said.into_iter().filter(|one| !is_note(one));
            let found = said.map(|one| {
                let from = one.location.offset;
                let to = from.saturating_add(one.location.length);
                Diagnostic {
                    path: path.clone(),
                    span: text.span(text.from_utf16(from), text.from_utf16(to)),
                    severity: one.severity,
                    code: Some(one.code),
                    message: one.message,
                    doubt: None,
                }
            });
            self.all[number] = Checked::Analysed(found.collect());
        }
    }

    /// Something in the server failed. It goes on, and what it says can lack something.
    fn failed(&mut self, failures: &[String]) {
        for failure in failures {
            let mut paths = self.files.iter();
            let about = paths.clone().find(|path| failure.contains(path.as_str()));
            let Some(path) = about.or(paths.next()) else {
                return;
            };
            let first = failure.lines().next().unwrap_or_default();
            let message = format!("the analyzer failed in the middle: {first}");
            let open = Open::file(path.clone(), Why::Undecided, message);
            if !self.open.contains(&open) {
                self.open.push(open);
            }
        }
    }

    /// What the server has said about the files of this look.
    fn said(&mut self) -> Answer<Vec<Checked>> {
        let analysed = |checked: &&Checked| matches!(checked, Checked::Analysed(_));
        let analysed = self.all.iter().filter(analysed).count();
        self.has_said |= analysed > self.bare.len();
        if let Some(first) = self.bare.first()
            && !self.has_said
        {
            return Err(Refusal::new(Reason::NotInstalled, first.message.clone()));
        }
        self.open.append(&mut self.bare);
        let (all, open) = (mem::take(&mut self.all), mem::take(&mut self.open));
        Ok(Found::new(all, open))
    }

    /// The files that somebody has written while the server worked.
    fn changed(self) -> Vec<Open> {
        let root = self.context.root();
        let mut read = Vec::from_iter(self.read);
        let absent = self.absent.into_iter();
        read.extend(absent.filter(|path| root.absolute(path).is_file()));
        self.context.changed(&read)
    }
}

#[cfg(test)]
mod tests;
