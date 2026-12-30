use oma_code_core::testing::Project;

use super::*;
use crate::graph::{Graph, scan};

/// Follows `import { name } from "path"` in a file: the files on the way, and the import paths that lead
/// nowhere. A link is written as `folder -> folder`.
fn follow(
    files: &[(&str, &str)],
    file: &str,
    path: &str,
    name: &str,
) -> (Vec<String>, Vec<String>) {
    let project = Project::new(files);
    let context = project.context();
    let disk = Disk::new(&context);
    let own = Own::new(&disk);
    let configs = Configs::new(&disk, &own, true);
    let texts = Texts::new(&context);
    let ways = Ways::new(&disk, &own, &configs, &texts);
    let way = ways.follow(&Import::new(&join(disk.root(), file), path, name));
    let inside = |full: &String| disk.inside(full).unwrap().to_string();
    let lost = way.lost.iter().map(|import| import.path.clone());
    (way.files.iter().map(inside).collect(), lost.collect())
}

fn found(files: &[(&str, &str)], path: &str, name: &str) -> Vec<String> {
    let (files, lost) = follow(files, "app.ts", path, name);
    assert_eq!(lost, [""; 0], "{path} {name}");
    files
}

#[test]
fn a_name_that_is_passed_on() {
    let files = [
        (
            "index.ts",
            "export * from \"./cart\";\nexport { total as sum } from \"./shop\";\n\
             export * as shapes from \"./shapes\";\nimport open from \"./door\";\nexport { open };\n\
             import { other } from \"./other\";\nexport default other;\n",
        ),
        (
            "cart.ts",
            "export interface Cart {}\nexport declare abstract class Shelf {}\n",
        ),
        ("shop/index.tsx", "const total = 1;\nexport { total };\n"),
        (
            "shapes.ts",
            "export const area = 1; export function Cart() {}\n",
        ),
        ("door.mts", "export default () => 1;\n"),
        ("other.ts", "export async function* other() {}\n"),
        ("unrelated.ts", "export interface Cart {}\n"),
    ];
    for (name, wanted) in [
        ("Cart", &["cart.ts", "index.ts"][..]),
        ("Shelf", &["cart.ts", "index.ts"]),
        ("sum", &["index.ts", "shop/index.tsx"]),
        ("shapes", &["index.ts", "shapes.ts"]),
        ("open", &["door.mts", "index.ts"]),
        (DEFAULT, &["index.ts", "other.ts"]),
    ] {
        assert_eq!(found(&files, "./index", name), wanted, "{name}");
        assert_eq!(found(&files, "./index.js", name), wanted, "{name}");
        assert_eq!(found(&files, ".", name), wanted, "{name}");
    }
    let all = found(&files, "./index", ALL);
    assert_eq!(all.len(), 6, "{all:?}");
    let (none, _) = follow(&files, "app.ts", "./index", "nobody");
    assert_eq!(none, [""; 0]);
}

/// The text does not say that these are declarations.
#[test]
fn a_name_that_is_declared_in_another_way() {
    let files = [
        (
            "index.ts",
            "export * from \"./unrelated\"; export * from \"./pattern\";\n",
        ),
        (
            "pattern.ts",
            "export const { total, size: count } = make();\n",
        ),
        ("unrelated.ts", "export const price = 1;\n"),
        (
            "common.js",
            "exports.total = () => 1;\nmodule.exports.price = 2;\n",
        ),
        ("object.js", "module.exports = { total, price: 1 };\n"),
        (
            "old.ts",
            "import Kit = require(\"./kit\");\nexport = Kit;\n",
        ),
        (
            "kit.ts",
            "declare namespace Kit { interface Box {} }\nexport = Kit;\n",
        ),
        ("data.json", "{ \"total\": 1 }"),
        // In a file of declarations everything is for others.
        (
            "all.ts",
            "export * from \"./plain\"; export * from \"./typed\";\n",
        ),
        ("plain.d.ts", "export declare const price: 1;\n"),
        (
            "typed.d.ts",
            "declare function total(): 1; interface Price {}\n",
        ),
    ];
    assert_eq!(
        found(&files, "./index", "count"),
        ["index.ts", "pattern.ts"]
    );
    assert_eq!(found(&files, "./common", "total"), ["common.js"]);
    assert_eq!(found(&files, "./object", "total"), ["object.js"]);
    assert_eq!(found(&files, "./object", "price"), ["object.js"]);
    assert_eq!(found(&files, "./old", "Box"), ["kit.ts", "old.ts"]);
    assert_eq!(found(&files, "./data.json", DEFAULT), ["data.json"]);
    assert_eq!(found(&files, "./all", "total"), ["all.ts", "typed.d.ts"]);
    assert_eq!(found(&files, "./all", "Price"), ["all.ts", "typed.d.ts"]);
    // The module itself, as for `require`.
    assert_eq!(found(&files, "./unrelated", DEFAULT), ["unrelated.ts"]);
}

