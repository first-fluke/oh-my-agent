//! Where the Dart SDK of the project lies.

use std::ffi::OsStr;
use std::io::Read;
use std::path::Path;
use std::process::Command;

use oma_code_core::{Context, Reason, Refusal};

use crate::paths;

/// The variable that names the `dart` to use.
const NAMED: &str = "OMA_CODE_DART";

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

/// The folder of the SDK that the project runs with.
///
/// # Errors
/// There is none.
pub fn find(context: &Context) -> Result<String, Refusal> {
    for program in ["flutter", "dart"] {
        if let Some(folder) = installed(context, program)? {
            return Ok(folder);
        }
    }
    let path = std::env::var_os("PATH").unwrap_or_default();
    on_path(&path).ok_or_else(|| {
        let message = format!(
            "neither `mise` nor the PATH has a Flutter or a Dart for this project, and {NAMED} names none"
        );
        Refusal::new(Reason::NotInstalled, message)
    })
}

fn installed(context: &Context, program: &str) -> Result<Option<String>, Refusal> {
    let mut mise = Command::new("mise");
    mise.args(["which", program])
        .current_dir(context.root().path());
    let mut path = String::new();
    let Ok(mut started) = context.start(mise, 50) else {
        context.check()?;
        return Ok(None);
    };
    let read = started.output.read_to_string(&mut path);
    Ok(read.ok().and_then(|_| of_program(Path::new(path.trim()))))
}

/// The SDK of the first `dart` on the PATH. It can be the script of Flutter: that is only looked at, and never started.
fn on_path(path: &OsStr) -> Option<String> {
    let names: &[&str] = if cfg!(windows) {
        &["dart.exe", "dart.bat"]
    } else {
        &["dart"]
    };
    // What a relative path means depends on the folder that somebody asks in.
    let folders = std::env::split_paths(path).filter(|folder| folder.is_absolute());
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

#[cfg(test)]
mod tests {
    use super::*;
    use oma_code_core::testing::Project;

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
