//! The analysis server of the SDK, which has a protocol of its own.
//!
//! Paths have the form of [`paths`] here. The server wants them as the system writes them.

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::Duration;
use std::{fs, thread};

use oma_code_core::{Asked, Context, Notice, Process, Protocol, Reason, Refusal, Server, Severity};
use rustc_hash::FxHashMap;
use serde::de::{Deserialize, Deserializer, IgnoredAny};
use serde_json::{Map, Value, json};

use crate::paths;
use crate::sdk::Sdk;
use crate::state::{self, State};

/// The memory for a few files of an app.
const USUAL_MB: u32 = 300;

/// What the server says about a file, or why it says nothing.
pub type Said = Result<Vec<Finding>, String>;

#[derive(Debug, serde::Deserialize)]
pub struct Finding {
    #[serde(deserialize_with = "severity")]
    pub severity: Severity,
    #[serde(rename = "type")]
    pub kind: String,
    pub location: Location,
    pub message: String,
    pub code: String,
}

/// Where something stands in a file, in UTF-16 units.
#[derive(Debug, serde::Deserialize)]
pub struct Location {
    pub offset: u32,
    pub length: u32,
}

#[derive(serde::Deserialize)]
struct Checked {
    errors: Vec<Finding>,
}

/// The same about a file, without being asked.
#[derive(serde::Deserialize)]
struct Published {
    file: PathBuf,
    errors: Vec<Finding>,
}

#[derive(serde::Deserialize)]
struct Failure {
    message: String,
}

/// What the server says when it begins to work, and when it has nothing left to do.
#[derive(serde::Deserialize)]
struct Status {
    analysis: Option<Work>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Work {
    is_analyzing: bool,
}

pub struct Analyzer {
    server: Server,
    state: Option<State>,
    /// What counts in place of the files on the disk.
    texts: FxHashMap<String, String>,
    failures: Vec<String>,
    is_busy: bool,
}

impl Analyzer {
    /// # Errors
    /// The SDK has no server, or it does not start.
    pub fn start(context: &Context, sdk: &Sdk, state: Option<State>) -> Result<Self, Refusal> {
        let mut command = sdk.analysis_server()?;
        command.args(["--protocol=analyzer", "--client-id=oma-code"]);
        command.arg("--suppress-analytics");
        // Plugins load packages from the network first. An older server does not know the option.
        if sdk.number() >= (3, 12) {
            command.arg("--no-plugins");
            // For each library the server notes what it has used of others. To read these notes and to compare them
            // costs nearly every question more than they save. They also leave something out: when a folder is looked
            // at, the server does not see that a class has become a part of a circle, or that a parameter has another
            // name. Without the notes it looks at a file again after every change in what the file can import.
            command.arg("--no-with-fine-dependencies");
        }
        if let Some(folder) = state.as_ref().and_then(State::other_folder) {
            command.env(state::NAMED, folder);
        }
        command.current_dir(context.root().path());
        let server = Server::start(context, command, USUAL_MB, Protocol::Dart)?;
        Ok(Analyzer {
            server,
            state,
            texts: FxHashMap::default(),
            failures: Vec::new(),
            is_busy: false,
        })
    }

    /// These texts count in place of those on the disk, also for files that are not there.
    ///
    /// # Errors
    /// The server is gone.
    pub fn set_texts(&mut self, texts: &[(&str, &str)]) -> Result<(), Refusal> {
        let owned = texts.iter().copied();
        let owned = owned.map(|(path, text)| (path.to_owned(), text.to_owned()));
        self.texts.extend(owned);
        let files = texts.iter().map(|(path, text)| {
            let text = json!({ "type": "add", "content": text });
            (paths::to_system(path), text)
        });
        let files: Map<String, Value> = files.collect();
        self.tell("analysis.updateContent", &json!({ "files": files }))
    }

    /// What was put in place of these files is gone again; the disk counts once more.
    ///
    /// # Errors
    /// The server is gone.
    pub fn remove_texts(&mut self, paths: &[&str]) -> Result<(), Refusal> {
        for path in paths {
            self.texts.remove(*path);
        }
        let files = paths.iter().map(|path| {
            let text = json!({ "type": "remove" });
            (paths::to_system(path), text)
        });
        let files: Map<String, Value> = files.collect();
        self.tell("analysis.updateContent", &json!({ "files": files }))
    }

    /// Begins to work on these files with the settings that count for them. What was before is over. The server watches
    /// each of the files, so many of them take long.
    ///
    /// # Errors
    /// The server is gone, or it cannot work with the settings.
    pub fn set_roots(&mut self, paths: &[&str]) -> Result<(), Refusal> {
        let files: Vec<_> = paths.iter().map(|path| paths::to_system(path)).collect();
        let roots = json!({ "included": files, "excluded": [] });
        self.tell("analysis.setAnalysisRoots", &roots)
    }

