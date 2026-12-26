//! What the compiler loads for the same configs is the measure.

use std::fmt::Write;

use serde_json::json;

use super::*;
use crate::api::Talk;
use crate::complete::Complete;
use crate::config::Configs;
use crate::disk::Disk;
use crate::graph::scan;
use crate::own::Own;
use crate::program::{Checker, Compiler, Level, Project};
use crate::random::Random;
use crate::traps::write;

/// Runs with the graph of a repository, which is written like those in `traps/`.
fn with_graph(text: &str, check: impl FnOnce(&Disk, &Graph)) {
    let (project, _) = write(text);
    let context = project.context();
    let disk = Disk::new(&context);
    let own = Own::new(&disk);
    let configs = Configs::new(&disk, &own, true);
    let scanned = scan(&context, None).unwrap();
    let graph = Graph::new(&context, &disk, &own, &configs, scanned);
    check(&disk, &graph);
    context.finish();
}

/// Asks for the files of all projects, and the compiler, too.
fn have_the_same(text: &str) {
    with_graph(text, |disk, graph| {
        let complete = Complete::load(graph.context, disk);
        assert_eq!(complete.differences(graph.configs, graph), [""; 0]);
    });
}

/// A project with files that import each other at random. Some come in only that way.
fn at_random(random: &mut Random) -> String {
    let count = 30;
    let name = |file: usize| format!("{}f{file}", ["", "deep/", "deep/er/"][file % 3]);
    let listed: Vec<_> = (0..random.below(5) + 2)
        .map(|_| format!("src/{}.ts", name(random.below(count))))
        .collect();
    let options = json!({ "module": "esnext", "moduleResolution": "bundler", "paths": { "~/*": ["./src/*"] } });
    let config = json!({ "files": listed, "compilerOptions": options });
    let mut text = format!("\n=== tsconfig.json\n{config}\n");
    for file in 0..count {
        writeln!(text, "=== src/{}.ts\nexport {{}};", name(file)).unwrap();
        for _ in 0..random.below(5) {
            let path = format!("~/{}", name(random.below(count)));
            match random.below(4) {
                0 => writeln!(text, "import(\"{path}\");").unwrap(),
                _ => writeln!(text, "import \"{path}\";").unwrap(),
            }
        }
    }
    text
}

/// Whatever part of a project the compiler gets, it reads the files in the same order as in the whole project.
#[test]
fn the_order_of_a_part() {
    let mut random = Random(8);
    for _ in 0..6 {
        let text = at_random(&mut random);
        with_graph(&text, |disk, graph| {
            let config: Rc<str> = disk
                .full(&ProjectPath::new("tsconfig.json").unwrap())
                .into();
            let all = graph.read_by(Some(&config)).unwrap();
            let parts = (0..20).map(|_| {
                let files = (0..=random.below(3)).map(|_| all[random.below(all.len())].clone());
                files.collect::<BTreeSet<_>>()
            });
            let parts: Vec<_> = parts.collect();
            let mut compiler = Compiler::start(graph.context, disk, Talk::InTurn).unwrap();
            for level in [Level::Files, Level::Everything] {
                let project = |files: &BTreeSet<ProjectPath>| Project {
                    config: Some(config.clone()),
                    files: files.clone(),
                    order: graph
                        .arrange(None, files, &BTreeSet::new(), level == Level::Everything)
                        .unwrap(),
                    ..Project::default()
                };
                compiler
                    .load(level, parts.iter().map(project).collect())
                    .unwrap();
                for (program, part) in compiler.programs().iter().zip(&parts) {
                    let checker = Checker::new(&compiler, program);
                    let read = checker.find(|| checker.names()).unwrap().unwrap();
                    let read = read.iter().filter_map(|path| disk.inside(path));
                    let read: Vec<_> = read.filter(|file| all.contains(file)).collect();
                    let expected = all.iter().filter(|file| read.contains(file));
                    assert!(
                        expected.eq(&read),
                        "{part:?}: {read:?} of {all:?} in {text}"
                    );
                    assert!(part.iter().all(|file| read.contains(file)));
                }
            }
        });
    }
}

/// Every way to import something, and what only looks like one. A name with `no` in it is not in the project.
#[test]
fn a_project_has_what_its_files_import() {
    have_the_same(include_str!("imports.txt"));
}

/// The same import can lead elsewhere in another project.
#[test]
fn what_a_config_says_about_imports() {
    have_the_same(include_str!("configs.txt"));
}

