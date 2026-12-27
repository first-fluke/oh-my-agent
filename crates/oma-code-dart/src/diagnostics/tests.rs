//! Most of these need a Dart SDK: the one of the PATH, or the one that `OMA_CODE_DART` names.

use std::collections::BTreeSet;
use std::time::SystemTime;

use oma_code_core::testing::{Project, looks};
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
    looks(texts, |first, next| diagnostics(context, first, next))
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
fn a_deleted_library_is_missing_again_after_the_baseline() {
    let import = "import 'cart.dart';\nCart? cart;\n";
    let project = package(&[("lib/a.dart", import), ("lib/b.dart", import)]);
    let cart = ProjectPath::new("lib/cart.dart").unwrap();
    let first = Look {
        files: vec![ProjectPath::new("lib/a.dart").unwrap()],
        is_compared: true,
        ..Look::default()
    };
    let mut before = first.clone();
    before.texts.insert(
        cart.clone(),
        Some(Arc::new(SourceText::new("class Cart {}\n"))),
    );
    let second = Look {
        files: vec![ProjectPath::new("lib/b.dart").unwrap()],
        texts: BTreeMap::from([(cart, None)]),
        is_compared: true,
    };
    let mut looks = [before, second].into_iter();
    let mut missing = Vec::new();
    let end = diagnostics(&project.context(), first, &mut |found| {
        let (said, open) = show(Ok(found));
        assert!(open.is_empty(), "{open:?}");
        missing.push(said[0].contains("uri_does_not_exist"));
        Ok(looks.next())
    })
    .unwrap();
    assert!(matches!(end, Found::Complete(_)));
    assert_eq!(missing, [true, false, true]);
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
    let pubspec =
        "name: new\nenvironment:\n  sdk: ^3.0.0\ndependencies:\n  flutter:\n    sdk: flutter\n";
    let project = package(&[
        ("lib/a.dart", "int a = '';\n"),
        ("new/pubspec.yaml", pubspec),
        (
            "new/lib/b.dart",
            "import 'package:flutter/material.dart';\n",
        ),
        ("new/lib/clean.dart", "int clean = '';\n"),
        ("new/lib/through.dart", "import 'b.dart';\n"),
        (
            "new/lib/whole.dart",
            "import 'package:flutter/material.dart';\npart 'part.dart';\n",
        ),
        ("new/lib/part.dart", "part of 'whole.dart';\n"),
    ]);
    let message = "the packages are not installed: run `flutter pub get` in new (`flutter`)";
    let refused = ask(&project.context(), &[("new/lib/b.dart", None)]).unwrap_err();
    assert_eq!(
        (refused.reason, refused.message.as_str()),
        (Reason::NotInstalled, message)
    );

    let files = [
        "lib/a.dart",
        "new/lib/b.dart",
        "new/pubspec.yaml",
        "new/lib/clean.dart",
        "new/lib/through.dart",
        "new/lib/part.dart",
    ];
    let (said, open) = say(&project, &files);
    assert_eq!(
        said,
        [
            "1:9-1:11 Error invalid_assignment",
            "",
            "",
            "1:13-1:15 Error invalid_assignment",
            "",
            "",
        ]
    );
    let expected = [
        "new/lib/b.dart",
        "new/lib/through.dart",
        "new/lib/part.dart",
    ];
    assert_eq!(
        open,
        expected.map(|path| format!("{path} Missing {message}"))
    );
}

/// A package `new` in the root package. Its `pubspec.yaml` names `gone`, which nobody has installed.
fn needs_gone(files: &[(&str, &str)]) -> Project {
    let pubspec = "name: new\nenvironment:\n  sdk: ^3.0.0\ndependencies:\n  gone: ^1.0.0\n";
    let mut all = vec![("new/pubspec.yaml", pubspec)];
    all.extend_from_slice(files);
    package(&all)
}

/// What an open file of `new` says.
const GONE: &str = "the packages are not installed: run `dart pub get` in new (`gone`)";

/// A file that needs nothing of the missing package is answered, also beside one that needs it.
#[test]
fn a_file_that_does_not_need_the_missing_package() {
    let project = needs_gone(&[
        ("new/lib/clean.dart", "int a = '';\n"),
        ("new/lib/needs.dart", "import 'package:gone/gone.dart';\n"),
    ]);
    let (said, open) = say(&project, &["new/lib/clean.dart", "new/lib/needs.dart"]);
    assert_eq!(said, ["1:9-1:11 Error invalid_assignment", ""]);
    assert_eq!(open, [format!("new/lib/needs.dart Missing {GONE}")]);
}

