//! A project as `ty` has it in memory, and its threads.

use std::panic::resume_unwind;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread::{self, Builder, available_parallelism, park_timeout};
use std::time::Duration;

use rayon::ThreadPoolBuilder;
use ruff_db::STACK_SIZE;
use ruff_db::files::system_path_to_file;
use ruff_db::system::{SystemPath, SystemPathBuf};
use ruff_ranged_value::{RangedValue, ValueSource};
use serde::de::value::MapDeserializer;
use serde_json::Value;
use ty_combine::Combine;
use ty_project::metadata::Options;
use ty_project::watch::ChangeEvent;
use ty_project::{CheckMode, Db as _, ProjectDatabase, ProjectMetadata, UseUv};
use ty_python_semantic::default_lint_registry;

use crate::followed;
use crate::messages::{About, Begin, Finding, Look, Looked, Said};
use crate::system::Files;
use crate::{findings, places};

/// As many threads as the server of `ty` has at most.
const THREADS: usize = 4;

/// So long one thread works alone. Most questions are done by then, and every further thread takes memory for itself.
const ALONE: Duration = Duration::from_millis(100);

pub struct Project {
    db: ProjectDatabase,
    is_steady: bool,
}

impl Project {
    /// Reads the settings. Files are read when somebody asks about them.
    pub fn begin(begin: &Begin) -> Said<Self> {
        let folder = SystemPathBuf::from(begin.folder.as_str());
        let files = Files::new(&folder);
        let wrong = |error: &dyn std::fmt::Display| {
            format!("cannot work with the settings of this project: {error:#}")
        };
        let mut metadata = ProjectMetadata::discover(&folder, &files).map_err(|e| wrong(&e))?;
        // Without this the settings of a project could start `uv`, and that could want the network.
        let no_uv = RangedValue::new(UseUv::Off, ValueSource::Editor);
        let own = own_settings(&begin.settings)?;
        metadata.set_override_options(Options::from_uv_mode(Some(no_uv)).combine(own));
        metadata
            .apply_configuration_files(&files)
            .map_err(|e| wrong(&e))?;
        let mut db = ProjectDatabase::fallible(metadata, files).map_err(|e| wrong(&e))?;
        db.set_check_mode(CheckMode::OpenFiles);
        Ok(Self {
            db,
            is_steady: begin.is_steady,
        })
    }

    pub fn write(&mut self, file: &str, text: &str) {
        let file = SystemPath::new(file);
        let files = self.db.system_mut().as_any_mut();
        let files = files
            .downcast_mut::<Files>()
            .expect("the files that it began with");
        files.write(file, text);
        let change = ChangeEvent::file_content_changed(file.to_path_buf());
        self.db.apply_changes(&[change]);
    }

    pub fn look(&self, look: &Look) -> Looked {
        if look.about == About::Uses {
            // `ty` searches as many files at a time as there are processors.
            start_threads(0);
        }
        let parts = places::parts(&look.places);
        let found = self.each(parts.len(), |db, number| {
            places::look(db, look.about, &parts[number])
        });
        places::together(found)
    }

    pub fn check(&mut self, files: &[String]) -> Vec<Said<Vec<Finding>>> {
        // With more threads `ty` does parts of a file at the same time. That takes more memory and hardly less time.
        start_threads(1);
        // Only an opened file is checked.
        for file in files {
            let path = SystemPath::new(file);
            let project = self.db.project();
            if let Ok(file) = system_path_to_file(&self.db, path)
                && project.is_file_included(&self.db, path).is_included()
            {
                project.open_file(&mut self.db, file);
            }
        }
        self.each(files.len(), |db, number| findings::of(db, &files[number]))
    }