    fn tell(&mut self, method: &str, what: &Value) -> Result<(), Refusal> {
        let asked = self.server.ask(method, what)?;
        let answer = self.server.answer::<IgnoredAny>(asked)?;
        answer.map(drop).map_err(|why| {
            let message = format!("the analyzer cannot work with this project: {why}");
            Refusal::new(Reason::EngineFailed, message)
        })
    }

    /// Asks what is wrong in files in Dart. They need not be roots: for others the settings of a root count, so there
    /// should be only one.
    ///
    /// # Errors
    /// The server is gone.
    pub fn ask(&mut self, paths: &[&str]) -> Result<Vec<Asked>, Refusal> {
        let asked = paths.iter().map(|path| {
            let file = json!({ "file": paths::to_system(path) });
            self.server.ask("analysis.getErrors", file)
        });
        asked.collect()
    }

    /// The same, and waits for the answers.
    ///
    /// # Errors
    /// The server is gone.
    pub fn check(&mut self, paths: &[&str]) -> Result<Vec<Said>, Refusal> {
        let asked = self.ask(paths)?;
        self.answers(asked)
    }

    /// Waits for the answers.
    ///
    /// # Errors
    /// The server is gone.
    pub fn answers(&mut self, asked: Vec<Asked>) -> Result<Vec<Said>, Refusal> {
        let said = asked.into_iter().map(|asked| {
            let answer = self.server.answer::<Checked>(asked)?;
            Ok(answer.map(|answer| answer.errors))
        });
        said.collect()
    }

    /// What is wrong in the files of a folder, by their paths. The folder is the only root afterwards.
    ///
    /// For many files this is much quicker than [`Self::check`]: there the server works on each file anew, and here it
    /// takes from its cache what it has found before. It says nothing about files that the options leave out, and
    /// nothing about one at which it failed.
    ///
    /// It stops early, and the answer is `false`, when that `is_enough` for one server, given how many files are in
    /// `said`. One that is [`Self::renewed`] can go on then: it finds in the cache what this one has worked out. When
    /// this one cannot write there, as in many sandboxes, it goes on to the end.
    ///
    /// # Errors
    /// The server is gone, or it cannot work with the settings.
    pub fn check_folder(
        &mut self,
        folder: &str,
        said: &mut FxHashMap<String, Vec<Finding>>,
        is_enough: impl Fn(&Process, usize) -> bool,
    ) -> Result<bool, Refusal> {
        let status = json!({ "subscriptions": ["STATUS"] });
        self.tell("server.setSubscriptions", &status)?;
        // It does not say again what is wrong in a root that it has already.
        self.set_roots(&[])?;
        // Until here it has spoken about others.
        self.published();
        self.set_roots(&[folder])?;
        // It can answer before it says that it has begun.
        self.is_free()?;
        said.extend(self.published());
        while self.is_busy {
            if is_enough(self.server.process(), said.len())
                && self.state.as_ref().is_some_and(State::is_writable)
            {
                self.set_roots(&[])?;
                said.extend(self.published());
                return Ok(false);
            }
            let notice = self.server.notice()?;
            self.hear(&notice, said);
        }
        Ok(true)
    }

    /// A new server with the same texts and without roots. It starts when the memory of this one is free.
    ///
    /// # Errors
    /// The server does not start, or it is gone.
    pub fn renewed(mut self, context: &Context, sdk: &Sdk) -> Result<Self, Refusal> {
        self.write_all();
        let failures = self.failures();
        drop(self.server);
        let mut next = Self::start(context, sdk, self.state)?;
        next.failures = failures;
        let texts = self.texts.iter();
        let texts = texts.map(|(path, text)| (path.as_str(), text.as_str()));
        next.set_texts(&texts.collect::<Vec<_>>())?;
        Ok(next)
    }

    /// What is wrong in files in YAML, given by their paths and texts. They are the roots afterwards.
    ///
    /// # Errors
    /// The server is gone, or it cannot work with the settings.
    pub fn check_yaml(&mut self, files: &[(&str, &str)]) -> Result<Vec<Said>, Refusal> {
        // The server says that nothing is wrong with a pubspec that it cannot read. As options the same text gets an
        // error. This file is only in its memory.
        let as_options = |path: &str| {
            let folder = path.strip_suffix("/pubspec.yaml")?;
            Some(format!(
                "{folder}/.dart_tool/oma-code/analysis_options.yaml"
            ))
        };
        let copies = files
            .iter()
            .filter_map(|(path, text)| Some((as_options(path)?, *text)));
        let copies: Vec<_> = copies.collect();
        let copies = copies.iter().map(|(path, text)| (path.as_str(), *text));
        let copies: Vec<_> = copies.collect();
        self.set_texts(&copies)?;
        let roots = files.iter().chain(&copies).map(|(path, _)| *path);
        self.set_roots(&roots.collect::<Vec<_>>())?;

        // It says this before it answers that it has the roots.
        let mut said = self.published();
        let mut about = |path: &str| {
            let nothing = || "the analyzer has said nothing about it".to_owned();
            said.remove(path).ok_or_else(nothing)
        };
        let all = files.iter().map(|(path, _)| {
            let mut found = about(path)?;
            if let Some(copy) = as_options(path) {
                let others = about(&copy)?.into_iter();
                found.extend(others.filter(|one| one.code == "parse_error"));
            }
            Ok(found)
        });
        Ok(all.collect())
    }

