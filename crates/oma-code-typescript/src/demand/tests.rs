use std::collections::BTreeMap;
use std::fmt::Write;
use std::iter;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};

use oma_code_core::ProjectPath;

use super::*;
use crate::graph::{is_mixed, scan};
use crate::names::Texts;
use crate::own::Own;
use crate::packages;
use crate::pinned::symbols;
use crate::program::{Compiler, Handle, Level};
use crate::random::Random;
use crate::traps::write;

/// Everything around a small repository.
struct Around<'q> {
    context: &'q Context,
    disk: &'q Disk<'q>,
    configs: &'q Configs<'q>,
    ways: &'q Ways<'q>,
    graph: &'q Graph<'q>,
}

/// Goes through a repository, which is written like those in `traps/`.
fn with(text: &str, check: impl FnOnce(Around, &mut Compiler)) {
    let (project, _) = write(text);
    let context = project.context();
    let disk = Disk::new(&context);
    let own = Own::new(&disk);
    let mut compiler = Compiler::start(&context, &disk).unwrap();
    compiler.know(disk.files());
    let configs = Configs::new(&disk, &own, compiler.is_exact());
    let texts = Texts::new(&context);
    let ways = Ways::new(&disk, &own, &configs, &texts);
    let scanned = scan(&context, None).unwrap();
    let graph = Graph::new(&context, &disk, &own, &configs, scanned);
    ways.add_paths(graph.own_paths());
    ways.add_built(graph.built());
    let around = Around {
        context: &context,
        disk: &disk,
        configs: &configs,
        ways: &ways,
        graph: &graph,
    };
    check(around, &mut compiler);
    drop(compiler);
    context.finish();
}

impl Around<'_> {
    /// The project of a config with some of its files, as a question has it.
    fn project(&self, config: Option<&Rc<str>>, files: BTreeSet<ProjectPath>) -> Project {
        let config = config.cloned();
        let mut others = BTreeSet::new();
        for file in &files {
            let ambient = self.graph.around_in(config.as_deref(), file).unwrap();
            others.extend(ambient.files.iter().cloned());
        }
        let mut project = Project {
            others,
            options: self.ways.options(config.as_deref()),
            packages: packages::speaking(self.disk, self.configs, self.graph, config.as_deref()),
            config,
            files,
            ..Project::default()
        };
        let followed = self.graph.guests(None, &project.files).unwrap();
        project.guests = self.ways.guests(&project, followed);
        project
    }

    /// What each name in these files means in a project with everything that its files import.
    fn whole(
        &self,
        compiler: &mut Compiler,
        mut project: Project,
        asked: &[ProjectPath],
    ) -> Vec<Vec<Meant>> {
        let Project { files, others, .. } = &project;
        project.order = self.graph.arrange(None, files, others, true).unwrap();
        compiler.load(Level::Everything, vec![project]).unwrap();
        let checker = Checker::new(compiler, &compiler.programs()[0]);
        asked.iter().map(|file| meant(checker, file)).collect()
    }

    /// The same with files on demand. Says which came, too. Nothing when only the whole project can answer.
    fn on_demand(
        &self,
        compiler: &mut Compiler,
        mut project: Project,
        asked: &[ProjectPath],
    ) -> Option<(Vec<Vec<Meant>>, Vec<Came>)> {
        let Project { files, others, .. } = &project;
        project.order = self.graph.arrange(None, files, others, false).unwrap();
        let mut demand = Demand::new(self.context, self.disk, self.configs, self.ways, self.graph);
        loop {
            compiler.load(Level::Late, vec![project.clone()]).unwrap();
            let checker = Checker::new(compiler, &compiler.programs()[0]);
            let found: Vec<_> = asked.iter().map(|file| meant(checker, file)).collect();
            let is_open = found.iter().flatten().any(Meant::is_open);
            match demand
                .meet(&mut project, checker, Vec::new(), is_open)
                .unwrap()
            {
                Met::All => return Some((found, demand.came)),
                Met::More => {}
                Met::Never => return None,
            }
        }
    }
}

/// What a name in a file means.
#[derive(Debug, PartialEq, Eq)]
struct Meant {
    name: String,
    end: u32,
    /// Its declarations in the repository, in their order, and those in packages.
    own: Vec<Handle>,
    foreign: Vec<Handle>,
    type_: Option<String>,
}

impl Meant {
    /// Is it the same as in the whole project? There other packages can add to something that is here. The compiler does not
    /// say that this is missing as long as nobody asks for what they add.
    fn is_like(&self, whole: &Self) -> bool {
        let of = |one: &Self| {
            let is_declared = !one.own.is_empty() || !one.foreign.is_empty();
            (one.end, one.own.clone(), is_declared, one.type_.clone())
        };
        of(self) == of(whole) && self.foreign.iter().all(|one| whole.foreign.contains(one))
    }