#[test]
fn modules_that_import_each_other() {
    let files = [
        (
            "a.ts",
            "export * from \"./b\";\nexport { round } from \"./b\";\n",
        ),
        (
            "b.ts",
            "export * from \"./a\";\nexport { round } from \"./a\";\nexport const total = 1;\n",
        ),
    ];
    assert_eq!(found(&files, "./a", "total"), ["a.ts", "b.ts"]);
    assert_eq!(found(&files, "./a", "round"), ["a.ts", "b.ts"]);
}

#[test]
fn by_paths_and_own_packages() {
    let files = [
        (
            "tsconfig.json",
            r#"{"compilerOptions": {"baseUrl": ".", "paths": {"@/*": ["./src/*"], "@/ui/*": ["./ui/*"], "~cart": ["./src/cart.ts"]}}}"#,
        ),
        ("src/cart.ts", "export const total = 1;"),
        ("ui/cart.ts", "export const total = 1;"),
        (
            "package.json",
            r##"{"name": "root", "imports": {"#cart": "./src/cart.ts"}}"##,
        ),
        (
            "packages/core/package.json",
            r#"{"name": "@shop/core", "exports": {".": "./dist/main.js"}}"#,
        ),
        (
            "packages/core/src/main.ts",
            "export { total } from \"@/cart\"; export * from \"./inner\";",
        ),
        ("packages/core/src/inner.ts", "export const price = 1;"),
    ];
    assert_eq!(found(&files, "@/cart", "total"), ["src/cart.ts"]);
    assert_eq!(found(&files, "~cart", "total"), ["src/cart.ts"]);
    assert_eq!(found(&files, "@/ui/cart", "total"), ["ui/cart.ts"]);
    assert_eq!(found(&files, "src/cart", "total"), ["src/cart.ts"]);
    assert_eq!(found(&files, "#cart", "total"), ["src/cart.ts"]);
    assert_eq!(
        found(&files, "@shop/core", "price"),
        ["packages/core/src/inner.ts", "packages/core/src/main.ts"]
    );
    assert_eq!(
        found(&files, "@shop/core", "total"),
        ["packages/core/src/main.ts", "src/cart.ts"]
    );
}

/// Where a package is installed the compiler finds it by itself. The others do not see it there.
#[test]
fn what_the_compiler_is_told_about_own_packages() {
    let by_web = [
        (
            "packages/ui/package.json",
            r#"{"name": "@acme/ui", "exports": {"./*": "./src/*.ts"}}"#,
        ),
        ("packages/ui/src/cart.ts", "export interface Cart {}"),
        ("apps/web/node_modules/@acme/ui/index.d.ts", ""),
        ("apps/web/a.ts", "import \"@acme/ui/cart\";"),
        ("apps/web/parts/a.ts", "import \"@acme/ui/cart.js\";"),
    ];
    let by_shop = [("apps/shop/a.ts", "import \"@acme/ui/cart\";")];
    let by_both = [&by_web[..], &by_shop].concat();
    for (files, is_told) in [(&by_web[..], false), (&by_both, true)] {
        let project = Project::new(files);
        let context = project.context();
        let disk = Disk::new(&context);
        let own = Own::new(&disk);
        let configs = Configs::new(&disk, &own, true);
        let texts = Texts::new(&context);
        let ways = Ways::new(&disk, &own, &configs, &texts);
        let scanned = scan(&context, None).unwrap();
        let graph = Graph::new(&context, &disk, &own, &configs, scanned);
        ways.add_told(graph.told());
        // Somebody follows an import in a file that nobody knows yet.
        for (file, is_told) in [("apps/web/b.ts", is_told), ("apps/shop/b.ts", true)] {
            ways.follow(&Import::new(
                &join(disk.root(), file),
                "@acme/ui/cart",
                "Cart",
            ));
            let told = ways.options(None).paths.unwrap_or_default();
            let expected = ["@acme/ui/cart", "@acme/ui/cart.js", "@acme/ui/cart.ts"];
            let expected = if is_told { &expected[..] } else { &[] };
            assert_eq!(Vec::from_iter(told.keys()), expected, "{file}");
        }
        assert_eq!(graph.told().files().is_empty(), !is_told);
    }
}