/// An import leads to the source of a package in every project, also where only a condition of the repository
/// names it, or where the package has only declarations or JavaScript. The compiler has to be told so.
#[test]
fn packages_that_the_compiler_does_not_find() {
    let text = r#"
=== .gitignore
dist
=== packages/common/package.json
{"name": "@acme/common", "exports": {
    ".": {"acme-source": "./src/index.ts", "types": "./dist/index.d.ts"},
    "./*": {"acme-source": "./src/*.ts", "types": "./dist/*.d.ts"}
}}
=== packages/common/src/index.ts
export * from "./parts";
=== packages/common/src/parts.ts
export {};
=== packages/common/src/deep.ts
export {};
=== packages/common/src/other.ts
export {};
=== packages/kinds/package.json
{"name": "@acme/kinds", "exports": {"./*": {"types": "./dist/*.d.ts"}}}
=== packages/kinds/global.d.ts
=== packages/kinds/other.d.ts
=== packages/tools/package.json
{"name": "@acme/tools", "main": "./index.js"}
=== packages/tools/index.js
module.exports = require("./tool");
=== packages/tools/tool.js
module.exports = 1;
=== packages/tools/other.js
=== packages/told/package.json
{"name": "@acme/told", "main": "./index.js", "types": "./told.d.ts"}
=== packages/told/index.js
=== packages/told/told.d.ts
=== packages/made/package.json
{"name": "@acme/made", "types": "./dist/index.d.ts"}
=== packages/made/dist/index.d.ts
=== node_modules/@acme/common -> ../../packages/common
=== node_modules/@acme/tools -> ../../packages/tools
=== node_modules/@acme/made -> ../../packages/made
=== web/tsconfig.json
{"compilerOptions": {"module": "esnext", "moduleResolution": "bundler"}}
=== web/a.ts
import "@acme/common"; import "@acme/common/deep.js"; import "@acme/kinds/global";
import "@acme/tools"; import "@acme/told"; import "@acme/made";
=== app/tsconfig.json
{
  "compilerOptions": {
    "module": "esnext", "moduleResolution": "bundler", "allowJs": true, "customConditions": ["acme-source"]
  }
}
=== app/a.ts
import "@acme/common"; import "@acme/common/deep.js"; import "@acme/kinds/global";
import "@acme/tools"; import "@acme/told"; import "@acme/made";
"#;
    with_graph(text, |disk, graph| {
        let files = |config: &str| {
            let config = disk.full(&ProjectPath::new(config).unwrap());
            let files = graph.files().iter();
            let files = files.filter(|file| graph.has(Some(&config), true, file).unwrap());
            files.map(ToString::to_string).collect::<Vec<_>>()
        };
        let of_both = [
            "packages/common/src/deep.ts",
            "packages/common/src/index.ts",
            "packages/common/src/parts.ts",
            "packages/kinds/global.d.ts",
            "packages/made/dist/index.d.ts",
            "packages/told/told.d.ts",
        ];
        let of_web = [&of_both[..], &["web/a.ts"]].concat();
        assert_eq!(files("web/tsconfig.json"), of_web);
        let scripts = ["packages/tools/index.js", "packages/tools/tool.js"];
        let of_app = [&["app/a.ts"], &of_both[..], &scripts].concat();
        assert_eq!(files("app/tsconfig.json"), of_app);
        let Graph { own, configs, .. } = graph;
        let complete = Complete::with_sources(graph.context, disk, own, configs, graph);
        assert_eq!(complete.differences(configs, graph), [""; 0]);
    });
}

/// The same import means something else in the package that somebody uses. There the config of the package decides.
#[test]
fn files_with_imports_that_another_config_explains() {
    let text = include_str!("../../../traps/aliases.txt");
    with_graph(text, |disk, graph| {
        let Graph { own, configs, .. } = graph;
        let complete = Complete::with_sources(graph.context, disk, own, configs, graph);
        assert_eq!(complete.differences(configs, graph), [""; 0]);
        let guests = |app: &str| {
            let [config, file] = ["tsconfig.json", "src/main.ts"]
                .map(|name| ProjectPath::new(&format!("{app}/{name}")).unwrap());
            let config = disk.full(&config).into();
            let guests = graph.guests(Some(&config), &BTreeSet::from([file]));
            let guests = guests.unwrap().decided.into_values().flatten();
            guests.map(|file| file.to_string()).collect::<Vec<_>>()
        };
        // Only these two have such an import, and `@acme/near` is a part of the shop.
        let of_ui = ["packages/ui/src/cart.ts", "packages/ui/src/index.ts"];
        assert_eq!(guests("apps/web"), of_ui);
        assert_eq!(guests("apps/shop"), of_ui);
    });
}

