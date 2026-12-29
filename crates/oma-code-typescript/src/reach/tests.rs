use oma_code_core::ProjectPath;
use oma_code_core::testing::Project;

use super::*;
use crate::config::Configs;
use crate::disk::Disk;
use crate::names::Texts;
use crate::own::Own;

/// Looks at what a project with these files brings, and maybe with a `tsconfig.json`. `look` also gets what makes
/// paths of the repository from absolute ones.
fn reached<T>(
    project: &Project,
    files: &[&str],
    look: impl FnOnce(&mut Reach, &dyn Fn(&[String]) -> Vec<String>) -> T,
) -> T {
    let context = project.context();
    let disk = Disk::new(&context);
    let own = Own::new(&disk);
    let configs = Configs::new(&disk, &own, true);
    let texts = Texts::new(&context);
    let ways = Ways::new(&disk, &own, &configs, &texts);
    let root = format!("{}/", disk.root());
    let files = files.iter().map(|file| ProjectPath::new(file).unwrap());
    let files = files.collect();
    let config = format!("{root}tsconfig.json");
    let config = disk.is_file(&config).then(|| configs.read(&config));
    let mut reach = Reach::new(&context, &disk, &ways, config, files).unwrap();
    look(&mut reach, &|files| {
        let files = files
            .iter()
            .map(|file| file.strip_prefix(&root).unwrap().to_owned());
        files.collect()
    })
}

/// The files that speak for everyone: at first, and after all packages were followed to their ends.
fn speaking(project: &Project, files: &[&str]) -> (Vec<String>, Vec<String>) {
    reached(project, files, |reach, shown| {
        let first = shown(reach.speaking());
        reach.finish().unwrap();
        let all = shown(reach.speaking());
        assert!(all.starts_with(&first));
        (first.clone(), all[first.len()..].to_vec())
    })
}

#[test]
fn files_of_the_repository() {
    let project = Project::new(&[
        (
            "tsconfig.json",
            r#"{"compilerOptions": {"paths": {"~/*": ["./src/*"]}}}"#,
        ),
        (
            "src/a.ts",
            "import './b';\nimport './words.json';\nimport '~/more.json';\n",
        ),
        ("src/words.json", "{}"),
        ("src/more.json", "{}"),
        ("src/b.ts", "export * from '../shared';\n"),
        (
            "shared/index.ts",
            "import './globals';\nexport const x = 1;\n",
        ),
        (
            "shared/globals.ts",
            "export {};\ndeclare global { var shop: string }\n",
        ),
        ("shared/unused.ts", "declare var nobody: string;\n"),
        ("src/style.d.ts", "declare module '*.css';\n"),
    ]);
    let (first, more) = speaking(&project, &["src/a.ts", "src/style.d.ts"]);
    assert_eq!(first, ["src/style.d.ts", "shared/globals.ts"]);
    assert_eq!(more, [""; 0]);
}

#[test]
fn files_of_packages() {
    let project = Project::new(&[
        (
            "a.ts",
            "import 'expect';\nimport { kit } from 'kit';\nimport 'gone';\n",
        ),
        (
            "node_modules/expect/index.d.ts",
            "declare const expect: any;\n",
        ),
        (
            "node_modules/kit/package.json",
            r#"{"types": "./dist/kit.d.ts"}"#,
        ),
        (
            "node_modules/kit/dist/kit.d.ts",
            "export { kit } from './inner.js';\n",
        ),
        (
            "node_modules/kit/dist/inner.d.ts",
            "/// <reference types=\"node\" />\nimport 'far';\nexport const kit: Buffer;\n",
        ),
        (
            "node_modules/@types/node/index.d.ts",
            "/// <reference path=\"buffer.d.ts\" />\n",
        ),
        (
            "node_modules/@types/node/buffer.d.ts",
            "declare class Buffer {}\n",
        ),
        (
            "node_modules/kit/node_modules/far/index.d.ts",
            "declare var far: string;\n",
        ),
        (
            "node_modules/unused/index.d.ts",
            "declare var unused: string;\n",
        ),
    ]);
    let (first, more) = speaking(&project, &["a.ts"]);
    assert_eq!(first, ["node_modules/expect/index.d.ts"]);
    let far = "node_modules/kit/node_modules/far/index.d.ts";
    let (inner, node) = (
        "node_modules/kit/dist/inner.d.ts",
        "node_modules/@types/node",
    );
    let [index, buffer] = ["index", "buffer"].map(|name| format!("{node}/{name}.d.ts"));
    assert_eq!(more, [inner, far, &index, &buffer]);
}

