//! These need a Dart SDK: the one of the PATH, or the one that `OMA_CODE_DART` names.

use std::time::SystemTime;

use oma_code_core::testing::Project;
use serde_json::json;

use super::*;

const PUBSPEC: &str = "name: app\nenvironment:\n  sdk: ^3.0.0\n";

/// A package with these files, for which `pub get` was run.
fn package(files: &[(&str, &str)]) -> Project {
    let project = Project::new(&[("pubspec.yaml", PUBSPEC)]);
    installed(&project, "", &[("app", "../")]);
    for (path, text) in files {
        project.write(path, text);
    }
    project
}

/// Writes what `pub get` writes in a folder: packages by their names, and where they lie from `.dart_tool`.
fn installed(project: &Project, folder: &str, packages: &[(&str, &str)]) {
    let packages = packages.iter().map(|(name, root)| {
        json!({ "name": name, "rootUri": root, "packageUri": "lib/", "languageVersion": "3.0" })
    });
    let packages: Vec<_> = packages.collect();
    let config = json!({ "configVersion": 2, "packages": packages });
    let path = format!("{folder}/.dart_tool/package_config.json");
    project.write(path.trim_start_matches('/'), &config.to_string());
}

fn ask(context: &Context, texts: &[(&str, Option<&str>)]) -> Answer<Vec<Checked>> {
    let texts = texts.iter().map(|(path, text)| TextToCheck {
        path: ProjectPath::new(path).unwrap(),
        text: text.map(str::to_owned),
    });
    diagnostics(context, &texts.collect::<Vec<_>>())
}

/// What is said about each text, and what is open.
fn show(answer: Answer<Vec<Checked>>) -> (Vec<String>, Vec<String>) {
    let (checked, open) = match answer.unwrap() {
        Found::Complete(all) => (all.into_items(), vec![]),
        Found::Incomplete(some) => {
            let open = some.open().to_vec();
            (some.into_items(), open)
        }
    };
    let checked = checked.into_iter().map(|checked| match checked {
        Checked::Excluded => "excluded".to_owned(),
        Checked::Analysed(found) => {
            let found = found.iter().map(|one| {
                let span = one.span;
                let code = one.code.as_deref().unwrap_or_default();
                format!("{}-{} {:?} {code}", span.from, span.to, one.severity)
            });
            found.collect::<Vec<_>>().join(", ")
        }
    });
    let open = open.iter().map(|open| {
        let at = open.at.map(|at| format!(":{at}")).unwrap_or_default();
        format!("{}{at} {:?} {}", open.path, open.why, open.message)
    });
    (checked.collect(), open.collect())
}

/// The same with nothing that is open.
fn all(expected: &[&str]) -> (Vec<String>, Vec<String>) {
    let expected = expected.iter().map(|said| (*said).to_owned());
    (expected.collect(), vec![])
}

/// The version of the SDK.
fn dart(project: &Project) -> (u32, u32) {
    Sdk::of(&project.context()).unwrap().number()
}

/// The same for files as they are on the disk.
fn say(project: &Project, files: &[&str]) -> (Vec<String>, Vec<String>) {
    let texts: Vec<_> = files.iter().map(|path| (*path, None)).collect();
    show(ask(&project.context(), &texts))
}

#[test]
fn what_the_analyzer_finds() {
    let project = package(&[
        (
            "analysis_options.yaml",
            "linter:\n  rules:\n    - avoid_print\n",
        ),
        (
            "lib/a.dart",
            "import 'b.dart';\n\n/* 😀 é */ int a = b;\n// TODO: no problem.\nvoid main() => print(a);\n",
        ),
        ("lib/b.dart", "String b = '';\nString c = b!;\n"),
        ("lib/c.dart", "int c = 1;\n"),
        ("lib/d.dart", "int d = ;\n"),
    ]);
    let files = ["lib/a.dart", "lib/b.dart", "lib/c.dart", "lib/d.dart"];
    let expected = [
        "3:19-3:20 Error invalid_assignment, 5:16-5:21 Info avoid_print",
        "2:13-2:14 Warning unnecessary_non_null_assertion",
        "",
        "1:9-1:10 Error missing_identifier",
    ];
    assert_eq!(say(&project, &files), all(&expected));
}

