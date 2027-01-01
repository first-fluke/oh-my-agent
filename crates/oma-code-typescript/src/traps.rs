//! Repositories made to mislead the engine, in `traps/`.
//!
//! A line `=== path` begins a file, and `=== path -> other` is a link. The comment behind a line says what the line has
//! to do with a declaration: `is:Cart/total` is the declaration itself, `use:Cart/total` a use of it, and
//! `other:Cart/total` something else with that name. `more:Cart/total` is a use that only the engine finds: it knows
//! the source of a package that is not built, follows the `exports` of old modules like an `export`, knows that
//! `cart["total"]` gets at a private member from everywhere, and looks into files that no project has, like tests.
//! `quoted:Cart/total` and `mocked:Cart/total` are places of the kinds `text` and `mock`, and these the engine finds
//! alone, too. `open:Cart/total` stands behind a line that nobody can decide: an answer has to name it. `refused:*.svg`
//! is a declaration that nobody can ask for. A line with `for:others` hands on what others use, so it is there also
//! when they are asked alone.
//!
//! The judge is the complete compiler, see [`Complete`]. It must agree with the marks, and the engine must
//! agree with it: nothing else, and nothing less without saying so.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::path::Path;

use oma_code_core::testing::{Project, looks};
use oma_code_core::{
    Checked, Context, Engine, Flag, Language, Open, Place, Position, ProjectPath, Reason, Refusal,
    Severity, Symbol, SymbolKind, UseKind, Word,
};
use oma_code_syntax::Outline;

use crate::complete::{Complete, Uses};
use crate::disk::Disk;
use crate::testing::sources;
use crate::{TypeScript, parts};

/// A line of a file.
pub type Line = (ProjectPath, u32);

/// The marks for places at which nobody gets the symbol.
const NAMING: [(&str, UseKind); 2] = [("quoted", UseKind::Text), ("mocked", UseKind::Mock)];

/// What an answer says.
pub struct Said {
    pub uses: BTreeSet<Place>,
    /// The places that only name the symbol, see [`NAMING`]. The judge does not know them.
    named: BTreeSet<(UseKind, Place)>,
    pub open: Vec<Open>,
}

/// What the comments say about a declaration.
#[derive(Default)]
pub struct Marks {
    pub is: Option<Place>,
    /// The lines by the word in front of the colon.
    lines: BTreeMap<String, BTreeSet<Line>>,
}

impl Marks {
    fn has(&self, word: &str, line: &Line) -> bool {
        self.lines(word).any(|marked| marked == line)
    }

    pub fn lines(&self, word: &str) -> impl Iterator<Item = &Line> {
        self.lines.get(word).into_iter().flatten()
    }
}

/// Writes a repository to the disk, and reads the marks in it.
pub fn write(text: &str) -> (Project, BTreeMap<String, Marks>) {
    let mut files = Vec::new();
    let mut links = Vec::new();
    let text = format!("\n{text}");
    for part in text.split("\n=== ").skip(1) {
        let (head, text) = part.split_once('\n').unwrap_or((part, ""));
        match head.split_once(" -> ") {
            Some(link) => links.push(link),
            None => files.push((head, text)),
        }
    }
    let project = Project::new(&files);
    for (path, to) in links {
        let path = project.root().path().join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        link(to, &path);
    }
    let mut marks: BTreeMap<String, Marks> = BTreeMap::new();
    for (path, text) in files {
        let path = ProjectPath::new(path).unwrap();
        for (number, line) in (1..).zip(text.lines()) {
            let words = line.split_whitespace();
            for (word, key) in words.filter_map(|word| word.split_once(':')) {
                match word {
                    "is" => {
                        let name = key.rsplit('/').next().unwrap();
                        let name = Word::new(name, Language::TypeScript);
                        let at = name.places(line).next().expect(line);
                        let column = u32::try_from(line[..at].chars().count()).unwrap() + 1;
                        let at = Position::new(number, column).unwrap();
                        let path = path.clone();
                        marks.entry(key.to_owned()).or_default().is = Some(Place { path, at });
                    }
                    "use" | "other" | "open" | "more" | "quoted" | "mocked" | "refused" => {
                        let marks = marks.entry(key.to_owned()).or_default();
                        let lines = marks.lines.entry(word.to_owned()).or_default();
                        lines.insert((path.clone(), number));
                    }
                    _ => {}
                }
            }
        }
    }
    (project, marks)
}

/// Makes a link to a folder, which is given by its path from the folder of the link.
fn link(to: &str, path: &Path) {
    #[cfg(unix)]
    std::os::unix::fs::symlink(to, path).unwrap();
    // Not everybody may make links there, but everybody may make junctions, and so do the package managers.
    #[cfg(windows)]
    {
        let with_backslashes = |path: &Path| path.to_string_lossy().replace('/', "\\");
        let to = path.parent().unwrap().join(to);
        let mut command = std::process::Command::new("cmd");
        let command = command.args(["/c", "mklink", "/J"]);
        let command = command.args([path, &to].map(with_backslashes));
        let made = command.output().unwrap();
        assert!(made.status.success(), "{made:?}");
    }
}

/// The declaration with this mark.
fn marked(key: &str, marks: &Marks) -> Symbol {
    let place = marks.is.clone().expect(key);
    Symbol {
        name: key.to_owned(),
        own_name: key.rsplit('/').next().unwrap().to_owned(),
        kind: SymbolKind::Variable,
        start_line: place.at.line(),
        end_line: place.at.line(),
        place,
        flags: BTreeSet::new(),
    }
}

/// Every declaration in the files of a repository; inside of functions only what has a mark. Nobody can ask for `[names.total]`.
fn declared(context: &Context, marks: &BTreeMap<String, Marks>) -> Vec<Symbol> {
    let (files, _) = parts(context.files().unwrap());
    let files = files.iter().filter(|path| !context.is_ignored(path));
    let files = files.filter(|path| Language::of(path) == Some(Language::TypeScript));
    let symbols = files.flat_map(|path| Outline::of(context, path).unwrap().all().to_vec());
    let is_marked = |symbol: &Symbol| {
        let marks = marks.get(&symbol.name);
        marks.is_some_and(|marks| marks.is.as_ref() == Some(&symbol.place))
    };
    let is_local = |symbol: &Symbol| symbol.flags.contains(&Flag::Local);
    let symbols = symbols.filter(|symbol| !is_local(symbol) || is_marked(symbol));
    let symbols: Vec<_> = symbols
        .filter(|symbol| !symbol.own_name.starts_with('['))
        .collect();
    // Nobody would look at the other marks of a name that the outline does not have.
    for (key, _) in marks.iter().filter(|(_, marks)| marks.is.is_some()) {
        let is_it = |symbol: &Symbol| symbol.name == *key && is_marked(symbol);
        assert!(symbols.iter().any(is_it), "nobody declares {key}");
    }
    symbols
}