    /// What the server has said about files without being asked, by their paths.
    fn published(&mut self) -> FxHashMap<String, Vec<Finding>> {
        let mut files = FxHashMap::default();
        for notice in self.server.notices().collect::<Vec<_>>() {
            self.hear(&notice, &mut files);
        }
        files
    }

    fn hear(&mut self, notice: &Notice, files: &mut FxHashMap<String, Vec<Finding>>) {
        match notice.method.as_str() {
            "analysis.errors" => match notice.read::<Published>() {
                Ok(about) => {
                    files.insert(paths::from_system(&about.file), about.errors);
                }
                Err(why) => self.failures.push(why),
            },
            "server.status" => match notice.read::<Status>() {
                Ok(status) => {
                    self.is_busy = status
                        .analysis
                        .map_or(self.is_busy, |work| work.is_analyzing);
                }
                Err(why) => self.failures.push(why),
            },
            "server.error" => {
                let failure = notice.read::<Failure>();
                let failure = failure.map_or_else(|why| why, |failure| failure.message);
                self.failures.push(failure);
            }
            _ => {}
        }
    }

    /// What failed in the server since the last time. It goes on then, and can leave something out.
    pub fn failures(&mut self) -> Vec<String> {
        self.published();
        std::mem::take(&mut self.failures)
    }

    /// The server still writes into its cache what it has learned about packages. Ended now, it would have to learn it
    /// again for the next question. For Flutter these are thousands of small files: a moment, but half a minute on
    /// Windows.
    pub fn finish(mut self, context: &Context) {
        context.afterwards(move |_| {
            // Nobody reads again what is in a copy.
            if !self.state.as_ref().is_some_and(State::is_copy) {
                self.write_all();
            }
        });
    }

    /// Waits until the server has written everything. It is of no use afterwards.
    pub fn write_all(&mut self) {
        match &self.state {
            // It answers when it is done.
            Some(state) if state.is_view() => drop(self.tell("server.shutdown", &Value::Null)),
            Some(state) => {
                let cache = state.cache().to_owned();
                let end = format!("-temp-{}", self.server.process().id());
                wait_for_files(&cache, &end, || self.is_free().is_ok());
            }
            None => {}
        }
    }

    /// Waits until the server has nothing else to do.
    fn is_free(&mut self) -> Result<(), Refusal> {
        let asked = self.server.ask("server.getVersion", Value::Null)?;
        self.server.answer::<IgnoredAny>(asked).map(drop)
    }
}

/// Waits until the server has written its files. It has up to 20 at a time, and their names end like this until they
/// are complete. While it does something else it begins none, so each look comes when it `is_free`. On Windows it
/// cannot replace a file that another server reads, and then leaves its own there for ever, so files at which nothing
/// happens any more do not count.
fn wait_for_files(cache: &Path, end: &str, mut is_free: impl FnMut() -> bool) {
    let mut files = BTreeSet::new();
    let mut looks = 0;
    while looks < if files.is_empty() { 3 } else { 100 } && is_free() {
        thread::sleep(Duration::from_millis(20));
        let now = files_with(cache, end);
        looks = if now == files { looks + 1 } else { 0 };
        files = now;
    }
}

fn severity<'d, D: Deserializer<'d>>(from: D) -> Result<Severity, D::Error> {
    let name = String::deserialize(from)?;
    Ok(match name.as_str() {
        "INFO" => Severity::Info,
        "WARNING" => Severity::Warning,
        _ => Severity::Error,
    })
}

/// The files in a folder whose names end like this.
fn files_with(folder: &Path, end: &str) -> BTreeSet<OsString> {
    let files = fs::read_dir(folder).into_iter().flatten().flatten();
    let names = files.map(|file| file.file_name());
    names
        .filter(|name| name.to_string_lossy().ends_with(end))
        .collect()
}

#[cfg(test)]
mod tests {
    use oma_code_core::testing::Project;

    use super::*;

    /// How often it looks while these files lie in the cache, and the first of them goes after 10 looks.
    fn looks(files: &[(&str, &str)]) -> u32 {
        let project = Project::new(files);
        let mut looks = 0;
        wait_for_files(project.root().path(), "-temp-7", || {
            if looks == 10 {
                fs::remove_file(project.root().path().join(files[0].0)).unwrap();
            }
            looks += 1;
            looks < 500
        });
        looks
    }

    #[test]
    fn the_cache_of_the_server() {
        // Those of others do not count.
        assert_eq!(looks(&[("a", ""), ("a-temp-75", ""), ("a-temp-8", "")]), 3);
        assert_eq!(looks(&[("a-temp-7", "")]), 14);
        // One that stays.
        assert_eq!(looks(&[("a-temp-7", ""), ("b-temp-7", "")]), 111);
    }
}
