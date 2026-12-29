use std::fmt::Write;
use std::ops::Range;
use std::time::Duration;

use oma_code_core::Limits;
use oma_code_core::testing::{Project as Folder, looks};
use serde_json::json;

use super::*;
use crate::config::object;
use crate::demand::tests::at_random;
use crate::editor::Editor;
use crate::parts;
use crate::random::{Random, Sample};
use crate::testing::sources;

fn answer(context: &Context, texts: &[(&str, Option<&str>)]) -> (Vec<Checked>, Vec<Open>) {
    let ask = |large| parts(looks(texts, |first, next| find(context, first, next, large)).unwrap());
    let found = ask(LARGE);
    // In a large project most files come only when the compiler needs them, and it has to say the same.
    assert_eq!(ask(Large { files: 0, code: 0 }), found);
    found
}

/// The errors in these texts, as `line code`, with a `?` behind those in doubt; and the files that are open.
fn say(project: &Folder, texts: &[(&str, Option<&str>)]) -> (Vec<String>, Vec<String>) {
    let (checked, open) = answer(&project.context(), texts);
    let shown = texts.iter().zip(checked).map(|((path, _), checked)| {
        let Checked::Analysed(found) = checked else {
            return "excluded".to_owned();
        };
        assert!(found.iter().all(|found| found.path.as_str() == *path));
        let found = found
            .iter()
            .filter(|found| found.severity == Severity::Error);
        let found = found.map(|found| {
            let code = found.code.as_deref().unwrap_or_default();
            let doubt = found.doubt.as_ref().map_or("", |_| "?");
            format!("{} {code}{doubt}", found.span.from.line())
        });
        found.collect::<Vec<_>>().join(", ")
    });
    let open = open
        .iter()
        .map(|open| format!("{} {:?}", open.path, open.why));
    (shown.collect(), open.collect())
}

#[test]
fn is_listed_handles_apostrophes_in_paths() {
    let project = Folder::new(&[
        (
            "O'Connor/tsconfig.json",
            r#"{"compilerOptions": {"composite": true}, "include": ["src"]}"#,
        ),
        ("O'Connor/src/cart.ts", "export const total = 1;\n"),
        ("O'Connor/lib/outside.ts", "export const out = 1;\n"),
    ]);
    let context = project.context();
    let disk = Disk::new(&context);
    let own = Own::new(&disk);
    let configs = Configs::new(&disk, &own, true);
    let config = disk.full(&ProjectPath::new("O'Connor/tsconfig.json").unwrap());
    let listed = disk.full(&ProjectPath::new("O'Connor/src/cart.ts").unwrap());
    let unlisted = disk.full(&ProjectPath::new("O'Connor/lib/outside.ts").unwrap());
    let finding = |file: &str| -> Finding {
        let text = format!(
            "File '{file}' is not listed within the file list of project '{config}'. \
             Projects must list all files or use an 'include' pattern."
        );
        Finding::of(NOT_LISTED, text)
    };
    assert_eq!(
        misplaced(&finding(&listed).message.text),
        Some(listed.as_str())
    );
    assert!(is_listed(&configs, Some(&config), &finding(&listed)));
    assert!(!is_listed(&configs, Some(&config), &finding(&unlisted)));
    assert_eq!(misplaced("unrelated message"), None);
}