/// # Errors
/// Nobody can ask for it.
pub fn ask(context: &Context, symbol: &Symbol) -> Result<Said, Refusal> {
    let (found, open) = parts(TypeScript.references(context, symbol)?);
    // The judge has no `default` as in `{ default as total }` and `{ total as default }`, but that in `cart.default`.
    let is_name = |place: &Place| {
        let text = context.read(&place.path).unwrap();
        let (before, behind) = text.as_str().split_at(text.offset(place.at).unwrap());
        let before = before.trim_end();
        let is_first = behind.starts_with("default as ") && !before.ends_with('.');
        !is_first && !(behind.starts_with("default") && before.ends_with(" as"))
    };
    let (mut uses, mut named) = (BTreeSet::new(), BTreeSet::new());
    for one in found {
        if NAMING.iter().any(|(_, kind)| *kind == one.kind) {
            named.insert((one.kind, one.place));
        } else if is_name(&one.place) {
            uses.insert(one.place);
        }
    }
    Ok(Said { uses, named, open })
}

/// Does an answer name this line as open?
pub fn is_named(open: &[Open], line: &Line) -> bool {
    let mut open = open.iter();
    open.any(|one| one.path == line.0 && one.at.is_none_or(|at| at.line() == line.1))
}

/// Compares an answer of the engine with the judge, and both with the marks.
fn compare(project: &Project, symbol: &Symbol, marks: &Marks, truth: &Uses) -> String {
    let key = &symbol.name;
    let Uses {
        uses,
        related,
        beside,
    } = truth;
    let context = project.context();
    let Said {
        uses: have,
        named,
        open,
    } = match ask(&context, symbol) {
        Ok(answer) => answer,
        Err(refusal) => {
            let line = (symbol.place.path.clone(), symbol.place.at.line());
            let is_expected = marks.has("refused", &line) && refusal.reason == Reason::Unsupported;
            return match is_expected {
                true => String::new(),
                false => format!("{key}: {refusal:?}\n"),
            };
        }
    };

    let mut out = String::new();
    let mut say = |what: &str, (path, line): &Line| {
        let text = context.read(path).unwrap();
        let text = text.as_str().lines().nth(*line as usize - 1).unwrap_or("");
        writeln!(out, "{key}: {what} {path}:{line} {}", text.trim()).unwrap();
        let there = |place: &&Place| place.path == *path && place.at.line() == *line;
        let columns = |places: &BTreeSet<Place>| {
            let places = places.iter().filter(there);
            places.map(|place| place.at.column()).collect::<Vec<_>>()
        };
        writeln!(out, "    {:?} and not {:?}", columns(&have), columns(uses)).unwrap();
    };
    let line = |place: &Place| (place.path.clone(), place.at.line());
    let lines: BTreeSet<_> = uses.iter().map(line).collect();
    // The complete compiler reads no pages. There the marks come from the framework's language server.
    let page = |line: &Line| crate::graph::is_mixed(&line.0);
    for marked in marks.lines("use") {
        if page(marked) {
            if !have.iter().any(|place| line(place) == *marked) {
                say("missing use in a page at", marked);
            }
        } else if !lines.contains(marked) {
            say("the compiler knows no use at", marked);
        }
    }
    for marked in marks.lines("other").filter(|marked| lines.contains(marked)) {
        say("the compiler has a use at", marked);
    }
    let lost: BTreeSet<_> = uses.difference(&have).map(line).collect();
    for lost in lost.iter().filter(|line| !is_named(&open, line)) {
        say("not a word about", lost);
    }
    let more = have.difference(uses);
    let more: BTreeSet<_> = more
        .filter(|place| !related.contains(place))
        .map(line)
        .collect();
    for more in more
        .iter()
        .filter(|line| !(marks.has("more", line) || page(line) && marks.has("use", line)))
    {
        say("no use at", more);
    }
    for beside in have.intersection(beside).map(line) {
        say("it only overrides the same one:", &beside);
    }
    for marked in marks.lines("more").filter(|marked| !more.contains(marked)) {
        say("not found:", marked);
    }
    for (word, kind) in NAMING {
        let named = named.iter().filter(|(of, _)| *of == kind);
        let named: BTreeSet<_> = named.map(|(_, place)| line(place)).collect();
        for marked in marks.lines(word).filter(|marked| !named.contains(marked)) {
            say(&format!("nothing {word} at"), marked);
        }
        for one in named.iter().filter(|one| !marks.has(word, one)) {
            say(&format!("something {word} at"), one);
        }
    }
    for marked in marks
        .lines("open")
        .filter(|marked| !is_named(&open, marked))
    {
        say("not open:", marked);
    }
    let mut named = BTreeSet::new();
    for one in &open {
        let line = (one.path.clone(), one.at.map_or(1, |at| at.line()));
        if !marks.has("open", &line) {
            say(&format!("open ({}):", one.message), &line);
        }
        if !named.insert((&one.path, one.at, &one.message)) {
            say("open more than once:", &line);
        }
    }
    context.finish();
    out
}

/// Asks for every declaration of a repository, or for those that have a mark.
fn check(text: &str, every: bool) {
    let (project, marks) = write(text);
    let wanted = match every {
        true => declared(&project.context(), &marks),
        false => all_marked(&marks),
    };
    let wrong = wrong(&project, &marks, &wanted);
    assert!(wrong.is_empty(), "{wrong}");
}

fn all_marked(marks: &BTreeMap<String, Marks>) -> Vec<Symbol> {
    marks.iter().map(|(key, one)| marked(key, one)).collect()
}

/// What is wrong in the answers about these declarations.
fn wrong(project: &Project, marks: &BTreeMap<String, Marks>, wanted: &[Symbol]) -> String {
    let context = project.context();
    let places: Vec<_> = wanted.iter().map(|symbol| &symbol.place).collect();
    let disk = Disk::new(&context);
    let truth = Complete::load(&context, &disk).uses(&places);
    context.finish();
    let asked: Vec<_> = wanted.iter().zip(&truth).collect();
    let count = asked.len().div_ceil(4);
    let none = Marks::default();
    std::thread::scope(|scope| {
        let parts = asked.chunks(count).map(|part| {
            scope.spawn(|| {
                let one = part.iter().map(|(symbol, truth)| {
                    let marks = marks.get(&symbol.name).unwrap_or(&none);
                    compare(project, symbol, marks, truth)
                });
                one.collect::<String>()
            })
        });
        let parts: Vec<_> = parts.collect();
        parts.into_iter().map(|part| part.join().unwrap()).collect()
    })
}