/// `dart:ui` is not in the SDK: Flutter's package `sky_engine` brings it.
#[test]
fn a_library_that_only_a_package_brings() {
    let project = needs_gone(&[
        ("new/lib/ui.dart", "import 'dart:ui';\n"),
        (
            "new/lib/of_sdk.dart",
            "import 'dart:async';\nTimer? t;\nint a = '';\n",
        ),
    ]);
    let (said, open) = say(&project, &["new/lib/ui.dart", "new/lib/of_sdk.dart"]);
    assert_eq!(said, ["", "3:9-3:11 Error invalid_assignment"]);
    let message = "the packages are not installed: run `dart pub get` in new (`dart:ui`)";
    assert_eq!(open, [format!("new/lib/ui.dart Missing {message}")]);
}

/// Without an entry of its own the analyzer would take the newest language for the files of a package: it would name
/// the first of these as wrong, and not the second.
#[test]
fn the_language_of_a_package_without_its_packages() {
    let pubspec =
        "name: new\nenvironment:\n  sdk: \">=2.19.0 <4.0.0\"\ndependencies:\n  gone: ^1.0.0\n";
    let project = package(&[
        ("new/pubspec.yaml", pubspec),
        ("new/lib/a.dart", "class Base {}\nclass A with Base {}\n"),
        ("new/lib/b.dart", "enum Color { red }\nColor c = .red;\n"),
    ]);
    let (said, open) = say(&project, &["new/lib/a.dart", "new/lib/b.dart"]);
    assert_eq!((said[0].as_str(), open), ("", Vec::new()));
    if dart(&project) >= (3, 9) {
        assert_eq!(said[1], "2:11-2:12 Error experiment_not_enabled");
    } else {
        // This parser does not know the form in any language, and says so in other words.
        assert!(said[1].starts_with("2:11-2:12 Error "), "{}", said[1]);
    }
}

/// Where nobody can tell what `pub get` would write, every file of the package stays open.
#[test]
fn a_package_whose_language_nobody_knows() {
    let needs = "dependencies:\n  gone: ^1.0.0\n";
    let cases = [
        (
            "silent",
            "",
            "; its pubspec.yaml does not say under `sdk` which language it is written in",
        ),
        (
            "newer",
            "environment:\n  sdk: ^99.1.0\n",
            "; its `sdk` begins at Dart 99.1, which Dart",
        ),
        (
            "member",
            "environment:\n  sdk: ^3.6.0\nresolution: workspace\n",
            "",
        ),
    ];
    for (folder, says, why) in cases {
        let pubspec = format!("name: new\n{says}{needs}");
        let project = package(&[
            ("lib/a.dart", "int a = 1;\n"),
            (&format!("{folder}/pubspec.yaml"), &pubspec),
            (&format!("{folder}/lib/a.dart"), "int a = '';\n"),
        ]);
        let (said, open) = say(&project, &["lib/a.dart", &format!("{folder}/lib/a.dart")]);
        assert_eq!(said, ["", ""]);
        let expected = format!(
            "{folder}/lib/a.dart Missing the packages are not installed: run `dart pub get` in {folder}{why}"
        );
        assert!(
            open.len() == 1 && open[0].starts_with(&expected),
            "{open:?}"
        );
    }
}

