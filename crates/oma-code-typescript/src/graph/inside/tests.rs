//! What the compiler loads for the same configs is the measure.

use std::fmt::Write;

use serde_json::json;

use super::*;
use crate::complete::Complete;
use crate::config::Configs;
use crate::disk::Disk;
use crate::graph::{Edge, scan};
use crate::own::Own;
use crate::program::{Came, Checker, Compiler, Importer, Level, Project};
use crate::random::Random;
use crate::traps::write;

#[test]
fn shared_imports_leave_room_for_other_roots_in_both_groups() {
    let mut files = [0, 1, 2, 3, 4, 5, 6, 7, 8];
    balance(&mut files, 4, |file| *file < 4);
    assert_eq!(files, [0, 1, 6, 7, 4, 5, 2, 3, 8]);
    let balanced = files;
    balance(&mut files, 4, |file| *file < 4);
    assert_eq!(files, balanced);
}

/// Runs with the graph of a repository, which is written like those in `traps/`.
pub fn with_graph(text: &str, check: impl FnOnce(&Disk, &Graph)) {
    let (project, _) = write(text);
    let context = project.context();
    let disk = Disk::new(&context);
    let own = Own::new(&disk);
    let configs = Configs::new(&disk, &own, true);
    let scanned = scan(&context, None).unwrap();
    let graph = Graph::new(&context, &disk, &own, &configs, scanned);
    check(&disk, &graph);
    assert_eq!(graph.differences(), [""; 0], "{text}");
    context.finish();
}

impl Graph<'_> {
    /// Where a project alone has other files than together with all others, or than somebody finds who looks only for one.
    pub fn differences(&self) -> Vec<String> {
        let census = Census::new(self).unwrap();
        let mut found = Vec::new();
        let files = self.files.iter();
        let wanted = files.map(|file| self.wanted(vec![file.clone()]));
        let wanted: Vec<_> = wanted.collect();
        for config in self.configs.projects() {
            let order = self.order(Some(&config), true).unwrap();
            let project = census.number(&config).unwrap();
            for (number, file) in self.files.iter().enumerate() {
                let alone = [order.has(number), order.surely_has(number)];
                let together = [false, true].map(|is_sure| census.has(project, number, is_sure));
                let single = [false, true].map(|is_sure| {
                    self.gone.take();
                    let follower = Follower::new(self, Some(&config), true);
                    follower.finds(&wanted[number], is_sure).unwrap().unwrap()
                });
                if [together, single] != [alone; 2] {
                    let others = format!("{together:?} and {single:?}");
                    found.push(format!("{config}: {file} {alone:?}, but {others}"));
                }
            }
        }
        found
    }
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
            let mut compiler = Compiler::start(graph.context, disk).unwrap();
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

