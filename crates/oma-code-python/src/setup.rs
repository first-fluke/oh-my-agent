//! What `ty` is told about a project before it looks at it.
//!
//! `ty` reads what an installed package says about its types as soon as a file imports it, and most of the time
//! goes there. For most questions about names of the repository this is not needed. So the first answer comes
//! from an empty environment that knows only the repository's own packages, and what is open then is asked
//! again with the real one.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::{env, fs, io};

use oma_code_core::{Reason, Refusal};
use serde_json::{Value, json};

use crate::environment::Modules;

/// For an environment that does not say its version.
const VERSION: &str = "3.14";

/// How much `ty` sees of the installed packages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Nothing. This is the fast one.
    Hidden,
    /// Everything.
    Real,
}

/// The settings for one `ty`.
#[derive(Debug)]
pub struct Setup {
    pub options: Value,
    /// The virtual environment as a shell would name it. What the project says itself in its settings counts
    /// more. Without one `ty` finds the interpreter in the same way as we did.
    pub environment: Option<PathBuf>,
    /// `ty` reads it until it ends.
    pub empty: Option<Empty>,
}

impl Setup {
    /// For questions about names.
    pub fn for_names(modules: &Modules, step: Step) -> Result<Self, Refusal> {
        let mut setup = match step {
            Step::Real => Self::for_checks(modules)?,
            Step::Hidden => {
                let empty = Empty::new(modules)?;
                let first: Vec<_> = modules.first.iter().map(|folder| written(folder)).collect();
                let environment = json!({
                    "python": written(&empty.folder),
                    "extra-paths": first,
                });
                Self {
                    options: json!({ "configuration": { "environment": environment } }),
                    environment: None,
                    empty: Some(empty),
                }
            }
        };
        let configuration = &mut setup.options["configuration"];
        // Otherwise the members in `if sys.platform == "win32":` mean something only on Windows.
        configuration["environment"]["python-platform"] = "all".into();
        // `ty` does not say by itself what a function returns that has no annotation. Whatever such a function
        // makes would have no type, and in many projects that is most of it.
        configuration["analysis"] = json!({ "return-type-inference": "always" });
        Ok(setup)
    }

    /// For what `ty check` says in the project.
    pub fn for_checks(modules: &Modules) -> Result<Self, Refusal> {
        let mut paths: Vec<_> = modules.first.iter().collect();
        let (environment, empty) = match &modules.installed {
            Some(installed) => {
                // `ty` reads the links itself.
                let own = modules.own.iter();
                paths.extend(own.filter(|folder| !installed.linked.contains(folder)));
                (installed.is_virtual.then(|| installed.folder.clone()), None)
            }
            None => {
                let empty = Empty::new(modules)?;
                (Some(empty.folder.clone()), Some(empty))
            }
        };
        let options = if paths.is_empty() {
            json!({})
        } else {
            let paths: Vec<_> = paths.into_iter().map(|folder| written(folder)).collect();
            json!({ "configuration": { "environment": { "extra-paths": paths } } })
        };
        Ok(Self {
            options,
            environment,
            empty,
        })
    }
}

/// `ty` replaces `$NAME` in a path.
fn written(path: &Path) -> String {
    path.to_string_lossy().replace('$', "$$")
}

/// An environment without packages, in a temporary folder that is removed with this value.
#[derive(Debug)]
pub struct Empty {
    folder: PathBuf,
}

impl Empty {
    fn new(modules: &Modules) -> Result<Self, Refusal> {
        Self::write(modules).map_err(|error| {
            let folder = env::temp_dir();
            let message = format!("cannot write into {}: {error}", folder.display());
            Refusal::new(Reason::EngineFailed, message)
        })
    }

