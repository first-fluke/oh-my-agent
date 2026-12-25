//! The files with the types of Python, which `ty` brings along.
//!
//! When `ty` names a place in one of them, it first writes this file into its cache. Where it cannot, it leaves the
//! place out and says nothing: in a sandbox that lets nobody write into the home folder, or because somebody else
//! writes the same file at this moment. So each `ty` has a cache of its own, which goes away with it. The files that an
//! answer names have to stay, and lie in one folder for all.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Component, Path, PathBuf};
use std::{fs, io};

use oma_code_core::own_folder;

/// Here `ty` looks for the folder with its cache.
pub const CACHE: &str = if cfg!(windows) {
    "LOCALAPPDATA"
} else {
    "XDG_CACHE_HOME"
};

/// None of the files is larger.
pub const LARGEST: usize = 1 << 19;

/// The way from this folder to a file in it.
pub fn below<'f>(folder: &Path, file: &'f Path) -> Option<&'f Path> {
    // `ty` can spell the folder in another way, but no other one has its name.
    let mut parts = file.components();
    parts.find(|part| Some(part.as_os_str()) == folder.file_name())?;
    Some(parts.as_path())
}

/// The folder in which the files of this `ty` stay.
pub fn lasting(ty: &Path) -> io::Result<PathBuf> {
    // Another version can bring other types along, and gives their files the same names.
    let found = ty.metadata()?;
    let mut version = DefaultHasher::new();
    (found.len(), found.modified()?).hash(&mut version);
    let version = version.finish() >> 32;
    // Beside it, a number behind a dash says how much memory a question has taken.
    Ok(own_folder()?.join("types").join(format!("{version:08x}")))
}

/// Copies a file that `ty` has written into its folder to where it stays, and says where that is.
pub fn keep(own: &Path, folder: &Path, lasting: &Path) -> io::Result<PathBuf> {
    let parts: Vec<_> = own
        .components()
        .filter_map(|part| match part {
            Component::Normal(part) => Some(part),
            _ => None,
        })
        .collect();
    // Before its name stands `vendored/typeshed`, and a version that says less than ours.
    let mut name: PathBuf = parts
        .iter()
        .copied()
        .skip_while(|part| *part != "typeshed")
        .skip(2)
        .collect();
    if name.as_os_str().is_empty() {
        name = parts.iter().copied().collect();
    }
    if name.as_os_str().is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "empty typeshed path",
        ));
    }
    let kept = lasting.join(name);
    let text = fs::read(folder.join(own))?;
    let is_there = || fs::read(&kept).is_ok_and(|there| there == text);
    if !is_there() {
        fs::create_dir_all(kept.parent().unwrap_or(lasting))?;
        // Nobody may find half of it.
        let whole = folder.join("whole");
        fs::write(&whole, &text)?;
        // On Windows this can fail while somebody else does the same.
        fs::rename(whole, &kept).or_else(|error| if is_there() { Ok(()) } else { Err(error) })?;
    }
    Ok(kept)
}

#[cfg(test)]
mod tests {
    use std::fs::File;
    use std::sync::Barrier;
    use std::thread;
    use std::time::{Duration, SystemTime};

    use super::*;
    use crate::setup::Temporary;

    const OWN: &str = "ty/vendored/typeshed/54c96ec/stdlib/abc.pyi";

    /// The folder of a `ty` that has written one file.
    fn written(text: &str) -> Temporary {
        let folder = Temporary::new(|folder| {
            fs::create_dir_all(folder.join(OWN).parent().unwrap())?;
            fs::write(folder.join(OWN), text)
        });
        folder.unwrap()
    }

    fn keep_in(lasting: &Temporary, folder: &Temporary) -> PathBuf {
        keep(Path::new(OWN), folder.path(), lasting.path()).unwrap()
    }

    #[test]
    fn what_is_below_a_folder() {
        let folder = Path::new("/tmp/oma-code-1-2");
        let below = |file: &'static str| below(folder, Path::new(file));
        let own = Path::new("ty/a.pyi");
        assert_eq!(below("/tmp/oma-code-1-2/ty/a.pyi"), Some(own));
        assert_eq!(below("/private/tmp/oma-code-1-2/ty/a.pyi"), Some(own));
        for other in ["/tmp/oma-code-1-20", "/tmp/oma-code-1-3", "/home/.cache"] {
            assert_eq!(super::below(folder, &Path::new(other).join(own)), None);
        }
    }

    #[test]
    fn a_file_stays() {
        let lasting = Temporary::new(|_| Ok(())).unwrap();
        let one = written("one");
        let kept = keep_in(&lasting, &one);
        assert_eq!(kept, lasting.path().join("stdlib/abc.pyi"));
        // It can be named a second time.
        assert_eq!(keep_in(&lasting, &one), kept);
        drop(one);
        assert_eq!(fs::read_to_string(&kept).unwrap(), "one");
        // Somebody has changed it, and somebody reads that. Nobody gets something between the two.
        fs::write(&kept, "on").unwrap();
        let reader = File::open(&kept).unwrap();
        assert_eq!(keep_in(&lasting, &written("one")), kept);
        assert_eq!(fs::read_to_string(&kept).unwrap(), "one");
        assert_eq!(io::read_to_string(reader).unwrap(), "on");
    }

    /// Nobody writes a file that is right: somebody could be reading it.
    #[test]
    fn a_file_that_is_there() {
        let lasting = Temporary::new(|_| Ok(())).unwrap();
        let kept = keep_in(&lasting, &written("one"));
        let mut access = kept.metadata().unwrap().permissions();
        access.set_readonly(true);
        fs::set_permissions(&kept, access).unwrap();
        assert_eq!(keep_in(&lasting, &written("one")), kept);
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
                    let folder = written(&text);
                    begin.wait();
                    let kept = keep_in(&lasting, &folder);
                    assert!(fs::read_to_string(kept).unwrap() == text);
                });
            }
        });
    }

    #[test]
    fn keep_handles_paths_without_typeshed_prefix() {
        for relative in [
            "ty/other/stdlib/abc.pyi",
            "ty/vendored/typeshed/abc.pyi",
            "ty/vendored/typeshed",
        ] {
            let lasting = Temporary::new(|_| Ok(())).unwrap();
            let folder = Temporary::new(|dir| {
                let target = dir.join(relative);
                fs::create_dir_all(target.parent().unwrap())?;
                fs::write(&target, relative)
            })
            .unwrap();
            let kept = keep(Path::new(relative), folder.path(), lasting.path()).unwrap();
            assert_ne!(kept, lasting.path());
            assert_eq!(kept, lasting.path().join(relative));
            assert_eq!(fs::read_to_string(&kept).unwrap(), relative);
        }
        let lasting = Temporary::new(|_| Ok(())).unwrap();
        let empty = Temporary::new(|_| Ok(())).unwrap();
        let error = keep(Path::new(""), empty.path(), lasting.path()).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    }

    #[test]
    fn another_version_of_ty() {
        let folder = Temporary::new(|_| Ok(())).unwrap();
        let ty = folder.path().join("ty");
        let version = |text: &str, second| {
            fs::write(&ty, text).unwrap();
            let time = SystemTime::UNIX_EPOCH + Duration::from_secs(second);
            let file = File::options().append(true).open(&ty).unwrap();
            file.set_modified(time).unwrap();
            lasting(&ty).unwrap()
        };
        let one = version("one", 1);
        assert_eq!(one.parent(), Some(&*own_folder().unwrap().join("types")));
        assert_eq!(version("one", 1), one);
        assert_ne!(version("other", 1), one);
        assert_ne!(version("two", 2), one);
    }
}