    /// Does nobody say what it is? The word in `declare global` and a number in a type never have an answer.
    fn is_open(&self) -> bool {
        let is_number = self.name.starts_with(|first: char| first.is_ascii_digit());
        let is_unsaid = match self.type_.as_deref() {
            Some(type_) => matches!(type_, "any" | "unknown"),
            None => self.own.is_empty() && self.foreign.is_empty(),
        };
        is_unsaid && !is_number && self.name != "global"
    }
}

/// What each name in a file means. Nothing when the project has something else in place of the file, like the source of what a
/// build has made.
fn meant(checker: Checker, file: &ProjectPath) -> Vec<Meant> {
    let found = checker.find(|| {
        let file = checker.file(file)?;
        let words = file.tree.root().below().filter(|node| node.is_word());
        let meant = words.map(|word| {
            let symbol = checker.symbol_at(&file, word.end() - 1)?;
            let symbol = match symbol {
                Some(symbol) if symbol.flags.has(symbols::ALIAS) => checker.aliased(&symbol)?,
                symbol => symbol,
            };
            let declared = symbol.map_or(Vec::new(), |symbol| symbol.declarations);
            let is_own = |one: &Handle| checker.path(one.file()).is_some();
            let (own, mut foreign): (Vec<_>, Vec<_>) = declared.into_iter().partition(is_own);
            // A package can come at another place, see `Graph::bring`.
            foreign.sort();
            let type_ = checker.type_at(&file, word)?;
            Ok(Meant {
                name: word.text().into_owned(),
                end: word.end(),
                own,
                foreign,
                type_: type_.map(|type_| checker.written(&type_)).transpose()?,
            })
        });
        meant.collect()
    });
    found.unwrap().unwrap_or_default()
}

/// Asks what every word of a repository means: with files on demand for each file alone and for several together, and in the
/// project with all of its files. Gives back where that is not the same, unless a project with everything that these files
/// import does not know it either. And then the files about which only the whole project can say something.
fn differences(text: &str) -> [Vec<String>; 2] {
    let (mut found, mut wholes) = (Vec::new(), Vec::new());
    with(text, |around, compiler| {
        let projects = around.configs.projects().into_iter();
        let projects: Vec<Option<Rc<str>>> = projects.map(|config| Some(config.into())).collect();
        for config in projects.into_iter().chain(iter::once(None)) {
            let files = around.graph.files().iter();
            let files = files.filter(|file| !is_mixed(file) && around.configs.of(file) == config);
            let files: Vec<_> = files.cloned().collect();
            let project = |files: &[ProjectPath]| {
                around.project(config.as_ref(), files.iter().cloned().collect())
            };
            let whole = around.whole(compiler, project(&files), &files);
            let whole: BTreeMap<_, _> = files.iter().cloned().zip(whole).collect();
            let alone = files.iter().map(|file| vec![file.clone()]);
            let every_second = |from| files.iter().skip(from).step_by(2).cloned().collect();
            let together = (0..2).map(every_second);
            for asked in alone.chain(together.filter(|files: &Vec<_>| files.len() > 1)) {
                let Some((late, _)) = around.on_demand(compiler, project(&asked), &asked) else {
                    let names: Vec<_> = asked.iter().map(ProjectPath::as_str).collect();
                    wholes.push(names.join(", "));
                    continue;
                };
                if asked.iter().map(|file| &whole[file]).eq(&late) {
                    continue;
                }
                let main = around.whole(compiler, project(&asked), &asked);
                for ((file, main), late) in asked.iter().zip(main).zip(late) {
                    for ((whole, main), late) in whole[file].iter().zip(main).zip(late) {
                        if !late.is_like(whole) && !late.is_like(&main) {
                            found.push(format!("{file}: {late:?}, but it is {whole:?}"));
                        }
                    }
                }
            }
        }
    });
    [found, wholes]
}

/// Whoever has only a part of a project sees the same in it as the whole.
#[test]
fn every_word_of_the_traps() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/traps");
    let files = std::fs::read_dir(folder).unwrap();
    let files = files.map(|file| file.unwrap().path());
    let mut files: Vec<_> = files
        .filter(|path| {
            // These have many small repositories in one file, and tests of their own.
            let several = ["definitions.txt", "errors.txt", "ways.txt"];
            !several.iter().any(|name| path.ends_with(name))
        })
        .collect();
    files.sort();
    let [mut found, mut wholes] = each(files.len(), |number| {
        let path = &files[number];
        let name = path.file_name().unwrap().to_str().unwrap();
        let found = differences(&std::fs::read_to_string(path).unwrap());
        found.map(|all| {
            let all = all.into_iter();
            all.map(|one| format!("{name}: {one}")).collect()
        })
    });
    // Every question lets the compiler read scripts. So in the whole project `import "./script"` brings in one that the config
    // leaves out, and what that declares for everyone.
    found.retain(|one| !one.starts_with("everyone.txt: lib/src/main.ts: "));
    assert!(found.is_empty(), "{}", found.join("\n"));
    // There the files refer to each other in a circle.
    wholes.sort();
    let circle = [
        "src/a-coat.ts",
        "src/a-coat.ts, src/uses.ts",
        "src/b-cloak.ts",
        "src/uses.ts",
    ];
    assert_eq!(wholes, circle.map(|files| format!("circle.txt: {files}")));
}