    fn write(modules: &Modules) -> io::Result<Self> {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let empty = loop {
            let number = COUNT.fetch_add(1, Ordering::Relaxed);
            let name = format!("oma-code-{}-{number}", std::process::id());
            let folder = env::temp_dir().join(name);
            // Never one that is there already: somebody else could have written into it.
            match fs::create_dir(&folder) {
                Ok(()) => break Self { folder },
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                Err(error) => return Err(error),
            }
        };
        let installed = modules.installed.as_deref();
        let version = installed.and_then(|found| found.version.as_deref());
        let version = version.unwrap_or(VERSION);
        let site = if cfg!(windows) {
            empty.folder.join("Lib")
        } else {
            empty.folder.join("lib").join(format!("python{version}"))
        };
        let site = site.join("site-packages");
        fs::create_dir_all(&site)?;
        let home = installed.and_then(|found| found.home.as_deref());
        let home = home.unwrap_or("nowhere");
        let config = format!("home = {home}\nversion_info = {version}.0\n");
        fs::write(empty.folder.join("pyvenv.cfg"), config)?;
        // Like packages that are installed as a link. So their modules come last, as they do in reality: the
        // tests in the root of a repository count more than those beside one of its packages.
        let own = modules.own.iter().map(|folder| folder.to_string_lossy());
        let own: String = own.map(|folder| format!("{folder}\n")).collect();
        fs::write(site.join("own.pth"), own)?;
        Ok(empty)
    }
}

impl Drop for Empty {
    fn drop(&mut self) {
        // What stays behind is a few bytes in the temporary folder of the system.
        let _ = fs::remove_dir_all(&self.folder);
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use super::*;
    use crate::environment::Installed;

    fn modules(installed: Option<Installed>) -> Modules {
        Modules {
            installed: installed.map(Rc::new),
            own: ["/a/src", "/b$"].map(PathBuf::from).to_vec(),
            first: vec![],
        }
    }

    fn installed(is_virtual: bool) -> Installed {
        Installed {
            folder: "/env".into(),
            sites: vec![],
            is_virtual,
            home: Some("/bin".to_owned()),
            version: Some("3.12".to_owned()),
            linked: vec!["/a/src".into()],
            hooked: vec![],
        }
    }

    #[test]
    fn an_empty_environment() {
        let modules = modules(Some(installed(true)));
        let one = Setup::for_names(&modules, Step::Hidden).unwrap();
        let folder = one.empty.as_ref().unwrap().folder.clone();
        let environment = &one.options["configuration"]["environment"];
        assert_eq!(environment["python"].as_str().unwrap(), written(&folder));
        assert_eq!(one.environment, None);
        let config = fs::read_to_string(folder.join("pyvenv.cfg")).unwrap();
        assert_eq!(config, "home = /bin\nversion_info = 3.12.0\n");
        let other = Setup::for_names(&modules, Step::Hidden).unwrap();
        assert_ne!(other.empty.as_ref().unwrap().folder, folder);
        drop(one);
        assert!(!folder.exists());
    }

    #[test]
    fn folders_that_come_first() {
        let mut modules = modules(Some(installed(true)));
        modules.first = vec!["/tests".into()];
        for (step, paths) in [
            (Step::Hidden, json!(["/tests"])),
            (Step::Real, json!(["/tests", "/b$$"])),
        ] {
            let setup = Setup::for_names(&modules, step).unwrap();
            let environment = &setup.options["configuration"]["environment"];
            assert_eq!(environment["extra-paths"], paths);
        }
    }

    #[test]
    fn the_real_environment() {
        let setup = Setup::for_checks(&modules(Some(installed(true)))).unwrap();
        assert_eq!(setup.environment, Some("/env".into()));
        // The other one is linked, so `ty` finds it.
        let own = json!({ "configuration": { "environment": { "extra-paths": ["/b$$"] } } });
        assert_eq!(setup.options, own);
        let setup = Setup::for_checks(&modules(Some(installed(false)))).unwrap();
        assert_eq!(setup.environment, None);
        // With no package at all the project has still its own.
        let setup = Setup::for_checks(&modules(None)).unwrap();
        assert_eq!(setup.options, json!({}));
        assert_eq!(
            setup.environment,
            setup.empty.map(|empty| empty.folder.clone())
        );
    }
}
