//! The walk calls an answer certain only when the complete compiler gives the same one. So for each name in
//! the traps only the files are loaded that the walk asks for.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::time::Duration;

use oma_code_core::testing::Project as Folder;
use oma_code_core::{Context, Limits, ProjectPath};

use super::*;
use crate::complete::Complete;
use crate::config::Configs;
use crate::disk::Disk;
use crate::graph::{Graph, scan};
use crate::names::Texts;
use crate::own::Own;
use crate::pinned::{Kind, Part, symbols, types};
use crate::program::{Compiler, File, Level, Project, Reply};
use crate::random::Sample;
use crate::role::{Role, is_pattern};
use crate::testing::sources;
use crate::traps::write;
use crate::ways::Followed;

/// Where the compiler says that a name is declared, in few words.
#[derive(Debug, Default, Clone, PartialEq)]
struct Meaning {
    /// All of the library is one.
    declarations: BTreeSet<String>,
    /// It is different in the parts of a union.
    is_mixed: bool,
    /// The name is a key, and the compiler knows no other declaration of it.
    is_itself: bool,
    /// Something of it stands in the small library.
    is_small: bool,
    /// The object has to fit more than one thing here, and only the whole project says which ones.
    has_more: bool,
}

fn meaning(checker: Checker, name: &Handle) -> Reply<Meaning> {
    let file = checker.file_by(name.file())?;
    let node = file.node(name);
    let role = Role::of(node);
    let of = match role {
        Role::Key(object) if !is_pattern(object) => checker.expected_at(&file, object)?,
        Role::Attribute(attributes) => checker.expected_at(&file, attributes)?,
        Role::Taken(pattern) => checker.type_at(&file, pattern)?,
        Role::Property(left) => checker.type_at(&file, left)?,
        _ => None,
    };
    let mut ways = Vec::new();
    let mut queue: Vec<_> = of.into_iter().collect();
    while let Some(part) = queue.pop() {
        if part.flags.has(types::UNION) {
            queue.extend(checker.parts(&part)?);
        } else if !part.flags.has(types::ANY)
            && let Some(property) = checker.property(&part, &node.text())?
        {
            let declarations: BTreeSet<_> = property.declarations.into_iter().collect();
            if !declarations.is_empty() && !ways.contains(&declarations) {
                ways.push(declarations);
            }
        }
    }
    let has_more = match role {
        Role::Key(object) if !checker.has_everything() => checker.has_more_around(&file, object)?,
        _ => false,
    };
    let mut out = Meaning {
        is_mixed: ways.len() > 1,
        has_more,
        ..Meaning::default()
    };
    let mut declarations: BTreeSet<_> = ways.into_iter().flatten().collect();
    let is_key = matches!(role, Role::Key(_) | Role::Attribute(_) | Role::Taken(_));
    let is_own = |one: &Handle| one.file() == file.key && file.node(one) == node.parent();
    out.is_itself = is_key && declarations.iter().all(is_own);
    if declarations.is_empty() {
        let symbol = checker.symbol_at(&file, node.end() - 1)?;
        let symbol = match symbol {
            Some(symbol) if symbol.flags.has(symbols::ALIAS) => checker.aliased(&symbol)?,
            symbol => symbol,
        };
        declarations.extend(symbol.into_iter().flat_map(|found| found.declarations));
    }
    for one in declarations {
        out.is_small |= checker.is_small_library(one.file());
        if checker.is_library(one.file()) {
            out.declarations.insert("library".to_owned());
            continue;
        }
        out.declarations.insert(short(&one));
    }
    Ok(out)
}

fn short(one: &Handle) -> String {
    format!("{one:?}")
}

/// The compiler with only a part of a repository.
struct Partial<'q> {
    level: Level,
    configs: &'q Configs<'q>,
    ways: &'q Ways<'q>,
    compiler: Compiler<'q>,
}

