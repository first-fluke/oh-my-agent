use oma_code_core::testing::Project;

use super::*;
use crate::syntax::arena::Arena;

/// Which of these files are left out. The project is the folder `app` of the files.
fn left_out(files: &[(&str, &str)], asked: &[&'static str]) -> Vec<&'static str> {
    left_out_by((3, 14), files, asked)
}

/// The same with another version of Dart.
fn left_out_by(
    dart: (u32, u32),
    files: &[(&str, &str)],
    asked: &[&'static str],
) -> Vec<&'static str> {
    let project = Project::new(files);
    let root = oma_code_core::Root::open(&project.root().path().join("app")).unwrap();
    let context = project.context_in(root);
    let arena = Arena::default();
    let world = World::new(&arena, &context, None, None);
    let mut settings = Settings::new(&world, dart);
    let mut is_left_out = |path: &&str| {
        let file = world.file(&paths::join(world.root(), path));
        settings.leaves_out(file)
    };
    asked
        .iter()
        .copied()
        .filter(|path| is_left_out(path))
        .collect()
}

const CONFIG: &str = r#"{"configVersion": 2, "packages": []}"#;

const NEW: (u32, u32) = (3, 14);
const OLD: (u32, u32) = (3, 13);

fn matches(pattern: &str, path: &str, dart: (u32, u32)) -> bool {
    let patterns = expressions(pattern, dart);
    patterns
        .iter()
        .flatten()
        .any(|pattern| pattern.is_match(path))
}

#[test]
fn oldest_versions() {
    let cases = [
        ("^3.1.0", Some((3, 1))),
        (">=2.19.0 <4.0.0", Some((2, 19))),
        ("<4.0.0 >= 3.2.0-0", Some((3, 2))),
        ("3.4.1", Some((3, 4))),
        ("<4.0.0", None),
        ("<=3.0.0", None),
        ("any", None),
    ];
    for (constraint, expected) in cases {
        assert_eq!(lowest(constraint), expected, "{constraint}");
    }
}

#[test]
fn patterns() {
    let yes = [
        ("lib/a.dart", "lib/a.dart"),
        ("lib/*.g.dart", "lib/a.g.dart"),
        // Two stars can stand inside of a name, too.
        ("lib/**.g.dart", "lib/deep/a.g.dart"),
        ("**/*.g.dart", "lib/deep/a.g.dart"),
        ("build/**", "build/a/b.dart"),
        ("build/**", "build"),
        ("build//", "build"),
        ("**", "a/b.dart"),
        ("?.dart", "é.dart"),
        ("{lib,test/{a,b}}/x.dart", "test/b/x.dart"),
        ("a{,.g}.dart", "a.dart"),
        ("[a-c\\]].dart", "].dart"),
        ("[a-].dart", "-.dart"),
        ("[!a-c].dart", "d.dart"),
        ("\\*+$.dart", "*+$.dart"),
    ];
    for (pattern, path) in yes {
        assert!(matches(pattern, path, OLD), "{pattern} is for {path}");
    }
    let no = [
        ("lib/*.dart", "lib/deep/a.dart"),
        ("lib", "lib/a.dart"),
        ("a.dart", "lib/a.dart"),
        ("a.dart", "abdart"),
        ("./lib/**", "lib/a.dart"),
        ("/lib/a.dart", "lib/a.dart"),
        ("a[+-9]b", "a/b"),
        ("a[!b]c", "a/c"),
        ("a?b", "a/b"),
        ("[!a-c].dart", "b.dart"),
    ];
    for (pattern, path) in no {
        assert!(!matches(pattern, path, NEW), "{pattern} is not for {path}");
    }
    for pattern in [
        "a(b)", "{a}", "{}", "{a,b", "a}", "[]", "[b-a]", "[a/]", "[a", "a\\", "]",
    ] {
        assert!(expressions(pattern, NEW)[0].is_none(), "{pattern}");
    }
}

/// `**/` for no folder at all came with Dart 3.14.
#[test]
fn a_pattern_that_changed() {
    for (pattern, path) in [
        ("**/a.dart", "a.dart"),
        ("lib/**/a.dart", "lib/a.dart"),
        ("**/**/a.dart", "a.dart"),
        ("{**/a,b}.dart", "a.dart"),
    ] {
        assert!(matches(pattern, path, NEW), "{pattern}");
        assert!(!matches(pattern, path, OLD), "{pattern}");
    }
    assert!(!matches("lib**/a.dart", "lib.dart", NEW));
    assert!(!matches("**/a.dart", "ba.dart", NEW));
}

#[test]
fn files_that_options_leave_out() {
    let files = [
        (
            "app/analysis_options.yaml",
            "analyzer:\n  exclude:\n    - lib/gen/**\n    - '**/*.g.dart'\n    - [a]\n    - 3\n",
        ),
        (
            "app/test/analysis_options.yaml",
            "analyzer: {exclude: [data/*.dart]}\n",
        ),
    ];
    let asked = [
        "lib/a.dart",
        "lib/a.g.dart",
        "lib/gen/a.dart",
        "lib/gen/deep/pubspec.yaml",
        // Nobody writes `.dart_tool` into the options.
        ".dart_tool/build/a.dart",
        "lib/.hidden.dart",
        "test/a.dart",
        "test/a.g.dart",
        "test/data/a.dart",
        "test/deep/data/a.dart",
        "data/a.dart",
    ];
    let expected = [
        "lib/a.g.dart",
        "lib/gen/a.dart",
        "lib/gen/deep/pubspec.yaml",
        ".dart_tool/build/a.dart",
        "lib/.hidden.dart",
        "test/a.g.dart",
        "test/data/a.dart",
    ];
    assert_eq!(left_out(&files, &asked), expected);
}

/// Options that cannot be read count as none, for the analyzer as well.
#[test]
fn options_that_leave_nothing_out() {
    for options in [
        "",
        "analyzer:\n",
        "analyzer: [exclude]\n",
        "analyzer:\n  exclude: lib/**\n",
        "analyzer:\n  exclude: [., '']\n",
        "analyzer:\n  exclude: [lib/**\n",
        "analyzer:\n  exclude: [lib/**]\nanalyzer:\n",
        "exclude: [lib/**]\n",
    ] {
        let files = [("app/analysis_options.yaml", options)];
        assert!(left_out(&files, &["lib/a.dart"]).is_empty(), "{options}");
    }
}

#[test]
fn options_that_leave_everything_out() {
    for pattern in ["**", "*", "**/*", "{a,*}"] {
        let options = format!("analyzer:\n  exclude: ['{pattern}']\n");
        let files = [
            ("app/analysis_options.yaml", options.as_str()),
            ("app/pubspec.yaml", "name: app\n"),
            ("app/.dart_tool/package_config.json", CONFIG),
        ];
        let asked = ["a.dart", "lib/deep/a.dart"];
        assert_eq!(left_out(&files, &asked), asked, "{pattern}");
    }
}

/// The analyzer does not get past it.
#[test]
fn a_broken_pattern() {
    let exclude = "analyzer:\n  exclude: ['*.a.dart', '[', '*.b.dart']\n";
    let files = [("app/analysis_options.yaml", exclude)];
    let asked = ["x.a.dart", "x.b.dart"];
    assert_eq!(left_out(&files, &asked), ["x.a.dart"]);
}

#[test]
fn options_that_include_others() {
    let config =
        r#"{"packages": [{"name": "lints", "rootUri": "../../lints", "packageUri": "lib/"}]}"#;
    let files = [
        ("app/.dart_tool/package_config.json", config),
        (
            "lints/lib/all.yaml",
            "include: more/more.yaml\nanalyzer:\n  exclude: ['*.a.dart']\n",
        ),
        // Its paths begin in the folder of the first options, too.
        (
            "lints/lib/more/more.yaml",
            "include: ../all.yaml\nanalyzer:\n  exclude: ['*.b.dart']\n",
        ),
        (
            "app/analysis_options.yaml",
            "include:\n  - package:lints/all.yaml\n  - package:gone/all.yaml\n  - gone.yaml\n  - own.yaml\n",
        ),
        ("app/own.yaml", "analyzer:\n  exclude: ['*.c.dart']\n"),
    ];
    let asked = [
        "x.a.dart",
        "x.b.dart",
        "x.c.dart",
        "x.d.dart",
        "lib/x.a.dart",
    ];
    assert_eq!(
        left_out(&files, &asked),
        ["x.a.dart", "x.b.dart", "x.c.dart"]
    );
}

/// Whoever asks about a package that the options around it leave out wants to know about it. A template has a pubspec
/// as well, and nobody can run `pub get` for it.
#[test]
fn packages_in_packages() {
    let exclude = "analyzer:\n  exclude: [packages/**, '**/*.g.dart', tool]\n";
    let files = [
        ("app/analysis_options.yaml", exclude),
        ("app/pubspec.yaml", "name: app\n"),
        ("app/.dart_tool/package_config.json", CONFIG),
        ("app/packages/a/pubspec.yaml", "name: a\n"),
        ("app/packages/a/.dart_tool/package_config.json", CONFIG),
        ("app/packages/template/pubspec.yaml", "name: {{name}}\n"),
        ("app/packages/own/pubspec.yaml", "name: own\n"),
        ("app/packages/own/.dart_tool/package_config.json", CONFIG),
        ("app/packages/own/analysis_options.yaml", "linter:\n"),
        ("app/tool/.hidden/pubspec.yaml", "name: hidden\n"),
        ("app/tool/.hidden/.dart_tool/package_config.json", CONFIG),
    ];
    let asked = [
        "lib/a.g.dart",
        "tool/a.dart",
        "tool/.hidden/a.dart",
        "tool/.hidden/.a.dart",
        "packages/a/a.dart",
        "packages/a/a.g.dart",
        "packages/template/a.dart",
        // The options of the package are the nearest ones, and the others do not count.
        "packages/own/a.g.dart",
    ];
    let expected = [
        "lib/a.g.dart",
        "tool/a.dart",
        "tool/.hidden/.a.dart",
        "packages/a/a.g.dart",
        "packages/template/a.dart",
    ];
    assert_eq!(left_out(&files, &asked), expected);
}

/// The options of a workspace count for its members as well, also when the project is only one of them.
#[test]
fn workspaces() {
    let workspace = "name: all\nworkspace: [app, app/member]\n";
    let files = [
        ("pubspec.yaml", workspace),
        (".dart_tool/package_config.json", CONFIG),
        (
            "analysis_options.yaml",
            "analyzer:\n  exclude: [app, app/other/**, '**/*.g.dart']\n",
        ),
        ("app/pubspec.yaml", "name: app\nresolution: workspace\n"),
        (
            "app/analysis_options.yaml",
            "analyzer:\n  exclude: ['{*,**/*}.h.dart']\n",
        ),
        (
            "app/member/pubspec.yaml",
            "name: member\nresolution: workspace\n",
        ),
        (
            "app/member/analysis_options.yaml",
            "analyzer:\n  exclude: ['{*,**/*}.i.dart']\n",
        ),
        ("app/low/pubspec.yaml", "name: low\nresolution: workspace\n"),
    ];
    let asked = [
        "a.dart",
        "a.g.dart",
        "a.h.dart",
        "other/a.dart",
        "member/a.dart",
        "member/a.g.dart",
        "member/a.h.dart",
        "member/a.i.dart",
        "low/a.g.dart",
        "low/a.h.dart",
    ];
    let expected = [
        "a.g.dart",
        "a.h.dart",
        "other/a.dart",
        "member/a.g.dart",
        "member/a.i.dart",
        "low/a.g.dart",
        "low/a.h.dart",
    ];
    assert_eq!(left_out(&files, &asked), expected);
    // Options between the workspace and its member counted for nothing then,
    let expected = expected.split_last().unwrap().1;
    assert_eq!(left_out_by((3, 10), &files, &asked), expected);
    // and before that only the nearest ones did.
    let expected = ["a.h.dart", "member/a.i.dart", "low/a.h.dart"];
    assert_eq!(left_out_by((3, 8), &files, &asked), expected);
}

/// The analyzer takes a folder with another plugin for itself, and then nothing from above leaves out its files.
#[test]
fn folders_with_other_plugins() {
    let files = [
        (
            "app/analysis_options.yaml",
            "analyzer:\n  plugins: [custom_lint]\n  exclude: ['{*,**/*}.g.dart']\n",
        ),
        ("app/test/analysis_options.yaml", "linter:\n"),
        (
            "app/bin/analysis_options.yaml",
            "include: ../analysis_options.yaml\n",
        ),
        (
            "app/tool/analysis_options.yaml",
            "analyzer:\n  plugins: custom_lint\n",
        ),
        (
            "app/web/analysis_options.yaml",
            "analyzer:\n  plugins:\n    other:\n",
        ),
    ];
    let asked = [
        "lib/a.g.dart",
        "test/a.g.dart",
        "bin/a.g.dart",
        "tool/a.g.dart",
        "web/a.g.dart",
    ];
    let expected = ["lib/a.g.dart", "bin/a.g.dart", "tool/a.g.dart"];
    assert_eq!(left_out(&files, &asked), expected);
    assert_eq!(left_out_by((3, 5), &files, &asked), asked);
    // Every folder with options was analysed for itself then.
    let expected = ["lib/a.g.dart", "bin/a.g.dart"];
    assert_eq!(left_out_by((3, 4), &files, &asked), expected);
}

#[test]
fn packages_that_nobody_has_loaded() {
    let config = r#"{"packages": [{"name": "app", "rootUri": "../", "packageUri": "lib/"},
        {"name": "path", "rootUri": "../../path", "packageUri": "lib/"}]}"#;
    let project = Project::new(&[
        ("pubspec.yaml", "name: app\ndependencies:\n  new: any\n"),
        (".dart_tool/package_config.json", config),
        (
            "enough/pubspec.yaml",
            "name: enough\ndependencies:\n  path: any\n",
        ),
        ("alone/pubspec.yaml", "name: alone\n"),
        (
            "needs/pubspec.yaml",
            "name: needs\ndev_dependencies:\n  test: any\n",
        ),
        ("needs/lib/a.dart", ""),
        ("broken/pubspec.yaml", "name: [\n"),
    ]);
    let context = project.context();
    let arena = Arena::default();
    let world = World::new(&arena, &context, None, None);
    let mut settings = Settings::new(&world, (3, 14));
    let mut without = |folder: &str| {
        let folder = settings.folder(&paths::join(world.root(), folder));
        folder.is_bare.as_deref().map(str::to_owned)
    };
    // A package that was added since then is an error in the files that use it.
    assert_eq!(without("lib"), None);
    assert_eq!(without("enough"), None);
    assert_eq!(without("alone/lib"), None);
    let message = "the packages are not installed: run `dart pub get` in needs";
    assert_eq!(without("needs/lib").as_deref(), Some(message));
    assert_eq!(without("broken"), None);
}

