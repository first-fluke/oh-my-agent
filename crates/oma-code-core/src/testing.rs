//! A small project on the disk, for tests of all crates (feature `testing`).

use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use crate::{Context, Limits, ProjectPath, Root, Tools};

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
