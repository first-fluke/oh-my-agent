use oma_code_core::testing::Project;

use super::*;
use crate::config::Configs;
use crate::own::Own;

/// What `older` finds for a config with these options.
fn left_out(version: Version, options: &str) -> Value {
    let config = format!(r#"{{"compilerOptions": {options}}}"#);
    let project = Project::new(&[("tsconfig.json", config.as_str())]);
    let context = project.context();
    let disk = Disk::new(&context);
    let own = Own::new(&disk);
    let configs = Configs::new(&disk, &own, true);
    let config = configs.read(&join(disk.root(), "tsconfig.json"));
    let mut found = older(version, &config);
    // What does not depend on the config.
    for name in ["libReplacement", "noUncheckedSideEffectImports", "types"] {
        assert_eq!(found.remove(name).is_some(), version < (6, 0), "{name}");
    }
    Value::Object(found)
}

#[test]
fn what_an_older_version_takes() {
    let of_old_node = |mut others: Value| {
        for name in [
            "resolveJsonModule",
            "resolvePackageJsonExports",
            "resolvePackageJsonImports",
        ] {
            others[name] = false.into();
        }
        others
    };
    let nothing = json!({"strict": false, "target": "es5", "module": "commonjs"});
    assert_eq!(left_out((5, 9), "{}"), of_old_node(nothing));
    let modern = r#"{"strict": true, "target": "ES2022", "module": "ESNext", "moduleResolution": "bundler"}"#;
    assert_eq!(left_out((5, 9), modern), json!({}));
    let since_5_6 = json!({"strictBuiltinIteratorReturn": false});
    assert_eq!(left_out((5, 5), modern), since_5_6);
    let node = left_out((5, 9), r#"{"strict": true, "module": "NodeNext"}"#);
    assert_eq!(node, json!({"target": "esnext"}));
    let target = left_out((5, 9), r#"{"strict": null, "target": "es2017"}"#);
    assert_eq!(
        target,
        of_old_node(json!({"strict": false, "module": "es2015"}))
    );
    // Version 6 still knows the old way to find packages, but only for who asks for it.
    assert_eq!(left_out((6, 0), "{}"), json!({}));
    let old_node = r#"{"moduleResolution": "Node", "resolveJsonModule": true}"#;
    let found = json!({"resolvePackageJsonExports": false, "resolvePackageJsonImports": false});
    assert_eq!(left_out((6, 0), old_node), found);
    assert_eq!(left_out((7, 0), old_node), json!({}));
}

#[test]
fn a_base_url_leads_somewhere_up_to_version_6() {
    let options = r#"{"baseUrl": "src", "paths": {"@/*": ["./*"]}}"#;
    let paths = left_out((6, 0), options)["paths"].clone();
    let ends = |name: &str, end: &str| paths[name][0].as_str().unwrap().ends_with(end);
    assert!(ends("*", "/src/*") && ends("@/*", "/src/*"), "{paths}");
    assert_eq!(left_out((7, 0), options), json!({}));
}

#[test]
fn the_version_of_the_package_around_a_config() {
    let project = Project::new(&[
        (
            "node_modules/typescript/package.json",
            r#"{"version": "5.9.3"}"#,
        ),
        (
            "package.json",
            r#"{"devDependencies": {"typescript": "^5.8"}}"#,
        ),
        (
            "packages/new/node_modules/typescript/package.json",
            r#"{"version": "7.0.2"}"#,
        ),
        (
            "packages/other/package.json",
            r#"{"devDependencies": {"typescript": "^6.0"}}"#,
        ),
    ]);
    let context = project.context();
    let disk = Disk::new(&context);
    let of = |config: &str| version(&disk, &join(disk.root(), config));
    assert_eq!(of("tsconfig.json"), Some((5, 9)));
    assert_eq!(of("packages/new/tsconfig.json"), Some((7, 0)));
    assert_eq!(of("packages/new/test/tsconfig.json"), Some((7, 0)));
    // The one that is installed counts more than the one that is asked for.
    assert_eq!(of("packages/other/tsconfig.json"), Some((5, 9)));
}

#[test]
fn the_version_that_is_asked_for() {
    let project = Project::new(&[
        (
            "package.json",
            r#"{"dependencies": {"typescript": "^5.8"}}"#,
        ),
        (
            "packages/kit/package.json",
            r#"{"peerDependencies": {"typescript": ">=4"}, "devDependencies": {"typescript": "~6.0.2"}}"#,
        ),
        (
            "packages/ui/package.json",
            r#"{"devDependencies": {"typescript": "catalog:"}}"#,
        ),
        ("packages/web/package.json", "{"),
    ]);
    let context = project.context();
    let disk = Disk::new(&context);
    let of = |config: &str| version(&disk, &join(disk.root(), config));
    assert_eq!(of("tsconfig.json"), Some((5, u32::MAX)));
    assert_eq!(of("packages/kit/tsconfig.json"), Some((6, u32::MAX)));
    // These two do not say one, so it is that of the repository.
    assert_eq!(of("packages/ui/tsconfig.json"), Some((5, u32::MAX)));
    assert_eq!(of("packages/web/tsconfig.json"), Some((5, u32::MAX)));

    let project = Project::new(&[("package.json", "{}")]);
    let context = project.context();
    let disk = Disk::new(&context);
    assert_eq!(version(&disk, &join(disk.root(), "tsconfig.json")), None);
}

#[test]
fn the_newest_version_of_a_range() {
    for (range, expected) in [
        ("5.9.3", 5),
        ("^5.3", 5),
        ("~5.8.2", 5),
        ("5.x", 5),
        ("v5", 5),
        (">=4.7 <6", 5),
        (">=4.7.0 <6.0.0", 5),
        (">= 5.0 < 6.1", 6),
        (">=4 <=6", 6),
        ("^4.9 || ^5.0", 5),
        ("4.7 - 5.9", 5),
        ("6.0.0-beta", 6),
        ("npm:typescript@^5.4", 5),
    ] {
        assert_eq!(newest(range), Some(expected), "{range}");
    }
    for range in [
        "",
        "*",
        "x",
        "latest",
        "next",
        ">=5",
        "5 || >=6",
        "catalog:",
        "workspace:^",
        "https://example.org/typescript-5.tgz",
        "file:../typescript-5",
        "npm:typescript",
    ] {
        assert_eq!(newest(range), None, "{range}");
    }
}