/// Starts a compiler that will see only parts of a repository.
fn partly<T>(context: Context, level: Level, run: impl FnOnce(&mut Partial) -> T) -> T {
    context.set_limits(Limits {
        memory_mb: 4000,
        time: Duration::from_secs(3600),
    });
    let disk = Disk::new(&context);
    let own = Own::new(&disk);
    let mut compiler = Compiler::start(&context, &disk).unwrap();
    compiler.know(disk.files());
    let configs = Configs::new(&disk, &own, compiler.is_exact());
    let texts = Texts::new(&context);
    let ways = Ways::new(&disk, &own, &configs, &texts);
    let mut partial = Partial {
        level,
        configs: &configs,
        ways: &ways,
        compiler,
    };
    let result = run(&mut partial);
    // The question ends only after its compiler.
    drop(partial);
    context.finish();
    result
}

impl<'q> Partial<'q> {
    /// Loads what the walk asks for, until nothing new comes.
    fn ask(&mut self, file: &ProjectPath, name: &Handle) -> (Meaning, Walk<'q>) {
        let config = self.configs.of(file);
        let has_browser = |config: &str| self.configs.read(config).has_browser();
        let level = match self.level {
            // Like a question does it. A project without the browser can have something else with the same name.
            Level::Browser if !config.as_deref().is_none_or(has_browser) => Level::Library,
            level => level,
        };
        let mut project = Project {
            files: BTreeSet::from([file.clone()]),
            options: self.ways.options(config.as_deref()),
            config,
            ..Project::default()
        };
        let mut walk = Walk::new(self.ways);
        loop {
            project.guests = self.ways.guests(&project, Followed::default());
            let projects = vec![project.clone()];
            self.compiler.load(level, projects).unwrap();
            let checker = Checker::new(&self.compiler, &self.compiler.programs()[0]);
            walk.go(checker, std::slice::from_ref(name)).unwrap();
            assert!(walk.is_whole());
            if !walk.extend(&mut project, level > Level::Files) {
                let found = checker.decide(&[()], |()| meaning(checker, name)).unwrap();
                let found = found.into_iter().next().unwrap().unwrap_or_default();
                return (found, walk);
            }
        }
    }
}

/// Every name of a file that can mean something that is declared elsewhere.
fn names(file: &File) -> Vec<Handle> {
    let nodes = file.tree.root().below();
    let nodes = nodes.filter(|node| node.is_word() || node.is_quoted());
    let nodes = nodes.filter(|node| match Role::of(*node) {
        Role::Value => false,
        Role::Name => node.parent().child(Part::Name) != *node,
        _ => true,
    });
    nodes.map(|node| Handle::new(file, node)).collect()
}

/// A name with what it means in each of the complete projects.
struct Asked {
    path: ProjectPath,
    name: Handle,
    line: String,
    truth: Vec<Meaning>,
}

/// Names of a repository, as the complete compiler knows them. `pick` says which ones of a file.
fn truth(
    context: Context,
    files: &[ProjectPath],
    mut pick: impl FnMut(Vec<Handle>) -> Vec<Handle>,
) -> Vec<Asked> {
    let disk = Disk::new(&context);
    let own = Own::new(&disk);
    let configs = Configs::new(&disk, &own, true);
    let scanned = scan(&context, None).unwrap();
    let graph = Graph::new(&context, &disk, &own, &configs, scanned);
    let complete = Complete::with_sources(&context, &disk, &own, &configs, &graph);
    let mut asked = Vec::new();
    for path in files {
        let checkers: Vec<_> = complete.checkers(path).collect();
        let Some(checker) = checkers.first() else {
            continue;
        };
        let file = checker.decide(&[()], |()| checker.file(path)).unwrap();
        let file = file.into_iter().next().unwrap().unwrap();
        let names = pick(names(&file));
        let mut truth: Vec<_> = names.iter().map(|_| Vec::new()).collect();
        for checker in checkers {
            let found = checker.decide(&names, |name| meaning(checker, name));
            for (truth, found) in truth.iter_mut().zip(found.unwrap()) {
                truth.push(found.unwrap_or_default());
            }
        }
        let source = context.read(path).unwrap();
        for (name, truth) in names.into_iter().zip(truth) {
            let node = file.node(&name);
            let at = source.position(source.from_utf16(node.end() - 1));
            let line = context.line(path, at).unwrap();
            asked.push(Asked {
                line: format!("{path}:{at} {} in {}", node.text(), line.trim()),
                path: path.clone(),
                name,
                truth,
            });
        }
    }
    // The question ends only after its compiler.
    drop(complete);
    context.finish();
    asked
}