/// Every way to a missing package: by an import, through another file, through an export, as a part of a library
/// that needs it, by a part that the library lists, by one address of a condition, and by a doc import.
#[test]
fn ways_to_a_missing_package() {
    let project = needs_gone(&[
        ("new/lib/own.dart", "int own = '';\n"),
        ("new/lib/direct.dart", "import 'package:gone/gone.dart';\n"),
        ("new/lib/through.dart", "import 'direct.dart';\n"),
        ("new/lib/exporting.dart", "export 'direct.dart';\n"),
        (
            "new/lib/whole.dart",
            "library the.whole;\nimport 'package:gone/gone.dart';\npart 'part_uri.dart';\npart 'part_name.dart';\n",
        ),
        ("new/lib/part_uri.dart", "part of 'whole.dart';\n"),
        ("new/lib/part_name.dart", "part of the.whole;\n"),
        ("new/lib/lists.dart", "part 'part_of_package.dart';\n"),
        (
            "new/lib/part_of_package.dart",
            "part of 'package:gone/gone.dart';\n",
        ),
        (
            "new/lib/conditional.dart",
            "import 'own.dart' if (dart.library.io) 'package:gone/gone.dart';\n",
        ),
        (
            "new/lib/own_package.dart",
            "import 'package:new/own.dart';\nString b = own;\n",
        ),
        (
            "new/lib/own_way.dart",
            "import 'package:new/direct.dart';\n",
        ),
        (
            "new/lib/doc.dart",
            "/// @docImport 'package:gone/gone.dart';\nlibrary;\n",
        ),
        (
            "new/lib/doc_block.dart",
            "/**\n * @docImport \"package:gone/gone.dart\";\n */\nlibrary;\n",
        ),
        (
            "new/lib/doc_block_plain.dart",
            "/**\n  @docImport 'package:gone/gone.dart';\n */\nlibrary;\n",
        ),
        (
            "new/lib/doc_single.dart",
            "/** @docImport 'package:gone/gone.dart'; */\nlibrary;\n",
        ),
    ]);
    let files = [
        "new/lib/own.dart",
        "new/lib/direct.dart",
        "new/lib/through.dart",
        "new/lib/exporting.dart",
        "new/lib/whole.dart",
        "new/lib/part_uri.dart",
        "new/lib/part_name.dart",
        "new/lib/lists.dart",
        "new/lib/conditional.dart",
        "new/lib/own_package.dart",
        "new/lib/own_way.dart",
        "new/lib/doc.dart",
        "new/lib/doc_block.dart",
        "new/lib/doc_block_plain.dart",
        "new/lib/doc_single.dart",
    ];
    let (said, open) = say(&project, &files);
    let mut expected = vec![String::new(); files.len()];
    expected[0] = "1:11-1:13 Error invalid_assignment".to_owned();
    // The package itself needs no `pub get`.
    expected[9] = "2:12-2:15 Error invalid_assignment".to_owned();
    assert_eq!(said, expected);
    let expected = [
        format!("new/lib/direct.dart Missing {GONE}"),
        format!("new/lib/through.dart Missing {GONE}"),
        format!("new/lib/exporting.dart Missing {GONE}"),
        format!("new/lib/whole.dart Missing {GONE}"),
        format!("new/lib/part_uri.dart Missing {GONE}"),
        format!("new/lib/part_name.dart Missing {GONE}"),
        format!("new/lib/lists.dart Missing {GONE}"),
        format!("new/lib/conditional.dart Missing {GONE}"),
        format!("new/lib/own_way.dart Missing {GONE}"),
        format!("new/lib/doc.dart Missing {GONE}"),
        format!("new/lib/doc_block.dart Missing {GONE}"),
        format!("new/lib/doc_block_plain.dart Missing {GONE}"),
        format!("new/lib/doc_single.dart Missing {GONE}"),
    ];
    assert_eq!(open, expected);
}

/// Two files that import each other, and one of them needs the missing package.
#[test]
fn files_that_import_each_other() {
    let project = needs_gone(&[
        (
            "new/lib/one.dart",
            "import 'two.dart';\nimport 'package:gone/gone.dart';\n",
        ),
        ("new/lib/two.dart", "import 'one.dart';\n"),
        ("new/lib/three.dart", "import 'two.dart';\n"),
        ("new/lib/clean.dart", "int a = '';\n"),
    ]);
    let files = [
        "new/lib/one.dart",
        "new/lib/two.dart",
        "new/lib/three.dart",
        "new/lib/clean.dart",
    ];
    let (said, open) = say(&project, &files);
    assert_eq!(said, ["", "", "", "1:9-1:11 Error invalid_assignment"]);
    let expected = files[..3]
        .iter()
        .map(|path| format!("{path} Missing {GONE}"));
    assert_eq!(open, expected.collect::<Vec<_>>());
}