#[test]
fn into_an_installed_package() {
    let files = [
        (".gitignore", "node_modules\n"),
        (
            "node_modules/kit/package.json",
            r#"{"main": "./dist/index.js", "exports": {
                ".": {"types@<5.0": "./old.d.ts", "require": "./dist/index.cjs", "import": "./dist/index.mjs"},
                "./parts/*": {"browser": "./no.js", "default": {"types": "./types/*.d.ts"}},
                "./shelf": {"types@>=5.5": "./types/shelf.d.ts", "types": "./old.d.ts"}}}"#,
        ),
        ("node_modules/kit/old.d.ts", "export interface Shelf {}"),
        (
            "node_modules/kit/dist/index.d.cts",
            "export interface Box {}",
        ),
        (
            "node_modules/kit/dist/index.d.mts",
            "export { Box } from \"./box.mjs\"; export * from \"other\";",
        ),
        ("node_modules/kit/dist/box.d.mts", "export interface Box {}"),
        (
            "node_modules/kit/types/shelf.d.ts",
            "export interface Shelf {}",
        ),
        ("node_modules/other/index.js", "exports.make = 1"),
        (
            "node_modules/@types/other/index.d.ts",
            "export = Other; declare namespace Other { function make(): 1; }",
        ),
        (
            "node_modules/@types/scope__plain/package.json",
            r#"{"types": "./plain.d.ts"}"#,
        ),
        (
            "node_modules/@types/scope__plain/plain.d.ts",
            "export function plain(): void;",
        ),
        (
            "barrel.ts",
            "export { Box } from \"kit\";\nexport { gone } from \"gone\";\n",
        ),
    ];
    let kit = "node_modules/kit";
    assert_eq!(
        found(&files, "kit", "Box"),
        [
            format!("{kit}/dist/box.d.mts"),
            format!("{kit}/dist/index.d.mts")
        ]
    );
    assert_eq!(
        found(&files, "kit", "make"),
        [
            "node_modules/@types/other/index.d.ts".to_owned(),
            format!("{kit}/dist/index.d.mts")
        ]
    );
    for path in ["kit/parts/shelf", "kit/shelf"] {
        let types = format!("{kit}/types/shelf.d.ts");
        assert_eq!(found(&files, path, "Shelf"), [types], "{path}");
    }
    assert_eq!(
        found(&files, "@scope/plain", "plain"),
        ["node_modules/@types/scope__plain/plain.d.ts"]
    );
    assert_eq!(found(&files, "./barrel", "Box").len(), 3);
    let (some, lost) = follow(&files, "app.ts", "./barrel", "gone");
    assert_eq!(
        (some, lost),
        (vec!["barrel.ts".to_owned()], vec!["gone".to_owned()])
    );
}

