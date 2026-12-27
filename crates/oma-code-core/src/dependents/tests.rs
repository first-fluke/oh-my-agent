//! The files of these tests are in a small language of their own, with one statement in each line:
//!
//! - `import total as sum, Cart from cart`, `import * as cart from cart` and `import cart` take something from `cart.ts`,
//! - `pass total from cart` and `pass * from cart` hand it on,
//! - `type Cart = total: Money, count: number` declares something with members, and `const total = Cart 3` something else.
//!   With `export` in front others can import it, and with `global` they need not,
//! - `use total cart.total` is code.

use super::*;
use crate::testing::Project;

fn surface(text: &str) -> Surface {
    let mut all = Surface::default();
    for line in text.lines().map(str::trim).filter(|line| !line.is_empty()) {
        let (first, rest) = line.split_once(' ').unwrap();
        match first {
            "import" | "pass" => take(&mut all, first == "pass", rest),
            "use" => all.uses.join(uses(rest)),
            _ => declare(&mut all, line),
        }
    }
    all
}

fn take(all: &mut Surface, is_passed: bool, rest: &str) {
    let (names, path) = rest.rsplit_once(" from ").unwrap_or(("", rest));
    let brings = all.imports.entry(path.to_owned()).or_default();
    for name in names.split(", ") {
        let (name, here) = name.split_once(" as ").unwrap_or((name, name));
        let hidden = format!("pass {here}");
        brings.insert(match (name, is_passed) {
            ("", _) => Brings::Nothing,
            ("all", false) => Brings::All {
                but: BTreeSet::from(["hidden".to_owned()]),
            },
            ("*", true) => Brings::Names {
                but: BTreeSet::new(),
            },
            ("*", false) => Brings::Object(here.to_owned()),
            (name, _) => {
                let mut inside = here.to_owned();
                if is_passed {
                    all.exports.insert(here.to_owned(), hidden.clone());
                    inside = hidden;
                }
                Brings::One {
                    name: name.to_owned(),
                    here: inside,
                }
            }
        });
    }
}

fn declare(all: &mut Surface, line: &str) {
    let (names, value) = line.split_once(" = ").unwrap();
    let mut words: Vec<_> = names.split(' ').collect();
    let (name, sort) = (words.pop().unwrap(), words.pop().unwrap());
    let is_type = sort == "type";
    let member = |member: &str| {
        let (name, type_) = member.split_once(": ")?;
        Some((name.to_owned(), format!(" {type_}")))
    };
    let shape = Shape {
        text: format!(" {}", value.replace([':', ','], "")),
        uses: uses(&value.replace([':', ','], "")),
        members: match is_type {
            true => value.split(", ").filter_map(member).collect(),
            false => BTreeMap::new(),
        },
        is_value: !is_type,
        is_type,
    };
    let is_for_all = words == ["global"];
    let declared = if is_for_all {
        &mut all.everywhere
    } else {
        &mut all.declared
    };
    declared.entry(name.to_owned()).or_default().join(shape);
    if words == ["export"] {
        all.exports.insert(name.to_owned(), name.to_owned());
    }
}

fn uses(text: &str) -> Uses {
    let mut uses = Uses::default();
    for word in text.split_whitespace() {
        match word.split_once('.') {
            Some((name, part)) => uses.add(name, Taken::part(part)),
            None => uses.add(word, Taken::All),
        }
    }
    uses
}

/// A path means the file with this name. Nobody can read a file with `???` in it.
struct Toy(BTreeMap<ProjectPath, String>);

impl Links for Toy {
    fn importers(&self, file: &ProjectPath) -> Vec<ProjectPath> {
        let path = file.as_str().trim_end_matches(".ts");
        let files = self.0.iter();
        let files = files.filter(|(_, text)| text.contains("???") || text.contains(path));
        files.map(|(file, _)| file.clone()).collect()
    }

    fn targets(&self, path: &str, _: &ProjectPath) -> Vec<ProjectPath> {
        let file = at(path);
        self.0
            .contains_key(&file)
            .then_some(file)
            .into_iter()
            .collect()
    }

    fn leads(&self, path: &str, _: &ProjectPath, file: &ProjectPath) -> bool {
        at(path) == *file
    }

    fn read(&self, files: &[ProjectPath]) -> Result<Vec<Option<Surface>>, Refusal> {
        let texts = files.iter().map(|file| &self.0[file]);
        let texts = texts.map(|text| (!text.contains("???")).then(|| surface(text)));
        Ok(texts.collect())
    }
}

