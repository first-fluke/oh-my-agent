//! A project as `ty` has it in memory, and its threads.

use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering, fence};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, Builder, ScopedJoinHandle, available_parallelism};
use std::time::{Duration, Instant};

use rayon::ThreadPoolBuilder;
use ruff_db::Db as _;
use ruff_db::files::{File, system_path_to_file};
use ruff_db::system::SystemPath;
use ruff_ranged_value::{RangedValue, ValueSource};
use serde::de::value::MapDeserializer;
use serde_json::Value;
use ty_combine::Combine;
use ty_project::metadata::Options;
use ty_project::{CheckMode, Db as _, ProjectDatabase, ProjectMetadata, UseUv};
use ty_python_semantic::default_lint_registry;

use crate::ahead::Ahead;
use crate::findings;
use crate::followed;
use crate::places::{self, safely};
use crate::said::{About, Finding, Looked, Said};
use crate::system::{Files, Known, Read};

/// As many threads as the server of `ty` has at most.
const THREADS: usize = 4;

/// So many are at work when a check does one file after the other: itself, and those that read [ahead](Ahead) for it. With
/// one more it takes 8 % less time and 5 % more memory.
const READERS: usize = 2;

/// The stack of each thread that works with `ty`, in bytes. The thread that answers a question has as much: `ty` goes some
/// calls deeper for each level of the code, and each of them can be the one that comes to the deepest text. Only what is
/// used of it takes memory, on Windows as well: there the rest is reserved and no more.
pub const ROOM: usize = 512 * 1024 * 1024;

/// So much time is between two looks at the memory.
const LOOK: Duration = Duration::from_millis(5);

/// How to look at a project.
#[derive(Debug)]
pub struct Settings {
    /// Here, and in the folders above, `ty` looks for the settings of the project.
    pub folder: String,
    /// The virtual environment, when it is not the usual one of the project.
    pub environment: Option<String>,
    /// It takes the texts from here first, and only then from the disk.
    pub known: Known,
    /// They look like those in `ty.toml`, and count more than the project's own.
    pub own: Value,
    /// Does one thing after the other. Otherwise, where types need each other in a circle, it depends on the fastest
    /// thread whether there is an error, and how `ty` words it.
    pub is_steady: bool,
    /// Of the files that nobody has [written](Project::write) it reads only what others see of them, see
    /// [`brief`](crate::brief). Every line stays where it is, but an offset can be another one. So this is for what is
    /// wrong in the written ones, and for no place in others. It also notes what it has [read](Project::read).
    pub is_brief: bool,
    /// May other threads read ahead what a check needs probably, and not only what it needs for certain? The answer is
    /// the same, but not [what was read](Project::read).
    pub may_guess: bool,
    /// With more memory than this, in MB, the question ends.
    pub limit_mb: u32,
    /// How much this process has now.
    pub has_mb: fn() -> u32,
    /// How much of that nobody uses.
    pub free_mb: fn() -> u32,
}

pub struct Project {
    db: ProjectDatabase,
    settings: Settings,
    room: Room,
    /// So many lines were in the log when it began.
    lines: usize,
}

/// How far the memory of the process may grow, in MB.
#[derive(Clone, Copy)]
struct Room {
    /// With more than this in use it is time for an empty one, see [`all`](Project::all).
    most: u32,
    /// When the process has more than this, the threads do not even end what they are at.
    end: u32,
}

/// The last project that nobody asks any more, see [`Project::leave`].
static LEFT: Mutex<Option<ProjectDatabase>> = Mutex::new(None);

impl Project {
    /// Reads the settings. Files are read when somebody asks about them.
    pub fn begin(settings: Settings) -> Said<Self> {
        let folder = SystemPath::new(&settings.folder);
        let (environment, known) = (settings.environment.clone(), settings.known.clone());
        let mut files = Files::new(folder, environment, known);
        files.read = settings.is_brief.then(Arc::default);
        let db = safely(|| open(&settings, files))??;
        Ok(Self {
            db,
            room: Room::now(&settings),
            settings,
            lines: followed::listen(),
        })
    }

    /// Forgets everything but the texts that somebody has written.
    fn renew(&mut self) -> Said<()> {
        let files = self.files().clone();
        self.db = safely(|| open(&self.settings, files))??;
        self.room = Room::now(&self.settings);
        Ok(())
    }

    /// Nobody asks this one any more. In a process that ends with its question it only has to make room for another
    /// one: to take apart what `ty` has in memory takes longer than some questions.
    pub fn leave(self) {
        *LEFT.lock().unwrap_or_else(PoisonError::into_inner) = Some(self.db);
    }

    /// Makes room for another one.
    pub fn clear() {
        drop(LEFT.lock().unwrap_or_else(PoisonError::into_inner).take());
    }

    /// The files in which imports were followed since it began. There can be others among them, of another project that
    /// somebody looks at in the same time.
    pub fn followed(&self) -> Vec<String> {
        followed::files(self.lines)
    }

    /// The files that it has read since it began. Nothing when it does not [note](Settings::is_brief) them.
    pub fn read(&self) -> Option<Vec<(String, Read)>> {
        let read = self.files().read.as_ref()?;
        let read = read.lock().unwrap_or_else(PoisonError::into_inner);
        let read = read.iter();
        let read = read.map(|(file, read)| (file.to_string(), read.clone()));
        Some(read.collect())
    }

    fn files(&self) -> &Files {
        let files = self.db.system().as_any().downcast_ref();
        files.expect("the files that it began with")
    }

    fn files_mut(&mut self) -> &mut Files {
        let files = self.db.system_mut().as_any_mut().downcast_mut();
        files.expect("the files that it began with")
    }