/// Asks for each line with a use as if the others were not there. What the engine loads for one of them can hide
/// that another one lacks it.
fn each_alone(text: &str) {
    let text = format!("\n{text}");
    let files = text.split("\n=== ").skip(1);
    let files: Vec<Vec<_>> = files.map(|file| file.lines().collect()).collect();
    let is_marked = |line: &str| {
        let words = line.split_whitespace();
        let marks = words.filter_map(|word| word.split_once(':'));
        let marks: Vec<_> = marks.map(|(mark, _)| mark).collect();
        // The others need what is declared, and what hands it on.
        let has = |words: &[&str]| words.iter().any(|word| marks.contains(word));
        has(&["use", "other", "open", "more", "quoted", "mocked"]) && !has(&["is", "for"])
    };
    let lines = files.iter().flatten();
    let marked: Vec<&&str> = lines.filter(|line| is_marked(line)).collect();
    let mut out = String::new();
    for wanted in marked {
        let mut alone = String::new();
        for file in &files {
            let lines = file.iter();
            let lines = lines.filter(|line| std::ptr::eq(*line, wanted) || !is_marked(line));
            let lines: Vec<_> = lines.copied().collect();
            let mut rest = lines[1..].iter();
            // Without its other lines a file has only imports left.
            let has_nothing = rest.all(|line| line.starts_with("import") && !is_marked(line));
            if lines.len() == file.len() || !has_nothing {
                writeln!(alone, "=== {}", lines.join("\n")).unwrap();
            }
        }
        let (project, mut marks) = write(&alone);
        let words = wanted.split_whitespace();
        let names: Vec<_> = words.filter_map(|word| word.split_once(':')).collect();
        marks.retain(|key, _| names.iter().any(|(_, name)| name == key));
        out += &wrong(&project, &marks, &all_marked(&marks));
    }
    assert!(out.is_empty(), "{out}");
}

/// The lines with errors.
fn broken(text: &str) -> BTreeSet<Line> {
    let (project, _) = write(text);
    let context = project.context();
    let files = sources(&context);
    let files: Vec<_> = files.iter().map(|path| (path.as_str(), None)).collect();
    let found = looks(&files, |first, next| {
        TypeScript.diagnostics(&context, first, next)
    });
    let (checked, _) = parts(found.unwrap());
    context.finish();
    let found = checked.into_iter().flat_map(|checked| match checked {
        Checked::Analysed(found) => found,
        Checked::Excluded => Vec::new(),
    });
    let errors = found.filter(|one| one.severity == Severity::Error);
    errors.map(|one| (one.path, one.span.from.line())).collect()
}

/// Gives each declaration another name, and nothing else, and asks the compiler what is wrong then. That is what a use is:
/// every line with one is wrong, and no other line that has no mark for it.
fn renamed(text: &str) {
    let mut out = String::new();
    for (key, marks) in write(text).1 {
        let name = key.rsplit('/').next().unwrap();
        let mark = format!(" // is:{key}");
        let line = text.lines().find(|line| line.contains(&mark)).expect(&key);
        let broken = broken(&text.replace(line, &line.replacen(name, "renamed", 1)));
        for word in ["use", "more"] {
            for (path, line) in marks.lines(word).filter(|line| !broken.contains(line)) {
                writeln!(out, "{word}:{key} is fine without it: {path}:{line}").unwrap();
            }
        }
        let is_marked = |line: &Line| {
            ["use", "more", "open"]
                .iter()
                .any(|word| marks.has(word, line))
        };
        for (path, line) in broken.iter().filter(|line| !is_marked(line)) {
            writeln!(out, "{key} is needed: {path}:{line}").unwrap();
        }
    }
    assert!(out.is_empty(), "{out}");
}

/// The same for keys that break something only together, or in another line. When all lines with a mark have the new name,
/// nothing is wrong, and when only one of them does not have it, something is.
fn renamed_together(text: &str) {
    let mut out = String::new();
    for key in write(text).1.into_keys() {
        let name = key.rsplit('/').next().unwrap();
        let has = |line: &str, words: &[&str]| {
            let marks = line.split_whitespace();
            let mut marks = marks.filter_map(|word| word.split_once(':'));
            marks.any(|(word, of)| of == key && words.contains(&word))
        };
        let without = |old: Option<&str>| {
            let lines = text.lines().map(|line| {
                let is_old = old.is_some_and(|old| std::ptr::eq(old, line));
                match has(line, &["is", "use", "more"]) && !is_old {
                    true => line.replacen(name, "renamed", 1),
                    false => line.to_owned(),
                }
            });
            broken(&lines.collect::<Vec<_>>().join("\n"))
        };
        for (path, line) in without(None) {
            writeln!(out, "{key} is needed for {path}:{line}").unwrap();
        }
        for old in text.lines().filter(|line| has(line, &["use", "more"])) {
            if without(Some(old)).is_empty() {
                writeln!(out, "{key} is fine without it: {old}").unwrap();
            }
        }
    }
    assert!(out.is_empty(), "{out}");
}

/// The traps of the prototype.
#[test]
fn references() {
    check(include_str!("../traps/references.txt"), false);
}

/// Packages, configs and old kinds of modules.
#[test]
fn references_in_a_repository() {
    check(include_str!("../traps/repository.txt"), false);
}

/// A file can pass on a module without a word of what is in it. A function behind `then` gets it, too.
#[test]
fn references_behind_a_module_in_an_object() {
    for text in [
        include_str!("../traps/passed.txt"),
        include_str!("../traps/then.txt"),
    ] {
        check(text, false);
        each_alone(text);
    }
}

/// Others take a default export by the word `default`, or with the whole module, and then nothing at all names it.
#[test]
fn references_to_a_default_export() {
    check(include_str!("../traps/defaults.txt"), false);
}

#[test]
fn each_reference_to_a_default_export() {
    each_alone(include_str!("../traps/defaults.txt"));
}

/// With `module.exports = Cart` the module is the symbol itself.
#[test]
fn references_to_what_a_module_is() {
    check(include_str!("../traps/itself.txt"), false);
    each_alone(include_str!("../traps/itself.txt"));
}

