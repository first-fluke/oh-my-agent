//! What is wrong in some files, by the analyzer of the SDK that the project runs with.

use std::collections::{BTreeMap, HashSet};
use std::path::Path;

use oma_code_core::{
    Answer, Checked, Context, Diagnostic, Found, Open, ProjectPath, Reason, Refusal, Severity,
    TextToCheck, Why,
};

use crate::analyzer::{Analyzer, Finding, Said};
use crate::paths;
use crate::sdk::Sdk;
use crate::settings::Settings;
use crate::syntax::arena::Arena;
use crate::world::{F, World, found};

/// The packages and the options that count for a file. The server can work with one of each at a time.
type Setup<'a> = [Option<&'a str>; 2];

pub fn diagnostics(context: &Context, texts: &[TextToCheck]) -> Answer<Vec<Checked>> {
    context.set_lasting("the analyzer still reads the SDK and the packages of this project");
    let sdk = Sdk::of(context)?;
    let arena = Arena::default();
    let mut check = Check {
        context,
        texts,
        all: texts.iter().map(|_| Checked::Excluded).collect(),
        open: Vec::new(),
        bare: Vec::new(),
        read: HashSet::new(),
        folders: HashSet::new(),
    };
    let mut started = None;
    let mut begun: Option<Setup> = None;
    let mut others = BTreeMap::new();
    for round in rounds(texts) {
        let asked = round.iter().map(|&number| &texts[number]);
        others.extend(asked.filter_map(|asked| Some((&asked.path, asked.text.as_deref()?))));
        let world = World::new(&arena, context, None, None);
        let changed = others.iter().map(|(path, text)| {
            world.put(path, text);
            (world.own_file(path).path, *text)
        });
        let changed: Vec<_> = changed.collect();
        let mut settings = Settings::new(&world, sdk.number());
        let (yaml, dart) = check.sort(&world, &mut settings, round);
        if yaml.is_empty() && dart.is_empty() {
            continue;
        }
        let analyzer = match &mut started {
            Some(analyzer) => analyzer,
            None => started.insert(Analyzer::start(context, &sdk)?),
        };
        if !changed.is_empty() {
            analyzer.set_texts(&changed)?;
        }
        // The server reads settings only when it begins.
        if !yaml.is_empty() || changed.iter().any(|(path, _)| !path.ends_with(".dart")) {
            analyzer.set_roots(&[])?;
            begun = None;
        }
        if !yaml.is_empty() {
            let files = yaml.iter().map(|(_, file)| (file.path, world.text(file)));
            let said = analyzer.check_yaml(&files.collect::<Vec<_>>())?;
            check.judge(&world, yaml, said);
        }
        for (setup, files) in dart {
            if begun != Some(setup) {
                let mut roots = files.iter().map(|(_, file)| file.path);
                let on_disk = roots.clone().find(|path| Path::new(path).is_file());
                let root = on_disk.or(roots.next()).unwrap_or_default();
                analyzer.set_roots(&[root])?;
                begun = Some(setup);
            }
            // The server has to know the library of a part that says only its name.
            let folder = settings.folder(paths::folder(files[0].1.path));
            let project = settings.project(folder.config);
            let libraries = files
                .iter()
                .filter_map(|(_, file)| project.library_by_name(file));
            let libraries: Vec<_> = libraries.map(|library| library.path).collect();
            analyzer.check(&libraries)?;

            let paths: Vec<_> = files.iter().map(|(_, file)| file.path).collect();
            let said = analyzer.check(&paths)?;
            check.judge(&world, files, said);
        }
        check.failed(&analyzer.failures());
    }
    if let Some(analyzer) = started {
        analyzer.finish(context);
    }
    check.answer()
}

/// First the files as they are on disk, then all other texts together: when a change goes over several files, the
/// earlier text of one means something only beside those of the others. One more text for the same file has to wait for
/// the next round.
fn rounds(texts: &[TextToCheck]) -> Vec<Vec<usize>> {
    let (now, mut others): (Vec<_>, Vec<_>) =
        (0..texts.len()).partition(|&number| texts[number].text.is_none());
    let mut rounds = vec![now];
    while !others.is_empty() {
        let mut seen = HashSet::new();
        let (round, later) = others
            .into_iter()
            .partition(|&number| seen.insert(&texts[number].path));
        rounds.push(round);
        others = later;
    }
    rounds
}