/// A file of a package comes in front of the first one that imports it, whether that one is loaded or not.
#[test]
fn the_order_of_files_that_come_later() {
    let text = "
=== tsconfig.json
{ \"files\": [\"a.ts\"] }
=== a.ts
import \"./b\";
import \"./c\";
import \"./d\";
=== b.ts
import \"kit\";
=== c.ts
import \"./data.json\";
import \"tool\";
=== d.ts
import \"kit\";
=== data.json
{}
=== other/tsconfig.json
{}
=== other/e.ts
export {};
";
    let path = |file: &str| {
        let is_own = !file.contains('/') || file.starts_with("other/");
        is_own.then(|| ProjectPath::new(file).unwrap())
    };
    let [kit, tool, deep] = ["kit/index.d.ts", "tool/index.d.ts", "tool/deep.d.ts"];
    let data = "data.json";
    with_graph(text, |_, graph| {
        for (came, expected) in [
            (vec![("c.ts", vec!["a.ts"])], "c.ts a.ts"),
            // Those of the repository have a place of their own, whoever has asked for them.
            (
                vec![("d.ts", vec!["a.ts"]), ("b.ts", vec!["d.ts"])],
                "b.ts d.ts a.ts",
            ),
            // One of them imports the package, but is not here.
            (vec![(kit, vec!["d.ts"])], "(kit/index.d.ts) a.ts"),
            (
                vec![("c.ts", vec!["a.ts"]), (kit, vec!["d.ts"])],
                "c.ts (kit/index.d.ts) a.ts",
            ),
            (
                vec![("c.ts", vec!["a.ts"]), (kit, vec!["d.ts", "b.ts"])],
                "(kit/index.d.ts) c.ts a.ts",
            ),
            // The compiler comes to the second one by way of the first one, so that is there sooner.
            (
                vec![(tool, vec!["c.ts"]), (deep, vec![tool])],
                "(tool/deep.d.ts tool/index.d.ts) a.ts",
            ),
            (
                vec![
                    (tool, vec!["c.ts"]),
                    (deep, vec!["b.ts", tool]),
                    ("c.ts", vec!["a.ts"]),
                    ("b.ts", vec!["a.ts"]),
                ],
                "(tool/deep.d.ts) b.ts (tool/index.d.ts) c.ts a.ts",
            ),
            // The graph knows no file of this kind.
            (
                vec![("c.ts", vec!["a.ts"]), (data, vec!["c.ts"])],
                "(data.json) c.ts a.ts",
            ),
            // This one only belongs to another project.
            (vec![("other/e.ts", vec!["a.ts"])], "(other/e.ts) a.ts"),
            // Nobody knows who brings it in, or that one is in another project.
            (vec![(kit, vec![])], "a.ts (kit/index.d.ts)"),
            (vec![(kit, vec!["other/e.ts"])], "a.ts (kit/index.d.ts)"),
        ] {
            let mut project = Project {
                files: path("a.ts").into_iter().collect(),
                ..Project::default()
            };
            let came = came.iter().map(|(file, by)| Came {
                full: (*file).to_owned(),
                key: (*file).to_owned(),
                path: path(file),
                by: by
                    .iter()
                    .map(|by| Importer {
                        key: (*by).to_owned(),
                        path: path(by),
                    })
                    .collect(),
            });
            let came: Vec<_> = came.collect();
            // It stays the same when somebody does it again.
            for _ in 0..2 {
                graph.bring(&mut project, &came, false).unwrap();
                let brought = |at| {
                    project
                        .brought
                        .get(&at)
                        .map(|files| format!("({})", files.join(" ")))
                };
                let files = project.order.iter().flat_map(|file| {
                    brought(Some(file.clone()))
                        .into_iter()
                        .chain([file.to_string()])
                });
                let files: Vec<_> = files.chain(brought(None)).collect();
                assert_eq!(files.join(" "), expected, "{came:?}");
            }
        }
    });
}

/// Projects at random, in which the same import leads to different files: by the `paths` of their configs, by what a
/// build makes of a package, by references, or because nobody can read all of a config.
fn projects_at_random(random: &mut Random) -> String {
    let (count, files) = (random.below(9) + 2, 5);
    let mut text = String::new();
    for project in 0..count {
        let other = random.below(count);
        let mut options = json!({ "module": "esnext", "moduleResolution": "bundler" });
        match random.below(4) {
            0 => options["paths"] = json!({ "~/*": ["./*"] }),
            1 => options["paths"] = json!({ "~/*": [format!("../p{other}/*")] }),
            2 => options["paths"] = json!({ "@acme/*": ["../*/f1.ts"] }),
            _ => {}
        }
        if random.below(3) == 0 {
            options["allowJs"] = true.into();
        }
        let mut config = json!({ "compilerOptions": options });
        match random.below(4) {
            0 => config["files"] = json!(["f0.ts"]),
            1 => config["include"] = json!([format!("../p{other}/f1.ts"), "f2.*"]),
            2 => config["references"] = json!([{ "path": format!("../p{other}") }]),
            _ => {}
        }
        if random.below(3) == 0 {
            config["extends"] = "@acme/nowhere/tsconfig.json".into();
        }
        writeln!(text, "\n=== p{project}/tsconfig.json\n{config}").unwrap();
        let main = ["./f0.ts", "./dist/f0.js"][random.below(2)];
        let package = json!({ "name": format!("@acme/p{project}"), "main": main });
        writeln!(text, "=== p{project}/package.json\n{package}").unwrap();
        for file in 0..files {
            let ending = ["ts", "ts", "ts", "js", "vue"][random.below(5)];
            writeln!(text, "=== p{project}/f{file}.{ending}\nexport {{}};").unwrap();
            for _ in 0..random.below(3) {
                let (other, file) = (random.below(count), random.below(files));
                let path = match random.below(4) {
                    0 => format!("./f{file}"),
                    1 => format!("../p{other}/f{file}"),
                    2 => format!("~/f{file}"),
                    _ => format!("@acme/p{other}"),
                };
                writeln!(text, "import \"{path}\";").unwrap();
            }
        }
    }
    text
}

/// What one project teaches about import paths holds for those that say the same, and for no others.
#[test]
fn imports_after_other_projects() {
    let mut random = Random(6);
    for _ in 0..60 {
        let text = projects_at_random(&mut random);
        with_graph(&text, |_, graph| {
            let files = |config: &String| {
                let order = graph.order(Some(config), true).unwrap();
                let files = 0..graph.files.len();
                files.map(|file| order.leads(file)).collect::<Vec<_>>()
            };
            let configs = graph.configs.projects();
            let together: Vec<_> = configs.iter().map(files).collect();
            for (config, expected) in configs.iter().zip(together) {
                graph.release_traversals();
                assert_eq!(files(config), expected, "{config} in {text}");
            }
        });
    }
}

/// Alone each project has the same files as together with all others.
#[test]
fn projects_alone_and_together() {
    let mut random = Random(5);
    let (mut some, mut open) = (0, 0);
    for _ in 0..100 {
        with_graph(&projects_at_random(&mut random), |_, graph| {
            let census = Census::new(graph).unwrap();
            for (number, _) in graph.files.iter().enumerate() {
                let [all, sure] =
                    [false, true].map(|is_sure| census.having_one(&[number], is_sure).count());
                some += sure;
                open += all - sure;
            }
        });
    }
    // Both kinds have to be there.
    assert!(some > 1000 && open > 100, "{some} {open}");
}

/// Who asks for many projects gets them in one pass, and otherwise each of them is asked.
#[test]
fn many_projects_with_a_file() {
    let mut text = String::from(
        r#"
=== shared/cart.ts
import "./total";
=== shared/total.ts
export {};
=== alone/tsconfig.json
{}
=== alone/own.ts
export {};
"#,
    );
    let count = 70;
    for app in 0..count {
        writeln!(text, "=== apps/a{app}/tsconfig.json\n{{}}").unwrap();
        writeln!(
            text,
            "=== apps/a{app}/main.ts\nimport \"../../shared/cart\";"
        )
        .unwrap();
    }
    with_graph(&text, |disk, graph| {
        let config = |folder: &str| -> Rc<str> {
            let config = ProjectPath::new(&format!("{folder}/tsconfig.json"));
            disk.full(&config.unwrap()).into()
        };
        let projects = |file: &str| {
            let file = ProjectPath::new(file).unwrap();
            let leading = graph.loading([file.clone()]).unwrap();
            graph.projects(&[file], &leading, true).unwrap()
        };
        let own = |at: &str| BTreeSet::from([config(at)]);
        assert_eq!(projects("apps/a1/main.ts"), own("apps/a1"));
        assert!(graph.census.borrow().is_none());
        let all: BTreeSet<_> = (0..count)
            .map(|app| config(&format!("apps/a{app}")))
            .collect();
        assert_eq!(projects("shared/total.ts"), all);
        assert!(graph.census.borrow().is_some());
        assert_eq!(projects("alone/own.ts"), own("alone"));
        assert_eq!(projects("apps/a69/main.ts"), own("apps/a69"));
        let total = graph.wanted(vec![ProjectPath::new("shared/total.ts").unwrap()]);
        let alone = own("alone");
        for is_known in [true, false] {
            for (some, expected) in [(&all, all.first()), (&alone, None)] {
                let is_one = |config: &Rc<str>| Ok(some.contains(config));
                let found = graph.first_with(&total, true, is_one).unwrap();
                assert_eq!(found.as_ref(), expected);
            }
            let has = |config| graph.has_one(config, &total, true).unwrap();
            assert!(!has(alone.first().unwrap()) && all.iter().all(|config| has(config)));
            assert_eq!(graph.census.borrow().is_some(), is_known);
            graph.release_traversals();
        }
        // Whoever has gone far gets all projects, and the same answers.
        for config in all.iter().chain(&alone) {
            graph.gone.set(1 << 20);
            let has = graph.has_one(config, &total, true).unwrap();
            assert_eq!(has, !alone.contains(config));
            assert!(graph.census.borrow().is_some());
        }
    });
}

/// Many configs take what they say about their files from one. They have the same files, but each takes first those in its
/// own folder.
#[test]
fn configs_with_the_same_files() {
    let text = r#"
=== base.json
{ "include": ["apps/**/*", "libs/**/*"], "exclude": ["**/no.ts"] }
=== apps/a/tsconfig.json
{ "extends": "../../base.json" }
=== apps/b/tsconfig.json
{ "extends": "../../base.json", "compilerOptions": { "strict": true } }
=== libs/c/tsconfig.json
{ "extends": "../../base.json", "compilerOptions": { "allowJs": true } }
=== libs/d/tsconfig.json
{ "extends": "../../base.json", "files": ["../../other/e.ts"] }
=== other/tsconfig.json
{ "include": ["apps/**/*", "libs/**/*"], "exclude": ["**/no.ts"] }
=== apps/a/in/one.ts
=== apps/a/two.ts
=== apps/b/in/one.ts
=== apps/b/no.ts
=== apps/b/script.js
=== libs/c/a.ts
=== other/e.ts
=== other/libs/f.ts
"#;
    with_graph(text, |disk, graph| {
        let full = |folder: &str| {
            let config = ProjectPath::new(&format!("{folder}/tsconfig.json"));
            disk.full(&config.unwrap())
        };
        let [a, b, c, d, other] = ["apps/a", "apps/b", "libs/c", "libs/d", "other"].map(full);
        let choice = |config: &String| graph.configs.read(config).choice();
        assert_eq!(choice(&a), choice(&b));
        assert_eq!(BTreeSet::from([&a, &c, &d, &other].map(choice)).len(), 4);
        for config in [&a, &b, &c, &d, &other] {
            let alone = graph.configs.listed(config, graph.files.iter().enumerate());
            for file in 0..graph.files.len() {
                let lists = graph.lists_one(config, &[file]);
                assert_eq!(lists, alone.contains(&file), "{config}: {file}");
            }
            // By then somebody has looked at all of them.
            assert!(graph.listings.borrow().contains_key(&choice(config)));
        }
        let shared = [&a, &b].map(|config| graph.listing(config));
        assert!(Rc::ptr_eq(&shared[0], &shared[1]));
        let listed = |config: &String| {
            let files = graph.listed(config).into_iter();
            let files = files.map(|file| graph.files[file].as_str());
            files.collect::<Vec<_>>().join(" ")
        };
        let (one, two) = ("apps/a/two.ts apps/a/in/one.ts", "apps/b/in/one.ts");
        assert_eq!(listed(&a), format!("{one} {two} libs/c/a.ts"));
        assert_eq!(listed(&b), format!("{two} {one} libs/c/a.ts"));
        assert_eq!(listed(&other), "other/libs/f.ts");
        for config in [&a, &b, &c, &d, &other] {
            let files = graph.files.iter().enumerate();
            let alone = graph.configs.listed(config, files);
            assert_eq!(graph.listed(config), alone, "{config}");
            let listing = graph.listing(config);
            for file in 0..graph.files.len() {
                assert_eq!(
                    listing.files().contains(&file),
                    alone.contains(&file),
                    "{config}: {file}"
                );
                assert_eq!(listing.has_one(&[file]), alone.contains(&file));
            }
            let missing = (0..graph.files.len()).filter(|file| !listing.files().contains(file));
            let mut missing: Vec<_> = missing.collect();
            assert!(!listing.has_one(&missing));
            missing.push(graph.files.len());
            assert!(!listing.has_one(&missing));
            assert!(listing.has_one(&Vec::from_iter(0..graph.files.len())));
        }
    });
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
        let Graph { configs, .. } = graph;
        let complete = Complete::with_sources(graph.context, disk, configs, graph);
        assert_eq!(complete.differences(configs, graph), [""; 0]);
    });
}