#[test]
fn paths_in_code() {
    for (text, expected) in [
        ("import a from 'b'; export * from \"c\"", vec!["b", "c"]),
        (
            "import('a'); f.import('b'); import.meta('c')",
            vec!["a", "b"],
        ),
        (
            "import a = require('b'); import type c = require('d')",
            vec!["b", "d"],
        ),
        ("import * as a from 'b' with { type: 'json' }", vec!["b"]),
        ("'import(\"a\")'; \"import('b')\"; `import('c')`", vec![]),
        (
            "`${import('a')} import('b') ${`${import('c')}`}`; import('d')",
            vec!["a", "c", "d"],
        ),
        ("`${{ a: { b: import('c') } }} import('d')`", vec!["c"]),
        ("`\\`${import('a')}\\${import('b')}`", vec!["a"]),
        ("a = /import('b')/; c = 1 / import('d') / 2", vec!["d"]),
        ("a = /[/`]/; import('b')", vec!["b"]),
        ("a = /\\/`/; import('b')", vec!["b"]),
        ("return /`/; import('a')", vec!["a"]),
        ("a[0] / 2; f() / 2; '`' / 2; import('b')", vec!["b"]),
        (
            "a[0] / import('b') / 2; f() / import('c') / 2",
            vec!["b", "c"],
        ),
        ("a = {} / import('b') / 2", vec!["b"]),
        ("<a><b></b>{import('c')}</a>", vec!["c"]),
        ("<p>/ month\n{import('b')}</p>", vec!["b"]),
        ("<a>'</a>; import('b')\nimport('c')", vec!["c"]),
        ("// import('a')\n/* import('b') */ import('c')", vec!["c"]),
    ] {
        assert_eq!(imported(text, false), expected, "{text}");
    }
    let text = "const a = require('b'); import c = require('d')";
    assert_eq!(imported(text, false), ["d"]);
    assert_eq!(imported(text, true), ["b", "d"]);
}

/// The files that hold for one without an import.
fn around(graph: &Graph, file: &str) -> String {
    let around = graph.around(&ProjectPath::new(file).unwrap()).unwrap();
    let files = around.files.iter().map(ToString::to_string);
    files.collect::<Vec<_>>().join(" ")
}

/// A test knows what the setup of the tests brings, although no config lists the two.
#[test]
fn files_that_no_config_lists() {
    let text = r#"
=== tsconfig.json
{ "include": ["src"] }
=== src/a.ts
import "../shared/b";
=== shared/b.d.ts
=== src/kinds.d.ts
=== test/setup.d.ts
import "./deep/kit";
=== test/deep/kit.d.ts
=== test/c.ts
import "../lib/tool";
=== lib/tsconfig.json
{ "files": [] }
=== lib/d.ts
export {};
=== lib/kinds.d.ts
=== lib/tool.js
module.exports = 1;
"#;
    with_graph(text, |disk, graph| {
        let of_project = "shared/b.d.ts src/kinds.d.ts";
        assert_eq!(around(graph, "src/a.ts"), of_project);
        // It has come in by an import.
        assert_eq!(around(graph, "shared/b.d.ts"), of_project);
        let all = "shared/b.d.ts src/kinds.d.ts test/deep/kit.d.ts test/setup.d.ts";
        assert_eq!(around(graph, "test/c.ts"), all);
        assert_eq!(around(graph, "lib/d.ts"), "lib/kinds.d.ts");
        // Nobody knows what the options for these files are, so they can use everything.
        let [config, script] = ["tsconfig.json", "lib/tool.js"].map(ProjectPath::new);
        let config = disk.full(&config.unwrap());
        let script = script.unwrap();
        assert!(graph.has(Some(&config), false, &script).unwrap());
        assert!(!graph.has(Some(&config), true, &script).unwrap());
        let is_stray = |file| graph.is_stray(Some(&config), &ProjectPath::new(file).unwrap());
        let files = [
            "src/kinds.d.ts",
            "shared/b.d.ts",
            "test/setup.d.ts",
            "test/deep/kit.d.ts",
        ];
        assert_eq!(
            files.map(is_stray),
            [Ok(false), Ok(false), Ok(false), Ok(true)]
        );
    });
}

/// Files without any config are taken for one project.
#[test]
fn files_without_a_config() {
    let text =
        "\n=== a/one.d.ts\n=== b/two.ts\nexport {};\n=== c/tsconfig.json\n{}\n=== c/three.d.ts\n";
    with_graph(text, |_, graph| {
        assert_eq!(around(graph, "b/two.ts"), "a/one.d.ts");
        assert_eq!(around(graph, "c/three.d.ts"), "c/three.d.ts");
    });
}

/// Where the config says less than the compiler would read in it, an import can lead to every file. But that is not
/// certain of any.
#[test]
fn a_config_with_a_gap() {
    let text = r#"
=== web/tsconfig.json
{ "extends": "strictest", "files": ["a.ts"] }
=== web/a.ts
import "~kinds";
=== web/deep/kinds.d.ts
=== web/other.d.ts
=== app/tsconfig.json
{ "extends": "strictest", "files": ["a.ts"] }
=== app/a.ts
import "./b";
=== app/b.ts
export {};
=== app/kinds.d.ts
"#;
    with_graph(text, |disk, graph| {
        let config = disk.full(&ProjectPath::new("web/tsconfig.json").unwrap());
        for (file, has, surely_has) in [
            ("web/a.ts", true, true),
            ("web/deep/kinds.d.ts", true, false),
            ("web/other.d.ts", true, false),
            ("app/b.ts", false, false),
        ] {
            let file = ProjectPath::new(file).unwrap();
            assert_eq!(graph.has(Some(&config), true, &file), Ok(has));
            assert_eq!(graph.surely_has(Some(&config), true, &file), Ok(surely_has));
        }
        assert_eq!(around(graph, "web/a.ts"), "");
        assert_eq!(around(graph, "app/a.ts"), "");
    });
}