/// Nobody knows the lints of options that include an address of a missing package.
#[test]
fn options_that_include_a_missing_package() {
    let project = needs_gone(&[
        (
            "new/analysis_options.yaml",
            "include: package:gone/lints.yaml\n",
        ),
        ("new/lib/clean.dart", "int a = '';\n"),
        ("lib/a.dart", "int a = '';\n"),
    ]);
    let files = [
        "lib/a.dart",
        "new/lib/clean.dart",
        "new/analysis_options.yaml",
        "new/pubspec.yaml",
    ];
    let (said, open) = say(&project, &files);
    assert_eq!(said, ["1:9-1:11 Error invalid_assignment", "", "", ""]);
    let expected = [
        "new/lib/clean.dart",
        "new/analysis_options.yaml",
        "new/pubspec.yaml",
    ];
    assert_eq!(open, expected.map(|path| format!("{path} Missing {GONE}")));
}

/// A missing package that no file uses leaves every file answered.
#[test]
fn a_missing_package_that_nobody_uses() {
    let project = needs_gone(&[
        ("new/lib/a.dart", "int a = '';\n"),
        ("new/lib/b.dart", "import 'a.dart';\nint b = a;\n"),
    ]);
    let files = ["new/lib/a.dart", "new/lib/b.dart", "new/pubspec.yaml"];
    let said = say(&project, &files);
    assert_eq!(said, all(&["1:9-1:11 Error invalid_assignment", "", ""]));
}

/// An uninstalled nested package does not inherit installed packages from an enclosing package.
#[test]
fn a_nested_bare_package_is_isolated_from_parent_packages() {
    let project = Project::new(&[
        ("pubspec.yaml", "name: app\nenvironment:\n  sdk: ^3.0.0\n"),
        ("lib/app.dart", "int appValue = 1;\n"),
        ("vendor_http/lib/http.dart", "int httpVersion = 1;\n"),
        (
            "new/pubspec.yaml",
            "name: new\nenvironment:\n  sdk: ^3.0.0\ndependencies:\n  http: ^2.0.0\n  gone: ^1.0.0\n",
        ),
        ("new/lib/clean.dart", "int a = '';\n"),
        (
            "new/lib/own.dart",
            "import 'package:new/clean.dart';\nString s = a;\n",
        ),
        (
            "new/lib/uses_http.dart",
            "import 'package:http/http.dart';\nint x = httpVersion;\n",
        ),
        (
            "new/lib/uses_app.dart",
            "import 'package:app/app.dart';\nint y = appValue;\n",
        ),
    ]);
    installed(&project, "", &[("app", "../"), ("http", "../vendor_http")]);
    let files = [
        "new/lib/clean.dart",
        "new/lib/own.dart",
        "new/lib/uses_http.dart",
        "new/lib/uses_app.dart",
    ];
    let (said, open) = say(&project, &files);
    assert_eq!(
        said,
        [
            "1:9-1:11 Error invalid_assignment",
            "2:12-2:13 Error invalid_assignment",
            "",
            "",
        ]
    );
    let prefix = "the packages are not installed: run `dart pub get` in new";
    assert_eq!(
        open,
        [
            format!("new/lib/uses_http.dart Missing {prefix} (`http`)"),
            format!("new/lib/uses_app.dart Missing {prefix} (`app`)"),
        ]
    );
}

/// A synthetic package configuration from an earlier round is removed once a later round no longer makes it, even across
/// an intermediate round whose files were all closed and skipped.
#[test]
fn synthetic_config_overlay_is_removed_across_rounds() {
    let pubspec =
        "name: new\nenvironment:\n  sdk: \">=2.19.0 <4.0.0\"\ndependencies:\n  gone: ^1.0.0\n";
    let code = "class Base {}\nclass A with Base {}\n";
    let project = package(&[("new/pubspec.yaml", pubspec), ("new/lib/a.dart", code)]);
    let texts = [
        // Round 0: bare package at Dart 2.19 via synthetic overlay, where `class A with Base` is valid.
        ("new/lib/a.dart", None),
        // Round 1: edited to missing `sdk` (`is_closed`), so both files stay open and the round skips the server.
        (
            "new/pubspec.yaml",
            Some("name: new\ndependencies:\n  gone: ^1.0.0\n"),
        ),
        ("new/lib/a.dart", Some(code)),
        // Round 2: edited to `resolution: workspace` without missing deps, so no synthetic config is made.
        // Removing the Round 0 overlay lets the analyzer fall back to root's Dart 3.0 config.
        (
            "new/pubspec.yaml",
            Some("name: new\nenvironment:\n  sdk: ^3.0.0\nresolution: workspace\n"),
        ),
        ("new/lib/a.dart", Some(code)),
    ];
    let (said, open) = show(ask(&project.context(), &texts));
    assert_eq!(
        said,
        ["", "", "", "", "2:14-2:18 Error class_used_as_mixin"]
    );
    let closed = "Missing the packages are not installed: run `dart pub get` in new; its pubspec.yaml does not say under `sdk` which language it is written in";
    let mut expected = vec![
        format!("new/pubspec.yaml {closed}"),
        format!("new/lib/a.dart {closed}"),
    ];
    if dart(&project) == (3, 4) {
        // This server looks only at the pubspec beside the packages, so at that of the whole project in the last round.
        let nothing = "new/pubspec.yaml Undecided the analyzer has said nothing about it";
        expected.push(nothing.to_owned());
    }
    assert_eq!(open, expected);
}