fn at(name: &str) -> ProjectPath {
    ProjectPath::new(&format!("{name}.ts")).unwrap()
}

/// The files that use what has changed, in their order. `files` are those of today, and `before` has what some of them
/// were. An empty text stands for a file that is not there.
fn reached(before: &[(&str, &str)], files: &[(&str, &str)]) -> Vec<String> {
    let there = files.iter().filter(|(_, text)| !text.is_empty());
    let there: Vec<_> = there
        .map(|(name, text)| (format!("{name}.ts"), *text))
        .collect();
    let there: Vec<_> = there
        .iter()
        .map(|(name, text)| (name.as_str(), *text))
        .collect();
    let project = Project::new(&there);
    let now: BTreeMap<_, _> = files.iter().map(|(name, text)| (at(name), *text)).collect();
    let read = |text: &str| (!text.is_empty()).then(|| surface(text));
    let changed = before.iter().map(|(name, was)| {
        let now = now.get(&at(name)).copied().unwrap_or_default();
        let (was, is) = (read(was), read(now));
        (at(name), Difference::new(was.as_ref(), is.as_ref()))
    });
    found(&project, now.clone(), &changed.collect())
}

fn found(
    project: &Project,
    now: BTreeMap<ProjectPath, &str>,
    changed: &BTreeMap<ProjectPath, Difference>,
) -> Vec<String> {
    let there = now.into_iter().filter(|(_, text)| !text.is_empty());
    let toy = Toy(there.map(|(file, text)| (file, text.to_owned())).collect());
    let context = project.context();
    let found = dependents(&context, Language::TypeScript, &toy, changed).unwrap();
    let Found::Complete(files) = found else {
        panic!("{found:?}")
    };
    let files = files.into_items().into_iter();
    files
        .map(|file| file.as_str().trim_end_matches(".ts").to_owned())
        .collect()
}

#[test]
fn what_nobody_else_sees_is_no_difference() {
    let is_nothing =
        |was: &str, is: &str| Difference::new(Some(&surface(was)), Some(&surface(is))).is_nothing();
    let cart = "export type Cart = total: Money\nconst rate = 3";
    assert!(is_nothing(cart, cart));
    assert!(is_nothing(cart, &cart.replace('3', "4")));
    assert!(is_nothing(cart, &format!("use rate\n{cart}")));
    assert!(!is_nothing(cart, &cart.replace("Money", "number")));
    // What others see shows a declaration that they do not see themselves.
    let sum = "export const sum = rate";
    assert!(!is_nothing(
        &format!("{cart}\n{sum}"),
        &format!("{}\n{sum}", cart.replace('3', "4")),
    ));
    assert!(Difference::new(None, None).is_nothing());
    assert!(!Difference::new(None, Some(&Surface::default())).is_nothing());
}

#[test]
fn it_is_used_and_not_only_imported() {
    let files = [
        ("cart", "export const total = b\nexport const count = 1"),
        ("page", "import total from cart\nuse total"),
        ("list", "import count from cart\nuse count"),
        ("only", "import total from cart"),
        ("other", "import total from money\nuse total"),
    ];
    let was = "export const total = a\nexport const count = 1";
    assert_eq!(reached(&[("cart", was)], &files), ["page"]);
}

#[test]
fn it_goes_by_other_names() {
    let files = [
        ("cart", "export const total = b\nexport const count = 1"),
        ("index", "pass * from cart\npass total as sum from cart"),
        ("renamed", "import total as all from cart\nuse all"),
        ("object", "import * as cart from cart\nuse cart.total"),
        ("whole", "import * as cart from cart\nuse cart"),
        ("behind", "import sum from index\nuse sum"),
        ("star", "import total from index\nuse total"),
        ("both", "import * as all from index\nuse all.sum"),
        ("count", "import * as cart from cart\nuse cart.count"),
        ("same", "import count from index\nuse count"),
    ];
    let was = "export const total = a\nexport const count = 1";
    assert_eq!(
        reached(&[("cart", was)], &files),
        ["object", "renamed", "whole", "star", "behind", "both"]
    );
}

#[test]
fn what_shows_it_hands_it_on() {
    let files = [
        ("cart", "export type Cart = total: number"),
        (
            "make",
            "import Cart from cart\nexport const make = Cart\nexport const log = text\nconst hidden = Cart",
        ),
        ("page", "import make from make\nexport const page = make"),
        ("log", "import log from make\nuse log"),
        ("app", "import page from page\nuse page"),
        // What it does inside is its own affair.
        (
            "quiet",
            "import make from make\nuse make\nexport const quiet = text",
        ),
        ("last", "import quiet from quiet\nuse quiet"),
    ];
    let was = "export type Cart = total: Money";
    assert_eq!(reached(&[("cart", was)], &files), ["quiet", "app"]);
}

