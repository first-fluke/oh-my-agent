//! The folder of the project.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::slice;

use crate::{Answer, Found, Open, ProjectPath, Reason, Refusal, Why};

/// The folder of the project, absolute and without links on the way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Root(PathBuf);

impl Root {
    /// # Errors
    /// There is no such folder.
    pub fn open(folder: &Path) -> Result<Self, Refusal> {
        let real = real(folder).map_err(|error| unreadable(folder, &error))?;
        if real.is_dir() {
            Ok(Self(real))
        } else {
            Err(Refusal::new(
                Reason::NoSuchFile,
                format!("{} is no folder", folder.display()),
            ))
        }
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    /// Where a file of the project lies, as the system writes it.
    pub fn absolute(&self, path: &ProjectPath) -> PathBuf {
        let mut full = self.0.clone();
        full.extend(path.as_str().split('/').filter(|part| !part.is_empty()));
        full
    }

    /// The path of something in the project, or nothing when it lies elsewhere. Nothing is looked up on
    /// the disk, so `path` has to be spelled like the root. A name that is not Unicode is no path of the
    /// project either.
    pub fn relative(&self, path: &Path) -> Option<ProjectPath> {
        let inside = path.strip_prefix(&self.0).ok()?;
        ProjectPath::new(inside.to_str()?).ok()
    }

    /// The file or folder that somebody wrote in a question, relative to the root or absolute. The answer
    /// has the spelling of the disk, also where the system does not care about upper and lower case, and
    /// names what a link leads to.
    ///
    /// # Errors
    /// It does not exist, or it lies outside of the project.
    pub fn locate(&self, written: &str) -> Result<ProjectPath, Refusal> {
        let path = self.0.join(written);
        let real = real(&path).map_err(|error| unreadable(Path::new(written), &error))?;
        self.relative(&real).ok_or_else(|| {
            Refusal::new(
                Reason::OutsideProject,
                format!("{written} lies outside of {}", self.0.display()),
            )
        })
    }

    /// The same for several. One that does not exist takes nothing away from the others: it is open. `patterns` says what
    /// to do with one that looks like a pattern for several files.
    ///
    /// # Errors
    /// None of them exists, or one lies outside of the project.
    pub fn locate_all(&self, written: &[String], patterns: &str) -> Answer<Vec<ProjectPath>> {
        let (mut found, mut gone) = (Vec::new(), Vec::new());
        for written in written {
            match self.locate(written) {
                Ok(path) => found.push(path),
                Err(refusal) if refusal.reason == Reason::NoSuchFile => {
                    gone.push(self.name_of(written).ok_or(refusal)?);
                }
                Err(refusal) => return Err(refusal),
            }
        }
        let hint = |paths: &[ProjectPath]| {
            let mut paths = paths.iter().map(ProjectPath::as_str);
            match paths.any(|path| path.contains(['*', '?', '{'])) {
                true => format!(" ({patterns})"),
                false => String::new(),
            }
        };
        if found.is_empty() && !gone.is_empty() {
            let names: Vec<_> = gone.iter().map(ProjectPath::to_string).collect();
            let message = format!("there is no {}{}", names.join(" and no "), hint(&gone));
            return Err(Refusal::new(Reason::NoSuchFile, message));
        }
        let open = gone.into_iter().map(|path| {
            let message = format!("there is no {path}{}", hint(slice::from_ref(&path)));
            Open::file(path, Why::Unread, message)
        });
        Ok(Found::new(found, open.collect()))
    }

    /// What a path in a question is called in the project, also when nothing is there. Nothing when it leads out.
    pub fn name_of(&self, written: &str) -> Option<ProjectPath> {
        let full = self.0.join(written);
        // The part that exists can be spelled in another way than the root.
        let mut above = full.ancestors();
        let (above, real) = above.find_map(|above| Some((above, real(above).ok()?)))?;
        self.relative(&real.join(full.strip_prefix(above).ok()?))
    }
}

fn unreadable(path: &Path, error: &std::io::Error) -> Refusal {
    let path = path.display();
    match error.kind() {
        // Windows has signs that no name can have, like the star of a pattern.
        ErrorKind::NotFound | ErrorKind::NotADirectory | ErrorKind::InvalidFilename => {
            Refusal::new(Reason::NoSuchFile, format!("there is no {path}"))
        }
        _ => Refusal::new(Reason::Unreadable, format!("cannot read {path}: {error}")),
    }
}

/// The absolute path without links.
pub(crate) fn real(path: &Path) -> std::io::Result<PathBuf> {
    let real = path.canonicalize()?;
    if cfg!(windows)
        && let Some(plain) = real.to_str().and_then(without_prefix)
        && plain.len() < 260
    {
        return Ok(PathBuf::from(plain));
    }
    Ok(real)
}

/// Windows gives paths without links the form `\\?\C:\…`, or `\\?\UNC\computer\…` for a folder of another
/// computer. Most programs do not understand it. The usual form means the same as long as it is short.
pub(crate) fn without_prefix(path: &str) -> Option<String> {
    let path = path.strip_prefix(r"\\?\")?;
    match path.strip_prefix(r"UNC\") {
        Some(elsewhere) => Some(format!(r"\\{elsewhere}")),
        None => (path.as_bytes().get(1) == Some(&b':')).then(|| path.to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Project;

    #[test]
    fn a_file_has_the_spelling_of_the_disk() {
        let project = Project::new(&[("src/Cart.ts", "")]);
        let root = project.root();
        let path = ProjectPath::new("src/Cart.ts").unwrap();
        assert_eq!(root.locate("src/Cart.ts"), Ok(path.clone()));
        assert_eq!(root.locate("src/../src/./Cart.ts"), Ok(path.clone()));
        let absolute = root.absolute(&path);
        assert_eq!(root.locate(absolute.to_str().unwrap()), Ok(path.clone()));
        assert_eq!(root.relative(&absolute), Some(path.clone()));
        assert_eq!(root.locate("."), Ok(ProjectPath::root()));
        // Only where the disk does not care: elsewhere there is no such file.
        if let Ok(found) = root.locate("SRC/cart.ts") {
            assert_eq!(found, path);
        }
    }

    #[test]
    fn what_is_not_in_the_project() {
        let project = Project::new(&[("a/b.ts", "")]);
        let inner = Root::open(&project.root().path().join("a")).unwrap();
        let reason = |written: &str| inner.locate(written).unwrap_err().reason;
        assert_eq!(reason("c.ts"), Reason::NoSuchFile);
        assert_eq!(reason("b.ts/c.ts"), Reason::NoSuchFile);
        assert_eq!(reason(".."), Reason::OutsideProject);
        assert_eq!(inner.relative(project.root().path()), None);
        let file = project.root().path().join("a/b.ts");
        assert_eq!(Root::open(&file).unwrap_err().reason, Reason::NoSuchFile);
    }

    #[test]
    fn what_is_missing_among_several() {
        let project = Project::new(&[("a/b.ts", ""), ("c.ts", "")]);
        let root = project.root();
        let outside = root.path().parent().unwrap().join("gone.ts");
        let full = root.absolute(&ProjectPath::new("a/gone").unwrap());
        let locate = |written: &[&str]| {
            let written: Vec<_> = written.iter().map(|path| (*path).to_owned()).collect();
            let names = |paths: &[ProjectPath]| {
                let names: Vec<_> = paths.iter().map(ProjectPath::to_string).collect();
                names.join(", ")
            };
            match root.locate_all(&written, "no patterns") {
                Ok(Found::Complete(all)) => names(all.items()),
                Ok(Found::Incomplete(some)) => {
                    let open = some.open().iter();
                    let open = open.map(|open| format!("; {}: {}", open.path, open.message));
                    names(some.items()) + &open.collect::<String>()
                }
                Err(refusal) => format!("{:?}: {refusal}", refusal.reason),
            }
        };
        for (written, expected) in [
            (&[][..], ""),
            (&["c.ts", "a"], "c.ts, a"),
            (&["gone/x", "a"], "a; gone/x: there is no gone/x"),
            // It is named from the root, however it was written.
            (
                &["c.ts", full.to_str().unwrap()],
                "c.ts; a/gone: there is no a/gone",
            ),
            (&["c.ts", "./gone/../a/d"], "c.ts; a/d: there is no a/d"),
            (
                &["a/*.ts", "a", "a/?.ts"],
                "a; a/*.ts: there is no a/*.ts (no patterns); a/?.ts: there is no a/?.ts (no patterns)",
            ),
            (
                &["a/*.ts", "gone", "a/*.{ts,py}"],
                "NoSuchFile: there is no a/*.ts and no gone and no a/*.{ts,py} (no patterns)",
            ),
            (
                &["gone", "a/gone"],
                "NoSuchFile: there is no gone and no a/gone",
            ),
        ] {
            assert_eq!(locate(written), expected);
        }
        // Whatever leads out of the project is no small mistake.
        for out in ["..", "../gone.ts", outside.to_str().unwrap()] {
            let refused = locate(&["c.ts", out]);
            assert!(
                refused.starts_with("OutsideProject: ") || refused.starts_with("NoSuchFile: "),
                "{refused}"
            );
        }
    }

    #[test]
    fn a_path_of_windows_in_its_usual_form() {
        assert_eq!(without_prefix(r"\\?\C:\a").as_deref(), Some(r"C:\a"));
        let elsewhere = without_prefix(r"\\?\UNC\wsl.localhost\Ubuntu\a");
        assert_eq!(elsewhere.as_deref(), Some(r"\\wsl.localhost\Ubuntu\a"));
        for other in [r"C:\a", r"\\?\Volume{1}\a", "/a"] {
            assert_eq!(without_prefix(other), None);
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_link_means_what_it_leads_to() {
        let project = Project::new(&[("a.ts", "")]);
        let root = project.root();
        std::os::unix::fs::symlink("a.ts", root.path().join("b.ts")).unwrap();
        std::os::unix::fs::symlink("/", root.path().join("out")).unwrap();
        assert_eq!(root.locate("b.ts").unwrap().as_str(), "a.ts");
        assert_eq!(
            root.locate("out").unwrap_err().reason,
            Reason::OutsideProject
        );
    }
}