/// Nobody has run `pub get` at all. The files that need nothing are answered, and every other file says what it
/// lacks.
#[test]
fn no_packages_at_all() {
    let project = Project::new(&[
        (
            "pubspec.yaml",
            "name: app\nenvironment:\n  sdk: ^3.0.0\ndependencies:\n  gone: ^1.0.0\n  other: ^1.0.0\n",
        ),
        ("lib/clean.dart", "int a = '';\n"),
        ("lib/gone.dart", "import 'package:gone/gone.dart';\n"),
        ("lib/other.dart", "import 'package:other/other.dart';\n"),
        (
            "lib/both.dart",
            "import 'gone.dart';\nimport 'other.dart';\n",
        ),
    ]);
    let files = [
        "lib/clean.dart",
        "lib/gone.dart",
        "lib/other.dart",
        "lib/both.dart",
        "pubspec.yaml",
    ];
    let (said, open) = say(&project, &files);
    assert_eq!(said, ["1:9-1:11 Error invalid_assignment", "", "", "", ""]);
    let to_do = "run `dart pub get` for this project";
    assert_eq!(
        open,
        [
            format!("lib/gone.dart Missing the packages are not installed: {to_do} (`gone`)"),
            format!("lib/other.dart Missing the packages are not installed: {to_do} (`other`)"),
            format!(
                "lib/both.dart Missing the packages are not installed: {to_do} (`gone`, `other`)"
            ),
        ]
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
        ("lib/a.dart", "import 'b.dart';\nint a = '', c = b;\n"),
        ("lib/b.dart", "export 'c.dart';\nint b = 1;\n"),
        ("lib/c.dart", ""),
        // The answer does not come from these.
        ("lib/d.dart", "import 'a.dart';\n"),
        ("README.md", ""),
    ]);
    let context = project.context();
    for path in ["lib/c.dart", "lib/d.dart", "pubspec.yaml", "README.md"] {
        let file = std::fs::File::options()
            .write(true)
            .open(project.root().path().join(path));
        file.unwrap().set_modified(SystemTime::now()).unwrap();
    }
    let (said, open) = show(ask(&context, &[("lib/a.dart", None)]));
    assert_eq!(said, ["2:9-2:11 Error invalid_assignment"]);
    let changed = |path| format!("{path} Changed {path} changed while the question was answered");
    assert_eq!(open, ["lib/c.dart", "pubspec.yaml"].map(changed));
}

/// The text of a file in which nothing is wrong.
const FINE: &str = "int m = 1;\n";

/// So many files in a folder that the server looks at it as a whole.
fn fill(project: &Project, folder: &str) -> Vec<String> {
    let paths = (0..MANY).map(|number| format!("{folder}/m{number}.dart"));
    let paths: Vec<_> = paths.collect();
    for path in &paths {
        project.write(path, FINE);
    }
    paths
}

/// What is said about these texts when nothing is wrong in the others. It has to be the same without the others: then
/// the server is asked about each file.
fn say_in_both_ways(
    project: &Project,
    texts: &[(&str, Option<&str>)],
    others: &[(&str, Option<&str>)],
) -> (Vec<String>, Vec<String>) {
    let (mut said, open) = show(ask(&project.context(), &[texts, others].concat()));
    let about_others = said.split_off(texts.len());
    assert!(about_others.iter().all(String::is_empty));
    let few = show(ask(&project.context(), texts));
    assert_eq!((&said, &open), (&few.0, &few.1));
    few
}

