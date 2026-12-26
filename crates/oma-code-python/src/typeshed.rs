//! The files with the types of Python, which `ty` brings along.
//!
//! They are in this program, and until an answer leads to one of them it has only a name, like `stdlib/abc.pyi`. A file
//! that an answer names has to be there, and to stay. All of them lie in one folder, and have the same path in every
//! answer.

use std::path::{Path, PathBuf};
use std::{fs, io};

use oma_code_core::own_folder;

use crate::setup::Temporary;

/// The folder in which they stay.
fn lasting() -> io::Result<PathBuf> {
    // Another version can bring other types along, and gives their files the same names.
    // Beside it, a number behind a dash says how much memory a question has taken.
    Ok(own_folder()?.join("types").join(oma_code_ty::VERSION))
}

/// Puts a file to where it stays, and says where that is.
pub fn keep(name: &Path, text: &str) -> io::Result<PathBuf> {
    keep_in(&lasting()?, name, text)
}

fn keep_in(lasting: &Path, name: &Path, text: &str) -> io::Result<PathBuf> {
    let mut kept = lasting.to_path_buf();
    // Windows gets its own separators.
    kept.extend(name.components());
    let is_there = || fs::read(&kept).is_ok_and(|there| there == text.as_bytes());
    if !is_there() {
        fs::create_dir_all(kept.parent().unwrap_or(lasting))?;
        // Nobody may find half of it.
        let folder = Temporary::make(|folder| fs::write(folder.join("whole"), text))?;
        // On Windows this can fail while somebody else does the same.
        fs::rename(folder.path().join("whole"), &kept)
            .or_else(|error| if is_there() { Ok(()) } else { Err(error) })?;
    }
    Ok(kept)
}

#[cfg(test)]
mod tests {
    use std::fs::File;
    use std::sync::Barrier;
    use std::thread;

    use super::*;

    const NAME: &str = "stdlib/abc.pyi";

    fn keep(lasting: &Temporary, text: &str) -> PathBuf {
        keep_in(lasting.path(), Path::new(NAME), text).unwrap()
    }

    #[test]
    fn a_file_stays() {
        let lasting = Temporary::new(|_| Ok(())).unwrap();
        let kept = keep(&lasting, "one");
        assert_eq!(kept, lasting.path().join("stdlib").join("abc.pyi"));
        // It can be named a second time.
        assert_eq!(keep(&lasting, "one"), kept);
        assert_eq!(fs::read_to_string(&kept).unwrap(), "one");
        // Somebody has changed it, and somebody reads that. Nobody gets something between the two.
        fs::write(&kept, "on").unwrap();
        let reader = File::open(&kept).unwrap();
        assert_eq!(keep(&lasting, "one"), kept);
        assert_eq!(fs::read_to_string(&kept).unwrap(), "one");
        assert_eq!(io::read_to_string(reader).unwrap(), "on");
    }

    /// Nobody writes a file that is right: somebody could be reading it.
    #[test]
    fn a_file_that_is_there() {
        let lasting = Temporary::new(|_| Ok(())).unwrap();
        let kept = keep(&lasting, "one");
        let mut access = kept.metadata().unwrap().permissions();
        access.set_readonly(true);
        fs::set_permissions(&kept, access).unwrap();
        assert_eq!(keep(&lasting, "one"), kept);
        assert!(kept.metadata().unwrap().permissions().readonly());
    }

    #[test]
    fn many_keep_the_same_file() {
        let text = "class ABC: ...\n".repeat(1 << 14);
        let lasting = Temporary::new(|_| Ok(())).unwrap();
        let begin = Barrier::new(8);
        thread::scope(|scope| {
            for _ in 0..8 {
                scope.spawn(|| {
                    begin.wait();
                    let kept = keep(&lasting, &text);
                    assert!(fs::read_to_string(kept).unwrap() == text);
                });
            }
        });
    }

    /// Another version of `ty` can bring other types along.
    #[test]
    fn each_version_has_its_folder() {
        let folder = lasting().unwrap();
        assert!(folder.ends_with(Path::new("types").join(oma_code_ty::VERSION)));
        assert_eq!(folder.parent(), Some(&*own_folder().unwrap().join("types")));
    }
}
