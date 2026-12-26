//! Where the Dart SDK of the project lies.

use std::env::consts::EXE_EXTENSION;
use std::ffi::OsStr;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;

use oma_code_core::{Context, Reason, Refusal, Started};

use crate::paths;

/// The variable that names the `dart` to use.
const NAMED: &str = "OMA_CODE_DART";

/// The SDK that a project runs with.
pub struct Sdk {
    /// Its folder, with `/`.
    folder: String,
    /// Like `3.14.3`.
    pub version: String,
}

impl Sdk {
    /// # Errors
    /// There is none, or the one that somebody named is none.
    pub fn of(context: &Context) -> Result<Self, Refusal> {
        let folder = named()?.map_or_else(|| Search::begin(context).end(context), Ok)?;
        let version = std::fs::read_to_string(format!("{folder}/version"));
        Ok(Sdk {
            version: version.unwrap_or_default().trim().to_owned(),
            folder,
        })
    }

    /// Its folder, with `/`.
    pub fn folder(&self) -> &str {
        &self.folder
    }

    /// The first two numbers of the version. Without any it is an old one.
    pub fn number(&self) -> (u32, u32) {
        numbers(&self.version)
    }

    /// The program that analyses, without its arguments: compiled for this computer, or for an older SDK as a snapshot
    /// for `dart`.
    ///
    /// # Errors
    /// The SDK has none.
    pub fn analysis_server(&self) -> Result<Command, Refusal> {
        let programs = [
            ("dartaotruntime", "analysis_server_aot.dart.snapshot"),
            ("dart", "analysis_server.dart.snapshot"),
        ];
        let programs = programs.map(|(program, snapshot)| {
            let bin = Path::new(&self.folder).join("bin");
            let program = bin.join(program).with_extension(EXE_EXTENSION);
            (program, bin.join("snapshots").join(snapshot))
        });
        let mut programs = programs.into_iter();
        let program = programs.find(|(program, snapshot)| program.is_file() && snapshot.is_file());
        let (program, snapshot) = program.ok_or_else(|| {
            let message = format!("the Dart SDK in {} has no analysis server", self.folder);
            Refusal::new(Reason::NotInstalled, message)
        })?;
        let mut command = Command::new(program);
        command
            // Half as many MB for new objects as usual. Every server fills them, and a few files need no more.
            .arg("--new_gen_semi_max_size=8")
            .arg(snapshot)
            .arg(format!("--dart-sdk={}", self.folder));
        Ok(command)
    }
}

/// The folder of the SDK that somebody named, if anybody did.
///
/// # Errors
/// It is none. No other one takes its place then: an answer from another SDK would look like one from this.
pub fn named() -> Result<Option<String>, Refusal> {
    let Some(dart) = std::env::var_os(NAMED) else {
        return Ok(None);
    };
    let folder = of_program(Path::new(&dart)).ok_or_else(|| {
        let dart = dart.to_string_lossy();
        let message = format!("{NAMED} is {dart}, and that is no `dart` of a Dart SDK");
        Refusal::new(Reason::NotInstalled, message)
    });
    folder.map(Some)
}

/// Finds the SDK that the project runs with. `mise` is asked first, and it takes as long as all the rest of a small
/// question. So who knows that somebody will want the SDK begins early.
pub struct Search(Option<Started>);

impl Search {
    pub fn begin(context: &Context) -> Self {
        let mut mise = Command::new("mise");
        // The folders that it puts in front of the PATH in this project: one question for all programs.
        mise.arg("bin-paths").current_dir(context.root().path());
        Search(context.start(mise, 50).ok())
    }

    /// The folder of the SDK.
    ///
    /// # Errors
    /// There is none.
    pub fn end(self, context: &Context) -> Result<String, Refusal> {
        let mut folders = String::new();
        if let Some(mut started) = self.0 {
            // It says nothing when it fails, and then the PATH counts.
            _ = started.output.read_to_string(&mut folders);
        }
        context.check()?;
        let path = std::env::var_os("PATH").unwrap_or_default();
        in_folders(&folders).or_else(|| on_path(&path)).ok_or_else(|| {
            let message = format!(
                "neither `mise` nor the PATH has a Flutter or a Dart for this project, and {NAMED} names none"
            );
            Refusal::new(Reason::NotInstalled, message)
        })
    }
}

/// The names that a program can have.
const FLUTTER: &[&str] = if cfg!(windows) {
    &["flutter.bat"]
} else {
    &["flutter"]
};
const DART: &[&str] = if cfg!(windows) {
    &["dart.exe", "dart.bat"]
} else {
    &["dart"]
};

/// The SDK of the first `flutter` in these folders, one in each line, or else of the first `dart`.
fn in_folders(folders: &str) -> Option<String> {
    let folders = || folders.lines().map(PathBuf::from);
    first(folders(), FLUTTER).or_else(|| first(folders(), DART))
}