/// Files of a large package and one outside of it, and what is wrong in them.
const LARGE: [(&str, &str, &str); 10] = [
    (
        "app/lib/wrong.dart",
        "import 'many/m0.dart';\n\nString wrong = m;\n",
        "3:16-3:17 Error invalid_assignment",
    ),
    (
        "app/lib/print.dart",
        "// TODO: no problem.\nvoid main() => print('');\n",
        "2:16-2:21 Info avoid_print",
    ),
    ("app/lib/left.g.dart", "int left = '';\n", "excluded"),
    // Parts that only name their library, one before and one behind it.
    (
        "app/lib/a_part.dart",
        "part of the.whole;\n\nint a = b;\nint c = '';\n",
        "4:9-4:11 Error invalid_assignment",
    ),
    (
        "app/lib/whole.dart",
        "library the.whole;\n\npart 'a_part.dart';\npart 'z_part.dart';\n\nint b = 1;\n",
        "",
    ),
    (
        "app/lib/z_part.dart",
        "part of the.whole;\n\nString z = b;\n",
        "3:12-3:13 Error invalid_assignment",
    ),
    // This folder has options of its own.
    (
        "app/test/a_test.dart",
        "void main() => print('');\n",
        "1:22-1:24 Info prefer_double_quotes",
    ),
    // A package with packages of its own.
    (
        "app/inner/lib/a.dart",
        "import 'package:inner/b.dart';\n\nint a = b;\n",
        "3:9-3:10 Error invalid_assignment",
    ),
    ("app/inner/lib/b.dart", "String b = '';\n", ""),
    (
        "outside.dart",
        "int outside = '';\n",
        "1:15-1:17 Error invalid_assignment",
    ),
];

fn large() -> (Project, Vec<String>) {
    let options = "analyzer:\n  exclude: ['**.g.dart']\nlinter:\n  rules: [avoid_print]\n";
    let project = Project::new(&[
        ("app/pubspec.yaml", PUBSPEC),
        ("app/analysis_options.yaml", options),
        (
            "app/test/analysis_options.yaml",
            "linter:\n  rules: [prefer_double_quotes]\n",
        ),
        ("app/inner/pubspec.yaml", "name: inner\n"),
    ]);
    installed(&project, "app", &[("app", "../")]);
    installed(&project, "app/inner", &[("inner", "../")]);
    for (path, text, _) in LARGE {
        project.write(path, text);
    }
    let others = fill(&project, "app/lib/many");
    (project, others)
}

#[test]
fn many_files() {
    let (project, others) = large();
    let others: Vec<_> = others.iter().map(|path| (path.as_str(), None)).collect();
    let texts = LARGE.map(|(path, ..)| (path, None));
    let expected = LARGE.map(|(.., expected)| expected);
    let said = say_in_both_ways(&project, &texts, &others);
    assert_eq!(said, all(&expected));
    // Only those in `lib`: the options lie above their folder then.
    let said = say_in_both_ways(&project, &texts[..6], &others);
    assert_eq!(said, all(&expected[..6]));
}

/// The server is asked about each file of which it says nothing here, so this is what makes the answer quick.
#[test]
fn what_the_server_says_about_a_folder() {
    let (project, others) = large();
    let context = project.context();
    let sdk = Sdk::of(&context).unwrap();
    let arena = Arena::default();
    let world = World::new(&arena, &context, None, None);
    if sdk.number() < (3, 12) {
        return;
    }
    let mut analyzer = Analyzer::start(&context, &sdk, State::of(sdk.number())).unwrap();
    // Every server has to get them.
    let unsaved = others[..50].iter();
    let unsaved: Vec<_> = unsaved
        .map(|path| format!("{}/{path}", world.root()))
        .collect();
    let unsaved: Vec<_> = unsaved
        .iter()
        .map(|path| (path.as_str(), "int m = '';\n"))
        .collect();
    analyzer.set_texts(&unsaved).unwrap();

    let folder = |name: &str| format!("{}/{name}", world.root());
    let all = |_: &Process, _: usize| false;
    // In how many places something is wrong in each file in Dart.
    let count = |said: &FxHashMap<String, Vec<Finding>>| {
        let said = said.iter().filter(|(path, _)| path.ends_with(".dart"));
        let said = said.map(|(path, found)| (world.own(path).unwrap().to_owned(), found.len()));
        said.collect::<BTreeMap<_, _>>()
    };
    let mut said = FxHashMap::default();
    assert!(
        analyzer
            .check_folder(&folder("app"), &mut said, all)
            .unwrap()
    );
    let at_once = count(&said);
    let is_said = |path: &&str| path.starts_with("app/") && !path.ends_with(".g.dart");
    let paths = LARGE.iter().map(|(path, ..)| *path).filter(is_said);
    let paths: BTreeSet<_> = paths.chain(others.iter().map(String::as_str)).collect();
    assert!(at_once.keys().eq(paths));
    let is_wrong = |path: &String| at_once[path] == 1;
    assert_eq!(
        others.iter().filter(|path| is_wrong(path)).count(),
        unsaved.len()
    );

    let mut inner = FxHashMap::default();
    assert!(
        analyzer
            .check_folder(&folder("app/inner"), &mut inner, all)
            .unwrap()
    );
    assert_eq!(count(&inner).len(), 2);

    // As many servers as it takes: a quick one has done everything before somebody looks.
    let mut said = FxHashMap::default();
    let mut analyzer = analyzer.renewed(&context, &sdk).unwrap();
    loop {
        let most = said.len() + 30;
        let is_enough = |_: &Process, said| said >= most;
        let checked = analyzer.check_folder(&folder("app"), &mut said, is_enough);
        if checked.unwrap() {
            break;
        }
        analyzer = analyzer.renewed(&context, &sdk).unwrap();
    }
    assert_eq!(count(&said), at_once);
}

