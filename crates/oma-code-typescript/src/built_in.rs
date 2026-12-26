//! The files with the library of TypeScript. They are a part of the compiler, and so of this program. When an answer
//! names a place in one of them, that file is written to where somebody can open it, and stays there.

use std::hash::{BuildHasher, RandomState};
use std::path::{Path, PathBuf};
use std::{fs, io, process};

use oma_code_core::{Context, Declaration, Location, own_folder};
use tsrs_vfs::bundled;

use crate::disk::name;
use crate::pinned::VERSION;

/// Gives a declaration in the library a path that can be opened. All others stay as they are.
///
/// # Errors
/// The file cannot be written. The declaration keeps the name that the compiler has for it, and its line is known all
/// the same.
pub fn show(context: &Context, declared: &mut Declaration) -> Result<(), String> {
    let Location::Outside(path) = &declared.path else {
        return Ok(());
    };
    let full = path.to_string_lossy();
    let Some(text) = bundled::embedded_file(&full) else {
        return Ok(());
    };
    let name = name(&full);
    let kept = own_folder().and_then(|own| keep(&own.join("typescript").join(VERSION), name, text));
    let (path, shown) = match kept {
        Ok(kept) => (kept, Ok(())),
        Err(error) => {
            let why = format!(
                "`{name}` is a part of `oma-code` and cannot be written to where it could be opened: {error}"
            );
            (path.clone(), Err(why))
        }
    };
    context.set_outside(&path, text);
    declared.path = Location::Outside(path);
    shown
}

/// Writes a file into this folder, unless it is there already, and says where it is.
fn keep(folder: &Path, name: &str, text: &str) -> io::Result<PathBuf> {
    let kept = folder.join(name);
    let is_there = || fs::read(&kept).is_ok_and(|there| there == text.as_bytes());
    if !is_there() {
        fs::create_dir_all(folder)?;
        // Nobody may find half of it.
        let number = RandomState::new().hash_one(process::id());
        let whole = folder.join(format!(".{name}.{number:016x}"));
        let written = fs::write(&whole, text).and_then(|()| fs::rename(&whole, &kept));
        if let Err(error) = written {
            let _ = fs::remove_file(&whole);
            // On Windows this can fail while somebody else does the same.
            return if is_there() { Ok(kept) } else { Err(error) };
        }
    }
    Ok(kept)
}

#[cfg(test)]
mod tests {
    use std::thread;

    use oma_code_core::testing::Project;

    use super::*;

    const NAME: &str = "lib.es5.d.ts";

    fn text() -> &'static str {
        bundled::embedded_file(&format!("{}/{NAME}", bundled::lib_path())).unwrap()
    }

    #[test]
    fn a_file_that_is_missing_or_damaged_comes_back() {
        let project = Project::new(&[]);
        let folder = project.root().path().join("typescript/7");
        let file = folder.join(NAME);
        let damages: [&dyn Fn(); 3] = [
            &|| {},
            &|| fs::write(&file, &text()[..1000]).unwrap(),
            &|| fs::remove_dir_all(&folder).unwrap(),
        ];
        for damage in damages {
            damage();
            assert_eq!(keep(&folder, NAME, text()).unwrap(), file);
            assert_eq!(fs::read_to_string(&file).unwrap(), text());
        }
        let names = fs::read_dir(&folder).unwrap();
        let names: Vec<_> = names.map(|entry| entry.unwrap().file_name()).collect();
        assert_eq!(names, [NAME]);
    }

    #[test]
    fn questions_that_write_the_same_file() {
        let project = Project::new(&[]);
        let folder = project.root().path().join("typescript/7");
        thread::scope(|scope| {
            for _ in 0..8 {
                scope.spawn(|| {
                    let file = keep(&folder, NAME, text()).unwrap();
                    assert!(fs::read_to_string(file).unwrap() == text(), "half of it");
                });
            }
        });
    }

    #[test]
    fn a_folder_that_takes_no_file() {
        let project = Project::new(&[("typescript", "this is no folder")]);
        let folder = project.root().path().join("typescript/7");
        assert!(keep(&folder, NAME, text()).is_err());
    }

    /// The compiler can write its names in lower case.
    #[test]
    fn every_file_of_the_library_is_found() {
        for name in bundled::LIB_NAMES {
            let full = format!("{}/{}", bundled::lib_path(), name.to_lowercase());
            assert!(bundled::embedded_file(&full).is_some(), "{name}");
        }
    }
}