    /// Another text for a file than the one on the disk.
    pub fn write(&mut self, file: &str, text: &str) -> Said<()> {
        safely(|| self.put(file, text))
    }

    /// A change of text alone does not tell the import resolver that a module appeared or disappeared.
    pub fn set_present(&mut self, file: &str, present: bool) -> Said<()> {
        safely(|| {
            let file = SystemPath::new(file);
            if let Some(parent) = file.parent()
                && self.files_mut().set_present(parent, file, present)
            {
                // A failed import may have read only the directory, never the file.
                File::sync_path_only(&mut self.db, parent);
                File::sync_path_only(&mut self.db, file);
            }
        })
    }

    fn put(&mut self, file: &str, text: &str) {
        let file = SystemPath::new(file);
        self.files_mut().write(file, text);
        // Only the text of a source file changes. This is the part of `apply_changes` that
        // updates its revision without checking the environment, settings and ignore files.
        File::sync_path_only(&mut self.db, file);
    }

    /// The same question about many places: files, and the offsets in them.
    pub fn look(&mut self, about: About, places: &[(String, Vec<u32>)]) -> Said<Looked> {
        let parts = places::parts(places);
        let known = self.all(
            &parts,
            |_, _, _| {},
            |db, part| places::look(db, about, part),
        );
        known.map(places::together)
    }

    /// What is wrong in these files. When it [reads only a part](Settings::is_brief) of the files on the disk, somebody
    /// has to have written each of these.
    pub fn check(&mut self, files: &[String]) -> Said<Vec<Said<Vec<Finding>>>> {
        // With more threads `ty` does parts of a file at the same time. That takes more memory and hardly less time.
        start_threads(1);
        let (has_mb, half) = (self.settings.has_mb, self.settings.limit_mb / 2);
        let may_guess = self.settings.may_guess;
        let prepare = |db: &mut ProjectDatabase, files: &[(usize, &String)], together: usize| {
            let files = files.iter().filter_map(|(_, file)| show(db, file));
            let files = Vec::from_iter(files);
            // Several files have a thread each, and are helped only before they begin.
            let readers = if together == 1 { READERS } else { together };
            let has_room = move || may_guess && has_mb() < half;
            Ahead::begin(db, &files, together, readers.min(threads()), has_room)
        };
        self.all(files, prepare, |db, file| findings::of(db, file))
    }

    /// Does this work for all of them, and gives the results in their order.
    ///
    /// `ty` keeps whatever it works out. When that has become too much, an empty one goes on with those that are left.
    /// It works out some things once more, but the question has an answer. Each one is prepared for those that are left,
    /// and hears how many of them it does at the same time. What this gives lasts until the work ends.
    fn all<P: Sync, T: Send, A>(
        &mut self,
        all: &[P],
        prepare: impl Fn(&mut ProjectDatabase, &[(usize, &P)], usize) -> A,
        work: impl Fn(&ProjectDatabase, &P) -> T + Sync,
    ) -> Said<Vec<T>> {
        let mut known = Vec::from_iter(all.iter().map(|_| None));
        let mut left = Vec::from_iter(all.iter().enumerate());
        let mut is_full = self.room.is_full(&self.settings);
        // Without others this thread does the work itself.
        let is_one = self.settings.is_steady || all.len() == 1;
        let mut others = if is_one { 0 } else { threads() };
        while !left.is_empty() {
            if is_full {
                self.renew()?;
            }
            is_full = true;
            let prepared = prepare(&mut self.db, &left, others.max(1));
            let done = self.some(&left, others, &work);
            drop(prepared);
            if done.is_empty() {
                // Together they are too much, so from here on it is one after the other.
                others = 1;
            }
            for (number, result) in done {
                known[number] = Some(result);
            }
            left.retain(|(number, _)| known[*number].is_none());
        }
        Ok(known.into_iter().flatten().collect())
    }

    /// The same for as many of them as there is memory for.
    ///
    /// Nothing new begins when there is little left. One of them can take a lot by itself, too: when it gets really
    /// short, threads that work side by side give up what they are at. A single one always does at least one of them.
    fn some<P: Sync, T: Send>(
        &mut self,
        left: &[(usize, &P)],
        others: usize,
        work: impl Fn(&ProjectDatabase, &P) -> T + Sync,
    ) -> Vec<(usize, T)> {
        let (settings, room) = (&self.settings, self.room);
        let (next, is_over) = (AtomicUsize::new(0), AtomicBool::new(false));
        let run = |db: ProjectDatabase| {
            let mut done = Vec::new();
            let mut looked = None::<Instant>;
            loop {
                let is_time = looked.is_none_or(|looked| looked.elapsed() > LOOK);
                if is_time && next.load(Ordering::Relaxed) > 0 {
                    if room.is_full(settings) {
                        break;
                    }
                    looked = Some(Instant::now());
                }
                let Some((number, one)) = left.get(next.fetch_add(1, Ordering::Relaxed)) else {
                    break;
                };
                let result = catch_unwind(AssertUnwindSafe(|| work(&db, one)));
                // Then this can be the end of the step, or of one that it waited for, and no result.
                fence(Ordering::Acquire);
                if is_over.load(Ordering::Relaxed) {
                    break;
                }
                let result = result.unwrap_or_else(|panic| resume_unwind(panic));
                done.push((*number, result));
            }
            done
        };
        thread::scope(|scope| {
            // Nobody sends anything here. It is closed when the last thread ends.
            let (works, working) = mpsc::channel::<()>();
            let start = |_| {
                let (db, works, run) = (self.db.clone(), works.clone(), &run);
                let work = move || {
                    let _works = works;
                    run(db)
                };
                let thread = Builder::new().stack_size(ROOM);
                thread.spawn_scoped(scope, work).ok()
            };
            // With fewer threads it only takes longer.
            let others = Vec::from_iter((0..others.min(left.len())).filter_map(start));
            if others.is_empty() {
                return run(self.db.clone());
            }
            drop(works);
            while working.recv_timeout(LOOK) == Err(RecvTimeoutError::Timeout) {
                if others.len() > 1 && (settings.has_mb)() > room.end {
                    is_over.store(true, Ordering::Relaxed);
                    fence(Ordering::Release);
                    end_all(&mut self.db);
                }
            }
            let done = others.into_iter().map(ScopedJoinHandle::join);
            done.flat_map(|done| done.unwrap_or_else(|panic| resume_unwind(panic)))
                .collect()
        })
    }
}

