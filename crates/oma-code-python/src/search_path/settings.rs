//! The folders that the settings of the tests name: `pythonpath` for pytest, and `PYTHONPATH` for tox and other tools.
//!
//! Python looks there before it comes to the installed packages. No file with Python says so, and most of these folders are
//! those in which it would look anyway.

use oma_code_core::ProjectPath;
use toml::Value;

use super::{Change, Place, When};
use crate::files::{Files, PYTEST, tool};

/// Without one of these a file names no such folder. The second one comes from a plugin that was there before pytest could
/// do it itself.
const WORDS: [&str; 3] = ["pythonpath", "python_paths", "PYTHONPATH"];
/// The option that says what pytest does with the folder of a test.
const MODE: &str = "--import-mode";

/// What the settings of the tests do to the folders in which Python looks.
#[derive(Debug, Default)]
pub struct Settings {
    /// The folder in which Python looks first stands first.
    pub changes: Vec<Change>,
    pub mode: Mode,
}

/// What pytest does with the folders of the tests, and with those that have a `conftest.py`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// It puts them in front of all others.
    #[default]
    Prepend,
    /// It puts them behind all others.
    Append,
    /// Nothing, so Python does not look there.
    Importlib,
    /// That depends on the folder in which somebody starts it.
    Unknown,
}

impl Mode {
    /// Do the folders of `pythonpath` come before those of the tests?
    pub fn is_late(self) -> bool {
        matches!(self, Self::Append | Self::Importlib)
    }
}

/// The settings in some folders, each of which lies in the next one.
pub fn settings(files: &Files, above: &[ProjectPath]) -> Settings {
    let read = |folder: &ProjectPath| {
        let names = PYTEST.iter();
        let names = names.filter(|name| files.folders.has_settings(folder, &[**name]));
        let all = names.filter_map(|name| {
            let path = folder.join(name).ok()?;
            let text = files.context.read(&path).ok()?;
            Some((path, text))
        });
        all.collect::<Vec<_>>()
    };
    let there: Vec<_> = above.iter().map(read).collect();
    let mut texts = there.iter().flatten().map(|(_, text)| text.as_str());
    let words = WORDS.iter().chain([&MODE]);
    if !texts.any(|text| words.clone().any(|word| text.contains(word))) {
        return Settings::default();
    }
    // The first file for pytest in each folder, and what it says about one of these options.
    let options = |names: &[&str]| {
        let all = there.iter().filter_map(|all| {
            let mut all = all.iter();
            all.find_map(|(path, text)| Some((path, option(files, path, text.as_str(), names)?)))
        });
        all.collect::<Vec<_>>()
    };
    // Somebody who starts it in the root gets the usual mode when no settings are there.
    let modes = options(&["addopts"]);
    let is_in_root = modes
        .iter()
        .any(|(path, _)| Some(&path.folder()) == above.last());
    let usual = (!is_in_root).then_some(Mode::Prepend);
    let mut modes = modes.iter().map(|(_, words)| mode(words)).chain(usual);
    let mode = modes.next().unwrap_or_default();
    let mode = match modes.all(|other| other == mode) {
        true => mode,
        false => Mode::Unknown,
    };
    let of_pytest = options(&WORDS).into_iter();
    let of_pytest =
        of_pytest.map(|(path, folders)| folders_of(path, folders.iter().map(String::as_str)));
    let of_pytest: Vec<_> = of_pytest.collect();
    // With several of them it depends on the folder in which somebody starts pytest, unless they say the same.
    let place = match of_pytest.windows(2).all(|two| two[0] == two[1]) {
        true => Place::First,
        false => Place::Unknown,
    };
    let others = there.iter().flatten();
    let others = others.flat_map(|(path, text)| of_python(path, text.as_str()));
    let others = others.map(|folder| (Place::Unknown, folder));
    let all = of_pytest
        .into_iter()
        .flatten()
        .map(|folder| (place, folder));
    let all = all.chain(others).map(|(place, folder)| Change {
        at: 0,
        place,
        folder: Some(folder),
        when: When::Always,
    });
    Settings {
        changes: all.collect(),
        mode,
    }
}

