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

/// What the settings in some folders do, each of which lies in the next one. The folder in which Python looks first stands
/// first.
pub fn changes(files: &Files, above: &[ProjectPath]) -> Vec<Change> {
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
    if !texts.any(|text| WORDS.iter().any(|word| text.contains(word))) {
        return vec![];
    }
    let of_pytest = there.iter().filter_map(|all| {
        let mut all = all.iter();
        all.find_map(|(path, text)| of_pytest(files, path, text.as_str()))
    });
    let of_pytest: Vec<_> = of_pytest.collect();
    // With several of them it depends on the folder in which somebody starts pytest.
    let place = match of_pytest.len() {
        1 => Place::First,
        _ => Place::Unknown,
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
    all.collect()
}

/// What a file names for pytest. Nothing when pytest goes on to the next file, because this one is not for it.
fn of_pytest(files: &Files, path: &ProjectPath, text: &str) -> Option<Vec<ProjectPath>> {
    let table = files.table(path).filter(|_| path.name().ends_with(".toml"));
    let folders = match path.name() {
        "pyproject.toml" => {
            let options = tool(table.as_ref()?, &["pytest"])?;
            listed(options.get("ini_options").unwrap_or(options))
        }
        "pytest.toml" | ".pytest.toml" => {
            let options = table.as_ref()?.get("pytest");
            options.map(listed).unwrap_or_default()
        }
        // These are for pytest, whatever stands in them.
        "pytest.ini" | ".pytest.ini" => in_section(text, "[pytest]").unwrap_or_default(),
        "tox.ini" => in_section(text, "[pytest]")?,
        _ => in_section(text, "[tool:pytest]")?,
    };
    Some(folders_of(path, folders.into_iter()))
}

/// The folders in a table with the options of pytest.
fn listed(options: &Value) -> Vec<&str> {
    let mut values = WORDS.iter().filter_map(|word| options.get(word));
    match values.next() {
        Some(Value::String(all)) => all.split_whitespace().collect(),
        Some(Value::Array(all)) => all.iter().filter_map(Value::as_str).collect(),
        _ => vec![],
    }
}

/// The folders in a section of a file like `pytest.ini`. Nothing when it has no such section. A value goes on as long as its
/// lines start further right.
fn in_section<'t>(text: &'t str, name: &str) -> Option<Vec<&'t str>> {
    let mut lines = text.lines().skip_while(|line| line.trim_end() != name);
    lines.next()?;
    let (mut is_named, mut all) = (false, Vec::new());
    for line in lines.take_while(|line| !line.starts_with('[')) {
        let value = if line.starts_with(char::is_whitespace) {
            line
        } else {
            let (key, value) = line.split_once(['=', ':']).unwrap_or_default();
            is_named = WORDS.contains(&key.trim_end());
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