/// Everybody who works with a copy of this one gives up the next time that something is looked up. It waits until they
/// have let go of their copies.
///
/// `ty` ends its threads in the same way. A token for each of them would not do: nobody hears it in a place where there
/// could be a circle, and so not while types are inferred.
fn end_all(db: &mut impl ruff_db::Db) {
    db.trigger_cancellation();
}

/// So many work at the same time.
fn threads() -> usize {
    available_parallelism().map_or(1, usize::from).min(THREADS)
}

impl Room {
    /// For one that is empty now. It may take two thirds of what nobody uses.
    ///
    /// The process can have more than what is in use then: a free block is only good for one size. In half of the rest
    /// the threads may go on with what they are at, and the other half is for what they take between two looks at the
    /// memory. So only a step that is too large by itself comes to the limit.
    fn now(settings: &Settings) -> Self {
        if settings.is_steady {
            let (most, end) = (u32::MAX, u32::MAX);
            return Self { most, end };
        }
        let (limit, has) = (settings.limit_mb, (settings.has_mb)());
        let uses = has.saturating_sub((settings.free_mb)());
        let most = uses + limit.saturating_sub(uses) / 3 * 2;
        // What the last one had is free now, but the process still has it.
        let has = most.max(has);
        let end = has + limit.saturating_sub(has) / 2;
        Self { most, end }
    }

    /// There is none left for another step. What is free does not count, unless the process comes near its limit
    /// because nobody can use it.
    fn is_full(self, settings: &Settings) -> bool {
        let has = (settings.has_mb)();
        has.saturating_sub((settings.free_mb)()) > self.most || has > self.end
    }
}

/// `ty` with nothing in memory yet but the settings.
fn open(settings: &Settings, mut files: Files) -> Said<ProjectDatabase> {
    let folder = SystemPath::new(&settings.folder);
    let wrong = |error: &dyn std::fmt::Display| {
        format!("cannot work with the settings of this project: {error:#}")
    };
    let mut metadata = ProjectMetadata::discover(folder, &files).map_err(|e| wrong(&e))?;
    // Without this the settings of a project could start `uv`, and that could want the network.
    let no_uv = RangedValue::new(UseUv::Off, ValueSource::Editor);
    let own = own_settings(&settings.own)?;
    metadata.set_override_options(Options::from_uv_mode(Some(no_uv)).combine(own));
    metadata
        .apply_configuration_files(&files)
        .map_err(|e| wrong(&e))?;
    files.is_brief = settings.is_brief && !needs_bodies(&metadata);
    let mut db = ProjectDatabase::fallible(metadata, files).map_err(|e| wrong(&e))?;
    db.set_check_mode(CheckMode::OpenFiles);
    Ok(db)
}

/// Only a file that somebody has shown is checked. Nothing when the settings leave it out.
fn show(db: &mut ProjectDatabase, file: &str) -> Option<File> {
    let path = SystemPath::new(file);
    let project = db.project();
    let file = system_path_to_file(db, path).ok()?;
    if !project.is_file_included(db, path).is_included() {
        return None;
    }
    project.open_file(db, file);
    Some(file)
}