#[test]
fn an_import_alone_can_be_wrong() {
    let files = [
        ("cart", "export type total = b\nexport const added = 1"),
        ("gone", "import count from cart"),
        ("sort", "import total from cart"),
        ("waits", "import added from cart"),
        ("passes", "pass count from cart"),
        ("same", "import rate from cart"),
        ("star", "pass * from cart"),
        ("behind", "import count from star"),
    ];
    let was = "export const total = b\nexport const count = 1";
    assert_eq!(
        reached(&[("cart", was)], &files),
        ["gone", "passes", "sort", "waits", "behind"]
    );
}

#[test]
fn a_file_can_be_new_or_gone() {
    let cart = "export const total = a";
    let users = [
        ("import", "import cart"),
        ("name", "import other from cart"),
        ("star", "pass * from cart"),
        ("none", "import money"),
        ("behind", "import total from star"),
    ];
    let expected = ["import", "name", "star", "behind"];
    let with = |text| {
        let mut files = users.to_vec();
        files.push(("cart", text));
        files
    };
    assert_eq!(reached(&[("cart", cart)], &with("")), expected);
    assert_eq!(reached(&[("cart", "")], &with(cart)), expected);
}

#[test]
fn a_file_can_be_one_object() {
    let files = [
        ("cart", "use a"),
        ("name", "import total from cart\nuse total"),
        ("object", "import * as cart from cart\nuse cart.total"),
        ("only", "import total from cart"),
    ];
    let whole = |text: &str| {
        let mut all = Surface::default();
        declare(&mut all, &format!("const all = {text}"));
        all.exports.insert(OBJECT.to_owned(), "all".to_owned());
        all
    };
    let project = Project::new(&files.map(|(name, text)| (name, text)));
    let changed = Difference::new(Some(&whole("a")), Some(&whole("b")));
    let now = files.map(|(name, text)| (at(name), text)).into();
    let changed = BTreeMap::from([(at("cart"), changed)]);
    assert_eq!(found(&project, now, &changed), ["name", "object"]);
}

#[test]
fn nobody_knows_what_came_from_elsewhere() {
    let files = [
        ("index", "pass * from cart\nexport const own = 1"),
        ("cart", "export const total = a"),
        ("total", "import total from index"),
        ("own", "import own from index\nuse own"),
        ("object", "import * as all from index\nuse all.total"),
        ("far", "pass * from index"),
        ("behind", "import total from far"),
    ];
    let was = "pass * from order\nexport const own = 1";
    assert_eq!(
        reached(&[("index", was)], &files),
        ["object", "own", "total", "behind"]
    );
    // The order of the paths says nothing.
    let was = "export const own = 1\npass * from cart";
    assert_eq!(reached(&[("index", was)], &files), [""; 0]);
}

#[test]
fn two_files_can_hand_on_the_same_name() {
    let files = |order| {
        [
            ("index", "pass * from cart\npass * from order"),
            ("cart", "export const total = a\nexport const added = 1"),
            ("order", order),
            ("deep", "export const added = 2"),
            ("page", "import * as all from index\nuse all.other"),
        ]
    };
    let was = [("cart", "export const total = a")];
    assert_eq!(reached(&was, &files("export const added = 2")), ["index"]);
    assert_eq!(reached(&was, &files("pass * from deep")), ["index"]);
    assert_eq!(reached(&was, &files("pass * from index")), [""; 0]);
    assert_eq!(reached(&was, &files("export const other = 2")), [""; 0]);
}

#[test]
fn a_ring_of_imports_has_an_end() {
    let files = [
        (
            "cart",
            "import order from order\nexport const cart = order b",
        ),
        (
            "order",
            "import cart from cart\nexport const order = cart\npass * from page",
        ),
        (
            "page",
            "import order from order\nuse order\npass * from order",
        ),
    ];
    let was = "import order from order\nexport const cart = order a";
    assert_eq!(reached(&[("cart", was)], &files), ["page"]);
}