/// Only those count that the project has. Nobody follows the packages to their ends as long as that is clear.
#[test]
fn modules_to_which_files_add_something() {
    for (path, expected, is_far) in [
        ("..", "src/index.ts", false),
        ("../index", "src/index.ts", false),
        ("kit", "node_modules/kit/index.d.ts", false),
        ("gone", "", false),
        ("core", "node_modules/core/index.d.ts", true),
        ("alone", "", true),
        ("../../apart", "", true),
    ] {
        let adding = format!("export {{}};\ndeclare module '{path}' {{}}\n");
        let project = Project::new(&[
            ("src/deep/a.ts", &adding),
            ("src/index.ts", "import 'kit';\n"),
            ("apart.ts", "export {};\n"),
            ("node_modules/kit/index.d.ts", "export * from 'core';\n"),
            ("node_modules/core/index.d.ts", "export {};\n"),
            ("node_modules/alone/index.d.ts", "export {};\n"),
        ]);
        let files = ["src/index.ts", "src/deep/a.ts"];
        let found = reached(&project, &files, |reach, shown| {
            (shown(&reach.added_to().unwrap()), reach.edge.is_empty())
        });
        assert_eq!(
            (found.0.concat().as_str(), found.1),
            (expected, is_far),
            "{path}"
        );
    }
}

/// Two versions of the same types in one program would contradict each other.
#[test]
fn types_that_a_package_refers_to() {
    let mut files = vec![
        ("a.ts", "import 'kit';\n"),
        (
            "node_modules/kit/index.d.ts",
            "/// <reference types=\"node\" />\nexport {};\n",
        ),
        (
            "node_modules/kit/node_modules/@types/node/index.d.ts",
            "declare var old: 1;\n",
        ),
        (
            "node_modules/@types/node/index.d.ts",
            "declare var here: 1;\n",
        ),
        ("own/node/index.d.ts", "declare var own: 1;\n"),
    ];
    let found = |files: &[(&str, &str)]| speaking(&Project::new(files), &["a.ts"]).1;
    assert_eq!(found(&files), ["node_modules/@types/node/index.d.ts"]);
    let config = r#"{"compilerOptions": {"typeRoots": ["./gone", "./own"]}}"#;
    files.push(("tsconfig.json", config));
    assert_eq!(found(&files), ["own/node/index.d.ts"]);
    files.retain(|(path, _)| !path.starts_with("own/"));
    // The package looks for itself.
    let inner = "node_modules/kit/node_modules/@types/node/index.d.ts";
    assert_eq!(found(&files), [inner]);
}

#[test]
fn a_package_that_is_linked_or_not_built() {
    let project = Project::new(&[
        ("app/a.ts", "import '@acme/ui';\nimport '@acme/unbuilt';\n"),
        (
            "packages/ui/package.json",
            r#"{"name": "@acme/ui", "types": "./index.ts"}"#,
        ),
        (
            "packages/ui/index.ts",
            "export {};\ndeclare global { var ui: string }\n",
        ),
        (
            "packages/unbuilt/package.json",
            r#"{"name": "@acme/unbuilt", "types": "./dist/index.d.ts"}"#,
        ),
        (
            "packages/unbuilt/src/index.ts",
            "declare global { var unbuilt: string }\n",
        ),
        ("node_modules/x.txt", ""),
    ]);
    // Nothing is installed: the compiler finds neither of them.
    assert_eq!(speaking(&project, &["app/a.ts"]).0, [""; 0]);
    #[cfg(unix)]
    {
        let modules = project.root().path().join("node_modules/@acme");
        std::fs::create_dir_all(&modules).unwrap();
        for name in ["ui", "unbuilt"] {
            let to = format!("../../packages/{name}");
            std::os::unix::fs::symlink(to, modules.join(name)).unwrap();
        }
        // Of the one that is not built it still finds nothing.
        assert_eq!(
            speaking(&project, &["app/a.ts"]).0,
            ["packages/ui/index.ts"]
        );
    }
}