/// Does a setting, also one for a few files only, say that a function returns what its body does?
fn needs_bodies(metadata: &ProjectMetadata) -> bool {
    let options = metadata.to_merged_options();
    let options = serde_json::to_string(options.options());
    options.map_or(true, |options| {
        options.contains(r#""return-type-inference":"always""#)
    })
}

/// The threads among which `ty` itself divides work.
fn start_threads(count: usize) {
    let threads = ThreadPoolBuilder::new().num_threads(count);
    // It fails when they are there already.
    let _ = threads.stack_size(ROOM).build_global();
}

/// What `oma-code` sets itself, on top of what the project says.
fn own_settings(settings: &Value) -> Said<Options> {
    let mut settings = settings.as_object().cloned().unwrap_or_default();
    settings.insert("overrides".to_owned(), followed::everywhere());
    let settings = MapDeserializer::new(settings.into_iter());
    let settings =
        Options::deserialize_with(ValueSource::Editor, settings, default_lint_registry());
    settings.map_err(|error: serde_json::Error| {
        format!("does not know a setting of `oma-code`: {error}")
    })
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicU32;

    use oma_code_core::{SourceText, testing, with_room};
    use serde_json::json;

    use super::*;
    use crate::said::{File, Found, Severity};

    /// A project with these files, and `ty` with it in memory.
    fn begun(files: &[(&str, &str)]) -> (testing::Project, Project) {
        let project = testing::Project::new(files);
        let begun = begun_with(&project, json!({}), false);
        (project, begun)
    }

    fn begun_with(project: &testing::Project, own: Value, is_brief: bool) -> Project {
        let begun = Project::begin(Settings {
            folder: absolute(project, ""),
            environment: None,
            // As a question has the texts of its project.
            known: Known::new(|file| {
                let bytes = std::fs::read(file).ok()?;
                Some(Arc::new(SourceText::from_bytes(bytes)))
            }),
            own,
            is_steady: false,
            is_brief,
            may_guess: true,
            limit_mb: 1000,
            has_mb: || 0,
            free_mb: || 0,
        });
        begun.unwrap()
    }

    /// Written as `ty` writes it, on Windows as well.
    fn absolute(project: &testing::Project, file: &str) -> String {
        let mut path = project.root().path().to_owned();
        path.extend(file.split('/'));
        path.to_str().unwrap().to_owned()
    }

    /// The places that `ty` finds for one place, each with its file.
    fn found(looked: &Looked, number: usize) -> Vec<(&File, u32, u32)> {
        let found = looked.found[number].as_ref().unwrap().iter();
        found
            .map(|Found(file, from, to)| (&looked.files[*file], *from, *to))
            .collect()
    }

    /// `ty` itself leads from there to what the function has under this name.
    #[test]
    fn attributes_in_a_pattern() {
        let text =
            "def pay(cart, total):\n    match cart:\n        case Cart(total=[total]): ...\n";
        let (project, mut ty) = begun(&[("cart.py", text)]);
        let file = absolute(&project, "cart.py");
        let places = [text.find("total="), text.rfind("total")].map(|at| at.unwrap() as u32);
        for about in [About::Declaration, About::Definition] {
            let looked = ty.look(about, &[(file.clone(), places.into())]).unwrap();
            assert_eq!(found(&looked, 0), []);
            let own = found(&looked, 1);
            assert!(own.iter().any(|(_, from, _)| *from == places[1]), "{own:?}");
        }
    }

    #[test]
    fn every_way_to_write_a_text() {
        let mark = "\u{feff}# é\nsize = 1\nsize\n";
        let wide: Vec<u8> = mark.encode_utf16().flat_map(u16::to_le_bytes).collect();
        for bytes in [mark.as_bytes(), &wide] {
            let (project, mut ty) = begun(&[("b.py", "from a import size\n")]);
            let [a, b] = ["a.py", "b.py"].map(|file| absolute(&project, file));
            std::fs::write(&a, bytes).unwrap();
            let places = [(a.clone(), vec![14]), (b, vec![14])];
            let looked = ty.look(About::Definition, &places).unwrap();
            for number in 0..2 {
                assert_eq!(found(&looked, number), [(&File::Disk(a.clone()), 5, 9)]);
            }
        }
    }

    /// Whoever asks where a parameter is declared gets the fixture that it stands for, as with its definition.
    #[test]
    fn names_that_declare_themselves() {
        let test = "def test_size(cart, size):\n    cart\n";
        let project = testing::Project::new(&[
            ("site/_pytest/__init__.pyi", ""),
            (
                "site/_pytest/fixtures.pyi",
                "def fixture(function=...): ...\n",
            ),
            (
                "site/pytest/__init__.pyi",
                "from _pytest.fixtures import fixture as fixture\n",
            ),
            (
                "conftest.py",
                "import pytest\n@pytest.fixture\ndef cart(): ...\n",
            ),
            ("test_cart.py", test),
            ("cart.pyi", "size: int\n"),
        ]);
        let site = absolute(&project, "site");
        let mut ty = begun_with(
            &project,
            json!({ "environment": { "extra-paths": [site] } }),
            false,
        );
        let [conftest, tests, stub] =
            ["conftest.py", "test_cart.py", "cart.pyi"].map(|file| absolute(&project, file));
        let places = [(tests.clone(), vec![14, 20, 31]), (stub.clone(), vec![0])];
        let looked = ty.look(About::Declaration, &places).unwrap();
        for (number, (file, from)) in [(conftest, 34), (tests.clone(), 20), (tests, 14), (stub, 0)]
            .into_iter()
            .enumerate()
        {
            let file = File::Disk(file);
            assert_eq!(found(&looked, number), [(&file, from, from + 4)]);
        }
    }

    #[test]
    fn settings_that_ty_does_not_know() {
        let begun = Project::begin(Settings {
            folder: std::env::temp_dir().to_str().unwrap().to_owned(),
            environment: None,
            known: Known::default(),
            own: json!({ "colour": 1 }),
            is_steady: false,
            is_brief: false,
            may_guess: false,
            limit_mb: 1000,
            has_mb: || 0,
            free_mb: || 0,
        });
        let why = begun.map(drop).unwrap_err();
        assert!(why.contains("colour"), "{why}");
    }

    #[test]
    fn places_that_are_not_there() {
        let (project, mut ty) = begun(&[("a.py", "é = 1\n")]);
        let [a, b] = ["a.py", "b.py"].map(|file| absolute(&project, file));
        let places = [(a.clone(), vec![0, 1, 99]), (b, vec![0])];
        let looked = ty.look(About::Declaration, &places).unwrap();
        assert_eq!(found(&looked, 0), [(&File::Disk(a), 0, 2)]);
        for (number, why) in [(1, "changed"), (2, "changed"), (3, "is not there")] {
            let said = looked.found[number].as_ref().unwrap_err();
            assert!(said.contains(why), "{said}");
        }
    }

    #[test]
    fn a_mistake_of_ty_at_one_place() {
        let (project, ty) = begun(&[("a.py", "size = 1\n")]);
        let places = [(absolute(&project, "a.py"), vec![0, 5, 7])];
        let found = places::one_by_one(&ty.db, &places::parts(&places)[0], |_, place| {
            assert_ne!(place.to_u32(), 5, "nobody knows this type");
            vec![]
        });
        let [Ok(_), Err(said), Ok(_)] = &found[..] else {
            panic!("only the second one fails: {found:?}");
        };
        for part in ["project.rs", "nobody knows this type"] {
            assert!(said.contains(part), "{said}");
        }
    }

    #[test]
    fn errors_and_hints() {
        let text = "import os\nsize: str = 1\ndef f(cart: 'Cart'):\n    return\n    size\n";
        let (project, mut ty) = begun(&[("a.py", text), ("b.py", "")]);
        let files = ["a.py", "b.py", "c.py"].map(|file| absolute(&project, file));
        let said = ty.check(&files).unwrap();
        let [Ok(found), Ok(nothing), Err(missing)] = &said[..] else {
            panic!("{said:?}");
        };
        assert_eq!(nothing, &[]);
        assert!(missing.contains("is not there"), "{missing}");
        let brief = found.iter().map(|found| {
            let (from, to) = (found.from as usize, found.to as usize);
            (&text[from..to], found.severity, found.code.as_deref())
        });
        assert_eq!(
            Vec::from_iter(brief),
            [
                ("1", Severity::Error, Some("invalid-assignment")),
                ("Cart", Severity::Error, Some("unresolved-reference")),
                ("cart", Severity::Hint, None),
                ("size", Severity::Hint, None),
            ]
        );
    }

    #[test]
    fn an_importer_sees_each_text_of_a_module() {
        let original = "size = 1\n";
        let (project, mut ty) = begun(&[
            ("cart.py", original),
            ("main.py", "from cart import size\ncount: int = size\n"),
        ]);
        let cart = absolute(&project, "cart.py");
        let main = [absolute(&project, "main.py")];
        let errors = |ty: &mut Project| ty.check(&main).unwrap().remove(0).unwrap();
        assert!(errors(&mut ty).is_empty());
        ty.write(&cart, "size = 'one'\n").unwrap();
        let found = errors(&mut ty);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].code.as_deref(), Some("invalid-assignment"));
        ty.write(&cart, original).unwrap();
        assert!(errors(&mut ty).is_empty());
    }

    /// The files that this work reads when these have other texts than those on the disk, and whether that was a guess. It
    /// gets them in this order.
    fn read_by(
        project: &testing::Project,
        own: &Value,
        asked: &[(&str, &str)],
        work: impl FnOnce(&ProjectDatabase, &[ruff_db::files::File]),
    ) -> Vec<(String, bool)> {
        let mut ty = begun_with(project, own.clone(), true);
        let asked = asked.iter().map(|(file, text)| {
            let file = absolute(project, file);
            ty.write(&file, text).unwrap();
            file
        });
        let asked = Vec::from_iter(asked);
        let asked = asked.iter().map(|file| show(&mut ty.db, file).unwrap());
        let asked = Vec::from_iter(asked);
        work(&ty.db, &asked);
        // Also the settings of the environment.
        let read = ty.read().unwrap().into_iter();
        let read = read.filter(|(file, _)| file.ends_with(".py"));
        let mut read = Vec::from_iter(read.map(|(file, read)| (file, read.is_guess)));
        read.sort();
        read
    }

    /// What a check reads for certain.
    #[test]
    fn what_is_read_ahead() {
        let text = "\
import plain, package.other
from cart import total, size
from tools import *
from package import part
from ignored import x
from gone import x
if size:
    from one import x
else:
    from two import x
def pay():
    from .three import x
class Shop:
    from shop.four import x
";
        let needed = [
            "cart",
            "one",
            "package/__init__",
            "shop/__init__",
            "shop/four",
            "shop/main",
            "shop/three",
            "tools",
            "two",
        ];
        let others = ["ignored", "package/other", "package/part", "plain"];
        let files = needed.iter().chain(&others);
        let files = Vec::from_iter(files.map(|file| (format!("{file}.py"), "total = size = 1\n")));
        let files = Vec::from_iter(files.iter().map(|(file, text)| (file.as_str(), *text)));
        let project = testing::Project::new(&files);
        let own = json!({ "analysis": { "replace-imports-with-any": ["ignored"] } });
        let asked = [("shop/main.py", text)];
        let needed = needed.map(|file| (absolute(&project, &format!("{file}.py")), false));
        for threads in [1, 3] {
            let ahead = read_by(&project, &own, &asked, |db, asked| {
                // There is no room for a guess.
                Ahead::begin(db, asked, 1, threads, || false).wait();
            });
            assert_eq!(ahead, needed, "{threads}");
        }
        let main = absolute(&project, "shop/main.py");
        let check = |db: &ProjectDatabase, _: &[_]| drop(findings::of(db, &main).unwrap());
        assert_eq!(read_by(&project, &own, &asked, check), needed);
    }

    /// Behind the imports the helpers go by names. They say so, because the check perhaps does not need these files.
    #[test]
    fn where_names_lead() {
        const MAIN: &str = "\
import shop.prices
import shop.taxes as taxes
from cart import Cart, pay, rate
from names import far, least, one, own
from package import part
shop.prices.low, taxes.high, part.count
Cart().total, Cart().count, pay(1).paid, rate.name
def show(it):
    it.other
";
        const CART: &str = "\
from amounts import Amount
from base import Item
from rare import Rare
from rates import Rate
from results import Result
from seldom import Seldom
class Cart(Item):
    total: Amount
    other: Rare
    size: Seldom
def pay(amount) -> Result: ...
def unused() -> Seldom: ...
rate: Rate = Rate()
";
        // Another `total` is meant than the one of `Cart`.
        const AMOUNTS: &str = "\
from seldom import Seldom
class Amount:
    total: Seldom
";
        // Somebody asks a class below for this.
        const BASE: &str = "\
from counts import Count
class Item:
    count: Count
";
        const NAMES: &str = "\
from circle import one
from outside import far
from stars import least
from tool import own
";
        let files = [
            ("for certain", "main.py", ""),
            ("for certain", "second.py", ""),
            ("for certain", "cart.py", CART),
            ("for certain", "later.py", "x = 1\n"),
            ("for certain", "names.py", NAMES),
            ("for certain", "package/__init__.py", ""),
            ("probably", "amounts.py", AMOUNTS),
            ("probably", "base.py", BASE),
            ("probably", "circle.py", "from names import one\n"),
            ("probably", "counts.py", "class Count: ...\n"),
            ("probably", "digits.py", "least = 1\n"),
            ("probably", "package/part.py", "count = 1\n"),
            ("probably", "rates.py", "class Rate:\n    name = 1\n"),
            ("probably", "results.py", "class Result:\n    paid = 1\n"),
            ("probably", "shop/__init__.py", ""),
            ("probably", "shop/prices.py", "low = 1\n"),
            ("probably", "shop/taxes.py", "high = 1\n"),
            ("probably", "site-packages/parts.py", "own = 1\n"),
            ("probably", "site-packages/tool.py", "from parts import *\n"),
            ("probably", "stars.py", "from digits import *\n"),
            // Only another object is asked for this.
            ("needlessly", "rare.py", "class Rare: ...\n"),
            ("nobody", "seldom.py", "class Seldom: ...\n"),
        ];
        let project = testing::Project::new(&files.map(|(_, file, text)| (file, text)));
        let outside = testing::Project::new(&[("outside.py", "far = 1\n")]);
        let paths = [absolute(&outside, ""), absolute(&project, "site-packages")];
        let own = json!({ "environment": { "extra-paths": paths } });
        let asked = [("main.py", MAIN), ("second.py", "from later import x\n")];
        let those = |read: &[(&str, bool)]| {
            let of = |(kind, is_guess): &(&str, bool)| {
                let files = files.iter().filter(|(who, ..)| who == kind);
                let files = files.map(|(_, file, _)| (absolute(&project, file), *is_guess));
                let outside = (*kind == "probably").then(|| absolute(&outside, "outside.py"));
                Vec::from_iter(files.chain(outside.map(|file| (file, *is_guess))))
            };
            let mut files = Vec::from_iter(read.iter().flat_map(of));
            files.sort();
            files
        };
        let help = |together| {
            read_by(&project, &own, &asked, |db, asked| {
                Ahead::begin(db, asked, together, 3, || true).wait();
            })
        };
        assert_eq!(help(2), those(&[("for certain", false)]));
        let all = [
            ("for certain", false),
            ("probably", true),
            ("needlessly", true),
        ];
        assert_eq!(help(1), those(&all));
        let check = read_by(&project, &own, &asked, |db, _| {
            for (file, _) in asked {
                let findings = findings::of(db, &absolute(&project, file)).unwrap();
                assert_eq!(findings.len(), 0, "{findings:?}");
            }
        });
        assert_eq!(check, those(&[("for certain", false), ("probably", false)]));
    }

    /// The first file asks a class for one member, and the second for another. The second one comes after all that the
    /// first one leads to, and that is also the class.
    #[test]
    fn a_class_that_two_files_ask() {
        let cart = "\
from amounts import Amount
from counts import Count
from seldom import Seldom
class Cart:
    total: Amount
    count: Count
    size: Seldom
";
        let project = testing::Project::new(&[
            ("amounts.py", "class Amount: ...\n"),
            ("cart.py", cart),
            ("counts.py", "class Count: ...\n"),
            ("main.py", ""),
            ("second.py", ""),
            ("seldom.py", "class Seldom: ...\n"),
        ]);
        let asked = [
            ("main.py", "from cart import Cart\nCart().total\n"),
            ("second.py", "from cart import Cart\nCart().count\n"),
        ];
        let read = read_by(&project, &json!({}), &asked, Ahead::alone);
        let needed = [
            ("amounts.py", true),
            ("cart.py", false),
            ("counts.py", true),
            ("main.py", false),
            ("second.py", false),
        ];
        assert_eq!(
            read,
            needed.map(|(file, is_guess)| (absolute(&project, file), is_guess))
        );
    }

    /// The check waits for the helpers at its end, so they do not begin with a long file that it perhaps does not need.
    #[test]
    fn a_long_file() {
        let long = "size = 1\n".repeat(50_000);
        let project = testing::Project::new(&[
            ("amounts.py", &(long.clone() + "class Amount: ...\n")),
            (
                "cart.py",
                "from amounts import Amount\nfrom counts import Count\nclass Cart:\n    total: Amount\n    count: Count\n",
            ),
            ("counts.py", "class Count: ...\n"),
            ("main.py", ""),
            ("sizes.py", &long),
        ]);
        let text = "from cart import Cart\nfrom sizes import size\nCart().total, Cart().count\n";
        let read = read_by(&project, &json!({}), &[("main.py", text)], Ahead::alone);
        let needed = [
            ("cart.py", false),
            ("counts.py", true),
            ("main.py", false),
            // This one is needed for certain.
            ("sizes.py", false),
        ];
        assert_eq!(
            read,
            needed.map(|(file, is_guess)| (absolute(&project, file), is_guess))
        );
    }

    /// Whoever ends all threads waits until they have let go of their copies of `ty`.
    #[test]
    fn helpers_that_have_to_end() {
        let files = Vec::from_iter((0..200).map(|number| {
            let next = number + 1;
            (
                format!("a{number}.py"),
                format!("from a{next} import size\n"),
            )
        }));
        let files = Vec::from_iter(files.iter().map(|(file, text)| (&**file, &**text)));
        let (project, mut ty) = begun(&files);
        let file = show(&mut ty.db, &absolute(&project, "a0.py")).unwrap();
        for _ in 0..20 {
            let ahead = Ahead::begin(&ty.db, &[file], 1, 4, || true);
            end_all(&mut ty.db);
            drop(ahead);
        }
    }

    /// What `ty` says about each of these lines, which are a file beside the others. First when it gets the others as
    /// they are, and then when it gets what somebody else sees of them.
    fn said_both_ways(files: &[(&str, &str)], lines: &[&str]) -> [Vec<Vec<String>>; 2] {
        let project = testing::Project::new(files);
        let main = absolute(&project, "main.py");
        let text = lines.join("\n");
        [false, true].map(|is_brief| {
            let mut ty = begun_with(&project, json!({}), is_brief);
            ty.write(&main, &text).unwrap();
            let found = ty.check(std::slice::from_ref(&main)).unwrap().remove(0);
            let mut said = vec![vec![]; lines.len()];
            for found in found.unwrap() {
                let line = text[..found.from as usize].matches('\n').count();
                let message = found.message.lines().next().unwrap_or_default();
                said[line].push(message.to_owned());
            }
            said
        })
    }

    /// One case for each reason why a body stays, and for what stands around the bodies.
    #[test]
    fn what_others_see_of_a_file() {
        let shop = r#"
import json
from collections.abc import AsyncIterator, Callable
from typing import Protocol, overload

def text_of(function: Callable[[int], int]) -> Callable[[int], str]:
    texts = {}
    return lambda one: texts.setdefault(one, str(function(one)))

def limit() -> int:
    most = 3
    return most

@text_of
def price(one: int) -> int:
    two = one
    return two

def order(count=limit(), size: int = limit()):
    print(count)
    return count

@overload
def total(one: int) -> int: ...
@overload
def total(one: str) -> str:
    """What it does."""
def total(one: int | str) -> int | str:
    print(one)
    return one

async def items(count: int) -> AsyncIterator[int]:
    for one in range(count):
        yield one

async def item(count: int) -> int:
    one = count
    return one

def begin() -> None:
    global begun
    begun = "now"

def load() -> None:
    import json.tool
    print(json.tool)

tool = json.tool

class Base:
    def __init__(self) -> None:
        self.name: str = "cart"
        self.size = limit()

    def fill(this, one: bytes) -> None:
        def fill() -> None:
            this.nested = one
        print([None for this.each in [one]])
        this.filled = lambda: [one for this.listed in [one]]
        fill()

class Cart(Base):
    @property
    def total(self) -> int:
        total = self.size
        return total

class Priced(Protocol):
    def price(self) -> int: ...

class Taxed(Protocol):
    def tax(self) -> int:
        raise NotImplementedError

class Named(Protocol):
    def name(self) -> str:
        name = "cart"
        return name

class NoPrice(Priced): ...
class NoTax(Taxed): ...
class HasName(Named): ...
"#;
        let known = [
            ("import shop; from typing import reveal_type", ""),
            (
                "reveal_type(shop.price)",
                "Revealed type: `(int, /) -> str`",
            ),
            ("reveal_type(shop.price(1))", "Revealed type: `str`"),
            (
                "reveal_type(shop.order)",
                "Revealed type: `def order(count=..., size: int = ...) -> Unknown`",
            ),
            ("reveal_type(shop.total(1))", "Revealed type: `int`"),
            ("reveal_type(shop.total('1'))", "Revealed type: `str`"),
            (
                "reveal_type(shop.items(1))",
                "Revealed type: `AsyncIterator[int]`",
            ),
            (
                "reveal_type(shop.item(1))",
                "Revealed type: `CoroutineType[Any, Any, int]`",
            ),
            (
                "reveal_type(shop.begun)",
                "Revealed type: `Literal[\"now\"]`",
            ),
            (
                "reveal_type(shop.tool)",
                "Revealed type: `<module 'json.tool'>`",
            ),
            ("reveal_type(shop.Cart().name)", "Revealed type: `str`"),
            ("reveal_type(shop.Cart().size)", "Revealed type: `int`"),
            ("reveal_type(shop.Cart().total)", "Revealed type: `int`"),
            ("reveal_type(shop.Cart().each)", "Revealed type: `bytes`"),
            (
                "reveal_type(shop.Cart().filled)",
                "Revealed type: `() -> list[bytes]`",
            ),
            // These two `ty` does not see. Their bodies stay all the same.
            (
                "shop.Cart().nested",
                "Object of type `Cart` has no attribute `nested`",
            ),
            (
                "shop.Cart().listed",
                "Object of type `Cart` has no attribute `listed`",
            ),
            (
                "shop.NoPrice()",
                "Cannot instantiate `NoPrice` with unimplemented abstract method `price`",
            ),
            (
                "shop.NoTax()",
                "Cannot instantiate `NoTax` with unimplemented abstract method `tax`",
            ),
            ("shop.HasName()", ""),
        ];
        let expected = known.map(|(_, said)| match said {
            "" => vec![],
            said => vec![said.to_owned()],
        });
        for said in said_both_ways(&[("shop.py", shop)], &known.map(|(line, _)| line)) {
            assert_eq!(said, expected);
        }
    }

    /// When a setting says that a function returns what its body does, every body counts.
    #[test]
    fn settings_that_need_all_bodies() {
        let always = "return-type-inference = \"always\"\n";
        let settings = format!("[tool.ty.analysis]\n{always}");
        let of_one = "[[tool.ty.overrides]]\ninclude = [\"shop.py\"]\n";
        let of_one = format!("{of_one}[tool.ty.overrides.analysis]\n{always}");
        let shop = "def total():\n    one = 1\n    return str(one)\n";
        let script = format!("# /// script\n# [tool.ty.analysis]\n# {always}# ///\n{shop}");
        for (settings, shop, expected) in [
            ("", shop, "Unknown"),
            (&settings, shop, "str"),
            (&of_one, shop, "str"),
            ("", &script, "str"),
        ] {
            let files = [("pyproject.toml", settings), ("shop.py", shop)];
            let lines = [
                "from typing import reveal_type; from shop import total",
                "reveal_type(total())",
            ];
            let expected = [vec![], vec![format!("Revealed type: `{expected}`")]];
            for said in said_both_ways(&files, &lines) {
                assert_eq!(said, expected, "{settings} {shop}");
            }
        }
    }

    /// A thread takes what is there, and the answers stay in the order of the questions.
    #[test]
    fn many_threads() {
        let (_project, mut ty) = begun(&[]);
        for (is_steady, count) in [(false, 1000), (true, 1000), (false, 0)] {
            ty.settings.is_steady = is_steady;
            let numbers = Vec::from_iter(0..count);
            let same = ty.all(&numbers, |_, _, _| {}, |_, number| *number);
            assert_eq!(same.unwrap(), numbers);
        }
    }

    /// Here `ty` sees that it has to end.
    fn look_up(db: &impl ruff_db::Db) {
        db.unwind_if_revision_cancelled();
    }

    /// Each thread can be the one that comes to a deep text. Without room for that the whole process ends.
    #[test]
    fn deep_texts() {
        let deep = ["1"; 40_000].join(" + ");
        let text = format!("size = {deep}\nname: str = size\n");
        let names = ["a.py", "b.py", "c.py", "d.py"];
        let (project, mut ty) = begun(&names.map(|file| (file, &*text)));
        let files = names.map(|file| absolute(&project, file));
        // The others go through these texts, and this one takes apart what they know of them.
        let said = with_room(move || ty.check(&files)).unwrap();
        let errors = said.into_iter().map(|said| said.unwrap().len());
        assert_eq!(Vec::from_iter(errors), [1; 4]);
    }

    /// The first step of each thread never ends by itself. They all give up, and then it is one after the other.
    #[test]
    fn steps_that_are_too_large_together() {
        static STEPS: AtomicU32 = AtomicU32::new(0);
        let (_project, mut ty) = begun(&[]);
        ty.settings.has_mb = || match STEPS.load(Ordering::Relaxed) as usize {
            begun if begun < threads() => 0,
            _ => 950,
        };
        let work = |db: &ProjectDatabase, number: &u32| {
            let step = STEPS.fetch_add(1, Ordering::Relaxed);
            while (step as usize) < threads() && threads() > 1 {
                look_up(db);
            }
            *number
        };
        let numbers = Vec::from_iter(0..20);
        assert_eq!(ty.all(&numbers, |_, _, _| {}, work).unwrap(), numbers);
        if threads() > 1 {
            assert_eq!(STEPS.load(Ordering::Relaxed) as usize, threads() + 20);
        }
    }

    /// What the last one had is free, but the process still has it. The next one works in that.
    #[test]
    fn free_memory() {
        static MEMORY: [AtomicU32; 2] = [const { AtomicU32::new(0) }; 2];
        let (_project, mut ty) = begun(&[]);
        ty.settings.has_mb = || MEMORY[0].load(Ordering::Relaxed);
        ty.settings.free_mb = || MEMORY[1].load(Ordering::Relaxed);
        let set = |has, uses| {
            MEMORY[0].store(has, Ordering::Relaxed);
            MEMORY[1].store(has - uses, Ordering::Relaxed);
        };
        for (begin, enough, too_much) in [
            ((0, 0), [(666, 666), (833, 666)], [(667, 667), (834, 1)]),
            ((650, 100), [(700, 700), (850, 700)], [(701, 701), (851, 1)]),
            // Here the process has more than the next one may take.
            ((900, 300), [(900, 766), (950, 766)], [(900, 767), (951, 1)]),
        ] {
            set(begin.0, begin.1);
            let room = Room::now(&ty.settings);
            for ((has, uses), is_full) in enough
                .map(|memory| (memory, false))
                .into_iter()
                .chain(too_much.map(|memory| (memory, true)))
            {
                set(has, uses);
                assert_eq!(
                    room.is_full(&ty.settings),
                    is_full,
                    "{begin:?} {has} {uses}"
                );
            }
        }
    }

    /// Whenever it looks, there is less room than `ty` needs. So it gets one part, and then an empty one goes on.
    #[test]
    fn many_empty_ones() {
        static USED: AtomicU32 = AtomicU32::new(0);
        let (project, mut ty) = begun(&[
            ("a.py", "size = 1\n"),
            ("b.py", "from a import size\n"),
            ("c.py", "from b import size\nsize: str\n"),
        ]);
        let files = ["a.py", "b.py", "c.py"].map(|file| absolute(&project, file));
        ty.settings.has_mb = || USED.fetch_add(1000, Ordering::Relaxed);
        // They all have to know this text.
        ty.write(&files[0], "\n\nsize = 1\n").unwrap();

        let places = files.clone().map(|file| (file, vec![14]));
        let places = [
            (files[0].clone(), vec![2]),
            places[1].clone(),
            places[2].clone(),
        ];
        let looked = ty.look(About::Declaration, &places).unwrap();
        let a = File::Disk(files[0].clone());
        for number in 0..3 {
            assert_eq!(found(&looked, number), [(&a, 2, 6)]);
        }
        let most = ty.room.most;
        assert!(most > 1000, "it was never an empty one: {most}");

        let said = ty.check(&files).unwrap();
        let errors = said.iter().map(|said| said.as_ref().unwrap().len());
        assert_eq!(Vec::from_iter(errors), [0, 0, 1]);
        assert!(ty.room.most > most);
    }
}