#[test]
fn files_that_set_up_a_package() {
    let options = "include: package:gone/x.yaml\nanalyzer:\n  exclude: [\"**.g.dart\"]\n  errors:\n    todo: error\n";
    let project = package(&[
        ("analysis_options.yaml", options),
        (
            "pubspec.yaml",
            "name: app\ndependencies:\n  gone:\n    path: ../gone\n",
        ),
        (
            "lib/a.dart",
            "// TODO: the options say that it is a problem.\nint a = 1;\n",
        ),
        ("lib/a.g.dart", "int a = '';\n"),
    ]);
    installed(&project, "", &[("app", "../"), ("gone", "../../gone")]);
    let files = [
        "pubspec.yaml",
        "lib/a.g.dart",
        "analysis_options.yaml",
        "lib/a.dart",
    ];
    let expected = [
        "4:11-4:18 Warning path_does_not_exist",
        "excluded",
        "1:10-1:29 Warning include_file_not_found",
        "1:4-1:47 Error todo",
    ];
    assert_eq!(say(&project, &files), all(&expected));
}

/// The server says that nothing is wrong with a pubspec that it cannot read.
#[test]
fn broken_settings() {
    let project = package(&[
        ("analysis_options.yaml", "linter:\n  rules: [\n"),
        ("pubspec.yaml", "name: app\nname: app\n"),
        ("lib/a.dart", "int a = '';\n"),
    ]);
    let expected = [
        "2:1-2:5 Error parse_error",
        "3:1-3:1 Error parse_error",
        "1:9-1:11 Error invalid_assignment",
    ];
    let files = ["pubspec.yaml", "analysis_options.yaml", "lib/a.dart"];
    assert_eq!(say(&project, &files), all(&expected));
}

/// An older analyzer goes on without it and without those behind it.
#[test]
fn a_broken_pattern() {
    let options = "analyzer:\n  exclude: ['lib/a*', 'lib/[', 'lib/b*']\n";
    let project = package(&[
        ("analysis_options.yaml", options),
        ("lib/a.dart", "int a = '';\n"),
        ("lib/b.dart", "int b = '';\n"),
    ]);
    let files = ["lib/a.dart", "lib/b.dart"];
    if dart(&project) < (3, 12) {
        let expected = ["excluded", "1:9-1:11 Error invalid_assignment"];
        assert_eq!(say(&project, &files), all(&expected));
        return;
    }
    let refused = ask(&project.context(), &files.map(|path| (path, None))).unwrap_err();
    assert_eq!(refused.reason, Reason::EngineFailed);
    assert!(refused.message.contains("expected more input"), "{refused}");
}

#[test]
fn a_file_that_is_not_there() {
    let project = package(&[("lib/a.dart", "int a = '';\n")]);
    let (said, open) = say(&project, &["lib/a.dart", "lib/gone.dart"]);
    assert_eq!(said, ["1:9-1:11 Error invalid_assignment", ""]);
    assert_eq!(open, ["lib/gone.dart Unread there is no lib/gone.dart"]);
}

/// Two packages of one repository, and files outside of both.
#[test]
fn every_file_with_its_own_settings() {
    let project = Project::new(&[
        ("a/pubspec.yaml", PUBSPEC),
        (
            "a/analysis_options.yaml",
            "linter:\n  rules: [avoid_print]\n",
        ),
        ("a/lib/a.dart", "void a() => print(1);\n"),
        ("b/pubspec.yaml", PUBSPEC),
        (
            "b/lib/b.dart",
            "import 'package:a/a.dart';\n\nvoid b() => print(a);\n",
        ),
        ("c.dart", "int c = '';\n"),
    ]);
    installed(&project, "a", &[("app", "../")]);
    installed(&project, "b", &[("app", "../"), ("a", "../../a")]);
    let expected = [
        "1:13-1:18 Info avoid_print",
        "",
        "1:9-1:11 Error invalid_assignment",
    ];
    let said = say(&project, &["a/lib/a.dart", "b/lib/b.dart", "c.dart"]);
    assert_eq!(said, all(&expected));
}

/// Without its library a part gets errors that nobody sees in an editor.
#[test]
fn a_part_that_only_names_its_library() {
    let project = package(&[
        (
            "lib/src/part.dart",
            "part of the.whole;\n\nint a = b;\nint c = '';\n",
        ),
        (
            "lib/whole.dart",
            "library the.whole;\n\npart 'src/part.dart';\n\nint b = 1;\n",
        ),
    ]);
    let said = say(&project, &["lib/src/part.dart"]);
    assert_eq!(said, all(&["4:9-4:11 Error invalid_assignment"]));
}