/// What came out for one name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Outcome {
    /// It is said to be certain, and the complete compiler says something else.
    Wrong,
    /// It is certain, but other files add something to it.
    Part,
    /// Nothing is found, although nothing seems to be missing.
    Nothing,
    /// Nothing is found, and a file or a package is missing.
    Missing,
    /// Nothing is found, and a name is missing that something declares for everyone.
    Global,
    /// Only the small library has it.
    Later,
    /// It is not certain.
    Doubted,
    Right,
    /// The complete compiler does not know it either.
    Unknown,
}

fn outcome(found: &Meaning, behind: &Behind, truth: &[Meaning]) -> Outcome {
    let is_found = !found.declarations.is_empty() && (!found.is_itself || behind.is_free);
    let has_all = |truth: &Meaning| truth.declarations.is_superset(&found.declarations);
    if truth.iter().all(|truth| truth.declarations.is_empty()) {
        return Outcome::Unknown;
    }
    // Then the order of the files counts, and here they come in another one.
    let is_declared = |one: &Handle| found.declarations.contains(&short(one));
    let has_declared = |member: &Shared| member.both.iter().any(is_declared);
    let is_ordered = behind.ordered().any(|one| one.counts(has_declared));
    match behind.is_certain() && !is_ordered && !found.has_more {
        false => Outcome::Doubted,
        true if found.is_small => Outcome::Later,
        true if is_found => {
            let is_same = |truth: &Meaning| truth.declarations == found.declarations;
            match truth.iter().any(is_same) {
                true => Outcome::Right,
                false if truth.iter().any(|one| !one.is_mixed && has_all(one)) => Outcome::Part,
                // Several types have it, and only the whole project says which one takes this object.
                false if found.is_mixed => Outcome::Doubted,
                false => Outcome::Wrong,
            }
        }
        true if truth.iter().all(|truth| truth.is_itself) => Outcome::Right,
        true => match behind.lacks().filter(|lack| lack.is_gap()).min() {
            Some(Lack::Global(_)) => Outcome::Global,
            Some(_) => Outcome::Missing,
            None => Outcome::Nothing,
        },
    }
}

type Outcomes = BTreeMap<(Level, Outcome), Vec<String>>;

/// Asks for each of these names with only the files that the walk wants, once with the small library and once with
/// that of this level. Four compilers work at it.
fn outcomes(context: impl Fn() -> Context + Sync, asked: &[Asked], library: Level) -> Outcomes {
    let halves = [Level::Files, library].map(|level| [(level, 0), (level, 1)]);
    std::thread::scope(|scope| {
        let threads = halves.as_flattened().iter().map(|(level, first)| {
            let asked = asked.iter().skip(*first).step_by(2);
            let context = &context;
            scope.spawn(move || {
                partly(context(), *level, |partial| {
                    let results = asked.map(|asked| {
                        let (found, walk) = partial.ask(&asked.path, &asked.name);
                        let behind = walk.behind(&asked.name);
                        let outcome = outcome(&found, &behind, &asked.truth);
                        let mut out = format!("{}\n    {found:?}\n", asked.line);
                        for truth in &asked.truth {
                            writeln!(out, "    {truth:?}").unwrap();
                        }
                        let lacks: BTreeSet<_> = behind.lacks().collect();
                        writeln!(out, "    {lacks:?}").unwrap();
                        ((*level, outcome), out)
                    });
                    results.collect::<Vec<_>>()
                })
            })
        });
        let threads: Vec<_> = threads.collect();
        let results = threads.into_iter().flat_map(|one| one.join().unwrap());
        let mut all: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for (outcome, message) in results {
            all.entry(outcome).or_default().push(message);
        }
        all
    })
}

/// Files with names that only a whole project knows, and the walk does not see that something is missing:
/// other files add them to a module or to everything, or they are members of a type that another one gets, as
/// in `Emitter<Events>`.
const ONLY_WHOLE: [&str; 5] = [
    "src/added-by-others.ts",
    "shop/src/chains.ts",
    "shop/src/merged.ts",
    "shop/src/more-user.ts",
    "shop/src/neighbour.ts",
];