/// The server also looks at a large folder as a whole when the packages of its package are not installed.
#[test]
fn many_files_without_their_packages() {
    let project = needs_gone(&[
        (
            "new/lib/wrong.dart",
            "import 'many/m0.dart';\n\nString wrong = m;\n",
        ),
        (
            "new/lib/needs.dart",
            "import 'package:gone/gone.dart';\n\nint a = '';\n",
        ),
    ]);
    let others = fill(&project, "new/lib/many");
    let others: Vec<_> = others.iter().map(|path| (path.as_str(), None)).collect();
    let texts = [("new/lib/wrong.dart", None), ("new/lib/needs.dart", None)];
    let (said, open) = say_in_both_ways(&project, &texts, &others);
    assert_eq!(said, ["3:16-3:17 Error invalid_assignment", ""]);
    assert_eq!(open, [format!("new/lib/needs.dart Missing {GONE}")]);
}

/// First all files as they are on the disk, then all with other texts.
#[test]
fn other_texts_of_many_files() {
    let uses = "import '../a.dart';\n\nint b = a;\n";
    let project = package(&[("lib/a.dart", "int a = 1;\n"), ("lib/many/b.dart", uses)]);
    let others = fill(&project, "lib/many");
    let others = others.iter().map(String::as_str);
    let others: Vec<_> = others
        .flat_map(|path| [(path, None), (path, Some(FINE))])
        .collect();
    let texts = [
        ("lib/a.dart", None),
        ("lib/many/b.dart", None),
        ("lib/a.dart", Some("String a = '';\n")),
        ("lib/many/b.dart", Some(uses)),
        // New files, in a folder that is there and in one that is not.
        ("lib/many/new.dart", Some(uses)),
        ("lib/new/new.dart", Some(uses)),
    ];
    let wrong = "3:9-3:10 Error invalid_assignment";
    let said = say_in_both_ways(&project, &texts, &others);
    assert_eq!(said, all(&["", "", "", wrong, wrong, wrong]));
}

/// What is said about one file among many others each time after its neighbour has got another text.
fn say_after(project: &Project, path: &str, neighbour: &str, texts: &[&str]) -> Vec<String> {
    let mut files = fill(project, "lib/many");
    files.push(path.to_owned());
    let files: Vec<_> = files.iter().map(String::as_str).collect();
    let said = texts.iter().map(|text| {
        project.write(neighbour, text);
        say(project, &files).0.swap_remove(MANY)
    });
    said.collect()
}

/// The server does not see that its cache is out of date when only the inside of a function has changed in another file
/// of the same library.
#[test]
fn a_part_that_changes() {
    let whole = "import 'dart:math';\n\npart 'part.dart';\n";
    let project = package(&[("lib/a.dart", whole)]);
    let used = "part of 'a.dart';\n\nint part() => max(1, 2);\n";
    let unused = "part of 'a.dart';\n\nint part() => 2;\n";
    let texts = [used, unused, used, unused];
    let said = say_after(&project, "lib/a.dart", "lib/part.dart", &texts);
    let is_unused = "1:8-1:19 Warning unused_import";
    assert_eq!(said, ["", is_unused, "", is_unused]);
}