/// The SDK of the first `dart` on the PATH. It can be the script of Flutter: that is only looked at, and never started.
fn on_path(path: &OsStr) -> Option<String> {
    first(std::env::split_paths(path), DART)
}

fn first(folders: impl Iterator<Item = PathBuf>, names: &[&str]) -> Option<String> {
    // What a relative path means depends on the folder that somebody asks in.
    let folders = folders.filter(|folder| folder.is_absolute());
    let mut programs = folders.flat_map(|folder| names.iter().map(move |name| folder.join(name)));
    programs.find_map(|program| of_program(&program))
}

/// The SDK that this `dart` or `flutter` belongs to. Flutter has one of its own, and its `dart` is a script in front of
/// it.
fn of_program(program: &Path) -> Option<String> {
    let real = paths::from_system(&program.canonicalize().ok()?);
    let bin = paths::folder(&real);
    let folders = [paths::join(bin, "cache/dart-sdk"), paths::join(bin, "..")];
    let is_sdk = |folder: &String| Path::new(folder).join("lib/core/core.dart").is_file();
    folders.into_iter().find(is_sdk)
}

/// The first two numbers of a version, and zero for those that it does not have.
pub fn numbers(version: &str) -> (u32, u32) {
    let mut numbers = version.split('.').map(|part| part.parse().ok());
    let mut next = || numbers.next().flatten().unwrap_or_default();
    (next(), next())
}

#[cfg(test)]
mod tests {
    use super::*;
    use oma_code_core::testing::Project;

    #[test]
    fn the_first_program_in_some_folders() {
        let project = Project::new(&[
            ("one/bin/dart", ""),
            ("one/bin/dart.bat", ""),
            ("one/lib/core/core.dart", ""),
            ("flutter/bin/flutter", ""),
            ("flutter/bin/flutter.bat", ""),
            ("flutter/bin/cache/dart-sdk/lib/core/core.dart", ""),
            ("node/bin/node", ""),
        ]);
        let folders = |names: &[&str]| {
            let folder = |name| project.root().path().join(name).join("bin");
            let lines = names
                .iter()
                .map(|name| format!("{}\n", folder(name).display()));
            in_folders(&lines.collect::<String>())
        };
        let root = paths::from_system(project.root().path());
        let flutter = Some(format!("{root}/flutter/bin/cache/dart-sdk"));
        assert_eq!(folders(&["node", "one"]), Some(format!("{root}/one")));
        assert_eq!(folders(&["node", "one", "flutter"]), flutter);
        assert_eq!(folders(&["node", "gone"]), None);
        assert_eq!(in_folders("one/bin\n"), None);
    }

    #[test]
    fn the_sdk_of_a_program() {
        let project = Project::new(&[
            ("flutter/bin/dart", ""),
            ("flutter/bin/flutter", ""),
            ("flutter/bin/cache/dart-sdk/bin/dart", ""),
            ("flutter/bin/cache/dart-sdk/lib/core/core.dart", ""),
            ("other/bin/dart", ""),
        ]);
        let root = paths::from_system(project.root().path());
        let sdk = format!("{root}/flutter/bin/cache/dart-sdk");
        let of = |path: &str| of_program(&project.root().path().join(path));
        assert_eq!(of("flutter/bin/flutter").as_ref(), Some(&sdk));
        assert_eq!(of("flutter/bin/dart").as_ref(), Some(&sdk));
        assert_eq!(
            of("flutter/bin/cache/dart-sdk/bin/dart").as_ref(),
            Some(&sdk)
        );
        assert_eq!(of("other/bin/dart"), None);
        assert_eq!(of("nothing"), None);
    }

    #[test]
    fn the_first_sdk_on_the_path() {
        let project = Project::new(&[
            ("empty/README.md", ""),
            // A shim leads to another program.
            ("shims/dart", ""),
            ("shims/dart.exe", ""),
            ("flutter/bin/dart", ""),
            ("flutter/bin/dart.bat", ""),
            ("flutter/bin/cache/dart-sdk/lib/core/core.dart", ""),
            ("dart/bin/dart", ""),
            ("dart/bin/dart.exe", ""),
            ("dart/lib/core/core.dart", ""),
        ]);
        let root = project.root().path();
        let path = |folders: &[&str]| {
            let folders = folders.iter().map(|folder| root.join(folder));
            on_path(&std::env::join_paths(folders).expect("a path"))
        };
        let found = path(&["gone", "empty", "shims", "flutter/bin", "dart/bin"]);
        let root = paths::from_system(root);
        let flutter = format!("{root}/flutter/bin/cache/dart-sdk");
        assert_eq!(found, Some(flutter));
        assert_eq!(
            path(&["dart/bin", "flutter/bin"]),
            Some(format!("{root}/dart"))
        );
        assert_eq!(path(&["empty"]), None);
        assert_eq!(on_path(OsStr::new("dart/bin")), None);
    }
}