/// All counts, and what is written about the names that are wanted.
fn say(all: &Outcomes, is_wanted: impl Fn(Level, Outcome, &str) -> bool) -> (String, String) {
    let (mut counts, mut wanted) = (String::new(), String::new());
    for ((level, outcome), names) in all {
        writeln!(counts, "{level:?} {outcome:?}: {}", names.len()).unwrap();
        for name in names
            .iter()
            .filter(|name| is_wanted(*level, *outcome, name))
        {
            write!(wanted, "{level:?} {outcome:?} {name}").unwrap();
        }
    }
    (counts, wanted)
}

/// `library` is the level with everything that the configs of these files have. Of a hundred names at most `doubted`
/// may be called open although the walk is right about them: each of them costs a whole project.
fn check(text: &str, library: Level, doubted: usize) {
    let (folder, _) = write(text);
    let files = sources(&folder.context());
    let asked = truth(folder.context(), &files, |names| names);
    let all = outcomes(|| folder.context(), &asked, library);
    let (counts, bad) = say(&all, |level, outcome, name| match (level, outcome) {
        (_, Outcome::Wrong) => true,
        // With only the small library much is missing.
        (Level::Files, _) => false,
        (_, Outcome::Nothing | Outcome::Missing) => {
            !ONLY_WHOLE.iter().any(|file| name.contains(file))
        }
        _ => false,
    });
    assert!(bad.is_empty(), "{counts}{bad}");
    // It has to be of use, too.
    let count = |outcome| all.get(&(library, outcome)).map_or(0, Vec::len);
    let known = asked.len() - count(Outcome::Unknown);
    let least = 80.min(100 - doubted);
    assert!(count(Outcome::Right) * 100 > known * least, "{counts}");
    let dear = (library, Outcome::Doubted);
    let (_, names) = say(&all, |level, outcome, _| (level, outcome) == dear);
    let is_cheap = count(Outcome::Doubted) * 100 <= known * doubted;
    assert!(is_cheap, "{counts}{names}");
}

