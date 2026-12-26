//! What `ty` is told about a project before it looks at it.
//!
//! `ty` reads what an installed package says about its types as soon as a file imports it, and most of the time
//! goes there. For most questions about names of the repository this is not needed. So the first answer comes
//! from an empty environment that knows only the repository's own packages, and what is open then is asked
//! again with the real one.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::{env, fs, io, iter};

use oma_code_core::{ProjectPath, Reason, Refusal};
use serde_json::{Value, json};

use crate::environment::{Installed, Modules};

/// For an environment that does not say its version.
const VERSION: &str = "3.14";
/// What packages with the decorator for fixtures have in them.
const FIXTURE: &str = "from _pytest.fixtures import fixture as fixture\n";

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
    /// The packages that `ty` sees.
    pub installed: Option<Rc<Installed>>,
    /// `ty` reads in them until it ends.
    pub temporary: Vec<Temporary>,
}

impl Setup {
    /// For questions about names.
    pub fn for_names(modules: &Modules, step: Step) -> Result<Self, Refusal> {
        let mut setup = match step {
            Step::Real => Self::for_checks(modules)?,
            Step::Hidden => {
                let empty = without_packages(modules)?;
                let first: Vec<_> = modules.first.iter().map(|folder| written(folder)).collect();
                let environment = json!({
                    "python": written(&empty.0),
                    "extra-paths": first,
                });
                Self {
                    options: json!({ "configuration": { "environment": environment } }),
                    environment: None,
                    installed: None,
                    temporary: vec![empty],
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

    /// `ty` knows how pytest finds the fixtures of a test. But only what the decorator of pytest itself makes is
    /// one for it, and pytest does not have to be installed.
    pub fn know_fixtures(&mut self) -> Result<(), Refusal> {
        let packages = Temporary::new(|folder| {
            for (package, file, text) in [
                ("_pytest", "__init__.pyi", ""),
                (
                    "_pytest",
                    "fixtures.pyi",
                    "def fixture(function=..., *, name=...): ...\n",
                ),
                ("pytest", "__init__.pyi", FIXTURE),
                ("pytest_asyncio", "__init__.pyi", FIXTURE),
            ] {
                fs::create_dir_all(folder.join(package))?;
                fs::write(folder.join(package).join(file), text)?;
            }
            Ok(())
        })?;
        let paths = &mut self.options["configuration"]["environment"]["extra-paths"];
        let mut all = vec![written(&packages.0).into()];
        all.extend(paths.as_array_mut().map(std::mem::take).unwrap_or_default());
        *paths = all.into();
        self.temporary.push(packages);
        Ok(())
    }

    /// Uses are searched in these files only, whatever the settings of the project say about them.
    ///
    /// `ty` leaves out everything, and then not these. A few hundred of them are too many to be named as what counts:
    /// then it looks into every folder, also into those with the installed packages.
    pub fn search_in<'p>(&mut self, files: impl Iterator<Item = &'p ProjectPath>) {
        let mut kept = BTreeSet::new();
        for file in files {
            kept.insert(format!("!{}", pattern(file)));
            let mut folder = file.folder();
            while !folder.is_root() && kept.insert(format!("!{}/", pattern(&folder))) {
                folder = folder.folder();
            }
        }
        // The usual exceptions, and those of the project, come before these.
        let exclude: Vec<_> = iter::once("**".to_owned()).chain(kept).collect();
        self.options["configuration"]["src"] = json!({
            "include": ["**"],
            "exclude": exclude,
            "respect-ignore-files": false,
        });
    }

    /// For what `ty check` says in the project.
    pub fn for_checks(modules: &Modules) -> Result<Self, Refusal> {
        let mut paths: Vec<_> = modules.first.iter().collect();
        let (environment, temporary) = match &modules.installed {
            Some(installed) => {
                // `ty` reads the links itself.
                let own = modules.own.iter();
                paths.extend(own.filter(|folder| !installed.linked.contains(folder)));
                (
                    installed.is_virtual.then(|| installed.folder.clone()),
                    vec![],
                )
            }
            None => {
                let empty = without_packages(modules)?;
                (Some(empty.0.clone()), vec![empty])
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
            installed: modules.installed.clone(),
            temporary,
        })
    }
}

/// A pattern that means this one file or folder.
fn pattern(path: &ProjectPath) -> String {
    let mut pattern = String::with_capacity(path.as_str().len());
    for character in path.as_str().chars() {
        match character {
            // It cannot be written in a pattern, so here any character may stand.
            '\\' => pattern.push('?'),
            _ if character.is_alphanumeric() || "_-./".contains(character) => {
                pattern.push(character)
            }
            _ => pattern.extend(['\\', character]),
        }
    }
    pattern
}

/// `ty` replaces `$NAME` in a path.
pub fn written(path: &Path) -> String {
    path.to_string_lossy().replace('$', "$$")
}

/// A folder in the temporary one of the system. It is removed with this value.
#[derive(Debug)]
pub struct Temporary(PathBuf);

impl Temporary {
    pub fn path(&self) -> &Path {
        &self.0
    }

    pub fn new(fill: impl FnOnce(&Path) -> io::Result<()>) -> Result<Self, Refusal> {
        let made = Self::make(fill);
        made.map_err(|error| Refusal::new(Reason::EngineFailed, unwritable(&error)))
    }

    pub fn make(fill: impl FnOnce(&Path) -> io::Result<()>) -> io::Result<Self> {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let made = loop {
            let number = COUNT.fetch_add(1, Ordering::Relaxed);
            let name = format!("oma-code-{}-{number}", std::process::id());
            let folder = env::temp_dir().join(name);
            // Never one that is there already: somebody else could have written into it.
            match fs::create_dir(&folder) {
                Ok(()) => break Ok(Self(folder)),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                Err(error) => break Err(error),
            }
        };
        made.and_then(|made| fill(&made.0).map(|()| made))
    }
}

impl Drop for Temporary {
    fn drop(&mut self) {
        // What stays behind is a few bytes in the temporary folder of the system.
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Why nothing can be put into the temporary folder of the system.
pub fn unwritable(error: &io::Error) -> String {
    format!("cannot write into {}: {error}", env::temp_dir().display())
}

/// An environment that has nothing but the packages of the repository.
fn without_packages(modules: &Modules) -> Result<Temporary, Refusal> {
    let installed = modules.installed.as_deref();
    let version = installed.and_then(|found| found.version.as_deref());
    let version = version.unwrap_or(VERSION);
    let home = installed.and_then(|found| found.home.as_deref());
    let home = home.unwrap_or("nowhere");
    // Like packages that are installed as a link. So their modules come last, as they do in reality: the
    // tests in the root of a repository count more than those beside one of its packages.
    let own = modules.own.iter().map(|folder| folder.to_string_lossy());
    let own: String = own.map(|folder| format!("{folder}\n")).collect();
    Temporary::new(|folder| {
        let site = if cfg!(windows) {
            folder.join("Lib")
        } else {
            folder.join("lib").join(format!("python{version}"))
        };
        let site = site.join("site-packages");
        fs::create_dir_all(&site)?;
        let config = format!("home = {home}\nversion_info = {version}.0\n");
        fs::write(folder.join("pyvenv.cfg"), config)?;
        fs::write(site.join("own.pth"), own)
    })
}

#[cfg(test)]
mod tests {
    use std::cell::OnceCell;
    use std::collections::HashSet;

    use super::*;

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
            names: HashSet::new(),
            copied: OnceCell::new(),
        }
    }

    #[test]
    fn an_empty_environment() {
        let modules = modules(Some(installed(true)));
        let one = Setup::for_names(&modules, Step::Hidden).unwrap();
        let folder = one.temporary[0].0.clone();
        let environment = &one.options["configuration"]["environment"];
        assert_eq!(environment["python"].as_str().unwrap(), written(&folder));
        assert_eq!(one.environment, None);
        let config = fs::read_to_string(folder.join("pyvenv.cfg")).unwrap();
        assert_eq!(config, "home = /bin\nversion_info = 3.12.0\n");
        let other = Setup::for_names(&modules, Step::Hidden).unwrap();
        assert_ne!(other.temporary[0].0, folder);
        drop(one);
        assert!(!folder.exists());
    }

    #[test]
    fn packages_that_give_fixtures() {
        for step in [Step::Hidden, Step::Real] {
            let mut setup = Setup::for_names(&modules(Some(installed(true))), step).unwrap();
            let paths = |setup: &Setup| {
                let environment = &setup.options["configuration"]["environment"];
                environment["extra-paths"].as_array().unwrap().clone()
            };
            let before = paths(&setup);
            setup.know_fixtures().unwrap();
            let folder = setup.temporary.last().unwrap().0.clone();
            assert!(folder.join("pytest/__init__.pyi").exists());
            assert_eq!(paths(&setup)[0], written(&folder));
            assert_eq!(paths(&setup)[1..], before);
            drop(setup);
            assert!(!folder.exists());
        }
    }

    #[test]
    fn a_pattern_means_one_file() {
        let pattern = |path: &str| pattern(&ProjectPath::new(path).unwrap());
        assert_eq!(pattern("src/größe_1-a.py"), "src/größe_1-a.py");
        assert_eq!(pattern("a [b]{c}*?!.py"), r"a\ \[b\]\{c\}\*\?\!.py");
        if !cfg!(windows) {
            assert_eq!(pattern(r"a\b.py"), "a?b.py");
        }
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
        assert_eq!(setup.environment.as_ref(), Some(&setup.temporary[0].0));
    }
}