#[test]
fn what_is_wrong_in_files() {
    let project = Folder::new(&[
        ("tsconfig.json", r#"{"compilerOptions": {"strict": true}}"#),
        ("model.ts", "export const size: number = 1;\n"),
        (
            "good.ts",
            "import { size } from './model';\nexport const x: number = size;\n",
        ),
        (
            "bad.ts",
            "import { size } from './model';\nexport const x: string = size;\nmissing;\n",
        ),
        ("broken.ts", "export function f( {\n"),
    ]);
    let (said, open) = say(
        &project,
        &[
            ("bad.ts", None),
            ("good.ts", None),
            ("gone.ts", None),
            ("broken.ts", None),
        ],
    );
    assert_eq!(said, ["2 2322, 3 2304", "", "", "1 2391, 1 7010, 2 1005"]);
    assert_eq!(open, ["gone.ts Unread"]);
}

/// A file with each text that it had: the first one is on the disk.
#[test]
fn earlier_texts_belong_together() {
    let project = Folder::new(&[
        ("tsconfig.json", r#"{"compilerOptions": {"strict": true}}"#),
        ("cart.ts", "export const total = 1;\n"),
        (
            "shop.ts",
            "import { total } from './cart';\nexport const size: number = total;\n",
        ),
    ]);
    let texts = [
        ("shop.ts", None),
        ("cart.ts", None),
        (
            "shop.ts",
            Some("import { sum } from './cart';\nexport const size: number = sum;\n"),
        ),
        ("cart.ts", Some("export const sum = '1';\n")),
        ("shop.ts", Some("export const size: number = missing;\n")),
    ];
    let (said, open) = say(&project, &texts);
    assert_eq!(said, ["", "", "2 2322", "", "1 2304"]);
    assert_eq!(open, [""; 0]);
}

/// The lines with an error in `user.ts`: with the texts on the disk, and then after each of these changes. A file without a text is not
/// there.
fn lines(project: &Folder, changes: &[&[(&str, Option<&str>)]]) -> Vec<Vec<u32>> {
    let path = |path: &str| ProjectPath::new(path).unwrap();
    let text = |text: &str| Arc::new(SourceText::new(text));
    let look = |texts: &[(&str, Option<&str>)]| Look {
        files: vec![path("user.ts")],
        texts: texts
            .iter()
            .map(|(file, now)| (path(file), now.map(text)))
            .collect(),
        is_compared: true,
    };
    let ask = |large| {
        let (mut changes, mut said) = (changes.iter(), Vec::new());
        let mut next = |found: Found<Vec<Checked>>| {
            let (checked, open) = parts(found);
            assert_eq!(open, []);
            let [Checked::Analysed(found)] = checked.as_slice() else {
                panic!("{checked:?}");
            };
            let lines = found.iter().map(|found| found.span.from.line());
            said.push(lines.collect());
            Ok(changes.next().map(|texts| look(texts)))
        };
        assert!(find(&project.context(), look(&[]), &mut next, large).is_ok());
        said
    };
    let said = ask(LARGE);
    assert_eq!(ask(Large { files: 0, code: 0 }), said);
    said
}

/// Of the two modules, `cart.ts` is new and `price.ts` is gone. The one with the same name in a folder counts in its place.
#[test]
fn files_that_were_not_there() {
    let config = r#"{"compilerOptions": {"strict": true}}"#;
    let user = "import { total } from './cart';\nimport { price } from './price';\n\
                export const a: string = total;\nexport const b: string = price;\n";
    let project = Folder::new(&[
        ("tsconfig.json", config),
        ("cart.ts", "export const total = 1;\n"),
        ("cart/index.ts", "export const total = '';\n"),
        ("price/index.ts", "export const price = '';\n"),
        ("user.ts", user),
    ]);
    let now = [
        ("cart.ts", Some("export const total = 1;\n")),
        ("price.ts", None),
    ];
    let before = [
        ("cart.ts", None),
        ("price.ts", Some("export const price = 1;\n")),
    ];
    let said = lines(&project, &[&before, &now]);
    assert_eq!(said, [[3], [4], [3]]);
}

/// Both say where imports lead, so another file can have an error without any change of its own. Nobody asks where `more.ts` leads, but
/// `total` comes from there. With a depth in today's config nobody knows the way of the compiler, but with the earlier ones somebody does.
#[test]
fn a_package_and_a_config_with_another_text() {
    let user = "import { kit } from 'near';\nexport const near: string = kit;\nexport const sum = total;\n";
    let old_kit = "export declare const kit: string;\ndeclare global { const total: 1 }\n";
    let package = |kit: &str| json!({ "types": format!("{kit}.d.ts") }).to_string();
    let config = |kit: &str, depth: u32| {
        let options = json!({
            "module": "esnext",
            "moduleResolution": "bundler",
            "maxNodeModuleJsDepth": depth,
            "paths": { "near": [format!("./kit/{kit}.d.ts")] },
        });
        json!({ "compilerOptions": options, "files": ["user.ts", "more.ts"] }).to_string()
    };
    let [new_package, old_package] = ["new", "old"].map(package);
    let [new_config, old_config] = ["new", "old"].map(|kit| config(kit, 0));
    for depth in [0, 1] {
        let today = config("new", depth);
        let project = Folder::new(&[
            ("tsconfig.json", &today),
            ("kit/package.json", &new_package),
            ("kit/new.d.ts", "export declare const kit: number;\n"),
            ("kit/old.d.ts", old_kit),
            ("more.ts", "import './kit';\n"),
            ("user.ts", user),
        ]);
        let looks: [&[_]; 3] = [
            &[
                ("kit/package.json", Some(old_package.as_str())),
                ("tsconfig.json", Some(new_config.as_str())),
            ],
            &[
                ("kit/package.json", Some(new_package.as_str())),
                ("tsconfig.json", Some(old_config.as_str())),
            ],
            &[("tsconfig.json", Some(today.as_str()))],
        ];
        let expected = [vec![2, 3], vec![2], vec![], vec![2, 3]];
        assert_eq!(lines(&project, &looks), expected, "{depth}");
    }
}

/// Only another file imports the module, and nothing on the disk adds anything to it.
#[test]
fn what_a_new_text_adds_to_a_module() {
    let shelf = "export interface Shelf { size: 1 }\nexport declare function read(name: keyof Shelf): void;\n";
    let more = "export {};\ndeclare module '.' { interface Shelf { depth: 1 } }\n";
    let user = "import { read } from './shelf';\nread('depth');\n";
    let project = Folder::new(&[
        ("tsconfig.json", "{}"),
        ("shelf.ts", shelf),
        ("index.ts", "export type { Shelf } from './shelf';\n"),
        ("more.ts", "export {};\n"),
        ("user.ts", user),
    ]);
    let other = format!("{user}read('width');\n");
    let texts = [
        ("user.ts", None),
        ("more.ts", None),
        ("more.ts", Some(more)),
        ("user.ts", Some(&other)),
        ("user.ts", Some(user)),
    ];
    let (said, open) = say(&project, &texts);
    assert_eq!(said, ["2 2345", "", "", "3 2345", ""]);
    assert_eq!(open, [""; 0]);
}

/// In the whole project only one package leads to the other, and nobody looks there before somebody adds something to it. When the
/// compiler does not have the module, it says that nobody can find it.
#[test]
fn what_a_module_adds_deep_in_a_package() {
    let project = Folder::new(&[
        ("tsconfig.json", r#"{"include": ["src"]}"#),
        ("node_modules/kit/index.d.ts", "export * from 'inner';\n"),
        ("node_modules/inner/index.d.ts", "export interface Box {}\n"),
        (
            "src/a.ts",
            "export {};\ndeclare module 'inner' { interface Box { size: Gone } }\n",
        ),
        ("src/b.ts", "import 'kit';\n"),
    ]);
    assert_eq!(say(&project, &[("src/a.ts", None)]).0, ["2 2304"]);
}

/// On the disk `a.ts` imports the script with `total`. With a slash at the end it would be a folder.
#[test]
fn a_script_that_a_new_text_does_not_import() {
    let user = "import './names';\nexport const a = total;\n";
    let project = Folder::new(&[
        ("tsconfig.json", r#"{"files": ["a.ts"]}"#),
        ("names.ts", "declare var total: number;\n"),
        ("a.ts", user),
    ]);
    let slash = user.replace("./names", "./names/");
    let texts = [
        ("a.ts", None),
        ("a.ts", Some("export const a = total;\n")),
        ("a.ts", Some(&slash)),
        ("a.ts", Some(user)),
    ];
    let (said, open) = say(&project, &texts);
    assert_eq!(said, ["", "1 2304", "1 2882, 2 2304", ""]);
    assert_eq!(open, [""; 0]);
}

/// Once `passes.ts` made it possible to name what `inner` declares. On the disk nobody can see that any more. In the last look
/// nobody asks about it, and it belongs to another project, but it still has its earlier text.
#[test]
fn what_an_earlier_text_passed_on() {
    let options = r#""declaration": true, "module": "esnext", "moduleResolution": "bundler""#;
    let config = format!(r#"{{"compilerOptions": {{{options}}}, "include": ["src"]}}"#);
    let a = "import { inner } from '../kit';\nimport './leads';\nexport const a = inner();\n";
    let project = Folder::new(&[
        ("tsconfig.json", &config),
        (
            "kit/node_modules/inner/index.d.ts",
            "export interface Inner { one: 1 }\n",
        ),
        (
            "kit/index.ts",
            "import type { Inner } from 'inner';\nexport declare function inner(): Inner;\n",
        ),
        ("lib/tsconfig.json", "{}"),
        ("lib/passes.ts", "export type Other = 1;\n"),
        ("src/leads.ts", "import '../lib/passes';\n"),
        ("src/a.ts", a),
    ]);
    let earlier = "export type { Inner as Other } from '../kit/node_modules/inner';\n";
    let texts = [
        ("src/a.ts", None),
        ("src/a.ts", Some(a)),
        ("lib/passes.ts", Some(earlier)),
        ("src/a.ts", Some(a)),
    ];
    let (said, open) = say(&project, &texts);
    assert_eq!(said, ["3 2883", "", "", ""]);
    assert_eq!(open, [""; 0]);
}

/// The compiler says it only at the first import in the whole project. Which one that is depends on files that nobody
/// asked for, and on new texts.
#[test]
fn a_file_from_outside_is_said_once() {
    let options = r#""composite": true, "outDir": "dist", "resolveJsonModule": true"#;
    let config = format!(r#"{{"compilerOptions": {{{options}}}, "include": ["src"]}}"#);
    let import = "import { cart } from '../lib/cart';\nexport const mine = cart;\n";
    let size = "import size from '../lib/size.json';\nexport const mine = size;\n";
    let project = Folder::new(&[
        ("tsconfig.json", &config),
        ("lib/cart.ts", "import './deep';\nexport const cart = 1;\n"),
        ("lib/deep.ts", "export const deep = 1;\n"),
        ("lib/late.ts", "export const late = 1;\n"),
        ("lib/size.json", "{}"),
        ("src/a.ts", "import './z';\n"),
        ("src/b.ts", import),
        ("src/c.ts", size),
        ("src/z.ts", import),
    ]);
    let ask = |texts: &[_]| say(&project, texts).0;
    assert_eq!(ask(&[("src/b.ts", None)]), [""]);
    let files = ["src/b.ts", "src/c.ts", "src/z.ts"].map(|file| (file, None));
    assert_eq!(ask(&files), ["", "1 6307", "1 6307"]);
    // The language server has another project for this file, but the compiler says it.
    assert_eq!(ask(&[("lib/cart.ts", None)]), ["1 6307"]);
    let texts = [
        ("src/b.ts", None),
        ("src/a.ts", Some(import)),
        ("src/b.ts", Some(size)),
        ("src/c.ts", Some(size)),
        ("src/z.ts", Some(import)),
    ];
    assert_eq!(ask(&texts), ["", "1 6307", "1 6307", "", ""]);
    let late = "const late = import('../lib/late');\nexport {};\n";
    assert_eq!(ask(&[("src/b.ts", Some(late))]), ["1 6307"]);
}

/// The compiler here is a 7, but the project has its own, for which a config means something else.
#[test]
fn a_project_with_an_older_compiler() {
    let config = r#"{"compilerOptions": {"baseUrl": "src"}}"#;
    let text = "import { inner } from 'kit/inner';\n\
        import './style.css';\n\
        import parts = require('parts');\n\
        export const f = (a) => a + shop + inner + parts.one;\n";
    let project = Folder::new(&[
        ("tsconfig.json", config),
        (
            "node_modules/kit/package.json",
            r#"{"exports": {".": "./index.js"}}"#,
        ),
        (
            "node_modules/kit/inner.d.ts",
            "export const inner: number;\n",
        ),
        (
            "node_modules/@types/shop/index.d.ts",
            "declare var shop: number;\n",
        ),
        ("src/parts.ts", "export const one = 1;\n"),
        ("src/a.ts", text),
    ]);
    let ask = || say(&project, &[("src/a.ts", None)]).0.remove(0);
    let as_it_is = "1 2307, 2 2882, 3 1202, 3 2307, 4 7006, 4 2304";
    // Nobody says which one it has.
    assert_eq!(ask(), as_it_is);
    let installed = "node_modules/typescript/package.json";
    project.write(installed, r#"{"version": "7.0.2"}"#);
    assert_eq!(ask(), as_it_is);
    project.write(installed, r#"{"version": "6.0.3"}"#);
    assert_eq!(ask(), "1 2307, 2 2882, 3 1202, 4 7006, 4 2304");
    project.write(installed, r#"{"version": "5.9.3"}"#);
    assert_eq!(ask(), "");
}

/// Some disks find `cart.ts` by `./Cart` and others do not. Neither goes well everywhere.
#[test]
fn a_name_with_another_spelling() {
    let project = Folder::new(&[
        ("tsconfig.json", r#"{"compilerOptions": {"strict": true}}"#),
        ("shop/cart.ts", "export const total = 1;\n"),
        (
            "a.ts",
            "import { total } from './shop/Cart';\nexport const x = total;\n",
        ),
        (
            "b.ts",
            "import { total } from './Shop/cart';\nexport const x = total;\n",
        ),
        (
            "c.ts",
            "import { total } from './shop/cart';\nexport const x = total;\n",
        ),
    ]);
    let is_found = project.root().path().join("shop/Cart.ts").exists();
    let wrong = if is_found { "1 1261" } else { "1 2307" };
    for (file, expected) in [("a.ts", wrong), ("b.ts", wrong), ("c.ts", "")] {
        let (said, open) = say(&project, &[(file, None)]);
        assert_eq!((said, open), (vec![expected.to_owned()], vec![]), "{file}");
    }
}

/// What nobody asked for is not said to be right.
#[test]
fn files_that_nobody_looks_at() {
    let config = r#"{"compilerOptions": {"skipLibCheck": true, "allowJs": true}}"#;
    let project = Folder::new(&[
        ("tsconfig.json", config),
        ("a.d.ts", "export const a: Missing;\n"),
        ("b.d.ts", "export const = 1;\n"),
        ("c.js", "export const c = missing;\n"),
    ]);
    let (said, _) = say(
        &project,
        &[("a.d.ts", None), ("b.d.ts", None), ("c.js", None)],
    );
    // In a script without types a missing name is no error.
    assert_eq!(said, ["excluded", "1 1134, 1 1134", ""]);
}

/// These know nothing of each other, although one config is the nearest for all of them.
#[test]
fn files_that_no_config_contains() {
    let project = Folder::new(&[
        (
            "tsconfig.json",
            r#"{"compilerOptions": {"strict": true}, "include": ["src"]}"#,
        ),
        ("src/globals.ts", "var shop = 1;\n"),
        ("test/setup.ts", "import 'expect';\n"),
        (
            "node_modules/expect/index.d.ts",
            "declare function expect(value: unknown): void;\n",
        ),
        (
            "test/one.ts",
            "const total = shop;\nexpect(total);\nexport const f = (a) => a;\n",
        ),
        (
            "scripts/one.js",
            "const { join } = require('path');\nconst x = 1;\n",
        ),
        ("scripts/two.js", "const x = 2;\n"),
        // Only a script knows what another one brings from elsewhere.
        ("other/tsconfig.json", "{}"),
        ("other/names.js", "var basket = 1;\n"),
        ("scripts/setup.js", "import '../other/names.js';\n"),
        ("scripts/first.ts", "export const a = basket;\n"),
        (
            "scripts/then.js",
            "// @ts-check\nexport const b = basket;\n",
        ),
        ("src/a.ts", "expect(shop);\n"),
    ]);
    let asked = [
        "test/one.ts",
        "scripts/one.js",
        "scripts/two.js",
        "scripts/first.ts",
        "scripts/then.js",
        "src/a.ts",
    ];
    let (said, open) = say(&project, &asked.map(|file| (file, None)));
    assert_eq!(said, ["3 7006?", "", "", "1 2304?", "", "1 2304"]);
    assert_eq!(open, [""; 0]);

    let project = Folder::new(&[
        ("one.ts", "const x = 1;\nexport const y: string = x;\n"),
        ("two.ts", "const x = 2;\nx.length;\n"),
        ("three.js", "const x = 3;\n"),
    ]);
    let (said, _) = say(
        &project,
        &["one.ts", "two.ts", "three.js"].map(|file| (file, None)),
    );
    assert_eq!(said, ["2 2322", "2 2339", ""]);
}

/// The compiler looks at such a file twice, and has to be told both times where the import paths lead.
#[test]
fn a_file_that_no_config_contains_with_an_older_compiler() {
    let project = Folder::new(&[
        (
            "node_modules/typescript/package.json",
            r#"{"version": "5.9.3"}"#,
        ),
        (
            "tsconfig.json",
            r#"{"compilerOptions": {"baseUrl": "src"}, "include": ["src"]}"#,
        ),
        ("src/cart.ts", "export const total = 1;\n"),
        (
            "test/a.ts",
            "import { total } from 'cart';\nexport const size: string = total;\n",
        ),
    ]);
    let (said, open) = say(&project, &[("test/a.ts", None)]);
    assert_eq!((said.join("; "), open.len()), ("2 2322".to_owned(), 0));
}

/// A project with `flow.ts` does not have a `flow.tsx` beside it: nobody there knows its names. What is wrong
/// in it depends on the options of that project all the same.
#[test]
fn files_that_give_way_to_another_one() {
    let project = Folder::new(&[
        (
            "tsconfig.json",
            r#"{"files": [], "references": [{"path": "./app.json"}]}"#,
        ),
        (
            "app.json",
            r#"{"compilerOptions": {"composite": true, "noUnusedLocals": true}, "include": ["src"]}"#,
        ),
        ("src/flow.ts", "export const flow = shop;\n"),
        (
            "src/flow.tsx",
            "var shop = 1;\nfunction flow() {\n  const one = 1;\n}\n",
        ),
        ("src/env.ts", "export const mode = env;\n"),
        ("src/env.d.ts", "declare const env: string;\n"),
    ]);
    let asked = ["src/flow.ts", "src/flow.tsx", "src/env.ts", "src/env.d.ts"];
    let (said, open) = say(&project, &asked.map(|file| (file, None)));
    assert_eq!(said, ["1 2304", "3 6133?", "1 2304", ""]);
    assert_eq!(open, [""; 0]);
}

/// Small projects in which the config of a file lies in all kinds of places. What the answers have to be stands with them.
#[test]
fn errors_by_a_config_anywhere() {
    let options = |more: &str| {
        let same = r#""module": "esnext", "moduleResolution": "bundler", "types": ["node"]"#;
        format!("{{ {same}, {more} }}")
    };
    let http = "import * as http from \"node:http\";\n";
    let types = format!("{http}export declare function serve(port: number): http.Server;");
    let code = format!(
        "{http}import * as fs from \"fs\";\n\
         export function serve(port) {{ return http.createServer().listen(port); }}\n\
         export const last = [1, 2].at(-1).toFixed();\n\
         export const home = process.env.HOME.length;\n\
         export const text = fs.readFileSync(\"a\", \"utf8\").replaceAll(\"a\", \"b\");"
    );
    let texts = [
        ("STRICT", options(r#""strict": true, "target": "es2022""#)),
        ("EASY", options(r#""strict": false, "target": "es2019""#)),
        ("CODE", code),
        ("TYPES", types),
    ];
    let node = "declare module \"node:http\" {\n\
        interface Server { listen(port: number): this; }\n\
        function createServer(): Server;\n\
        }\n\
        declare module \"fs\" { function readFileSync(path: string, encoding: string): string; }\n\
        declare const process: { env: { [name: string]: string | undefined } };";
    let mut wrong = String::new();
    let cases = include_str!("../../traps/settings.txt").split("##### ");
    for case in cases.skip(1) {
        let (head, files) = case.split_once("\n=== ").unwrap();
        let (title, answers) = head.split_once('\n').unwrap();
        let (file, _) = title.split_once(':').unwrap();
        let mut files = files.to_owned();
        for (name, text) in &texts {
            files = files.replace(name, text);
        }
        for line in answers.lines() {
            let (versions, expected) = line.split_once(": ").unwrap();
            for version in ["5.9.3", "7.0.2"] {
                if !versions.contains(&version[..1]) {
                    continue;
                }
                let (project, _) = crate::traps::write(&format!(
                    "=== node_modules/typescript/package.json\n{{ \"version\": \"{version}\" }}\n\
                     === node_modules/@types/node/index.d.ts\n{node}\n=== {files}"
                ));
                let (mut said, open) = say(&project, &[(file, None)]);
                said.retain(|said| !said.is_empty());
                said.extend(open);
                if said.is_empty() {
                    said.push("nothing".to_owned());
                }
                let said = said.join(", ");
                if said != expected {
                    writeln!(wrong, "{title}\n    {version}: {said}").unwrap();
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong}");
}

/// Several configs have the same file, and only some of them say that `a` needs a type.
#[test]
fn which_one_of_several_configs_counts() {
    let config = |strict: bool, more: &str| {
        format!(r#"{{ "compilerOptions": {{ "strict": {strict} }}{more} }}"#)
    };
    let (easy, strict) = (config(false, ""), config(true, ""));
    let src = r#", "include": ["src"]"#;
    let (easy_src, strict_src) = (config(false, src), config(true, src));
    let listing = config(true, r#", "include": ["../lib"]"#);
    let import = "import { cart } from '../lib/cart';\ncart(1);\n";
    let ask = |files: &[(&str, &str)]| {
        let own = [
            ("lib/cart.ts", "export const cart = (a) => a;\n"),
            ("test/tsconfig.json", easy.as_str()),
            ("test/a.ts", import),
        ];
        let project = Folder::new(&[&own, files].concat());
        let (said, open) = say(&project, &[("lib/cart.ts", None)]);
        assert_eq!(open, [""; 0], "{files:?}");
        said.concat()
    };
    assert_eq!(ask(&[]), "");
    // One that lists it counts more than one that imports it.
    assert_eq!(ask(&[("build/tsconfig.json", &listing)]), "1 7006");
    // Before all others comes one above it, but only when it has the file.
    let above = ("tsconfig.json", strict_src.as_str());
    let nearest = ("lib/tsconfig.json", easy_src.as_str());
    let user = ("src/a.ts", import);
    assert_eq!(ask(&[above, user]), "1 7006");
    assert_eq!(ask(&[above, user, nearest]), "1 7006");
    assert_eq!(ask(&[above, ("src/a.ts", "")]), "");
    let referring = r#"{ "files": [], "references": [{ "path": "./app.json" }] }"#;
    let referred = [("tsconfig.json", referring), ("app.json", above.1), user];
    assert_eq!(ask(&referred), "1 7006");
    // Nobody knows which one of these counts.
    let bench = |config| [("bench/tsconfig.json", config), ("bench/a.ts", import)];
    assert_eq!(ask(&bench(&strict)), "1 7006?");
    assert_eq!(ask(&bench(&easy)), "");
}

/// One project looks at the declarations of its packages and the other one does not. Nobody says that they are right.
#[test]
fn declarations_that_only_some_projects_look_at() {
    let import = "import { cart } from '../types/cart';\ncart;\n";
    let ask = |skips: [bool; 2]| {
        let [test, bench] =
            skips.map(|skips| format!(r#"{{"compilerOptions": {{"skipLibCheck": {skips}}}}}"#));
        let project = Folder::new(&[
            ("types/cart.d.ts", "export const cart: Missing;\n"),
            ("test/tsconfig.json", &test),
            ("test/a.ts", import),
            ("bench/tsconfig.json", &bench),
            ("bench/a.ts", import),
        ]);
        say(&project, &[("types/cart.d.ts", None)]).0.concat()
    };
    assert_eq!(ask([false, false]), "1 2304");
    assert_eq!(ask([true, false]), "1 2304");
    assert_eq!(ask([true, true]), "excluded");
}

/// Nobody knows with which settings somebody looks at these. So only that is wrong what is wrong with any.
#[test]
fn a_file_that_nobody_has() {
    let text = "export const total: string = 1;\n\
        total.gone;\n\
        export const f = (a) => a;\n\
        export const first: number = [1].at(-1);\n\
        basket;\n\
        import { one } from './gone';\n\
        import logo from './logo.svg';\n\
        import kit from 'kit';\n\
        function mark(target: object, name: string) {}\n\
        export class Cart { @mark size = 1; }\n\
        export const tag = <div />;\n";
    let checked = "// @ts-check\nexport const c = (a) => a.b.c;\nc(1, 2);\n";
    let project = Folder::new(&[
        ("a.tsx", text),
        ("b.ts", "export const = 1;\nconst name = 1;\n"),
        ("c.js", checked),
        ("logo.svg", ""),
    ]);
    let ask = |file: &str| {
        let (said, open) = say(&project, &[(file, None)]);
        assert_eq!(open, [""; 0], "{file}");
        said.concat()
    };
    let expected = "1 2322, 2 2339, 3 7006?, 4 2322?, 5 2304?, 6 2307, 7 2307?, 8 2307?, 10 1240?, 11 2875?, 11 7026?";
    assert_eq!(ask("a.tsx"), expected);
    assert_eq!(ask("b.ts"), "1 1134, 1 1134");
    assert_eq!(ask("c.js"), "2 7006?, 3 2554");
    // One that is not on the disk yet.
    let new = say(
        &project,
        &[("new.ts", Some("export const f = (a) => a.b;\nf();\n"))],
    );
    assert_eq!(new, (vec!["1 7006?, 2 2554".to_owned()], vec![]));
    // The editor of an older version is not so strict.
    let installed = "node_modules/typescript/package.json";
    project.write(installed, r#"{"version": "5.9.3"}"#);
    assert!(!ask("a.tsx").contains("7006"));
}

#[test]
fn the_outermost_package_in_each_scope() {
    let file = "/repo/apps/shop/src/cart.ts";
    let asks = |at: &str| matches!(at, "/repo" | "/repo/apps/shop" | "/repo/apps/shop/src");
    for (root, manifest) in [
        ("/repo", "package.json"),
        ("/repo/apps", "shop/package.json"),
        ("/repo/apps/shop", "package.json"),
    ] {
        let open = missing_packages(root, file, false, asks).unwrap();
        assert_eq!(open.path.as_str(), manifest);
        assert_eq!(open.why, Why::Missing);
    }
}

#[test]
fn a_dependency_outside_the_project_does_not_count() {
    let file = "C:/repo/shop/cart.ts";
    let asks = |at: &str| {
        assert_eq!(at, "C:/repo/shop");
        false
    };
    assert!(missing_packages("C:/repo/shop", file, false, asks).is_none());
}

#[test]
fn installed_packages_need_no_warning() {
    let file = "/repo/shop/src/cart.ts";
    assert!(missing_packages("/repo/shop", file, true, |_| true).is_none());
}

#[test]
fn what_nobody_can_know() {
    let import = "import { kit } from 'kit';\nkit();\n";
    let project = Folder::new(&[
        ("package.json", r#"{"dependencies": {"kit": "1"}}"#),
        ("tsconfig.json", r#"{"extends": "./gone.json"}"#),
        ("a.ts", import),
        ("other/tsconfig.json", "{"),
        ("other/b.ts", "export const b: string = 1;\n"),
    ]);
    let (said, open) = say(&project, &[("a.ts", None), ("other/b.ts", None)]);
    assert_eq!(said, ["1 2307", "1 2322"]);
    assert_eq!(
        open,
        [
            "tsconfig.json Missing",
            "package.json Missing",
            "other/tsconfig.json Syntax"
        ]
    );

    // The config of its tests is the only one that has this file, and nobody can read that one, either.
    let config = r#"{"extends": "./gone.json", "files": ["../cart.ts"]}"#;
    let project = Folder::new(&[
        ("test/tsconfig.json", config),
        ("cart.ts", "export const cart = (a) => a;\n"),
    ]);
    let (said, open) = say(&project, &[("cart.ts", None)]);
    assert_eq!(said, ["1 7006"]);
    assert_eq!(open, ["test/tsconfig.json Missing"]);
}

/// Everything that the compiler gets for a question stays in the conversation.
#[test]
fn nothing_is_written_into_the_project() {
    let options = r#""strict": true, "incremental": true, "composite": true, "outDir": "dist""#;
    let config =
        format!(r#"{{"compilerOptions": {{{options}, "tsBuildInfoFile": "build/info"}}}}"#);
    let project = Folder::new(&[
        ("tsconfig.json", config.as_str()),
        ("a.ts", "export const a = 1;\n"),
    ]);
    let (said, open) = say(
        &project,
        &[
            ("a.ts", None),
            ("a.ts", Some("export const a: string = 1;")),
        ],
    );
    assert_eq!((said.join("; "), open.len()), ("; 1 2322".to_owned(), 0));
    let names = std::fs::read_dir(project.root().path()).unwrap();
    let mut names: Vec<_> = names.map(|one| one.unwrap().file_name()).collect();
    names.sort();
    assert_eq!(names, ["a.ts", "tsconfig.json"]);
}

/// Everything that is wrong in the files of small repositories. Behind `error:` stands each code that a line has, with a `?`
/// when it comes only from a guess of the settings.
/// The judge is the language server of the compiler, which loads the whole project. Only for [`NOT_LISTED`] it is the mark:
/// the server says that at the import to which it comes first, and this depends on the order in which files were opened.
/// The command line always says it at the same one.
#[test]
fn errors_in_a_repository() {
    let cases: Vec<_> = include_str!("../../traps/errors.txt")
        .split("##### ")
        .skip(1)
        .collect();
    let wrong: String = std::thread::scope(|scope| {
        let parts = cases
            .chunks(cases.len().div_ceil(4))
            .map(|cases| scope.spawn(|| cases.iter().map(|case| check(case)).collect::<String>()));
        let parts: Vec<_> = parts.collect();
        parts.into_iter().map(|part| part.join().unwrap()).collect()
    });
    assert!(wrong.is_empty(), "{wrong}");
}

/// A line of a file, and the code of what is wrong there.
type Error = (String, u32, String);

fn check(case: &str) -> String {
    let (title, text) = case.split_once('\n').unwrap();
    let (project, _) = crate::traps::write(text);
    let context = project.context();
    let files = sources(&context);
    let (mut marked, mut in_doubt) = (BTreeSet::<Error>::new(), BTreeSet::<Error>::new());
    for file in &files {
        let text = context.read(file).unwrap();
        for (number, line) in (1..).zip(text.as_str().lines()) {
            let codes = line
                .split_whitespace()
                .filter_map(|word| word.strip_prefix("error:"));
            for code in codes {
                let error = (file.to_string(), number, code.replace('?', ""));
                if code.ends_with('?') {
                    in_doubt.insert(error.clone());
                }
                marked.insert(error);
            }
        }
    }
    let mut out = String::new();
    let not_listed = NOT_LISTED.to_string();
    let is_not_listed = |one: &Diagnostic| one.code.as_ref() == Some(&not_listed);
    let (outside, marked): (BTreeSet<Error>, BTreeSet<Error>) = marked
        .into_iter()
        .partition(|(.., code)| *code == not_listed);
    let errors = |all: &[Diagnostic]| {
        let all = all.iter().filter(|one| one.severity == Severity::Error);
        let all = all.map(|one| {
            let code = one.code.clone().unwrap_or_default();
            (one.path.to_string(), one.span.from.line(), code)
        });
        all.collect::<BTreeSet<Error>>()
    };

    let mut editor = Editor::start(&context);
    let mut truth = Vec::new();
    for file in &files {
        editor.open(file);
        let mut said = judge(&mut editor, file, &context.read(file).unwrap());
        said.retain(|one| !is_not_listed(one));
        said.sort_by(by_place);
        truth.push(said);
    }
    // The engine has to wait for its memory.
    drop(editor);
    context.finish();
    let judged = errors(&truth.concat());
    if judged != marked {
        writeln!(
            out,
            "{title}: the server says {judged:?}, and marked is {marked:?}"
        )
        .unwrap();
    }

    // All files at once, and each by itself.
    let mut questions = vec![files.clone()];
    questions.extend(files.iter().map(|file| vec![file.clone()]));
    for asked in questions {
        let texts: Vec<_> = asked.iter().map(|path| (path.as_str(), None)).collect();
        let context = project.context();
        let (checked, open) = answer(&context, &texts);
        for (file, checked) in asked.iter().zip(checked) {
            let mut mine = match checked {
                Checked::Analysed(found) => found,
                Checked::Excluded => vec![],
            };
            let has_doubt = |one: &mut Diagnostic| one.doubt.take().is_some();
            let doubted: Vec<_> = mine
                .iter_mut()
                .filter_map(|one| has_doubt(one).then(|| one.clone()))
                .collect();
            let theirs = in_doubt.iter().filter(|(path, ..)| path == file.as_str());
            if !errors(&doubted).iter().eq(theirs) {
                writeln!(
                    out,
                    "{title}, {} files, {file}: in doubt {doubted:?}",
                    asked.len()
                )
                .unwrap();
            }
            let (mine_outside, mine): (Vec<_>, Vec<_>) =
                mine.into_iter().partition(|one| is_not_listed(one));
            let theirs = outside.iter().filter(|(path, ..)| path == file.as_str());
            if !errors(&mine_outside).iter().eq(theirs) {
                writeln!(
                    out,
                    "{title}, {} files, {file}: {mine_outside:?}",
                    asked.len()
                )
                .unwrap();
            }
            let at = files.iter().position(|one| one == file).unwrap();
            for (who, one) in differences(&mine, &truth[at]) {
                writeln!(out, "{title}, {} files, {file}: {who} {one:?}", asked.len()).unwrap();
            }
        }
        for gap in open {
            writeln!(out, "{title}: open, {} {}", gap.path, gap.message).unwrap();
        }
        context.finish();
    }
    out
}

/// What the server says about a file that is open. Of some messages the engine shows only the first line.
fn judge(editor: &mut Editor, path: &ProjectPath, text: &SourceText) -> Vec<Diagnostic> {
    let mut said = editor.diagnostics(path, text);
    for one in &mut said {
        let code = one.code.as_ref().and_then(|code| code.parse().ok());
        if code.is_some_and(|code| EXPLAINED.contains(&code)) {
            let end = one.message.find('\n').unwrap_or(one.message.len());
            one.message.truncate(end);
        }
    }
    said
}

/// What only one of both says.
fn differences<'d>(
    mine: &'d [Diagnostic],
    theirs: &'d [Diagnostic],
) -> Vec<(&'static str, &'d Diagnostic)> {
    let more = mine.iter().filter(|one| !theirs.contains(one));
    let less = theirs.iter().filter(|one| !mine.contains(one));
    let more = more.map(|one| ("only the engine", one));
    more.chain(less.map(|one| ("only the server", one)))
        .collect()
}

/// The errors of random files of a real repository, and of random edits of them, see `random.rs`.
#[test]
#[ignore = "needs a repository in OMA_COMPARE"]
fn random_errors() {
    let mut sample = Sample::read();
    let (root, count) = (sample.root.clone(), sample.count);
    let folder = Folder::new(&[]);
    let context = folder.context_in(root.clone());
    let mut files = sources(&context);
    let older = {
        let disk = Disk::new(&context);
        let own = Own::new(&disk);
        let configs = Configs::new(&disk, &own, true);
        files.retain(|file| configs.covers(file));
        configs_of_older(&disk, &configs)
    };
    let texts = (0..count).map(|number| {
        let path = files[sample.below(files.len())].clone();
        let is_edited = number % 2 == 1;
        let text = is_edited.then(|| edited(&mut sample, context.read(&path).unwrap().as_str()));
        (path, text)
    });
    let texts: Vec<_> = texts.collect();
    let answers: Vec<_> = std::thread::scope(|scope| {
        let parts = texts.chunks(count.div_ceil(4)).map(|texts| {
            let ask = |(path, text): &(ProjectPath, Option<String>)| {
                let context = folder.context_in(root.clone());
                let said = answer(&context, &[(path.as_str(), text.as_deref())]);
                context.finish();
                said
            };
            scope.spawn(move || texts.iter().map(ask).collect::<Vec<_>>())
        });
        let parts: Vec<_> = parts.collect();
        parts
            .into_iter()
            .flat_map(|part| part.join().unwrap())
            .collect()
    });

    // One conversation about all texts takes longer than a question may.
    let context = folder.context_in(root);
    context.set_limits(Limits {
        memory_mb: 8000,
        time: Duration::from_secs(3600),
    });
    let mut editor = Editor::start(&context);
    for (config, text) in &older {
        editor.show(config, text);
    }
    let (mut all, mut open, mut wrong) = (0, String::new(), String::new());
    for ((path, text), (checked, gaps)) in texts.iter().zip(answers) {
        let source = match text {
            Some(text) => Arc::new(SourceText::new(text.as_str())),
            None => context.read(path).unwrap(),
        };
        editor.show(path, source.as_str());
        let theirs = judge(&mut editor, path, &source);
        editor.close(path);
        let mine = match &checked[0] {
            Checked::Analysed(found) => found.as_slice(),
            Checked::Excluded => &[],
        };
        all += theirs.len();
        let kind = if text.is_some() { "edited" } else { "as it is" };
        // An answer may say that it is not complete, but not what the compiler does not.
        for gap in gaps {
            writeln!(open, "{path} ({kind}): {}", gap.message).unwrap();
        }
        for (who, one) in differences(mine, &theirs) {
            let Diagnostic {
                span,
                severity,
                code,
                message,
                ..
            } = one;
            let code = code.as_deref().unwrap_or_default();
            let at = span.from;
            writeln!(
                wrong,
                "{path}:{}:{} ({kind}): {who} {severity:?} {code} {message}",
                at.line(),
                at.column()
            )
            .unwrap();
        }
    }
    println!("{count} texts, {all} messages\nThe engine does not call these complete:\n{open}");
    assert!(wrong.is_empty(), "{wrong}");
}

/// The configs of projects with an older TypeScript, with everything that this version takes for what they
/// leave out: the server takes what is usual since version 7.
fn configs_of_older(disk: &Disk, configs: &Configs) -> Vec<(ProjectPath, String)> {
    let texts = configs.projects().into_iter().filter_map(|config| {
        let version = defaults::version(disk, &config)?;
        let more = defaults::older(version, &configs.read(&config));
        let mut all = object(disk.text(&config).ok()?.as_str()).ok()?;
        let options = all.entry("compilerOptions").or_insert(json!({}));
        options.as_object_mut()?.extend(more);
        Some((disk.inside(&config)?, Value::Object(all).to_string()))
    });
    texts.collect()
}

/// A text after some careless edits.
fn edited(sample: &mut Sample, text: &str) -> String {
    let mut text = text.to_owned();
    for _ in 0..=sample.below(3) {
        let words = words(&text);
        if words.is_empty() {
            text += "missing;\n";
            continue;
        }
        let word = words[sample.below(words.len())].clone();
        let other = text[words[sample.below(words.len())].clone()].to_owned();
        match sample.below(4) {
            0 => text.replace_range(word, ""),
            1 => text.replace_range(word, &other),
            2 => text.insert_str(word.end, "Other"),
            _ => {
                let start = text[..word.start].rfind('\n').map_or(0, |at| at + 1);
                let end = text[word.end..]
                    .find('\n')
                    .map_or(text.len(), |at| word.end + at + 1);
                text.replace_range(start..end, "");
            }
        }
    }
    text
}

fn words(text: &str) -> Vec<Range<usize>> {
    let is_part = |one: char| one.is_alphanumeric() || one == '_' || one == '$';
    let mut words = Vec::new();
    let mut start = None;
    for (at, one) in text.char_indices().chain([(text.len(), ' ')]) {
        match (start, is_part(one)) {
            (None, true) => start = Some(at),
            (Some(from), false) => {
                words.push(from..at);
                start = None;
            }
            _ => {}
        }
    }
    words
}

/// A repository large enough that the first look takes only declarations.
fn repository(files: &[(&str, &str)]) -> Folder {
    let project = Folder::new(files);
    for number in 0..LARGE.files {
        project.write(&format!("other/{number}.txt"), "");
    }
    oma_code_core::testing::git(&project, "", "init -q");
    oma_code_core::testing::git(&project, "", "add .");
    project
}

#[test]
fn declarations_along_the_way_to_a_module() {
    let project = repository(&[
        ("tsconfig.json", r#"{"compilerOptions":{"strict":true}}"#),
        (".gitignore", "generated.d.ts\n"),
        ("types/cart.d.ts", "declare const count: number;"),
        (
            "types/kit.d.ts",
            "declare module 'kit' { export const n: number; }",
        ),
        ("types/gone.d.ts", "declare const count: string;"),
        (
            "app/src/user.ts",
            "import { n } from 'kit'; import { m } from './model'; export const a: number = n + m + count + local + generated;",
        ),
        ("app/src/model.ts", "export const m = 1;"),
        ("app/other.ts", "export {};"),
    ]);
    std::fs::remove_file(project.root().path().join("types/gone.d.ts")).unwrap();
    project.write(
        "app/tsconfig.json",
        r#"{"include":["src","*.d.ts","../types"]}"#,
    );
    project.write("app/local.d.ts", "declare const local: number;");
    project.write("app/generated.d.ts", "declare const generated: number;");
    let context = project.context();
    let texts = [("app/src/user.ts", None)];
    let found = answer(&context, &texts);
    assert!(!context.is_listed());
    assert_eq!(found, (vec![Checked::Analysed(vec![])], vec![]));
    let full = project.context();
    let _ = full.files().unwrap();
    assert_eq!(found, answer(&full, &texts));
}

#[test]
fn declarations_in_scripts_and_in_other_modules() {
    let project = repository(&[
        (
            "tsconfig.json",
            r#"{"compilerOptions":{"strict":true,"isolatedModules":true,"moduleDetection":"legacy"}}"#,
        ),
        ("src/user.ts", "export const a: number = count + local;"),
        (
            "src/other.ts",
            "export {}; declare global { const count: number; }",
        ),
        ("src/script.ts", "const local = 1;"),
        ("src/broken.ts", "const local = 2;"),
        (
            "lib/tsconfig.json",
            r#"{"compilerOptions":{"moduleDetection":"force","isolatedModules":true}}"#,
        ),
        ("lib/model.ts", "export interface Model { n: number }"),
        (
            "lib/more.ts",
            "export {}; declare module './model' { interface Model { size: string } }",
        ),
        (
            "lib/user.ts",
            "import { Model } from './model'; export const key: keyof Model = 'size';",
        ),
        ("lib/script.ts", "const local = 1;"),
        ("lib/other.ts", "export const a = local;"),
        ("lib/generated.ts", "export const b = generated;"),
        (".gitignore", "lib/out/\n"),
        ("app/tsconfig.json", r#"{"include":["src","../types/*"]}"#),
        (
            "app/src/user.ts",
            "export const a: number = shared + added + other;",
        ),
        ("types/shared.ts", "const shared = 1;"),
        ("app/other.ts", "const other = 1;"),
    ]);
    project.write("lib/out/types.d.ts", "declare const generated: number;");
    // Nobody has told Git about it yet.
    project.write("types/added.ts", "const added = 1;");
    for (path, errors) in [
        ("app/src/user.ts", "1 2304"),
        ("lib/generated.ts", ""),
        ("src/user.ts", ""),
        ("src/broken.ts", "1 2451"),
        ("lib/user.ts", ""),
        ("lib/other.ts", "1 2304"),
    ] {
        let texts = [(path, None)];
        let full = project.context();
        let _ = full.files().unwrap();
        let context = project.context();
        assert_eq!(answer(&context, &texts), answer(&full, &texts), "{path}");
        // Where a config names only some folders, nobody looks into all of them.
        assert_eq!(context.is_listed(), path.starts_with("src/"), "{path}");
        assert_eq!(say(&project, &texts).0, [errors], "{path}");
    }
}

/// Only the second look finds out what `shop.ts` declares for everyone. With that the project can be too large to load all of it
/// at once, although it was not at the first look.
#[test]
fn a_project_that_grows_from_look_to_look() {
    let project = Folder::new(&[
        ("tsconfig.json", r#"{"compilerOptions": {"strict": true}}"#),
        (
            "a.ts",
            "import { b } from './b';\nexport const a: Shop = b;\n",
        ),
        ("b.ts", "export const b = { name: 1 };\n"),
        ("shop.ts", "interface Shop { name: string }\n"),
    ]);
    oma_code_core::testing::git(&project, "", "init -q");
    oma_code_core::testing::git(&project, "", "add .");
    for code in [0, 1, 2, 3] {
        let large = Large { files: 0, code };
        let ask = |first, next: &mut Next| find(&project.context(), first, next, large);
        let (checked, open) = parts(looks(&[("a.ts", None)], ask).unwrap());
        let [Checked::Analysed(found)] = &checked[..] else {
            panic!("{checked:?}");
        };
        let codes: Vec<_> = found.iter().flat_map(|one| one.code.as_deref()).collect();
        assert_eq!((codes, open.len()), (vec!["2322"], 0), "{code}");
    }
}

/// So it is loaded at once up to a larger size.
#[test]
fn several_files_need_more_of_a_project() {
    let limits = [1, 2, 3, 40].map(|asked| LARGE.code_for(asked));
    assert_eq!(limits, [400, 800, 1_200, 1_200]);
}

/// The checker asks by its path for each module that this one passes on.
#[test]
fn a_module_that_passes_on_many_others() {
    let all = (0..40).map(|number| format!("export * from './{number}';\n"));
    let project = Folder::new(&[
        ("tsconfig.json", r#"{"compilerOptions": {"strict": true}}"#),
        (
            "a.ts",
            "import { price } from './all';\nexport const a: string = price;\n",
        ),
        ("all.ts", &all.collect::<String>()),
        ("39.ts", "export const price = 1;\n"),
    ]);
    assert_eq!(say(&project, &[("a.ts", None)]).0, ["2 2322"]);
}

/// In a large project most files come only when the compiler needs them, and it has to say the same, see [`answer`]. All files
/// at once, and each by itself.
#[test]
fn the_same_errors_with_files_on_demand() {
    let traps = include_str!("../../traps/errors.txt").split("##### ");
    let traps = traps.skip(1).map(str::to_owned);
    let random = (0..20).map(|number| at_random(&mut Random(number)));
    let texts: Vec<_> = traps.chain(random).collect();
    std::thread::scope(|scope| {
        for texts in texts.chunks(texts.len().div_ceil(4)) {
            scope.spawn(move || {
                for text in texts {
                    let (project, _) = crate::traps::write(text);
                    let files = sources(&project.context());
                    let all: Vec<_> = files.iter().map(|file| (file.as_str(), None)).collect();
                    answer(&project.context(), &all);
                    for one in &all {
                        answer(&project.context(), &[*one]);
                    }
                }
            });
        }
    });
}