/// The same import means something else in the package that somebody uses. There the config of the package decides.
#[test]
fn files_with_imports_that_another_config_explains() {
    let text = include_str!("../../../traps/aliases.txt");
    with_graph(text, |disk, graph| {
        let Graph { configs, .. } = graph;
        let complete = Complete::with_sources(graph.context, disk, configs, graph);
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

/// Each program costs something, and so does the text of its files. But one that several of them have is there only once.
#[test]
fn programs_that_are_there_at_the_same_time() {
    let long = " ".repeat(TEXT_OF_PROGRAM);
    let text = format!("=== shared.ts\n{long}\n=== a.ts\n=== b.ts\n=== c.ts\n{long}\n=== d.ts\n");
    with_graph(&text, |_, graph| {
        let set = |file: &str| BTreeSet::from([ProjectPath::new(file).unwrap()]);
        let projects = ["a.ts", "b.ts", "c.ts", "d.ts"].map(|file| Project {
            files: set(file),
            others: set("shared.ts"),
            ..Project::default()
        });
        let many = |most| graph.how_many(projects.iter(), most * TEXT_OF_PROGRAM + 1000);
        assert_eq!([0, 1, 2, 3, 4, 5, 6].map(many), [1, 1, 1, 2, 2, 3, 4]);
        assert_eq!(graph.how_many(projects[3..].iter(), usize::MAX), 1);
    });
}

/// Starting a new compiler for each group must not lose the ambient file, the subject, a cycle of imports
/// or the order in the config. Even files that do not need the large package must still be checked.
#[test]
fn a_large_package_is_loaded_only_for_its_importers() {
    let mut text = String::from(
        r#"
=== tsconfig.json
{"include": ["b", "a", "src"], "references": [{"path": "./lib"}]}
=== lib/tsconfig.json
{"compilerOptions": {"composite": true}}
=== lib/index.ts
export interface Product { price: number }
=== b/ambient.d.ts
declare const tax: number;
=== a/subject.ts
export interface Cart {}
export const total = tax;
=== a/add.ts
export {};
declare module "./subject" { interface Cart { items: number } }
=== a/global.ts
export {};
declare global { const discount: number; }
=== src/first.ts
import "./second";
import type { Product } from "../lib";
export const product: Product = { price: 1 };
=== src/second.ts
import "./first";
import "kit";
=== src/middle.ts
export { product } from "./first";
=== src/last.ts
import { product } from "./middle";
export const price = product.price;
=== src/other.ts
import { total } from "../a/subject";
=== node_modules/kit/index.d.ts
"#,
    );
    for i in 0..256 {
        writeln!(text, "export * from './part{i}';").unwrap();
    }
    for i in 0..256 {
        writeln!(text, "=== node_modules/kit/part{i}.d.ts").unwrap();
        writeln!(text, "export declare const part{i}: number;").unwrap();
    }
    with_graph(&text, |disk, _| {
        assert!(!large(disk, disk.root(), "kit", 16));
    });
    // The same number of exports, but now their text alone takes a sixteenth of the test allowance.
    writeln!(text, "// {}", "x".repeat(1 << 20)).unwrap();
    for i in 0..5 {
        writeln!(text, "=== src/user{i}.ts\nimport './first';").unwrap();
    }
    with_graph(&text, |disk, graph| {
        let path = |name: &str| ProjectPath::new(name).unwrap();
        let other = path("src/other.ts");
        let mut support = graph.around(&other).unwrap().files.clone();
        for ambient in ["b/ambient.d.ts", "a/add.ts", "a/global.ts"] {
            assert!(support.contains(&path(ambient)), "{ambient}");
        }
        support.insert(path("a/subject.ts"));
        let middle = path("src/middle.ts");
        let last = path("src/last.ts");
        let roots = BTreeSet::from([other.clone(), middle.clone(), last.clone()]);
        assert!(
            graph
                .groups(None, &roots, &support, 1250)
                .unwrap()
                .is_empty()
        );
        assert!(graph.large.get().is_none());
        // Give the planner a small allowance without constraining the compiler of the test process.
        let groups = graph.groups(None, &roots, &support, 16).unwrap();
        let mut checked = BTreeSet::new();
        let mut compiler = Compiler::start(graph.context, disk).unwrap();
        let config: Rc<str> = disk.full(&path("tsconfig.json")).into();
        let all = graph.read_by(Some(&config)).unwrap();
        let importers = || graph.near(&middle);
        let ambient = graph.around(&other).unwrap();
        let before = importers();
        let edge = Edge {
            sure: Some(true),
            ..Edge::default()
        };
        assert!(before.contains(&(graph.files.binary_search(&last).unwrap(), edge)));
        graph.release_traversals();
        let project = (Some(config.to_string()), true);
        assert!(!graph.orders.borrow().has(&project));
        assert!(graph.near.borrow().is_empty());
        assert_eq!(graph.read_by(Some(&config)).unwrap(), all);
        assert_eq!(graph.around(&other).unwrap(), ambient);
        assert_eq!(importers(), before);
        assert_eq!(groups.len(), 3);
        for group in groups {
            let needs_kit = !group.files.contains(&other);
            assert_eq!(group.large, needs_kit);
            assert_eq!(group.files.len(), 1);
            let project = Project {
                config: Some(config.clone()),
                files: group.files.clone(),
                others: support.clone(),
                order: group.order,
                separate: true,
                references: vec![disk.full(&path("lib/tsconfig.json"))],
                ..Project::default()
            };
            compiler.load(Level::Everything, vec![project]).unwrap();
            let checker = Checker::new(&compiler, &compiler.programs()[0]);
            let names = checker.find(|| checker.names()).unwrap().unwrap();
            let kit = names.iter().any(|name| name.ends_with("/kit/index.d.ts"));
            assert_eq!(kit, needs_kit);
            let found: Vec<_> = names
                .iter()
                .filter_map(|name| disk.inside(name))
                .filter(|file| all.contains(file))
                .collect();
            assert!(all.iter().filter(|file| found.contains(file)).eq(&found));
            if group.files.contains(&last) {
                // The declaration lives in a referenced project. Reaching it requires a re-export
                // whose own places were assigned to another group.
                assert!(found.contains(&middle));
                let text = graph.context.read(&last).unwrap();
                let at = text.to_utf16(text.as_str().rfind("price").unwrap());
                let price = checker.find(|| {
                    let file = checker.file(&last)?;
                    let key = file.tree.around(at);
                    let declared = checker.meant(&file, key)?;
                    Ok(declared
                        .iter()
                        .any(|name| name.file().ends_with("/lib/index.ts")))
                });
                assert!(price.unwrap().unwrap());
            }
            assert!(
                support
                    .iter()
                    .chain(&group.files)
                    .all(|file| found.contains(file))
            );
            assert!(checked.is_disjoint(&group.files));
            checked.extend(group.files);
        }
        assert_eq!(checked, roots);
    });
}