/// `module.exports = class Cart {}`: the name in there is only for the class itself, and others get to it by what it is
/// assigned to.
#[test]
fn references_to_what_a_javascript_file_gives_to_others() {
    check(include_str!("../traps/given.txt"), false);
    each_alone(include_str!("../traps/given.txt"));
}

/// `this.total = 1` and `Page.layout = wide` declare a property, and whoever has the value uses it.
#[test]
fn references_to_what_an_assignment_declares() {
    check(include_str!("../traps/assigned.txt"), false);
    each_alone(include_str!("../traps/assigned.txt"));
}

/// `"main": "../../shared/cart.ts"`: a package can have its source in another folder.
#[test]
fn references_to_a_package_with_its_source_outside() {
    check(include_str!("../traps/outside.txt"), false);
    each_alone(include_str!("../traps/outside.txt"));
}

/// A CommonJS module can have what another one has without a word of it, as after `Object.assign(exports, require("./cart"))`.
#[test]
fn references_behind_exports_that_a_program_fills() {
    check(include_str!("../traps/filled.txt"), false);
}

#[test]
fn each_reference_behind_exports_that_a_program_fills() {
    each_alone(include_str!("../traps/filled.txt"));
}

/// Of `import * as cart from "./cart"` a file may only use `cart.total`. Then nobody gets the cart from it, but it has it.
#[test]
fn references_to_single_names_of_a_whole_module() {
    check(include_str!("../traps/wholes.txt"), false);
    each_alone(include_str!("../traps/wholes.txt"));
}

/// A member belongs to those that it overrides, and to those that override it.
#[test]
fn references_to_what_overrides_a_member() {
    check(include_str!("../traps/kin.txt"), false);
}

#[test]
fn each_reference_to_what_overrides_a_member() {
    each_alone(include_str!("../traps/kin.txt"));
}

/// `{ total }` is a use of `total`, wherever that comes from. With `module.exports = { total }` a file hands it on.
#[test]
fn references_with_the_short_key_of_an_object() {
    check(include_str!("../traps/short.txt"), false);
    each_alone(include_str!("../traps/short.txt"));
}

/// `Pick<Cart & ButtonProps, "total">`: what `Pick` takes from a type is declared nowhere as long as that is not known.
#[test]
fn references_behind_a_name_from_a_type_that_is_not_known() {
    check(include_str!("../traps/unseen.txt"), false);
    each_alone(include_str!("../traps/unseen.txt"));
}

/// `run({ total: 1 }, take)`, and the package with `take` is not installed. Nobody knows what it asks of the object then, as with
/// `take({ total: 1 })`.
#[test]
fn references_beside_something_that_nobody_finds() {
    check(include_str!("../traps/unfound.txt"), false);
    each_alone(include_str!("../traps/unfound.txt"));
    // With the package everything is known.
    let text = r#"=== tsconfig.json
{ "compilerOptions": { "strict": true, "module": "esnext", "moduleResolution": "bundler", "types": [] }, "include": ["src"] }
=== node_modules/kit/package.json
{ "name": "kit", "version": "1.0.0", "types": "index.d.ts" }
=== node_modules/kit/index.d.ts
export interface Kit { total: number }
export interface KitBox<T> { of: T }
export declare function take(one: Kit): void;
=== src/cart.ts
export interface Cart { total: number } // is:Cart/total
export declare function show(one: Cart): void;
export declare function same<T>(one: T): T;
export declare function run<T>(one: T, by: (one: T) => void): void;
=== src/main.ts
import { type Kit, type KitBox, take } from "kit";
import { type Cart, run, same, show } from "./cart";
declare function packs<T>(one: T, by: (box: KitBox<T>) => void): void;
run({ total: 1 }, take); // other:Cart/total
take(same({ total: 1 })); // other:Cart/total
export const kit: Kit = same({ total: 1 }); // other:Cart/total
packs({ total: 1 }, (box: { of: Kit }) => {}); // other:Cart/total
packs({ total: 1 }, (box: { of: Cart }) => {}); // more:Cart/total
run({ total: 1 }, show); // more:Cart/total
"#;
    check(text, false);
    each_alone(text);
}

/// Where the compiler writes down a name like `__typename`, it puts another underscore in front of it.
#[test]
fn references_to_a_name_with_two_underscores() {
    let text = include_str!("../traps/unseen.txt");
    check(&text.replace("total", "__total"), false);
}

/// `show.call(shop, { total: 1 })`, `setTimeout(show, 100, { total: 1 })`: the function that takes the object is given to the one
/// that is called. The compiler makes a type from the object itself then, and its own search says nothing.
#[test]
fn references_behind_a_function_that_calls_another_one() {
    check(include_str!("../traps/bound.txt"), false);
    each_alone(include_str!("../traps/bound.txt"));
    renamed(include_str!("../traps/bound.txt"));
}

/// `run({ by: show }, { total: 1 })`: also when the function stands in something else, or takes only a part of the values.
#[test]
fn references_beside_a_function() {
    check(include_str!("../traps/beside.txt"), false);
    each_alone(include_str!("../traps/beside.txt"));
    renamed(include_str!("../traps/beside.txt"));
}

/// Functions with several forms or with type parameters of their own, members that can be missing, and types that are made with the
/// same alias. It is about how two types are compared, not about what is loaded, so no line is asked alone.
#[test]
fn references_between_two_types() {
    check(include_str!("../traps/facing.txt"), false);
    renamed(include_str!("../traps/facing.txt"));
}

/// `omitted(cart, { total: 1 })` for a `<T, S extends Omit<T, "id">>(of: T, by: S)`: another value says what the object has to
/// fit. And what a template with a tag gets goes to a function as well.
#[test]
fn references_with_a_bound_from_another_type() {
    check(include_str!("../traps/extends.txt"), false);
    each_alone(include_str!("../traps/extends.txt"));
    renamed(include_str!("../traps/extends.txt"));
}

/// Somebody is still writing these objects. They have no `name` yet, and so they fit nothing.
#[test]
fn references_in_objects_that_are_not_ready() {
    check(
        r#"=== tsconfig.json
{ "compilerOptions": { "strict": true, "types": [] }, "include": ["src"] }
=== src/cart.ts
export interface Cart { total: number; name: string; } // is:Cart/total
export declare function show(cart: Cart): void;
export declare function same<T>(one: T): T;
export declare function giver<T>(one: T): () => T;
export declare function perhaps<T>(by: ((one: T) => void) | undefined, one: T): void;
=== src/main.ts
import { giver, perhaps, same, show, type Cart } from "./cart";
perhaps(show, { total: 1 }); // use:Cart/total
export const cart: Cart | undefined = same({ total: 1 }); // more:Cart/total
export const give: () => Cart | undefined = giver({ total: 1 }); // more:Cart/total
"#,
        false,
    );
}