/// What the walk says about a place besides the files that it wants.
#[test]
fn behind_a_place() {
    let app = "import type { Cart } from \"./cart\";\nimport { run } from \"kit\";\n\
        declare const carts: Cart[];\n\
        export const first = (cart: Cart) => cart.total;\n\
        it(\"adds\", () => Promise.all(carts.map(async (cart) => cart.total)));\n\
        run((cart) => cart.total);\n\
        export const second = { total: 1 };\n\
        run({ total: 1 });\n";
    let folder = Folder::new(&[
        ("package.json", r#"{"dependencies": {"kit": "1"}}"#),
        ("tsconfig.json", "{}"),
        ("cart.ts", "export interface Cart { total: number; }\n"),
        ("app.ts", app),
    ]);
    let path = ProjectPath::new("app.ts").unwrap();
    let said = partly(folder.context(), Level::Library, |partial| {
        let project = Project {
            files: BTreeSet::from([path.clone()]),
            ..Project::default()
        };
        partial.compiler.load(partial.level, vec![project]).unwrap();
        let checker = Checker::new(&partial.compiler, &partial.compiler.programs()[0]);
        let file = checker.decide(&[()], |()| checker.file(&path)).unwrap();
        let file = file.into_iter().next().unwrap().unwrap();
        let names = names(&file).into_iter();
        let names = names.filter(|name| file.node(name).text() == "total");
        let said = names.map(|name| {
            let (_, walk) = partial.ask(&path, &name);
            let behind = walk.behind(&name);
            let files = behind.files().count();
            assert!(behind.is_certain(), "{behind:?}");
            (
                behind.is_hidden(),
                behind.is_free,
                behind.has_own_types,
                files,
            )
        });
        said.collect::<Vec<_>>()
    });
    let wanted = [
        (false, false, true, 2),
        // The list says what the function takes, so it does not matter that nobody knows `it`.
        (false, false, true, 2),
        (true, false, false, 1),
        (false, true, false, 1),
        (true, false, false, 1),
    ];
    assert_eq!(said, wanted);
}

/// `check.ok(cart);` can say what the cart is, and only the package knows whether it does. But some calls never
/// say anything, whatever the package has.
#[test]
fn calls_that_stand_alone() {
    let calls = [
        ("kit(cart);", true),
        ("checks.ok(cart);", true),
        ("(checks.ok)(cart), 1;", true),
        ("for (const check of all) check(cart);", true),
        // Nobody has written the type of these.
        ("made(cart);", false),
        ("made.ok(cart);", false),
        ("pair.ok(cart);", false),
        ("const { ok } = pair; ok(cart);", false),
        ("((ok = kit) => { ok(cart); })();", false),
        ("shop.ok(cart);", false),
        ("all[0](cart);", false),
        ("checks!.ok(cart);", false),
        ("made(all[0](cart));", false),
        // The function says nothing about the cart, so it does not matter what `kit` says about its result.
        ("kit(count(cart));", false),
        // This is another cart.
        ("{ const cart = shop; kit(cart); }", false),
        // Functions of the library say nothing about a cart, also when the repository adds to their type.
        ("canvas.after(cart);", false),
        ("canvas.style.after(cart);", false),
        ("image.after(cart);", false),
        // These two only have names of the library.
        ("blob.after(cart);", true),
        ("request.after(cart);", true),
        // What else the function is given does not matter.
        ("kit(cart, order);", true),
        // A function of the cart that says nothing about it, and one that only says something about what has it.
        ("cart.show();", false),
        ("holder.check(cart);", false),
    ];
    let bodies = calls.map(|(call, _)| {
        format!("export function _(cart: Cart) {{ {call} return cart.total; }}\n")
    });
    let app = format!(
        "import type {{ Cart }} from \"./cart\";\n\
         import {{ order }} from \"./order\";\n\
         import {{ type Check, type Full, kit, type Request }} from \"kit\";\n\
         declare global {{ interface ImageData {{ own: number; }} }}\n\
         interface Blob {{ own: number; }}\n\
         interface Holder {{ check(one: Cart): asserts this is Full; }}\n\
         declare const holder: Holder;\n\
         declare const checks: {{ ok: Check }};\n\
         declare const all: Check[];\n\
         declare const shop: any;\n\
         declare const canvas: HTMLElement;\n\
         declare const image: ImageData;\n\
         declare const blob: Blob;\n\
         declare const request: Request;\n\
         declare function count(cart: Cart): number;\n\
         const made = kit;\n\
         const pair = {{ ok: kit }};\n{}",
        bodies.concat()
    );
    // In JavaScript a comment can say the type, and `kit` has that of the package.
    let scripts = [
        ("kit.ok(cart);", true),
        ("ok(cart);", true),
        ("told(cart);", true),
        ("made(cart);", false),
    ];
    let bodies = scripts.map(|(call, _)| {
        let cart = "/** @param {import(\"./cart\").Cart} cart */";
        format!("{cart}\nfunction _(cart) {{ {call} return cart.total; }}\n")
    });
    let old = format!(
        "const kit = require(\"kit\");\n\
         const {{ ok }} = require(\"kit\");\n\
         /** @type {{import(\"kit\").Check}} */\n\
         const told = kit.ok;\n\
         const made = kit.ok;\n{}",
        bodies.concat()
    );
    let folder = Folder::new(&[
        ("package.json", r#"{"dependencies": {"kit": "1"}}"#),
        ("tsconfig.json", r#"{"compilerOptions": {"allowJs": true}}"#),
        (
            "cart.ts",
            "import type { Order } from \"./order\";\n\
             export interface Cart { total: number; show(by: Order): void; show(): void; }\n",
        ),
        (
            "order.ts",
            "export interface Order { price: number; }\nexport const order: Order = { price: 1 };\n",
        ),
        ("app.ts", &app),
        ("old.js", &old),
    ]);
    let paths = ["app.ts", "old.js", "cart.ts"].map(|path| ProjectPath::new(path).unwrap());
    let said = partly(folder.context(), Level::Library, |partial| {
        let project = Project {
            files: BTreeSet::from(paths.clone()),
            ..Project::default()
        };
        partial.compiler.load(partial.level, vec![project]).unwrap();
        let checker = Checker::new(&partial.compiler, &partial.compiler.programs()[0]);
        let files = checker.decide(&paths, |path| checker.file(path)).unwrap();
        let mut said = Vec::new();
        for (path, file) in paths.iter().zip(files).take(2) {
            let file = file.unwrap();
            let names = names(&file).into_iter();
            let names = names.filter(|name| file.node(name).text() == "total");
            said.extend(names.map(|name| {
                let (_, walk) = partial.ask(path, &name);
                let behind = walk.behind(&name);
                assert!(!behind.files().any(|file| file.ends_with("order.ts")));
                !behind.is_certain()
            }));
        }
        said
    });
    let wanted = calls.into_iter().chain(scripts);
    let (names, wanted): (Vec<_>, Vec<_>) = wanted.unzip();
    let said: Vec<_> = names.iter().zip(said).collect();
    assert_eq!(said, names.iter().zip(wanted).collect::<Vec<_>>());
}

/// The traps for the choices of the compiler.
#[test]
fn choices() {
    check(include_str!("../../traps/chosen.txt"), Level::Library, 1);
    check(include_str!("../../traps/walk.txt"), Level::Library, 1);
}

#[test]
fn tags() {
    check(include_str!("../../traps/tags.txt"), Level::Browser, 15);
}

/// The traps for types that the compiler compares.
#[test]
fn compared_types() {
    check(include_str!("../../traps/compared.txt"), Level::Library, 1);
    check(include_str!("../../traps/joined.txt"), Level::Library, 1);
}

/// The traps for types that are alike in two files, and for everything else that depends on the order of the files. Here
/// they come in another one, so the walk has to say where that counts.
#[test]
fn types_that_are_alike() {
    for text in [
        include_str!("../../traps/alike.txt"),
        include_str!("../../traps/order.txt"),
    ] {
        let (folder, _) = write(text);
        let files = sources(&folder.context());
        let asked = truth(folder.context(), &files, |names| names);
        let all = outcomes(|| folder.context(), &asked, Level::Library);
        let (counts, bad) = say(&all, |_, outcome, _| outcome == Outcome::Wrong);
        assert!(bad.is_empty(), "{counts}{bad}");
        let (_, doubted) = say(&all, |_, outcome, _| outcome == Outcome::Doubted);
        println!("{counts}{doubted}");
    }
}

/// The traps for types that the compiler makes out of others.
#[test]
fn guessed_types() {
    check(include_str!("../../traps/guessed.txt"), Level::Library, 15);
    check(include_str!("../../traps/indexed.txt"), Level::Library, 20);
    check(include_str!("../../traps/keyed.txt"), Level::Library, 25);
}

/// The traps for what the compiler finds without its name: a key can mean it, or it is a constructor, a `then`, or what a tag
/// takes.
#[test]
fn types_without_a_name() {
    // Of `const { [name]: box } = shelf` the walk says that it does not know the box.
    check(
        include_str!("../../traps/picked-by-key.txt"),
        Level::Library,
        1,
    );
    // What a tag takes only the types for tags say, and no file names these.
    check(
        include_str!("../../traps/several-keys.txt"),
        Level::Library,
        10,
    );
    check(include_str!("../../traps/nameless.txt"), Level::Library, 5);
    check(include_str!("../../traps/in-place.txt"), Level::Library, 5);
    check(include_str!("../../traps/spread.txt"), Level::Library, 5);
    check(include_str!("../../traps/together.txt"), Level::Library, 5);
    // Where a type says two things about a name, only the whole project says what a key means.
    check(include_str!("../../traps/unsaid.txt"), Level::Library, 10);
}

/// A key leads to each member that it can mean, but not to one that somebody writes out. Where a type takes over each member of
/// another one, the name leads to it.
#[test]
fn members_that_a_key_can_mean() {
    let shelf = "export interface Cart { total: number }
        export interface Shelf { bag: Cart; box: Cart; count: number; side: \"left\" | null; tax: Cart }";
    let cases = [
        ("declare const one: Shelf[\"box\"];", "box"),
        ("declare const one: Shelf[\"box\" | \"tax\"];", "box tax"),
        ("declare const one: Shelf[keyof Shelf & \"box\"];", "box"),
        (
            "declare const one: Extract<Shelf[keyof Shelf], Cart>;",
            "bag box tax",
        ),
        (
            "declare function get<K extends keyof Shelf>(name: K): Shelf[K]; const one = get(\"tax\");",
            "tax",
        ),
        (
            "declare function get<S, K extends keyof S>(of: S, name: K): S[K];
            const one = get(null! as Shelf, \"bag\");",
            "bag",
        ),
        (
            "declare const shelf: Shelf; const name = \"box\"; const one = shelf[name];",
            "box",
        ),
        (
            "type Open<T> = { [K in keyof T]: T[K] }; declare const open: Open<Shelf>; const one = open.box;",
            "box",
        ),
        (
            "type Open<T> = { [K in keyof T]: () => T[K] }; declare const open: Open<Shelf>; const one = open.tax();",
            "tax",
        ),
        (
            "type By<K> = K extends keyof Shelf ? Shelf[K] : never; declare const one: By<\"box\">;",
            "box",
        ),
    ];
    for (uses, wanted) in cases {
        let uses = format!("import type {{ Cart, Shelf }} from \"./shelf\"; {uses} one.total;");
        let folder = Folder::new(&[("shelf.ts", shelf), ("uses.ts", &uses)]);
        let path = ProjectPath::new("uses.ts").unwrap();
        let found = partly(folder.context(), Level::Library, |partial| {
            let project = Project {
                files: BTreeSet::from([path.clone()]),
                ..Project::default()
            };
            partial.compiler.load(partial.level, vec![project]).unwrap();
            let checker = Checker::new(&partial.compiler, &partial.compiler.programs()[0]);
            let names = checker.decide(&[()], |()| Ok(names(&*checker.file(&path)?)));
            let names = names.unwrap().remove(0).unwrap();
            let (meaning, walk) = partial.ask(&path, names.last().unwrap());
            assert_eq!(meaning.declarations.len(), 1, "{uses}");
            assert!(walk.behind(names.last().unwrap()).is_certain(), "{uses}");
            let checker = Checker::new(&partial.compiler, &partial.compiler.programs()[0]);
            let is_member = |one: &&Handle| one.kind() == Kind::PROPERTY_SIGNATURE;
            let members: Vec<_> = walk.places().filter(is_member).collect();
            let names = checker.decide(&members, |member| {
                let file = checker.file_by(member.file())?;
                Ok(file.node(member).child(Part::Name).text().into_owned())
            });
            let names: Result<BTreeSet<_>, _> = names.unwrap().into_iter().collect();
            names.unwrap()
        });
        let found: Vec<_> = found.into_iter().filter(|name| name != "total").collect();
        assert_eq!(found.join(" "), wanted, "{uses}");
    }
}

/// The walk stops behind so many steps, and in packages behind fewer. It says so.
#[test]
fn a_walk_with_limits() {
    let folder = Folder::new(&[
        (
            "a.ts",
            "import { outer } from \"kit\"; import { own } from \"./b\"; outer.one.two.three; own.one.two;",
        ),
        (
            "b.ts",
            "interface Three {} interface Two { two: Three } export declare const own: { one: Two };",
        ),
        (
            "node_modules/kit/index.d.ts",
            "interface Three { three: 1 } interface Two { two: Three }
            interface One { one: Two } export declare const outer: One;",
        ),
    ]);
    let file = ProjectPath::new("a.ts").unwrap();
    let kit = folder
        .context()
        .root()
        .path()
        .join("node_modules/kit/index.d.ts");
    let kit = kit.display().to_string().replace('\\', "/");
    let project = Project {
        files: BTreeSet::from([file.clone(), ProjectPath::new("b.ts").unwrap()]),
        outside: BTreeSet::from([kit]),
        ..Project::default()
    };
    partly(folder.context(), Level::Library, |partial| {
        let projects = vec![project.clone()];
        partial.compiler.load(Level::Library, projects).unwrap();
        let checker = Checker::new(&partial.compiler, &partial.compiler.programs()[0]);
        let names = checker.decide(&[()], |()| Ok(names(&*checker.file(&file)?)));
        let names = names.unwrap().remove(0).unwrap();
        // `outer.one.two.three` and `own.one.two`
        let ends = [names.len() - 4, names.len() - 1].map(|at| names[at].clone());
        let walk = |steps, outside| {
            let mut walk = Walk::new(partial.ways).at_most(steps, outside);
            walk.go(checker, &ends).unwrap();
            walk
        };
        let is_known = |walk: &Walk| ends.each_ref().map(|end| !walk.behind(end).is_beyond());
        for (outside, wanted) in [(100, [true, true]), (2, [false, true])] {
            let walk = walk(100, outside);
            assert!(walk.is_whole() && is_known(&walk) == wanted);
        }
        for steps in 1..20 {
            let mut walk = walk(steps, 100);
            assert!(
                walk.is_whole() || is_known(&walk) != [true, true],
                "{steps}"
            );
            // One more place. Also when no steps are left for it, the walk says so.
            walk.go(checker, &names[..1]).unwrap();
            let is_beyond = walk.behind(&names[0]).is_beyond();
            assert!(walk.is_whole() || is_beyond, "{steps}");
        }
        assert!(!walk(3, 100).is_whole());
    });
}

/// To which types on the way can another file add something, and does something there ask for all that one has?
#[test]
fn what_can_grow() {
    let folder = Folder::new(&[(
        "a.ts",
        "export interface Cart { total: number; tax: number }
        declare global { interface Window { cart: Cart } interface Shop { open: true } }
        declare const page: Window;
        declare const some: Omit<Cart, \"tax\">;
        declare const rest: Omit<Shop, keyof Cart>;
        page.cart.total; some.total; rest.open;",
    )]);
    let file = ProjectPath::new("a.ts").unwrap();
    let project = Project {
        files: BTreeSet::from([file.clone()]),
        ..Project::default()
    };
    partly(folder.context(), Level::Files, |partial| {
        partial.compiler.load(Level::Files, vec![project]).unwrap();
        let checker = Checker::new(&partial.compiler, &partial.compiler.programs()[0]);
        let names = checker.decide(&[()], |()| Ok(names(&*checker.file(&file)?)));
        let names = names.unwrap().remove(0).unwrap();
        for (from_end, all, own, takes_all) in [
            (5, "Cart Window", "Cart", false),
            (3, "Cart", "Cart", false),
            (1, "Cart Shop", "Cart Shop", true),
        ] {
            let mut walk = Walk::new(partial.ways);
            let place = &names[names.len() - from_end];
            walk.go(checker, std::slice::from_ref(place)).unwrap();
            let text = |names: BTreeSet<&str>| Vec::from_iter(names).join(" ");
            assert_eq!(text(walk.declares().collect()), all);
            assert_eq!(text(walk.declares_itself().collect()), own);
            assert_eq!(walk.takes_all(), takes_all, "{all}");
        }
    });
}

/// The traps for values that are one part of a union.
#[test]
fn picked_parts() {
    check(include_str!("../../traps/picked.txt"), Level::Library, 1);
}

/// The traps for types that somebody expects of an object.
#[test]
fn expected_types() {
    check(include_str!("../../traps/expected.txt"), Level::Library, 5);
}

/// The traps for names that a type seems not to have.
#[test]
fn absent_names() {
    check(include_str!("../../traps/absent.txt"), Level::Library, 10);
}

/// The traps for references.
#[test]
fn references() {
    check(
        include_str!("../../traps/references.txt"),
        Level::Library,
        1,
    );
}

#[test]
fn references_in_a_repository() {
    check(
        include_str!("../../traps/repository.txt"),
        Level::Library,
        10,
    );
}

/// Random names of a real repository, see `random.rs`.
#[test]
#[ignore = "needs a repository in OMA_COMPARE"]
fn random_names() {
    let mut sample = Sample::read();
    let (root, count) = (sample.root.clone(), sample.count);
    let folder = Folder::new(&[]);
    let context = || folder.context_in(root.clone());
    let files = sources(&context());
    let picked = (0..count).map(|_| files[sample.below(files.len())].clone());
    let picked: Vec<_> = picked.collect();
    let asked = truth(context(), &picked, |mut names| match names.len() {
        0 => names,
        count => vec![names.swap_remove(sample.below(count))],
    });
    let all = outcomes(context, &asked, Level::Browser);
    let (counts, more) = say(&all, |_, outcome, _| outcome != Outcome::Right);
    println!("{counts}{more}");
    let is_wrong = all.keys().any(|(_, outcome)| *outcome == Outcome::Wrong);
    assert!(!is_wrong, "{counts}");
}