#[test]
fn a_package_without_its_packages() {
    let pubspec = "name: new\ndependencies:\n  flutter:\n    sdk: flutter\n";
    let project = package(&[
        ("lib/a.dart", "int a = '';\n"),
        ("new/pubspec.yaml", pubspec),
        (
            "new/lib/b.dart",
            "import 'package:flutter/material.dart';\n",
        ),
    ]);
    let message = "the packages are not installed: run `flutter pub get` in new";
    let refused = ask(&project.context(), &[("new/lib/b.dart", None)]).unwrap_err();
    assert_eq!(
        (refused.reason, refused.message.as_str()),
        (Reason::NotInstalled, message)
    );

    let (said, open) = say(
        &project,
        &["lib/a.dart", "new/lib/b.dart", "new/pubspec.yaml"],
    );
    assert_eq!(said, ["1:9-1:11 Error invalid_assignment", "", ""]);
    let expected = ["new/lib/b.dart", "new/pubspec.yaml"];
    assert_eq!(
        open,
        expected.map(|path| format!("{path} Missing {message}"))
    );
}

#[test]
fn other_texts_than_on_the_disk() {
    let project = package(&[
        ("lib/a.dart", "import 'b.dart';\n\nint a = b;\n"),
        ("lib/b.dart", "int b = 1;\n"),
    ]);
    let texts = [
        ("lib/a.dart", None),
        ("lib/a.dart", Some("import 'b.dart';\n\nString a = b;\n")),
        ("lib/b.dart", Some("String b = '';\n")),
        ("lib/b.dart", None),
        // Every other text sees the ones beside it.
        ("lib/c.dart", Some("import 'b.dart';\n\nint c = b;\n")),
        ("lib/a.dart", Some("import 'b.dart';\n\nint a = b;\n")),
    ];
    let wrong = "3:9-3:10 Error invalid_assignment";
    let said = show(ask(&project.context(), &texts));
    assert_eq!(said, all(&["", "", "", "", wrong, wrong]));
    // A file that is not there yet, alone.
    let said = show(ask(
        &project.context(),
        &[("lib/new.dart", Some("int a = '';\n"))],
    ));
    assert_eq!(said, all(&["1:9-1:11 Error invalid_assignment"]));
}

#[test]
fn other_settings_than_on_the_disk() {
    let project = package(&[
        ("analysis_options.yaml", "linter:\n  rules: [avoid_print]\n"),
        ("lib/a.dart", "void main() => print(1);\n"),
    ]);
    let texts = [
        ("lib/a.dart", None),
        ("analysis_options.yaml", None),
        ("analysis_options.yaml", Some("include: gone.yaml\n")),
        ("lib/a.dart", Some("void main() => print('');\n")),
        (
            "pubspec.yaml",
            Some("name: app\ndependencies:\n  gone:\n    path: ../gone\n"),
        ),
    ];
    let expected = [
        "1:16-1:21 Info avoid_print",
        "",
        "1:10-1:19 Warning include_file_not_found",
        "",
        "4:11-4:18 Warning path_does_not_exist",
    ];
    assert_eq!(show(ask(&project.context(), &texts)), all(&expected));
}

/// The server would load them from the network first.
#[test]
fn plugins() {
    let project = package(&[
        (
            "analysis_options.yaml",
            "include: more.yaml\nplugins:\n  some_lints: ^1.0.0\n",
        ),
        ("more.yaml", "plugins:\n  some_lints: any\n  others: any\n"),
        ("lib/a.dart", "int a = '';\n"),
        ("lib/b.dart", "int b = '';\n"),
    ]);
    let (said, open) = say(&project, &["lib/a.dart", "lib/b.dart"]);
    assert_eq!(said, ["1:9-1:11 Error invalid_assignment"; 2]);
    let message = "`dart analyze` also runs plugins here, and this answer is without them: some_lints, others";
    let expected = format!("analysis_options.yaml:3:3 Undecided {message}");
    let has_plugins = dart(&project) >= (3, 10);
    assert_eq!(open, Vec::from_iter(has_plugins.then_some(expected)));
}

#[test]
fn a_file_that_changes_meanwhile() {
    let project = package(&[
        ("lib/a.dart", "int a = '';\n"),
        ("lib/b.dart", "int b = 1;\n"),
        ("README.md", ""),
    ]);
    let context = project.context();
    for path in ["lib/b.dart", "README.md"] {
        let file = std::fs::File::options()
            .write(true)
            .open(project.root().path().join(path));
        file.unwrap().set_modified(SystemTime::now()).unwrap();
    }
    let (said, open) = show(ask(&context, &[("lib/a.dart", None)]));
    assert_eq!(said, ["1:9-1:11 Error invalid_assignment"]);
    assert_eq!(
        open,
        ["lib/b.dart Changed lib/b.dart changed while the question was answered"]
    );
}