/// An uninstalled nested package does not inherit packages from the enclosing package's configuration.
#[test]
fn bare_nested_package_does_not_inherit_parent_packages() {
    let config = r#"{"packages": [
        {"name": "app", "rootUri": "../", "packageUri": "lib/"},
        {"name": "http", "rootUri": "../../http", "packageUri": "lib/"}
    ]}"#;
    let nested_pubspec = "\
name: nested
environment:
  sdk: ^3.0.0
dependencies:
  http: ^2.0.0
  gone: ^1.0.0
";
    let project = Project::new(&[
        ("pubspec.yaml", "name: app\ndependencies:\n  http: ^1.0.0\n"),
        (".dart_tool/package_config.json", config),
        ("nested/pubspec.yaml", nested_pubspec),
        ("nested/lib/a.dart", ""),
    ]);
    let context = project.context();
    let arena = Arena::default();
    let world = World::new(&arena, &context, None, None);
    let mut settings = Settings::new(&world, (3, 14));
    let folder = settings.folder(&paths::join(world.root(), "nested/lib"));
    assert!(folder.is_bare.is_some());
    assert_eq!(settings.made.len(), 1);
    let packages = &settings.project(folder.config).packages;
    assert!(packages.has("nested").is_some());
    assert!(packages.has("http").is_none());
    assert!(packages.has("app").is_none());
}