/// What is known so far.
struct Check<'c> {
    context: &'c Context,
    texts: &'c [TextToCheck],
    /// For each text.
    all: Vec<Checked>,
    open: Vec<Open>,
    /// About the texts whose packages are not installed. Nobody can say anything about these.
    bare: Vec<Open>,
    /// Asked files as they are on the disk, and the folders of the project from which the analyzer reads others.
    read: HashSet<ProjectPath>,
    folders: HashSet<ProjectPath>,
}

type Files<'a> = Vec<(usize, F<'a>)>;

impl Check<'_> {
    /// Which of these texts the server is asked about: first files in YAML, then those in Dart.
    fn sort<'a>(
        &mut self,
        world: &World<'a>,
        settings: &mut Settings<'_, 'a>,
        round: Vec<usize>,
    ) -> (Files<'a>, BTreeMap<Setup<'a>, Files<'a>>) {
        let mut yaml = Vec::new();
        let mut dart = BTreeMap::<_, Vec<_>>::new();
        let mut packages = HashSet::new();
        for number in round {
            let TextToCheck { path, text: other } = &self.texts[number];
            let file = world.own_file(path);
            if settings.leaves_out(file) {
                continue;
            }
            self.all[number] = Checked::Analysed(Vec::new());
            if other.is_none() {
                if let Err(unread) = self.context.read(path) {
                    self.open.push(unread.into());
                    continue;
                }
                self.read.insert(path.clone());
            }
            let folder = settings.folder(paths::folder(file.path));
            if let Some(message) = folder.is_bare.as_deref() {
                let open = Open::file(path.clone(), Why::Missing, message);
                self.bare.push(open);
                continue;
            }
            if packages.insert([folder.config, folder.pubspec].map(|file| Some(file?.path))) {
                let project = settings.project(folder.config);
                self.uses(world, folder.pubspec, project.packages.folders());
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

    /// The analyzer reads from the package of an asked file, and from all that it can import.
    fn uses<'a>(
        &mut self,
        world: &World<'a>,
        pubspec: Option<F<'a>>,
        packages: impl Iterator<Item = &'a str>,
    ) {
        let own = pubspec.and_then(|pubspec| world.own(paths::folder(pubspec.path)));
        let others = packages.filter_map(|folder| world.own(folder));
        // Without a package below the root, it is the whole project.
        let folders = others.chain([own.unwrap_or_default()]);
        let folders = folders.filter_map(|folder| ProjectPath::new(folder).ok());
        self.folders.extend(folders);
    }

    fn judge<'a>(&mut self, world: &World<'a>, files: Files<'a>, said: Vec<Said>) {
        for ((number, file), said) in files.into_iter().zip(said) {
            let path = &self.texts[number].path;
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
                }
            });
            self.all[number] = Checked::Analysed(found.collect());
        }
    }

    /// Something in the server failed. It goes on, and what it says can lack something.
    fn failed(&mut self, failures: &[String]) {
        for failure in failures {
            let mut paths = self.texts.iter().map(|asked| &asked.path);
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

    fn answer(mut self) -> Answer<Vec<Checked>> {
        let analysed = |checked: &&Checked| matches!(checked, Checked::Analysed(_));
        if let Some(first) = self.bare.first()
            && self.all.iter().filter(analysed).count() == self.bare.len()
        {
            return Err(Refusal::new(Reason::NotInstalled, first.message.clone()));
        }
        self.open.append(&mut self.bare);
        let is_read = |path: &ProjectPath| {
            let above = |folder: &ProjectPath| (!folder.is_root()).then(|| folder.folder());
            let mut folders = std::iter::successors(Some(path.folder()), above);
            let matters = matches!(path.extension(), Some("dart" | "yaml" | "lock" | "json"));
            matters && folders.any(|folder| self.folders.contains(&folder))
        };
        let files = found(self.context.files());
        self.read.extend(files.into_iter().filter(is_read));
        let read = Vec::from_iter(self.read);
        self.open.extend(self.context.changed(&read));
        Ok(Found::new(self.all, self.open))
    }
}

#[cfg(test)]
mod tests;
