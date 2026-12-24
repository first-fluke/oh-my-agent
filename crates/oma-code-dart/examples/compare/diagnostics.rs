//! Asks what is wrong in every file of every package.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::Path;
use std::time::Instant;

use oma_code_core::{
    Checked, Context, Engine, Found, Language, Open, ProjectPath, Severity, TextToCheck,
};
use oma_code_dart::Dart;
use serde::Deserialize;

/// What `dart analyze` says about a package, and the files that it looks at.
#[derive(Deserialize)]
struct Package {
    folder: String,
    /// Nothing: nobody but the SDK knows.
    files: Option<Vec<String>>,
    /// Nothing: it did not come to an end.
    findings: Option<Vec<Finding>>,
}

/// The file, where it begins and ends there, how bad it is, its code and what it says.
#[derive(Deserialize)]
struct Finding(String, u32, u32, String, String, String);

pub fn compare(question: impl Fn() -> Context, said: &Path) -> Vec<String> {
    let content = std::fs::read_to_string(said).expect("what the analyzer says");
    let packages: Vec<Package> = content
        .lines()
        .map(|line| serde_json::from_str(line).expect("a line of the analyzer"))
        .collect();
    let context = question();
    let path = |absolute: &str| context.root().relative(Path::new(absolute));
    let folder = |package: &Package| path(&package.folder).expect("a folder of the project");
    let folders: HashSet<ProjectPath> = packages.iter().map(folder).collect();
    let (listed, _) = parts(context.files().expect("the files"));
    let mut differences = Vec::new();
    let mut reasons = BTreeMap::<String, Vec<ProjectPath>>::new();
    for package in &packages {
        let folder = folder(package);
        let Some(findings) = &package.findings else {
            differences.push(format!("`dart analyze` has no answer about {folder}"));
            continue;
        };
        let is_here = |path: &ProjectPath| {
            let above = |folder: &ProjectPath| (!folder.is_root()).then(|| folder.folder());
            let mut above = std::iter::successors(Some(path.folder()), above);
            Language::checking(path) == Some(Language::Dart)
                && above.find(|folder| folders.contains(folder)).as_ref() == Some(&folder)
        };
        let analysed = package.files.as_ref().map(|files| {
            let files = files.iter().filter_map(|file| path(file));
            files.collect::<BTreeSet<_>>()
        });
        let files = analysed.iter().flatten().chain(&listed);
        let files = files.filter(|path| is_here(path));
        let files: BTreeSet<ProjectPath> = files.cloned().collect();
        let texts = files.iter().map(|path| TextToCheck {
            path: path.clone(),
            text: None,
        });
        let texts: Vec<_> = texts.collect();
        let asked = question();
        let begin = Instant::now();
        let answer = Dart.diagnostics(&asked, &texts);
        let took = begin.elapsed().as_secs_f64();
        asked.finish();
        let (checked, open) = match answer {
            Ok(found) => parts(found),
            Err(refusal) => {
                differences.push(format!("no answer about {folder}: {refusal}"));
                continue;
            }
        };

        let mut wanted = BTreeSet::new();
        for Finding(file, from, to, severity, code, message) in findings {
            let message = without_folder(message);
            if let Some(path) = path(file).filter(|path| files.contains(path)) {
                let text = context.read(&path).expect("a text");
                let span = text.span(text.from_utf16(*from), text.from_utf16(*to));
                let at = format!("{path}:{}-{}", span.from, span.to);
                wanted.insert((path, format!("{at} {severity} {code}: {message}")));
            }
        }
        let mut found = BTreeSet::new();
        for (path, checked) in files.iter().zip(&checked) {
            let is_analysed = matches!(checked, Checked::Analysed(_));
            let wanted = analysed.as_ref().map(|all| all.contains(path));
            if wanted.is_some_and(|wanted| wanted != is_analysed) {
                let what = if is_analysed { "analysed" } else { "excluded" };
                differences.push(format!("{path} is {what} only here"));
            }
            let Checked::Analysed(all) = checked else {
                continue;
            };
            for one in all {
                let severity = match one.severity {
                    Severity::Error => "ERROR",
                    Severity::Warning => "WARNING",
                    _ => "INFO",
                };
                let code = one.code.as_deref().unwrap_or_default();
                let at = format!("{path}:{}-{}", one.span.from, one.span.to);
                let message = without_folder(&one.message);
                found.insert((path.clone(), format!("{at} {severity} {code}: {message}")));
            }
        }
        let is_open = |path: &ProjectPath| open.iter().any(|open| open.path == *path);
        for (path, finding) in wanted.symmetric_difference(&found) {
            let whose = if found.contains(&(path.clone(), finding.clone())) {
                "only here"
            } else if is_open(path) {
                continue;
            } else {
                "missing here"
            };
            differences.push(format!("{whose}: {finding}"));
        }
        for Open {
            path, why, message, ..
        } in &open
        {
            let places = reasons.entry(format!("{why:?}: {message}")).or_default();
            places.push(path.clone());
        }
        println!(
            "{folder}: {} files, {} findings, {} open, {took:.1} s",
            files.len(),
            found.len(),
            open.len()
        );
    }
    for (reason, places) in reasons {
        println!(
            "open, {} times like in {}: {reason}",
            places.len(),
            places[0]
        );
    }
    differences
}

/// Older versions say about an `include` for which folder they looked for it, and that is not the same here.
fn without_folder(message: &str) -> &str {
    message.split(" when analyzing ").next().unwrap_or(message)
}

fn parts<T>(found: Found<T>) -> (T, Vec<Open>) {
    match found {
        Found::Complete(all) => (all.into_items(), Vec::new()),
        Found::Incomplete(some) => {
            let open = some.open().to_vec();
            (some.into_items(), open)
        }
    }
}