/// The import mode that these words choose. The last one counts.
fn mode(words: &[String]) -> Mode {
    let words = words.iter().map(|word| word.trim_matches(['"', '\'']));
    let next = words.clone().skip(1).map(Some).chain([None]);
    let modes = words.zip(next).filter_map(|(word, next)| {
        let mode = word.strip_prefix(MODE)?;
        mode.strip_prefix('=').or(next.filter(|_| mode.is_empty()))
    });
    match modes.last() {
        Some("append") => Mode::Append,
        Some("importlib") => Mode::Importlib,
        _ => Mode::Prepend,
    }
}

/// What a file says about the first of these options of pytest that it has. Nothing when pytest goes on to the next file,
/// because this one is not for it.
fn option(files: &Files, path: &ProjectPath, text: &str, names: &[&str]) -> Option<Vec<String>> {
    let table = files.table(path).filter(|_| path.name().ends_with(".toml"));
    let words = match path.name() {
        "pyproject.toml" => {
            let options = tool(table.as_ref()?, &["pytest"])?;
            listed(options.get("ini_options").unwrap_or(options), names)
        }
        "pytest.toml" | ".pytest.toml" => {
            let options = table.as_ref()?.get("pytest");
            options
                .map(|options| listed(options, names))
                .unwrap_or_default()
        }
        // These are for pytest, whatever stands in them.
        "pytest.ini" | ".pytest.ini" => in_section(text, "[pytest]", names).unwrap_or_default(),
        "tox.ini" => in_section(text, "[pytest]", names)?,
        _ => in_section(text, "[tool:pytest]", names)?,
    };
    Some(words.into_iter().map(str::to_owned).collect())
}

/// The words of an option in a table.
fn listed<'t>(options: &'t Value, names: &[&str]) -> Vec<&'t str> {
    let mut values = names.iter().filter_map(|name| options.get(name));
    match values.next() {
        Some(Value::String(all)) => all.split_whitespace().collect(),
        Some(Value::Array(all)) => all.iter().filter_map(Value::as_str).collect(),
        _ => vec![],
    }
}

/// The same in a section of a file like `pytest.ini`. Nothing when it has no such section. A value goes on as long as its
/// lines start further right.
fn in_section<'t>(text: &'t str, section: &str, names: &[&str]) -> Option<Vec<&'t str>> {
    let mut lines = text.lines().skip_while(|line| line.trim_end() != section);
    lines.next()?;
    let (mut is_named, mut all) = (false, Vec::new());
    for line in lines.take_while(|line| !line.starts_with('[')) {
        let value = if line.starts_with(char::is_whitespace) {
            line
        } else {
            let (key, value) = line.split_once(['=', ':']).unwrap_or_default();
            is_named = names.contains(&key.trim_end());
            value
        };
        if is_named && !value.trim_start().starts_with(['#', ';']) {
            all.extend(value.split_whitespace());
        }
    }
    Some(all)
}

/// The folders in `PYTHONPATH = {toxinidir}/src:lib`, wherever that stands in the file.
fn of_python(path: &ProjectPath, text: &str) -> Vec<ProjectPath> {
    let values = text.lines().filter_map(|line| {
        let (front, behind) = line.split_once("PYTHONPATH")?;
        let behind = behind.trim_start_matches(['"', '\'', ' ', '\t']);
        let mut words = behind.strip_prefix('=')?.split_whitespace();
        words.next().filter(|_| !front.contains(['#', ';']))
    });
    let values = values.map(|value| {
        let names = [("{toxinidir}", "."), ("{tox_root}", "."), ("{/}", "/")];
        let names = names.into_iter().chain([("{:}", ":")]);
        names.fold(value.to_owned(), |all, (name, meant)| {
            all.replace(name, meant)
        })
    });
    let values: Vec<_> = values.collect();
    let folders = values.iter().flat_map(|value| value.split([':', ';']));
    folders_of(path, folders)
}

/// The folders of the project that a file names, from its own place.
fn folders_of<'t>(path: &ProjectPath, names: impl Iterator<Item = &'t str>) -> Vec<ProjectPath> {
    let names = names.map(|name| name.trim_matches(['"', '\'', ',', '}']));
    let names = names.filter(|name| !name.is_empty());
    names
        .filter_map(|name| path.folder().join(name).ok())
        .collect()
}