    /// Does this work for every number, and gives the results in their order.
    fn each<T: Send>(
        &self,
        count: usize,
        work: impl Fn(&ProjectDatabase, usize) -> T + Sync,
    ) -> Vec<T> {
        let next = AtomicUsize::new(0);
        let run = |db: ProjectDatabase| {
            let numbers =
                || Some(next.fetch_add(1, Ordering::Relaxed)).filter(|next| *next < count);
            let mut done = Vec::new();
            while let Some(number) = numbers() {
                done.push((number, work(&db, number)));
            }
            done
        };
        let most = available_parallelism().map_or(1, usize::from).min(THREADS);
        let others = if self.is_steady { 1 } else { most.min(count) };
        let mut done = thread::scope(|scope| {
            let start = |_| {
                let db = self.db.clone();
                let help = || {
                    park_timeout(ALONE);
                    run(db)
                };
                Builder::new()
                    .stack_size(STACK_SIZE)
                    .spawn_scoped(scope, help)
            };
            // With fewer threads it only takes longer.
            let others: Vec<_> = (1..others).filter_map(|one| start(one).ok()).collect();
            let mut done = run(self.db.clone());
            for other in others {
                other.thread().unpark();
                done.extend(other.join().unwrap_or_else(|panic| resume_unwind(panic)));
            }
            done
        });
        done.sort_unstable_by_key(|(number, _)| *number);
        done.into_iter().map(|(_, result)| result).collect()
    }
}

/// The threads among which `ty` itself divides work, with as much stack as in its own program. `0` means as many as there
/// are processors.
fn start_threads(count: usize) {
    let threads = ThreadPoolBuilder::new().num_threads(count);
    // It fails when they are there already.
    let _ = threads.stack_size(STACK_SIZE).build_global();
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
    use oma_code_core::testing;
    use serde_json::json;

    use super::*;
    use crate::messages::{File, Found, Severity};

    /// A project with these files, and `ty` with it in memory.
    fn begun(files: &[(&str, &str)]) -> (testing::Project, Project) {
        let project = testing::Project::new(files);
        let begun = Project::begin(&Begin {
            folder: absolute(&project, ""),
            settings: json!({}),
            is_steady: false,
        });
        (project, begun.unwrap())
    }

    fn absolute(project: &testing::Project, file: &str) -> String {
        project
            .root()
            .path()
            .join(file)
            .to_str()
            .unwrap()
            .to_owned()
    }

    /// The places that `ty` finds for one place, each with its file.
    fn found(looked: &Looked, number: usize) -> Vec<(&File, u32, u32)> {
        let found = looked.found[number].as_ref().unwrap().iter();
        found
            .map(|Found(file, from, to)| (&looked.files[*file], *from, *to))
            .collect()
    }

    #[test]
    fn every_way_to_write_a_text() {
        let mark = "\u{feff}size = 1  # é\nsize\n";
        let wide: Vec<u8> = mark.encode_utf16().flat_map(u16::to_le_bytes).collect();
        for bytes in [mark.as_bytes(), &wide] {
            let (project, ty) = begun(&[("b.py", "from a import size\n")]);
            let [a, b] = ["a.py", "b.py"].map(|file| absolute(&project, file));
            std::fs::write(&a, bytes).unwrap();
            let looked = ty.look(&Look {
                about: About::Uses,
                places: vec![(a.clone(), vec![15]), (b.clone(), vec![14])],
            });
            let [a, b] = [a, b].map(File::Disk);
            for number in 0..2 {
                let mut found = found(&looked, number);
                found.sort_by_key(|(file, from, _)| (*file == &b, *from));
                assert_eq!(found, [(&a, 0, 4), (&a, 15, 19), (&b, 14, 18)]);
            }
        }
    }

    #[test]
    fn places_that_are_not_there() {
        let (project, ty) = begun(&[("a.py", "é = 1\n")]);
        let [a, b] = ["a.py", "b.py"].map(|file| absolute(&project, file));
        let looked = ty.look(&Look {
            about: About::Declaration,
            places: vec![(a.clone(), vec![0, 1, 99]), (b, vec![0])],
        });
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
        let said = ty.check(&files);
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

    /// A thread takes what is there, and the answers stay in the order of the questions.
    #[test]
    fn many_threads() {
        let (_project, mut ty) = begun(&[]);
        for (is_steady, count) in [(false, 1000), (true, 1000), (false, 0)] {
            ty.is_steady = is_steady;
            let numbers = Vec::from_iter(0..count);
            assert_eq!(ty.each(count, |_, number| number), numbers);
        }
    }
}