/// The imports by which a way leaves the repository say which package has what the barrel only passes on.
#[test]
fn out_of_the_repository() {
    let project = Project::new(&[
        ("package.json", r#"{"dependencies": {"kit": "1"}}"#),
        ("barrel.ts", "export * from \"./inner\";\n"),
        ("inner.ts", "export { Box as Case } from \"kit\";\n"),
        ("cart.ts", "export const total = 1;\n"),
    ]);
    let context = project.context();
    let disk = Disk::new(&context);
    let own = Own::new(&disk);
    let configs = Configs::new(&disk, &own, true);
    let texts = Texts::new(&context);
    let ways = Ways::new(&disk, &own, &configs, &texts);
    let foreign = |path, name| {
        let way = ways.follow(&Import::new(&join(disk.root(), "app.ts"), path, name));
        way.foreign.clone()
    };
    let inner = Import::new(&join(disk.root(), "inner.ts"), "kit", "Box");
    assert_eq!(foreign("./barrel", "Case"), BTreeSet::from([inner]));
    assert!(foreign("./cart", "total").is_empty());
}

/// A link in `node_modules` is the package that it leads to.
#[cfg(unix)]
#[test]
fn a_package_behind_a_link() {
    let project = Project::new(&[
        (
            "node_modules/.store/kit@1/node_modules/kit/index.d.ts",
            "export { Bolt } from \"bolt\";",
        ),
        (
            "node_modules/.store/kit@1/node_modules/bolt/index.d.ts",
            "export interface Bolt {}",
        ),
    ]);
    let link = project.root().path().join("node_modules/kit");
    std::os::unix::fs::symlink(".store/kit@1/node_modules/kit", link).unwrap();
    let context = project.context();
    let disk = Disk::new(&context);
    let own = Own::new(&disk);
    let configs = Configs::new(&disk, &own, true);
    let texts = Texts::new(&context);
    let ways = Ways::new(&disk, &own, &configs, &texts);
    let way = ways.follow(&Import::new(&join(disk.root(), "a.ts"), "kit", "Bolt"));
    let at = join(disk.root(), "node_modules/.store/kit@1/node_modules");
    let wanted = ["bolt/index.d.ts", "kit/index.d.ts"].map(|file| join(&at, file));
    assert_eq!(way.files, BTreeSet::from(wanted));
}

#[test]
fn what_lies_elsewhere() {
    let project = Project::new(&[
        ("package.json", r#"{"dependencies": {"kit": "1"}}"#),
        ("logo.svg", "<svg/>"),
        ("Cart.vue", "<script>export const total = 1;</script>"),
        ("cart.ts", "export const total = 1;"),
    ]);
    let context = project.context();
    let disk = Disk::new(&context);
    let own = Own::new(&disk);
    let configs = Configs::new(&disk, &own, true);
    let texts = Texts::new(&context);
    let ways = Ways::new(&disk, &own, &configs, &texts);
    let is_elsewhere =
        |path| ways.is_elsewhere(&Import::new(&join(disk.root(), "a.ts"), path, DEFAULT));
    for path in ["kit", "node:fs", "fs", "./logo.svg", "./logo.svg?raw"] {
        assert!(is_elsewhere(path), "{path}");
    }
    for path in [
        "./cart",
        "./cart.js",
        "./gone",
        "./gone.svg",
        "./Cart.vue",
        "nobody-knows",
    ] {
        assert!(!is_elsewhere(path), "{path}");
    }
    let packed = Import::new(&join(disk.root(), "node_modules/kit/a.d.ts"), "./b", ALL);
    assert!(ways.is_elsewhere(&packed));
}

#[test]
fn what_says_what_tags_are() {
    let project = Project::new(&[
        ("new.json", r#"{"compilerOptions": {"jsx": "react-jsx"}}"#),
        (
            "test.json",
            r#"{"extends": "./new", "compilerOptions": {"jsx": "react-JSXdev", "jsxImportSource": "tiny"}}"#,
        ),
        ("old.json", r#"{"compilerOptions": {"jsx": "react"}}"#),
        (
            "kept.json",
            r#"{"compilerOptions": {"jsx": "preserve", "jsxImportSource": "tiny"}}"#,
        ),
        ("with.tsx", "import React from \"react-old\";\n<p />;\n"),
        ("without.tsx", "<p />;\n"),
        ("told.tsx", "/** @jsxImportSource ./own */\n<p />;\n"),
    ]);
    let context = project.context();
    let disk = Disk::new(&context);
    let own = Own::new(&disk);
    let configs = Configs::new(&disk, &own, true);
    let texts = Texts::new(&context);
    let ways = Ways::new(&disk, &own, &configs, &texts);
    for (config, file, wanted) in [
        ("new.json", "with.tsx", Some("react/jsx-runtime")),
        ("test.json", "without.tsx", Some("tiny/jsx-dev-runtime")),
        ("old.json", "with.tsx", Some("react-old")),
        ("old.json", "without.tsx", None),
        ("", "with.tsx", Some("react-old")),
        ("kept.json", "with.tsx", Some("tiny/jsx-runtime")),
        ("test.json", "told.tsx", Some("./own/jsx-dev-runtime")),
        ("old.json", "told.tsx", Some("./own/jsx-runtime")),
        ("", "told.tsx", Some("./own/jsx-runtime")),
    ] {
        let [config_path, file_path] = [config, file].map(|name| join(disk.root(), name));
        let config = (!config.is_empty()).then_some(config_path.as_str());
        let import = ways.tags(config, &file_path);
        let wanted = wanted.map(|path| Import::new(&file_path, path, "JSX"));
        assert_eq!(import, wanted, "{config:?} {file}");
    }
}
