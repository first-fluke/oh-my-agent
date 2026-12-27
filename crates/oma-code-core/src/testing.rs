//! A small project on the disk, for tests of all crates (feature `testing`).

use std::collections::{HashSet, VecDeque};
use std::fs::File;
use std::mem;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use crate::{
    Answer, Checked, Context, Found, Limits, Look, Next, ProjectPath, Root, SourceText, Tools,
};

/// A project in a folder of its own, which is removed with this value.
#[derive(Debug)]
pub struct Project {
    root: Root,
}

impl Project {
    /// Writes these files, given as path and text.
    ///
    /// # Panics
    /// The disk does not take them.
    #[must_use]
    pub fn new(files: &[(&str, &str)]) -> Self {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let number = COUNT.fetch_add(1, Ordering::Relaxed);
        let name = format!("oma-code-test-{}-{number}", std::process::id());
        let folder = std::env::temp_dir().join(name);
        std::fs::create_dir_all(&folder).expect("a folder for the test");
        let project = Self {
            root: Root::open(&folder).expect("the folder of the test"),
        };
        for (path, text) in files {
            project.write(path, text);
        }
        project
    }

    /// Writes a file, or replaces it.
    ///
    /// # Panics
    /// The disk does not take it.
    pub fn write(&self, path: &str, text: &str) {
        let path = ProjectPath::new(path).expect("a path inside the project");
        let file = self.root.absolute(&path);
        let folder = file.parent().expect("a folder");
        std::fs::create_dir_all(folder).expect("the folder of the file");
        std::fs::write(file, text).expect("the file");
    }

    pub fn root(&self) -> &Root {
        &self.root
    }

    /// A question to this project, with the usual limits.
    pub fn context(&self) -> Context {
        self.context_with(Limits::default())
    }

    pub fn context_with(&self, limits: Limits) -> Context {
        Context::new(self.root.clone(), tools(), limits)
    }

    /// A question to a project that is only a folder of this one.
    pub fn context_in(&self, root: Root) -> Context {
        Context::new(root, tools(), Limits::default())
    }
}

/// Asks a compiler about files, each with its path and perhaps another text than the one on the disk. First come those
/// without one, then all others together. One more text for the same file has to wait for the next look. The answer has
/// what is said about each, in the order of `texts`.
///
/// # Errors
/// There is no answer.
///
/// # Panics
/// The compiler says something about more files than those of a look, or about fewer.
pub fn looks(
    texts: &[(&str, Option<&str>)],
    ask: impl FnOnce(Look, &mut Next<'_>) -> Answer<()>,
) -> Answer<Vec<Checked>> {
    let numbers = 0..texts.len();
    let (first, mut others): (Vec<_>, Vec<_>) =
        numbers.partition(|number| texts[*number].1.is_none());
    let mut rounds = VecDeque::from([first]);
    while !others.is_empty() {
        let mut seen = HashSet::new();
        let (round, later) = others
            .into_iter()
            .partition(|number| seen.insert(texts[*number].0));
        rounds.push_back(round);
        others = later;
    }
    let is_compared = rounds.len() > 1;
    rounds.retain(|round| !round.is_empty());
    let look = |round: &[usize]| {
        let path =
            |number: &usize| ProjectPath::new(texts[*number].0).expect("a path inside the project");
        let text = |number: &usize| {
            let text = SourceText::new(texts[*number].1?);
            Some((path(number), Some(Arc::new(text))))
        };
        Look {
            files: round.iter().map(path).collect(),
            texts: round.iter().filter_map(text).collect(),
            is_compared,
        }
    };
    let mut asked = rounds.pop_front().unwrap_or_default();
    let mut all = Found::new(Vec::new(), Vec::new());
    let end = ask(look(&asked), &mut |found| {
        let round = mem::replace(&mut asked, rounds.pop_front().unwrap_or_default());
        let found = found.map(|found| {
            assert_eq!(found.len(), round.len(), "one for each file");
            round.into_iter().zip(found).collect()
        });
        let known = mem::replace(&mut all, Found::new(Vec::new(), Vec::new()));
        all = known.join(found);
        Ok((!asked.is_empty()).then(|| look(&asked)))
    })?;
    all.and_then(|mut all: Vec<(usize, Checked)>| {
        all.sort_by_key(|(number, _)| *number);
        Ok(end.map(|()| all.into_iter().map(|(_, checked)| checked).collect()))
    })
}

/// The pinned programs, for tests that need them: `OMA_CODE_TOOLS` names their folder.
fn tools() -> Tools {
    Tools::in_folder(std::env::var_os("OMA_CODE_TOOLS").map_or_else(PathBuf::new, PathBuf::from))
}

/// A program for tests that need one: this test program itself, which then runs the one test with this name.
/// That test does what [`work`] says, and nothing when it runs among the others. So these tests need no other
/// program and are the same on every system.
///
/// # Panics
/// The system does not tell where this program lies.
pub fn helper(test: &str, work: &str) -> Command {
    let mut command = Command::new(std::env::current_exe().expect("the path of this program"));
    command.args(["--exact", test, "--nocapture"]);
    command.env(WORK, work);
    command
}

/// What the test that was started as a [`helper`] has to do.
pub fn work() -> Option<String> {
    std::env::var(WORK).ok()
}

const WORK: &str = "OMA_CODE_TEST_HELPER";

/// Has some program locked this file? The system opens a lock when its holder is gone, so this tells whether a
/// program still runs.
pub fn is_locked(file: impl AsRef<Path>) -> bool {
    File::open(file).is_ok_and(|file| file.try_lock().is_err())
}

/// # Panics
/// It is not so after 20 seconds.
pub fn wait_until(what: &str, mut done: impl FnMut() -> bool) {
    let begin = Instant::now();
    while !done() {
        let in_time = begin.elapsed() < Duration::from_secs(20);
        assert!(in_time, "not in time: {what}");
        thread::sleep(Duration::from_millis(5));
    }
}

/// Runs Git in a folder of the project, without the settings of whoever runs the tests.
///
/// # Panics
/// There is no Git, or it refuses.
pub fn git(project: &Project, folder: &str, arguments: &str) -> String {
    let mut git = Command::new("git");
    for name in ["GIT_DIR", "GIT_INDEX_FILE", "GIT_WORK_TREE"] {
        git.env_remove(name);
    }
    let settings = [
        "user.name=t",
        "user.email=t@t",
        "init.defaultBranch=main",
        // Else it may pack its objects anew behind our back.
        "maintenance.auto=false",
    ];
    git.args(settings.iter().flat_map(|setting| ["-c", setting]))
        .args(arguments.split(' '))
        .current_dir(project.root().path().join(folder));
    let output = git.output().unwrap();
    let complaint = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "git {arguments}: {complaint}");
    String::from_utf8(output.stdout).unwrap()
}

/// Gives a number below the one that it gets, always the same ones in the same order.
pub fn dice(mut state: u32) -> impl FnMut(usize) -> usize {
    move |most| {
        state = state.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (state >> 16) as usize % most
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        // What stays behind lies in the temporary folder of the system.
        let _ = std::fs::remove_dir_all(self.root.path());
    }
}