#[test]
fn some_need_no_import() {
    let files = [
        ("globals", "global type Window = cart: Cart, total: number"),
        ("page", "use window.cart"),
        ("list", "use window.other\nexport const list = Window"),
        ("make", "export const make = window.cart"),
        (
            "own",
            "import cart from store\nuse cart\nexport const own = cart",
        ),
        ("app", "import make from make\nuse make"),
        ("last", "import own from own\nuse own"),
        ("none", "use order"),
    ];
    let was = "global type Window = cart: Order, total: number";
    assert_eq!(
        reached(&[("globals", was)], &files),
        ["make", "own", "page", "list", "app", "last"]
    );
}

#[test]
fn the_nearest_come_first() {
    let files = [
        ("shop/cart", "export type Cart = total: number"),
        (
            "shop/a",
            "import Cart from shop/cart\nuse Cart\nexport const a = Cart",
        ),
        ("shop/b.test", "import Cart from shop/cart\nuse Cart"),
        ("shop/deep/c", "import Cart from shop/cart\nuse Cart"),
        ("web/d", "import Cart from shop/cart\nuse Cart cart.total"),
        ("shop/e", "import a from shop/a\nuse a.total"),
        ("tests/f", "import Cart from shop/cart\nuse Cart total"),
    ];
    let was = "export type Cart = total: Money";
    assert_eq!(
        reached(&[("shop/cart", was)], &files),
        [
            "web/d",
            "tests/f",
            "shop/a",
            "shop/deep/c",
            "shop/b.test",
            "shop/e"
        ]
    );
}

#[test]
fn several_files_change_together() {
    let files = [
        ("cart", "export const total = b"),
        (
            "order",
            "import total from cart\nexport const order = total\nexport const own = 2",
        ),
        ("page", "import order from order\nuse order"),
        ("list", "import own from order\nuse own"),
    ];
    let cart = ("cart", "export const total = a");
    let order = (
        "order",
        "import total from cart\nexport const order = total\nexport const own = 1",
    );
    assert_eq!(reached(&[cart], &files), ["page"]);
    assert_eq!(reached(&[cart, order], &files), ["list", "page"]);
}

#[test]
fn the_same_name_can_come_from_another_file() {
    let files = [
        ("index", "pass total from new"),
        ("new", "export const total = a"),
        ("page", "import total from index\nuse total"),
    ];
    assert_eq!(
        reached(&[("index", "pass total from old")], &files),
        ["page"]
    );
    assert_eq!(
        reached(&[("index", "export const total = a")], &files),
        ["page"]
    );
}

#[test]
fn everything_counts_when_nobody_knows_what_was_there() {
    let files = [
        ("cart", "export const total = a\nconst hidden = 1"),
        ("page", "import total from cart\nuse total"),
        ("only", "import total from cart"),
    ];
    let project = Project::new(&[]);
    let now: BTreeMap<_, _> = files.iter().map(|(name, text)| (at(name), *text)).collect();
    let mut changed = BTreeMap::new();
    changed.insert(at("cart"), Difference::unknown(Some(&surface(files[0].1))));
    assert_eq!(found(&project, now.clone(), &changed), ["page"]);
    changed.insert(at("cart"), Difference::unknown(None));
    assert_eq!(found(&project, now, &changed), ["only", "page"]);
}

#[test]
fn a_file_that_nobody_can_read_counts() {
    let files = [("cart", "export const total = b"), ("strange", "???")];
    let was = "export const total = a";
    assert_eq!(reached(&[("cart", was)], &files), ["strange"]);
}

#[test]
fn a_wildcard_can_bring_names_inside_without_passing_them_on() {
    let files = [
        ("cart", "export const total = b\nexport const hidden = b"),
        (
            "inside",
            "import all from cart\nuse total\nexport const sum = total",
        ),
        ("outside", "import total from inside\nuse total"),
        ("uses", "import sum from inside\nuse sum"),
        ("hidden", "import all from cart\nuse hidden"),
    ];
    let old = "export const total = a\nexport const hidden = a";
    assert_eq!(reached(&[("cart", old)], &files), ["inside", "uses"]);
}

#[test]
fn a_quiet_change_needs_no_import_search() {
    use std::sync::Arc;
    let project = Project::new(&[("cart.ts", "export const total = a\nuse log")]);
    let before = SourceText::new("export const total = a");
    let change = Change {
        path: at("cart"),
        before: Before::Text(Arc::new(before)),
    };
    let found = differences(&project.context(), &[change], |_, text| Some(surface(text))).unwrap();
    let Found::Complete(files) = found else {
        panic!("{found:?}")
    };
    assert!(files.into_items().is_empty());
}