/// Looks at so many repositories, several at a time, and gives back all that somebody finds there.
fn each(count: usize, look: impl Fn(usize) -> [Vec<String>; 2] + Sync) -> [Vec<String>; 2] {
    let next = AtomicUsize::new(0);
    let join = |[mut all, mut also]: [Vec<String>; 2], [found, more]: [Vec<String>; 2]| {
        all.extend(found);
        also.extend(more);
        [all, also]
    };
    std::thread::scope(|scope| {
        let work = || {
            let numbers = iter::repeat_with(|| next.fetch_add(1, Ordering::Relaxed));
            let numbers = numbers.take_while(|number| *number < count);
            numbers.map(&look).fold(Default::default(), join)
        };
        let threads: Vec<_> = (0..4).map(|_| scope.spawn(work)).collect();
        let found = threads.into_iter().map(|one| one.join().unwrap());
        found.fold(Default::default(), join)
    })
}

/// A small repository at random. Its files have types with the same names: they declare them, pass them on, add to those of
/// each other and to those that everyone knows. Packages add to that what nobody else declares.
fn at_random(random: &mut Random) -> String {
    const FILES: usize = 7;
    let one = |random: &mut Random, of: &[&str]| of[random.below(of.len())].to_owned();
    // The compiler follows no import to `f1.tsx` without this option.
    let tags = one(random, &["", "\"jsx\": \"preserve\", "]);
    let mut text = format!(
        "
=== tsconfig.json
{{ \"compilerOptions\": {{ {tags}\"module\": \"esnext\", \"moduleResolution\": \"bundler\", \"lib\": [\"es2022\"], \"types\": [], \"strict\": true }}, \"include\": [\"src\"] }}
"
    );
    let endings = [(); FILES].map(|()| one(random, &["ts", "ts", "ts", "tsx"]));
    let type_ = |random: &mut Random| one(random, &["Cart", "Shop", "Row"]);
    let value = |random: &mut Random| one(random, &["cart", "shop", "row"]);
    let member = |random: &mut Random| one(random, &["a", "b", "c"]);
    let path = |random: &mut Random| format!("./f{}", random.below(FILES));
    let kind = |random: &mut Random| {
        let (name, path, key) = (type_(random), path(random), member(random));
        match random.below(10) {
            0 => "number".to_owned(),
            1 => "string".to_owned(),
            2..5 => name,
            5 => format!("{name}[]"),
            6 => format!("import(\"{path}\").{name}"),
            7 => format!("(typeof import(\"{path}\"))[\"{}\"]", value(random)),
            8 => format!("{name}[\"{key}\"]"),
            _ => format!("Pick<{name}, \"{key}\">"),
        }
    };
    let shape = |random: &mut Random| {
        let (name, key) = (type_(random), member(random));
        format!("interface {name} {{ {key}: {} }}", kind(random))
    };
    // One more form of a function that everyone knows. The first one that fits counts.
    let load = |random: &mut Random, is_script: bool| {
        let one = one(random, &["0", "1", "2", "number"]);
        let form = format!("function load(one: {one}): {}", kind(random));
        match is_script {
            true => format!("declare {form};"),
            false => format!("declare global {{ {form}; }}"),
        }
    };
    for file in 0..FILES {
        let is_script = random.below(5) == 0;
        writeln!(text, "=== src/f{file}.{}", endings[file]).unwrap();
        let (other, refers) = (random.below(FILES), random.below(8) == 0);
        let ending = &endings[other];
        // Nobody refers to a file with tags in a project without them.
        if refers && (ending == "ts" || !tags.is_empty()) {
            writeln!(text, "/// <reference path=\"./f{other}.{ending}\" />").unwrap();
        }
        if !is_script {
            writeln!(text, "export {{}};").unwrap();
        }
        for number in 0..random.below(7) + 1 {
            let (name, value, key) = (type_(random), value(random), member(random));
            let (path, package) = (path(random), random.below(3));
            let line = match (is_script, random.below(if is_script { 7 } else { 30 })) {
                (_, 0) => format!(
                    "const own{file}{number} = {value}.{key}.{};",
                    member(random)
                ),
                (_, 1) => format!("const wide{file}{number} = wide{package}.{key};"),
                (true, 2) => format!("declare const {value}: {};", kind(random)),
                (true, 3) => format!("declare module \"made{package}\" {{ {} }}", shape(random)),
                (_, 4) => load(random, is_script),
                (_, 5) => format!("const got{file}{number} = load({}).{key};", random.below(3)),
                (true, _) => shape(random),
                (_, 2 | 3 | 6) => format!("export {}", shape(random)),
                (_, 19) => format!("export type {name} = {};", kind(random)),
                (_, 20) => format!("export class {name} {{ {key}!: {}; }}", kind(random)),
                (_, 21) => format!("export default class {{ {key}!: {}; }}", kind(random)),
                (_, 22) => format!("import {name} from \"{path}\"; new {name}().{key};"),
                (_, 23) => format!("export * as {value} from \"{path}\";"),
                (_, 24) => format!("import * as {value} from \"{path}\"; {value}.{value}.{key};"),
                (_, 25) => format!(
                    "import \"kit{package}\"; declare module \"kit{package}\" {{ interface Kit{package} {{ {key}: {} }} }}",
                    kind(random)
                ),
                (_, 26) => format!(
                    "export class {name} extends (null! as typeof import(\"{path}\")).{name} {{}} new {name}().{key};"
                ),
                (_, 27) => format!(
                    "declare const at{number}: {name} extends {{ {key}: infer One }} ? One : unknown; at{number}.{};",
                    member(random)
                ),
                (_, 28) => format!(
                    "import {{ Made{package} }} from \"made{package}\"; declare const made{number}: Made{package}; made{number}.first.{key};"
                ),
                (_, 29) => format!(
                    "declare const umd{number}: Umd{package}.Kit{package}; umd{number}.first; Umd{package}.on{package}(\"first\").first;"
                ),
                (_, 7) => format!("export * from \"{path}\";"),
                (_, 8) => format!("export {{ {name} }} from \"{path}\";"),
                (_, 9) => format!("import {{ {name}, {value} }} from \"{path}\";"),
                (_, 10) => format!("import {{ {name} }} from \"made{package}\";"),
                (_, 11) => format!("declare global {{ {} }}", shape(random)),
                (_, 12) => format!("declare global {{ const {value}: {}; }}", kind(random)),
                (_, 13) => format!("declare module \"{path}\" {{ {} }}", shape(random)),
                (_, 14) => format!("export declare const {value}: {};", kind(random)),
                (_, 15) => format!("import \"kit{package}\"; import \"{path}\";"),
                (_, 16 | 17) => {
                    let key = one(random, &["first", "more0", "more1", "more2"]);
                    format!(
                        "import {{ on{package} }} from \"kit{package}\"; on{package}(\"{key}\", (one) => one.first).first;"
                    )
                }
                _ => format!(
                    "import {{ Kit{package} }} from \"kit{package}\"; declare const kit{number}: Kit{package}; kit{number}.more{}.{key};",
                    random.below(3)
                ),
            };
            writeln!(text, "{line}").unwrap();
        }
    }
    for number in 0..3 {
        let (other, again) = (random.below(3), random.below(3));
        let mut lead = String::new();
        if random.below(2) == 0 {
            lead.push_str("/// <reference path=\"./globals.d.ts\" />\n");
        }
        if random.below(4) == 0 {
            writeln!(lead, "/// <reference types=\"kit{other}\" />").unwrap();
        }
        if random.below(2) == 0 {
            writeln!(lead, "export as namespace Umd{number};").unwrap();
        }
        if random.below(2) == 0 {
            writeln!(lead, "import \"kit{other}\";").unwrap();
        }
        let deep = ["import \"./deep\";", "export * from \"./deep\";", ""];
        lead.push_str(&one(random, &deep));
        writeln!(
            text,
            "=== node_modules/kit{number}/index.d.ts
{lead}
export interface Kit{number} {{ first: number }}
export interface Keys{number} {{ first: Kit{number} }}
export declare function on{number}<K extends keyof Keys{number}>(name: K, then?: (one: Keys{number}[K]) => void): Keys{number}[K];
=== node_modules/kit{number}/globals.d.ts
declare module \"made{number}\" {{
  import {{ Kit{other} }} from \"kit{other}\";
  interface Made{number} {{ first: Kit{other} }}
}}
interface Wide{other} {{ d{number}: Umd{again}.Kit{again} }}
=== node_modules/kit{number}/deep.d.ts
import \"kit{again}\";
declare global {{ interface Wide{number} {{ a: string; b: Wide{other}; first: string }} const wide{number}: Wide{number}; }}
declare module \"kit{again}\" {{
  interface Kit{again} {{ more{number}: Wide{number} }}
  interface Keys{again} {{ more{number}: Wide{number} }}
}}"
        )
        .unwrap();
    }
    text
}