/// `both({ total: 1 }, { total: 2 }, show, tell)`: each of the two has to fit something of its own.
#[test]
fn references_beside_other_objects() {
    check(include_str!("../traps/objects.txt"), false);
    renamed_together(include_str!("../traps/objects.txt"));
}

/// Nobody goes through all types of such a call, and what the last one asks is not known then. Calls inside of calls cost no
/// more than others: what one of them asks counts only once for all those around it.
#[test]
fn references_beside_very_many_functions() {
    let all =
        |member: &str| -> String { (0..5100).map(|at| format!("by{at}{member}; ")).collect() };
    let (takes, gives) = (all(": (...all: A) => void"), all("(one: unknown): void"));
    let objects = "{ total: 1 }, ".repeat(2600);
    let nested = "gather(asking({ total: 1 }, show), ".repeat(20);
    let ends = ")".repeat(20);
    let text = format!(
        "=== tsconfig.json
{{ \"compilerOptions\": {{ \"strict\": true, \"types\": [] }}, \"include\": [\"src\"] }}
=== src/cart.ts
export interface Cart {{ total: number; }} // is:Cart/total
export declare const many: {{ {gives} last(one: Cart): void; }};
export declare function run<A extends unknown[]>(by: {{ {takes} last: (...all: A) => void; }}, ...all: A): void;
export interface Held<T> {{ {gives} last: (one: T) => void; }}
export declare function held<T, H extends Held<T>>(by: H, one: T): void;
export declare function every<T>(by: (one: T) => void, ...all: T[]): void;
export declare const show: (cart: Cart) => void;
export declare function asking<T>(one: T, by: (one: T) => void): T;
export declare function gather<T>(one: T, two: T): T;
=== src/main.ts
import {{ asking, every, gather, held, many, run, show, type Cart }} from \"./cart\";
run(many, {{ total: 1 }}); // open:Cart/total
/** Only one of these functions has something to do with the object. */
held(many, {{ total: 1 }}); // more:Cart/total
/** So many objects may have as many pairs. */
every((cart: Cart) => {{}}, {objects}); // more:Cart/total
{nested}asking({{ total: 1 }}, show){ends}; // more:Cart/total
"
    );
    // The same where nobody finds the other value.
    let gone = "import { gone } from \"gone\";\nrun(gone, { total: 1 }); // open:Cart/total\n";
    check(&format!("{text}{gone}"), false);
    renamed(&text);
}

/// `const all: Cart[] = [...(isFull ? [{ total: 1 }] : [])]`: the compiler does not say what it expects in there, and its own
/// search says nothing.
#[test]
fn references_in_a_list_that_is_spread() {
    check(include_str!("../traps/spread.txt"), false);
    each_alone(include_str!("../traps/spread.txt"));
    renamed(include_str!("../traps/spread.txt"));
    // Each of the two types can take the object, so that another name in one of them breaks nothing.
    check(
        r#"=== tsconfig.json
{ "compilerOptions": { "strict": true, "types": [] }, "include": ["src"] }
=== src/cart.ts
export interface Cart { total: number; } // is:Cart/total
export interface Order { total: number; sent?: boolean; } // is:Order/total
export declare const isFull: boolean;
export const all: (Cart | Order)[] = [...(isFull ? [{ total: 1 }] : [])]; // more:Cart/total more:Order/total
"#,
        false,
    );
    // The key `[name]` can have every name, but it does not mean the one without a letter.
    // What has that one has to fit what stands for every name, too.
    check(
        r#"=== tsconfig.json
{ "compilerOptions": { "strict": true, "types": [] }, "include": ["src"] }
=== src/cart.ts
export interface Cart { total: number; } // is:Cart/total
export interface Order { total: number; sent?: boolean; } // is:Order/total
export interface Shelf { ""?: Order; [name: string]: Cart | undefined; }
export declare const isFull: boolean;
export declare const name: string;
export const all: Shelf[] = [...(isFull ? [{ [name]: { total: 1 } }] : [])]; // more:Cart/total
export const others: Shelf[] = [...(isFull ? [{ "": { total: 1 } }] : [])]; // more:Cart/total more:Order/total
"#,
        false,
    );
}

/// The same behind some keys that are values, and in what a `get` gives back.
#[test]
fn references_where_the_compiler_says_nothing() {
    check(include_str!("../traps/unsaid.txt"), false);
    each_alone(include_str!("../traps/unsaid.txt"));
    renamed(include_str!("../traps/unsaid.txt"));
}

/// `new Set([order, { total: 1 }])`: the type is made from both, and the compiler says that it expects one like `order` or one
/// like the object itself.
#[test]
fn references_together_with_values_of_other_types() {
    check(include_str!("../traps/together.txt"), false);
    each_alone(include_str!("../traps/together.txt"));
    renamed(include_str!("../traps/together.txt"));
}

/// `({ start } = require("./app"))`: tests take a name anew each time, without `const` in front.
#[test]
fn references_behind_a_pattern_without_a_declaration() {
    check(include_str!("../traps/taken.txt"), false);
    each_alone(include_str!("../traps/taken.txt"));
}

/// Somebody has moved or renamed a file, and others still import it by its old path. Or a build makes it.
#[test]
fn references_behind_a_file_that_is_not_there() {
    for text in [
        include_str!("../traps/gone.txt"),
        include_str!("../traps/renamed.txt"),
    ] {
        check(text, false);
        each_alone(text);
    }
    // Here the uses need the lines that pass the name on.
    check(include_str!("../traps/nowhere.txt"), false);
}

/// A link in a comment leads to what has the name in that file, also when it holds for everyone.
#[test]
fn references_in_the_links_of_comments() {
    check(include_str!("../traps/links.txt"), false);
    each_alone(include_str!("../traps/links.txt"));
}

/// In every app `@/cart` means another file. That one of them has it says nothing about the imports of the others, so
/// the answers are the same without that app.
#[test]
fn references_beside_an_app_with_the_same_short_paths() {
    let text = include_str!("../traps/apps.txt");
    check(text, false);
    let parts = text.split_inclusive("\n=== ");
    let others = parts.filter(|part| !part.starts_with("apps/shop/"));
    check(&others.collect::<String>(), false);
}

/// Not every path that leads nowhere is a gap: the templates of an agent are waiting to be copied, and a package from
/// elsewhere can have the scope of those in the repository.
#[test]
fn references_beside_templates() {
    check(include_str!("../traps/templates.txt"), false);
    each_alone(include_str!("../traps/templates.txt"));
}

/// A test of a rule for code has the code as a text. That hands nothing on, so an import beside it that leads nowhere has
/// nothing to do with the symbol.
#[test]
fn references_beside_code_that_is_only_text() {
    check(include_str!("../traps/strings.txt"), false);
}

/// Code in a line that begins like a comment, and types in one.
#[test]
fn references_in_lines_that_begin_like_a_comment() {
    check(include_str!("../traps/noted.txt"), false);
}

/// Whoever gives a member or an export another name has to change the texts that name it, too.
#[test]
fn references_in_texts() {
    check(include_str!("../traps/sight.txt"), false);
    check(include_str!("../traps/texts.txt"), false);
    check(include_str!("../traps/keyof.txt"), false);
    each_alone(include_str!("../traps/keyof.txt"));
}

/// The same in every form in which somebody can write it, and no other file says that the two have to do with each
/// other.
#[test]
fn references_behind_a_file_that_nobody_knows() {
    check(include_str!("../traps/forms.txt"), false);
    each_alone(include_str!("../traps/forms.txt"));
}

/// Git ignores what a build has made. The compiler reads it all the same.
#[test]
fn references_behind_a_file_that_git_ignores() {
    check(include_str!("../traps/ignored.txt"), false);
    each_alone(include_str!("../traps/ignored.txt"));
}

/// Where the compiler wants to read a file while it answers.
#[test]
fn references_with_a_file_that_is_wanted_late() {
    check(include_str!("../traps/late.txt"), true);
}

/// A build lies on the disk of everyone who works on a package. Its files say nothing about what they were made from.
#[test]
fn references_behind_a_build() {
    check(include_str!("../traps/built.txt"), false);
    each_alone(include_str!("../traps/built.txt"));
}

/// Tests import what others get of a package. Nothing is built, or what is built declares everything once more. But a
/// build makes it of a source, and there the import leads.
#[test]
fn references_behind_what_a_build_makes() {
    for text in [
        include_str!("../traps/behind.txt"),
        // The same by the folder of the package: `../..`.
        include_str!("../traps/folder.txt"),
    ] {
        check(text, false);
        each_alone(text);
    }
}

/// Names that stay in their file, `#total`, and private members.
#[test]
fn references_inside_of_a_file() {
    check(include_str!("../traps/inside.txt"), false);
}

/// What only a class can use, in code that nobody checks.
#[test]
fn references_that_nobody_checks() {
    check(include_str!("../traps/unchecked.txt"), false);
}

/// Every kind of declaration that there is.
#[test]
fn references_to_everything() {
    check(include_str!("../traps/kinds.txt"), true);
}

/// Where the compiler takes one of several ways, and does not say that it lacks what decides which one.
#[test]
fn references_behind_a_choice() {
    check(include_str!("../traps/chosen.txt"), false);
}

/// Where the compiler compares types to choose, or to drop one of a union.
#[test]
fn references_behind_a_comparison() {
    check(include_str!("../traps/compared.txt"), false);
    check(include_str!("../traps/joined.txt"), false);
}

/// A value can be one part of a union, and what is assigned to it says which one.
#[test]
fn references_behind_a_part_of_a_union() {
    check(include_str!("../traps/picked.txt"), false);
}

/// Where a type is missing the compiler expects nothing of an object, and does not say so.
#[test]
fn references_behind_an_expected_type() {
    check(include_str!("../traps/expected.txt"), false);
}

/// A module can be an object, too: `default` and `total` in `mock("./cart", () => ({ default: load, total: 1 }))` mean what
/// it exports, or something else. Only a package or a file without these names says it.
#[test]
fn references_with_a_key_that_can_be_a_name_of_a_module() {
    check(include_str!("../traps/keys.txt"), false);
    each_alone(include_str!("../traps/keys.txt"));
}

/// The compiler makes a type from an object, and then the key there is the only declaration of its property. Only what is
/// expected of the type says which one it should be.
#[test]
fn references_from_which_a_type_is_made() {
    check(include_str!("../traps/inferred.txt"), false);
}

#[test]
fn each_reference_from_which_a_type_is_made() {
    each_alone(include_str!("../traps/inferred.txt"));
}

#[test]
fn a_type_without_its_property() {
    renamed(include_str!("../traps/inferred.txt"));
}

/// A type seems not to have a name, because the small library has only a part of it, or because another file adds
/// it. The compiler then chooses by `any`.
#[test]
fn references_behind_an_absent_name() {
    check(include_str!("../traps/absent.txt"), false);
}

/// The compiler makes a type out of others, on a way that the walk does not follow, or does not find out what stands
/// for a type parameter, and then takes something else for it.
#[test]
fn references_behind_a_guess() {
    check(include_str!("../traps/guessed.txt"), false);
    check(include_str!("../traps/indexed.txt"), false);
}

/// The compiler finds a type by a key or in what a function is given, so no name leads to it, and nobody has loaded
/// what it extends.
#[test]
fn references_behind_a_key() {
    check(include_str!("../traps/keyed.txt"), false);
    each_alone(include_str!("../traps/keyed.txt"));
    check(include_str!("../traps/picked-by-key.txt"), false);
    each_alone(include_str!("../traps/picked-by-key.txt"));
    check(include_str!("../traps/several-keys.txt"), false);
    each_alone(include_str!("../traps/several-keys.txt"));
}

/// The compiler uses something without its name: a constructor, `then` and `next`, and the member of a class that says what
/// its tag takes.
#[test]
fn references_without_a_name() {
    check(include_str!("../traps/nameless.txt"), false);
    each_alone(include_str!("../traps/nameless.txt"));
}

/// What stands around a name says what it is: a test in front of it, a pattern that nobody declares, what a decorator
/// belongs to, and what goes through something step by step.
#[test]
fn references_that_their_place_decides() {
    check(include_str!("../traps/in-place.txt"), false);
    each_alone(include_str!("../traps/in-place.txt"));
}

/// Another file adds to a type, although nothing imports that file, and the compiler chooses something else, or finds
/// one more form of a function, or a member that hides the one of a base.
#[test]
fn references_behind_a_type_that_grows() {
    for text in [
        include_str!("../traps/switched.txt"),
        include_str!("../traps/grown.txt"),
        // A file on the way has another name now, or Git ignores it.
        include_str!("../traps/lost.txt"),
    ] {
        check(text, false);
        each_alone(text);
    }
}

/// Several projects have the same file, and not all of them have the file that adds to a type.
#[test]
fn references_in_several_projects() {
    check(include_str!("../traps/several.txt"), false);
    each_alone(include_str!("../traps/several.txt"));
}

/// Functions of packages and of the library hand on what they are given, and what holds for everyone comes back out
/// of them.
#[test]
fn references_behind_a_package() {
    check(include_str!("../traps/handed.txt"), false);
}

/// What a file declares for everyone, only the files of a project know that has it.
#[test]
fn references_to_what_holds_for_everyone() {
    check(include_str!("../traps/everyone.txt"), false);
    each_alone(include_str!("../traps/everyone.txt"));
}

/// A file that no project has says nothing to the others, and as long as nobody can read a config it is not certain
/// which files its project has.
#[test]
fn references_to_what_holds_for_nobody() {
    check(include_str!("../traps/stray.txt"), false);
    check(include_str!("../traps/generated.txt"), false);
}

/// A config that is not there matters only for a name of which nothing else says what it is.
#[test]
fn references_beside_a_config_that_is_not_there() {
    check(include_str!("../traps/hidden.txt"), false);
}

/// Some tools make a config that says the same about their short paths in every project. So these lead somewhere before the
/// tool has run.
#[test]
fn references_by_the_short_paths_of_a_tool() {
    check(include_str!("../traps/usual.txt"), false);
}

/// Which of several signatures a call takes nobody knows without the type of what it gets.
#[test]
fn references_behind_a_call_with_several_signatures() {
    check(include_str!("../traps/chosen-signature.txt"), false);
}

/// What a file and a package both declare for everyone is one thing, also where a file only adds a type.
#[test]
fn references_to_what_a_package_declares_too() {
    check(include_str!("../traps/shared.txt"), false);
    each_alone(include_str!("../traps/shared.txt"));
}

/// Several files say what `import logo from "./logo.png"` means, and which of them counts depends on the config.
#[test]
fn references_to_a_pattern_that_several_files_declare() {
    let text = include_str!("../traps/wildcards.txt");
    check(text, false);
    // The search of the compiler does not find the uses of such a default export, but it knows what an import means.
    let (project, marks) = write(text);
    let context = project.context();
    let disk = Disk::new(&context);
    let complete = Complete::load(&context, &disk);
    for (key, marks) in &marks {
        let symbol = marked(key, marks);
        let Said { uses, open, .. } = ask(&project.context(), &symbol).unwrap();
        let uses = uses
            .into_iter()
            .filter(|place| place.path != symbol.place.path);
        let open = open.into_iter().filter_map(|open| {
            let path = open.path;
            open.at.map(|at| Place { path, at })
        });
        let places = uses.map(|place| (place, true));
        for (place, is_use) in places.chain(open.map(|place| (place, false))) {
            let leads = complete.leads(&place, &symbol.place);
            assert_eq!(leads, is_use, "{key}: {place}");
        }
    }
    drop(complete);
    context.finish();
}

#[test]
fn each_reference_to_a_pattern_that_several_files_declare() {
    each_alone(include_str!("../traps/wildcards.txt"));
}

/// Files can say for everyone which elements a tag can name, or add them to a package.
#[test]
fn references_to_elements() {
    check(include_str!("../traps/elements.txt"), false);
    each_alone(include_str!("../traps/elements.txt"));
}

/// What `paths` say counts more than the package of that name.
#[test]
fn references_with_a_pattern_in_a_config() {
    check(include_str!("../traps/pattern.txt"), false);
}

/// In two packages the same path can mean different files, and one of them can use the other. An import in a package
/// that a build makes means what the config of that package says, whoever uses it.
#[test]
fn references_with_the_same_pattern_in_two_configs() {
    check(include_str!("../traps/aliases.txt"), false);
}

/// What a bundler makes of a package can use it without the endings that Node wants to see in an import.
#[test]
fn references_to_a_package_for_a_bundler() {
    check(include_str!("../traps/bundled.txt"), false);
}

/// The name of a package can look like a file: `chart.js`. And an import can name a file of the package with every
/// ending that the compiler knows.
#[test]
fn references_to_a_package_with_an_ending() {
    check(include_str!("../traps/ending.txt"), false);
}

/// A file can say in a comment where its tags come from, and that counts more than the config.
#[test]
fn references_to_the_tags_of_a_comment() {
    check(include_str!("../traps/told.txt"), false);
}

/// What a file adds to a package can come in by every import that leads out of the repository.
#[test]
fn references_to_what_is_added_to_a_package() {
    check(include_str!("../traps/augmented.txt"), false);
    each_alone(include_str!("../traps/augmented.txt"));
    check(include_str!("../traps/not-installed.txt"), false);
}

/// Script imports have declarations. Much of the template code stands in quotation marks, like texts for people.
#[test]
fn references_in_files_of_frameworks() {
    check(include_str!("../traps/frameworks.txt"), false);
}

/// A word in a comment or in a text is no name, in no part of such a file. An attribute of an element is one of the
/// browser, unless the repository says which elements there are. What holds for everyone can be called in a text, too.
#[test]
fn references_beside_the_texts_of_pages() {
    check(include_str!("../traps/pages.txt"), false);
    check(include_str!("../traps/pages-run.txt"), false);
    check(include_str!("../traps/pages-told.txt"), false);
    check(include_str!("../traps/pages-described.txt"), false);
}

/// A BOM, CRLF and an astral character before the use must leave the page column in characters.
#[test]
fn a_use_in_a_page_keeps_its_column() {
    let text = "=== cart.ts
export interface Cart { total: number } // is:Cart/total
=== Row.vue
\u{feff}<script setup lang=\"ts\">\r\nimport type { Cart } from './cart';\r\ndeclare const row: Cart;\r\nconst label = '😀' + row.total;\r\n</script>\r\n<template><p>😀{{ row.total }}</p></template>";
    let (project, marks) = write(text);
    let symbol = marked("Cart/total", &marks["Cart/total"]);
    let context = project.context();
    let answer = ask(&context, &symbol).unwrap();
    let places: Vec<_> = answer
        .uses
        .iter()
        .filter(|one| one.path.as_str() == "Row.vue")
        .map(|one| one.at)
        .collect();
    assert_eq!(
        places,
        [Position::new(4, 25).unwrap(), Position::new(6, 22).unwrap()]
    );
    context.finish();
}

/// A typed script can also use declarations supplied by its framework. Local names take precedence.
#[test]
fn references_in_the_scripts_of_pages() {
    check(include_str!("../traps/pages-scripts.txt"), false);
    check(include_str!("../traps/pages-globals.txt"), false);
    check(include_str!("../traps/pages-render.txt"), false);
    check(include_str!("../traps/pages-target.txt"), false);
    check(include_str!("../traps/pages-supplied.txt"), false);
    check(include_str!("../traps/pages-ignored-imports.txt"), false);
}

/// What a page declares itself is no member of a type from elsewhere: its variables, its props, and what has their types.
/// Everything else that has the same name there stays open.
#[test]
fn references_beside_the_own_names_of_pages() {
    check(include_str!("../traps/pages-own.txt"), false);
    check(include_str!("../traps/pages-object.txt"), false);
}

/// An element of the browser takes what the types of the framework say, and an attribute has one name. So `<p title>` and
/// `<Cart aria-title>` have nothing to do with a member `title`, but `<Cart title>` can have it.
#[test]
fn references_beside_the_tags_of_pages() {
    check(include_str!("../traps/pages-tags.txt"), false);
    check(include_str!("../traps/pages-elements.txt"), false);
}

/// What the repository gives to a type of a package, an element or a component of that package can take. All names between
/// that type and the one of the question count, and not that a file has both.
#[test]
fn references_beside_additions_for_pages() {
    check(include_str!("../traps/pages-additions.txt"), false);
}

/// A component that declares the prop `total` itself takes no member of a type from elsewhere. That counts when every
/// component that the tag can mean does it.
#[test]
fn references_beside_the_components_of_pages() {
    check(include_str!("../traps/pages-props.txt"), false);
}

/// Nobody imports these components: a tool finds them in the folders of an app, or a script registers them for all pages.
#[test]
fn references_beside_the_called_components_of_pages() {
    check(include_str!("../traps/pages-called.txt"), false);
    check(include_str!("../traps/pages-registered.txt"), false);
}

/// In SvelteKit a page gets what the `load` beside it returns, and those of the layouts above. Its types say no more.
#[test]
fn references_in_the_files_of_a_route() {
    check(include_str!("../traps/routes.txt"), false);
    check(include_str!("../traps/pages-forwarded.txt"), false);
}

/// Tools can load modules without import statements. The type behind an untyped lookup stays open.
#[test]
fn references_through_a_collection_of_modules() {
    check(include_str!("../traps/loaders.txt"), false);
}

/// Templates of Angular, and templates that are texts in a file. Nobody can say what a name in them means, so
/// each place with it is open. The lines with `<!-- crlf -->` end with `CRLF`.
#[test]
fn references_in_templates_of_angular() {
    let text = include_str!("../traps/angular.txt");
    check(&text.replace("<!-- crlf -->\n", "<!-- crlf -->\r\n"), false);
}

/// A tool like Nuxt brings names into files that import nothing.
#[test]
fn references_without_an_import() {
    check(include_str!("../traps/unimported.txt"), false);
}

/// It brings something from a package only into the apps that name this package: `@shop/site` is not `shop`.
#[test]
fn references_in_the_apps_that_name_a_package() {
    check(include_str!("../traps/named-packages.txt"), false);
}

/// Of two types that are alike the compiler keeps the one from the file that it has read first.
#[test]
fn references_to_members_of_types_that_are_alike() {
    check(include_str!("../traps/alike.txt"), false);
    each_alone(include_str!("../traps/alike.txt"));
    check(include_str!("../traps/order.txt"), false);
    each_alone(include_str!("../traps/order.txt"));
    check(include_str!("../traps/circle.txt"), false);
    each_alone(include_str!("../traps/circle.txt"));
}

#[test]
fn each_reference_behind_a_guess() {
    each_alone(include_str!("../traps/guessed.txt"));
    each_alone(include_str!("../traps/indexed.txt"));
}

#[test]
fn each_reference_behind_a_package() {
    each_alone(include_str!("../traps/handed.txt"));
    each_alone(include_str!("../traps/absent.txt"));
}

#[test]
fn each_reference_behind_a_choice() {
    each_alone(include_str!("../traps/chosen.txt"));
    each_alone(include_str!("../traps/joined.txt"));
}

#[test]
fn each_reference_behind_a_comparison() {
    each_alone(include_str!("../traps/compared.txt"));
}

/// Here so much decides that nobody looks at all of it before everything is loaded.
#[test]
fn references_behind_many_types() {
    let lines = |line: &dyn Fn(u32) -> String| (0..9000).map(line).collect::<String>();
    let text = include_str!("../traps/many.txt");
    let text = text.replace("/* types */", &lines(&|n| format!("type T{n} = Last; ")));
    let text = text.replace("/* narrow */", &lines(&|n| format!("t{n}: First; ")));
    let text = text.replace("/* wide */", &lines(&|n| format!("t{n}: T{n}; ")));
    check(&text, false);
}

#[test]
fn references_behind_a_long_way() {
    check(include_str!("../traps/walk.txt"), true);
}

/// Declarations that share a name in a module, and names that a module gives away only by another name.
#[test]
fn references_to_merged_and_renamed() {
    let text = include_str!("../traps/merged.txt");
    check(text, false);
    each_alone(text);
    // `const theme` + `export type theme` puts `themeMod.theme` in `related` for `Complete`;
    // verify the engine still finds it rather than dropping it as `Reach::Renamed`.
    let (project, marks) = write(text);
    let context = project.context();
    for (key, needle) in [("theme", "themeMod.theme"), ("light", "lightMod.light")] {
        let Said { uses, open, .. } = ask(&context, &marked(key, &marks[key])).unwrap();
        // There the whole module goes on, and with it the default export.
        let is_whole = |open: &Open| open.path.as_str() == "src/shelf.ts";
        assert!(open.iter().all(is_whole), "{key}: {open:?}");
        let found = uses.iter().any(|place| {
            let line = context.read(&place.path).unwrap();
            line.as_str()
                .lines()
                .nth(place.at.line() as usize - 1)
                .is_some_and(|line| line.contains(needle))
        });
        assert!(found, "{key}: missing `{needle}` in {uses:?}");
    }
    context.finish();
}