/// Until Dart 3.13 it also forgets a library that only a comment imports.
#[test]
fn a_comment_that_imports() {
    let options = "linter:\n  rules: [comment_references]\n";
    let text = "/// @docImport 'b.dart';\nlibrary;\n\n/// See [B].\nint a = 1;\n";
    let project = package(&[("analysis_options.yaml", options), ("lib/a.dart", text)]);
    let texts = ["class B {}\n", "class C {}\n", "class B {}\n"];
    let said = say_after(&project, "lib/a.dart", "lib/b.dart", &texts);
    let unknown = "4:10-4:11 Info comment_references";
    // Before Dart 3.5 a comment imports nothing.
    let known = if dart(&project) < (3, 5) { unknown } else { "" };
    assert_eq!(said, [known, unknown, known]);
}

/// Usually the server notes for each file what it has used of others. It does not note these things.
#[test]
fn a_neighbour_that_changes() {
    let options = "linter:\n  rules: [avoid_renaming_method_parameters]\n";
    let text = "import 'a.dart';\n\nclass B extends A {\n  void m(int a) {}\n}\n";
    let project = package(&[("analysis_options.yaml", options), ("lib/b.dart", text)]);
    let usual = "import 'b.dart';\n\nB? b;\n\nclass A {\n  void m(int a) {}\n}\n";
    let texts = [
        usual,
        &usual.replace("int a", "int b"),
        usual,
        &usual.replace("class A", "class A extends B"),
        usual,
    ];
    let said = say_after(&project, "lib/b.dart", "lib/a.dart", &texts);
    let name = "4:14-4:15 Info avoid_renaming_method_parameters";
    let circle = "3:7-3:8 Error recursive_interface_inheritance";
    assert_eq!(said, ["", name, "", circle, ""]);
}

/// At which folders the server would look as a whole when it is asked about these files.
fn wholes_for(dart: (u32, u32), project: &Project, asked: &[&[String]]) -> Vec<String> {
    let context = project.context();
    let arena = Arena::default();
    let world = World::new(&arena, &context, None, None);
    let mut settings = Settings::new(&world, dart);
    let mut files = BTreeMap::<Setup, Files>::new();
    for path in asked.concat() {
        let file = world.own_file(&ProjectPath::new(&path).unwrap());
        let folder = settings.folder(paths::folder(file.path));
        let setup = [folder.config, folder.options].map(|file| Some(file?.path));
        files.entry(setup).or_default().push((0, file));
    }
    let wholes = wholes(&world, &mut settings, &files);
    let wholes = wholes.iter().map(|(folder, _)| world.own(folder));
    wholes
        .map(|folder| folder.unwrap_or(".").to_owned())
        .collect()
}

#[test]
fn which_folders_are_looked_at_as_a_whole() {
    let project = package(&[
        ("analysis_options.yaml", "analyzer:\n  exclude: [gen/**]\n"),
        ("inner/pubspec.yaml", "name: inner\n"),
    ]);
    installed(&project, "inner", &[("inner", "../")]);
    // Those in `gen` are left out and do not count.
    let [lib, test, inner, _] =
        ["lib", "test", "inner", "gen"].map(|folder| fill(&project, folder));
    let new = |folder: &str| {
        let paths = (0..MANY).map(|number| format!("{folder}/n{number}.dart"));
        paths.collect::<Vec<_>>()
    };
    let cases: [(&[&[String]], &[&str]); 10] = [
        // The other package lies in the folder of this one.
        (&[&lib, &test, &inner], &["."]),
        (&[&lib, &test], &["."]),
        (&[&lib], &["lib"]),
        (&[&inner], &["inner"]),
        (&[&lib, &inner], &["lib", "inner"]),
        // Too few of them.
        (&[&lib[1..]], &[]),
        // A half of what lies there, and a third.
        (&[&lib[25..], &test[25..]], &["."]),
        (&[&lib[50..], &test[50..]], &[]),
        // Files that are only in the question.
        (&[&new("lib")], &["lib"]),
        (&[&new("new")], &[]),
    ];
    for (asked, expected) in cases {
        assert_eq!(wholes_for((3, 12), &project, asked), expected);
    }
    assert!(wholes_for((3, 11), &project, &[&lib]).is_empty());
}