/// The same as for the traps, in repositories that nobody has thought of.
#[test]
fn every_word_at_random() {
    let count = std::env::var("OMA_RANDOM").map_or(40, |count| count.parse().unwrap());
    let [found, wholes] = each(count, |number| {
        let mut random = Random(u64::try_from(number).unwrap());
        let text = at_random(&mut random);
        let [found, wholes] = differences(&text);
        let found = match found.is_empty() {
            true => Vec::new(),
            false => vec![format!("{number}: {}\n{text}", found.join("\n"))],
        };
        [found, wholes]
    });
    assert!(
        found.is_empty(),
        "{} of {count}: {}",
        found.len(),
        found.join("\n")
    );
    // Files that refer to each other in a circle are there, but they are few: each repository is asked nine times.
    assert!(wholes.len() < 2 * count, "{} in {count}", wholes.len());
}

/// Another file imports the package, and the one that is asked about needs something that it says for everyone.
#[test]
fn what_only_a_package_says() {
    let everyone = |said: &str| format!("declare global {{ {said} }}\nexport {{}};");
    let list = |said: &str| everyone(&format!("interface Array<T> {{ {said} }}"));
    let used = "import { total } from \"cart\"; total;";
    let events = "declare global { interface Events { first: { size: 1 } } }
        declare function on<K extends keyof Events>(name: K): Events[K];";
    let second = || everyone("interface Events { second: { size: 2 } }");
    let load = |forms: &str, key: u32| {
        format!(
            "declare global {{ interface Load {{ {forms} }} }}
            declare const load: Load; const one = load({key}); one;"
        )
    };
    let more = || everyone("interface Load { (one: 2): 2 }");
    let logo = "import logo from \"./logo.png\"; logo;";
    for (asked, said, comes) in [
        // A name.
        ("total;", everyone("const total: number"), true),
        ("total;", everyone("const count: number"), false),
        (
            "total;",
            "export declare const total: number;".into(),
            false,
        ),
        ("let one: Total;", everyone("type Total = 1"), true),
        (
            "let one: Total;",
            everyone("interface Cart { one: Total }"),
            false,
        ),
        (
            "let one: Total;",
            everyone("interface Cart extends Total {}"),
            false,
        ),
        (
            "let one: Shop.Total;",
            everyone("namespace Shop.Total { type All = 1 }"),
            true,
        ),
        // The name that a module has for everyone.
        (
            "let one: Total.All;",
            "export as namespace Total; export type All = 1;".into(),
            true,
        ),
        (
            "let one: Total.All;",
            "export as namespace Shop; export type All = 1;".into(),
            false,
        ),
        // One that means something else here.
        (
            "interface Total {} Total;",
            everyone("const Total: 1"),
            true,
        ),
        (
            "const Total = 1; let one: Total;",
            everyone("type Total = 1"),
            true,
        ),
        (
            "interface Total {} let one: Total.All;",
            everyone("namespace Total { type All = 1 }"),
            true,
        ),
        (
            "namespace Total { type All = 1 } Total;",
            everyone("const Total: 1"),
            true,
        ),
        // A member.
        ("[1].total;", list("total: T"), true),
        ("[1].total;", list("total?: T"), true),
        ("[1].total;", list("total(): T"), true),
        ("[1].total;", list("\"total\": T"), true),
        // What somebody adds to a type can change what else it has.
        ("[1].total;", list("count: T"), true),
        ("const { total } = [1];", list("total: T"), true),
        ("[1].length;", list("length: T"), false),
        // Only what stands in `declare global` is for everyone.
        (
            "[1].total;",
            "declare module \"./other\" { interface Array<T> { total: T } }\nexport {};".into(),
            false,
        ),
        // A key. Without it the compiler takes all others together, or it says nothing.
        (&format!("{events} on(\"second\").size;"), second(), true),
        (&format!("{events} on(\"first\").size;"), second(), false),
        (
            &format!(
                "{events} type Of<K> = K extends keyof Events ? Events[K] : unknown;
                declare const one: Of<\"second\">; one;"
            ),
            second(),
            true,
        ),
        // One more form of a function. When there is only one, the compiler takes that without a look at the call.
        (&load("(one: 1): 1", 2), more(), false),
        (&load("(one: 1): 1; (two: 3): 3", 2), more(), true),
        (&load("(one: 1): 1; (two: 3): 3", 3), more(), false),
        // A module.
        (
            used,
            "declare module \"cart\" { const total: 1 }".into(),
            true,
        ),
        (
            used,
            "declare module \"car*\" { const total: 1 }".into(),
            true,
        ),
        (
            used,
            "declare module \"card\" { const total: 1 }".into(),
            false,
        ),
        (
            logo,
            "declare module \"*.png\" { const logo: 1; export default logo }".into(),
            true,
        ),
        (
            logo,
            "declare module \"*.svg\" { const logo: 1; export default logo }".into(),
            false,
        ),
        // More in one that is there.
        (
            "import { total } from \"kit\"; total;",
            "import \"kit\"; declare module \"kit\" { const total: 1 }".into(),
            true,
        ),
        // One that counts in the place of the files that are there.
        (
            "type Of<T> = T extends { total: 1 } ? 1 : unknown;
            declare const one: Of<typeof import(\"kit\")>; one;",
            "declare module \"kit\" { const total: 1 }".into(),
            true,
        ),
        // A part of the library.
        ("document;", "/// <reference lib=\"dom\" />".into(), true),
        (
            "document;",
            "/// <reference lib=\"es2015\" />".into(),
            false,
        ),
        ("[1].length;", "/// <reference lib=\"dom\" />".into(), false),
    ] {
        let text = format!(
            "
=== tsconfig.json
{{ \"compilerOptions\": {{ \"moduleResolution\": \"bundler\", \"lib\": [\"es2022\"], \"types\": [] }}, \"files\": [\"a.ts\"] }}
=== a.ts
import \"./b\";
{asked}
=== b.ts
import \"kit\";
=== node_modules/kit/index.d.ts
import \"./deep\";
export {{}};
=== node_modules/kit/deep.d.ts
{said}"
        );
        with(&text, |around, compiler| {
            let config = around.configs.projects().into_iter().next();
            let config = config.map(Rc::from);
            let file = ProjectPath::new("a.ts").unwrap();
            let project = around.project(config.as_ref(), BTreeSet::from([file.clone()]));
            let found = around.on_demand(compiler, project.clone(), std::slice::from_ref(&file));
            let (late, came) = found.unwrap();
            let has_come = came.iter().any(|one| one.full.ends_with("/deep.d.ts"));
            assert_eq!(has_come, comes, "{asked} {said}");
            if comes {
                let whole = around.whole(compiler, project, &[file]);
                assert_eq!(late, whole, "{asked} {said}");
            }
        });
    }
}

/// The compiler puts some messages off, like the one about a member that is not there. Here nothing else says that something is
/// missing: the asked name has a type, and it is the wrong one.
#[test]
fn a_member_that_another_file_needs() {
    let text = "
=== tsconfig.json
{ \"compilerOptions\": { \"moduleResolution\": \"bundler\", \"lib\": [\"es2022\"], \"types\": [] }, \"files\": [\"a.ts\"] }
=== a.ts
import { row } from \"./b\";
row;
=== b.ts
import \"kit\";
declare function read(one: string): { size: 1 };
declare function read(one: number): { size: 2 };
export const row = read([1].total);
=== node_modules/kit/index.d.ts
import \"./deep\";
export {};
=== node_modules/kit/deep.d.ts
declare global { interface Array<T> { total: T } }
export {};";
    with(text, |around, compiler| {
        let config = Some(Rc::from("tsconfig.json"));
        let file = ProjectPath::new("a.ts").unwrap();
        let project = around.project(config.as_ref(), BTreeSet::from([file.clone()]));
        let asked = [file];
        let (late, came) = around.on_demand(compiler, project.clone(), &asked).unwrap();
        assert!(came.iter().any(|one| one.full.ends_with("/deep.d.ts")));
        let types = late[0].iter().map(|one| one.type_.as_deref());
        assert!(types.clone().all(|type_| type_ == Some("{ size: 2; }")));
        assert_eq!(late, around.whole(compiler, project, &asked));
    });
}

/// The `package.json` above a file says how it imports, or its name, or the import itself. That holds as well when the file comes
/// later. A package can have something else for each way.
#[test]
fn how_a_file_that_comes_later_imports() {
    let (module, script) = ("{ \"type\": \"module\" }", "{ \"type\": \"commonjs\" }");
    let usual = "import { total } from \"kit\"; export const row = total;";
    let said = "import type { total } from \"kit\" with { \"resolution-mode\": \"require\" };
        export declare const row: typeof total;";
    let in_type = "export declare const row:
        typeof import(\"kit\", { with: { \"resolution-mode\": \"require\" } }).total;";
    let required = "import kit = require(\"kit\"); export const row = kit.total;";
    let called = "const read = async () => (await import(\"kit\")).total;
        export declare const row: Awaited<ReturnType<typeof read>>;";
    for (says, file, code, count) in [
        (module, "cart.ts", usual, 1),
        (script, "cart.ts", usual, 2),
        ("{}", "cart.ts", usual, 2),
        ("{}", "cart.mts", usual, 1),
        (module, "cart.cts", usual, 2),
        (module, "cart.ts", said, 2),
        (module, "cart.ts", in_type, 2),
        (module, "cart.ts", required, 2),
        (script, "cart.ts", called, 1),
    ] {
        let made = file.replace("ts", "js");
        let text = format!(
            "
=== tsconfig.json
{{ \"compilerOptions\": {{ \"module\": \"nodenext\", \"lib\": [\"es2022\"], \"types\": [] }}, \"files\": [\"a.ts\"] }}
=== package.json
{{ \"type\": \"module\" }}
=== a.ts
import {{ row }} from \"./shop/{made}\";
row;
=== shop/package.json
{says}
=== shop/{file}
{code}
=== node_modules/kit/package.json
{{ \"name\": \"kit\", \"exports\": {{ \".\": {{ \"import\": \"./one.d.mts\", \"require\": \"./two.d.cts\" }} }} }}
=== node_modules/kit/one.d.mts
export declare const total: {{ size: 1 }};
=== node_modules/kit/two.d.cts
export declare const total: {{ size: 2 }};"
        );
        with(&text, |around, compiler| {
            let config = Some(Rc::from("tsconfig.json"));
            let asked = ProjectPath::new("a.ts").unwrap();
            let project = around.project(config.as_ref(), BTreeSet::from([asked.clone()]));
            let asked = [asked];
            let (late, came) = around.on_demand(compiler, project.clone(), &asked).unwrap();
            assert!(!came.is_empty(), "{says} {file} {code}");
            let type_ = format!("{{ size: {count}; }}");
            let mut types = late[0].iter().map(|one| one.type_.as_deref());
            assert!(
                types.all(|one| one == Some(&type_)),
                "{says} {file} {code}: {late:?}"
            );
            assert_eq!(
                late,
                around.whole(compiler, project, &asked),
                "{says} {file} {code}"
            );
        });
    }
}

/// Another version of the compiler can say these things in other words.
#[test]
fn how_the_compiler_says_that_something_is_missing() {
    for words in NO_NAME
        .iter()
        .chain(&NO_MEMBER)
        .chain(&NO_MODULE)
        .chain(&UNFIT)
        .chain([&NO_TAGS])
    {
        let mut all = tsrs_diagnostics::ALL_MESSAGES.iter();
        assert!(all.any(|one| one.text().contains(words)), "{words}");
    }
    let member = "Module '{0}' has no exported member '{1}'.";
    for (text, args, expected) in [
        (
            "Cannot find name '{0}'.",
            ["total", ""],
            Some(Missing::Name("total".into())),
        ),
        (
            "Cannot find module '{0}' or its corresponding type declarations.",
            ["kit", ""],
            Some(Missing::Module("kit".into())),
        ),
        (
            member,
            ["\"kit\"", "total"],
            Some(Missing::Member("total".into())),
        ),
        (
            member,
            ["\".store/kit@1/node_modules/kit\"", "total"],
            Some(Missing::Member("total".into())),
        ),
        (
            "JSX element implicitly has type 'any' because no interface 'JSX.{0}' exists.",
            ["IntrinsicElements", ""],
            Some(Missing::Name("JSX".into())),
        ),
        // No package adds something to a file here.
        (member, ["\"./cart\"", "total"], None),
        (member, ["\"../cart\"", "total"], None),
        (
            "Type '{0}' is not assignable to type '{1}'.",
            ["number", "string"],
            None,
        ),
    ] {
        assert_eq!(
            Missing::of(text, &args.map(str::to_owned)),
            expected,
            "{text}"
        );
    }
}

#[test]
fn what_a_file_declares_for_everyone() {
    for (text, expected) in [
        (
            "interface Cart { type: string } type Row = { name: string }; declare const total: number;",
            &["Cart", "Row", "total"][..],
        ),
        (
            "declare namespace Shop.Parts { interface Cart {} } declare function sum(one: { type: Row }): void;",
            &["Shop", "sum"],
        ),
        (
            "declare const enum Size { Small } declare abstract class Cart {} import Row = Shop.Row;",
            &["Size", "Cart", "Row"],
        ),
        (
            "declare module \"kit\" { interface Cart {} global { interface Row {} } interface Shop {} } declare var one: 1;",
            &["Row", "one"],
        ),
        // In a module.
        ("export interface Cart {} declare const total: 1;", &[]),
        (
            "export {}; declare global { interface Cart { rows: { type: 1 } } var total: 1; } interface Row {}",
            &["Cart", "total"],
        ),
        (
            "export as namespace Shop; export interface Cart {}",
            &["Shop"],
        ),
        (
            "import type { Cart } from \"./cart\"; interface Row {}",
            &[],
        ),
    ] {
        assert_eq!(global_names("a.d.ts", text), expected, "{text}");
    }
}

/// Some options change which files the compiler loads. But one that is there counts, whoever has brought it.
#[test]
fn what_options_say_about_files() {
    for (config, options, path, comes) in [
        ("tsconfig.json", "", "row.ts", Some(true)),
        ("tsconfig.json", "", "row.tsx", Some(false)),
        (
            "tsconfig.json",
            "\"jsx\": \"preserve\"",
            "row.tsx",
            Some(true),
        ),
        (
            "tsconfig.json",
            "\"noResolve\": true",
            "row.ts",
            Some(false),
        ),
        (
            "tsconfig.json",
            "",
            "node_modules/row/index.js",
            Some(false),
        ),
        // This one also reads the JavaScript of packages, unless it is too far away.
        ("jsconfig.json", "", "node_modules/row/index.js", None),
        (
            "jsconfig.json",
            "\"maxNodeModuleJsDepth\": 0",
            "node_modules/row/index.js",
            Some(false),
        ),
    ] {
        let from = path
            .strip_prefix("node_modules/row/")
            .map_or("./row", |_| "row");
        let text = format!(
            "
=== {config}
{{ \"compilerOptions\": {{ \"moduleResolution\": \"bundler\", \"module\": \"esnext\", \"lib\": [\"es2022\"], \"types\": [], {options} }} }}
=== a.ts
import {{ row }} from \"{from}\";
row.total;
=== {path}
export const row = {{ total: 1 }};"
        );
        with(&text, |around, compiler| {
            let config = Some(Rc::from(config));
            let file = ProjectPath::new("a.ts").unwrap();
            let project = around.project(config.as_ref(), BTreeSet::from([file.clone()]));
            let asked = [file.clone()];
            let whole = around.whole(compiler, project.clone(), &asked);
            let is_known = !whole.iter().flatten().any(Meant::is_open);
            assert_eq!(is_known, comes != Some(false), "{path} {options}");
            let found = around.on_demand(compiler, project, &asked);
            assert_eq!(found.is_some(), comes.is_some(), "{path} {options}");
            let Some((late, came)) = found else {
                return;
            };
            assert_eq!(Some(!came.is_empty()), comes, "{path} {options}");
            assert_eq!(late, whole, "{path} {options}");
            if from == "./row" {
                let asked = [file, ProjectPath::new(path).unwrap()];
                let project = around.project(config.as_ref(), asked.iter().cloned().collect());
                let (late, _) = around.on_demand(compiler, project.clone(), &asked).unwrap();
                assert!(
                    !late.iter().flatten().any(Meant::is_open),
                    "{path} {options}"
                );
                assert_eq!(
                    late,
                    around.whole(compiler, project, &asked),
                    "{path} {options}"
                );
            }
        });
    }
}

/// Two files add to one that nobody imports. It belongs to the project all the same.
#[test]
fn a_file_that_nobody_imports() {
    let text = "
=== tsconfig.json
{ \"compilerOptions\": { \"moduleResolution\": \"bundler\", \"lib\": [\"es2022\"], \"types\": [] } }
=== a.ts
export {};
declare module \"./cart\" { interface Row { a: 1 } const one: Row[\"b\"], two: Row[\"c\"]; }
=== b.ts
export {};
declare module \"./cart\" { interface Row { b: 2 } }
=== cart.ts
export interface Row { c: 3 }";
    with(text, |around, compiler| {
        let all = around.graph.files().iter().cloned().collect();
        let config = Some(Rc::from("tsconfig.json"));
        let [asked, cart] = ["a.ts", "cart.ts"].map(|path| ProjectPath::new(path).unwrap());
        let project = around.project(config.as_ref(), BTreeSet::from([asked.clone()]));
        let asked = [asked];
        let (late, came) = around.on_demand(compiler, project, &asked).unwrap();
        let came: Vec<_> = came.iter().map(|one| one.path.as_ref()).collect();
        assert_eq!(came, [Some(&cart)]);
        let whole = around.project(config.as_ref(), all);
        assert_eq!(late, around.whole(compiler, whole, &asked));
    });
}

/// The compiler loads no module only because somebody adds something to it.
#[test]
fn a_module_that_nobody_imports() {
    for (imports, comes) in [("", false), ("import \"kit\";", true)] {
        let text = format!(
            "
=== tsconfig.json
{{ \"compilerOptions\": {{ \"moduleResolution\": \"bundler\", \"lib\": [\"es2022\"], \"types\": [] }} }}
=== a.ts
import \"./b\";
wide.total;
=== b.ts
{imports}
declare module \"kit\" {{ interface Kit {{ total: 1 }} }}
export {{}};
=== node_modules/kit/index.d.ts
import \"./deep\";
export interface Kit {{ count: 1 }}
=== node_modules/kit/deep.d.ts
import {{ Kit }} from \"./index\";
declare global {{ const wide: Kit }}"
        );
        with(&text, |around, compiler| {
            let config = around.configs.projects().into_iter().next();
            let config = config.map(Rc::from);
            let file = ProjectPath::new("a.ts").unwrap();
            let project = around.project(config.as_ref(), BTreeSet::from([file.clone()]));
            let asked = [file];
            let (late, came) = around.on_demand(compiler, project.clone(), &asked).unwrap();
            assert_eq!(!came.is_empty(), comes, "{imports}");
            assert_eq!(late, around.whole(compiler, project, &asked), "{imports}");
        });
    }
}

/// A package can lead to JavaScript that the compiler finds and does not load. Then nobody knows what is there, as in the whole
/// project.
#[test]
fn a_script_behind_a_package() {
    let text = "
=== tsconfig.json
{ \"compilerOptions\": { \"moduleResolution\": \"bundler\", \"lib\": [\"es2022\"], \"types\": [\"kit\"] } }
=== a.ts
wide.total;
=== node_modules/kit/index.d.ts
import { row } from \"./row\";
declare global { const wide: typeof row }
=== node_modules/kit/row.js
export const row = { total: 1 };";
    with(text, |around, compiler| {
        let config = Some(Rc::from("tsconfig.json"));
        let file = ProjectPath::new("a.ts").unwrap();
        let project = around.project(config.as_ref(), BTreeSet::from([file.clone()]));
        let asked = [file];
        let (late, came) = around.on_demand(compiler, project.clone(), &asked).unwrap();
        assert!(late[0].iter().all(Meant::is_open) && came.is_empty());
        assert_eq!(late, around.whole(compiler, project, &asked));
    });
}
