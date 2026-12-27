//! What a file says by itself about the names that it declares.
//!
//! What a module does not export stays in its file, and `#total` stays in its class. `private` leaves to
//! everyone outside of the class only `cart["total"]`, what no compiler sees, `(cart as any).total`, and code
//! that nobody checks. So these questions need nothing of other files, or one look into their texts.

use oma_code_core::{Answer, Context, Flag, Language, ProjectPath, Symbol, SymbolKind, Why, Word};

use crate::class::is_class;
use crate::graph::{self, has_only_declarations, is_mixed, is_module, is_script};
use crate::judge::{Judge, Verdict};
use crate::mixed;
use crate::names::Reach;
use crate::pinned::{Kind, Part};
use crate::program::{self, File, Handle, Reply};
use crate::role::{Role, is_pattern};
use crate::statements::{Statements, in_name};
use crate::tree::Node;

/// Who can use a declaration, as far as its outline and the text say it? This decides what is read while the
/// compiler starts. The syntax tree has the last word, so a wrong guess costs time and nothing else.
pub fn guess(symbol: &Symbol, text: &str, statements: &Statements) -> Reach {
    let has = |flag: Flag| symbol.flags.contains(&flag);
    let is_member = matches!(
        symbol.kind,
        SymbolKind::Method
            | SymbolKind::Field
            | SymbolKind::Getter
            | SymbolKind::Setter
            | SymbolKind::EnumMember
    );
    if symbol.own_name.starts_with('#') {
        return Reach::File;
    }
    if is_member {
        return match has(Flag::Private) {
            true => Reach::Private,
            false => Reach::Holders,
        };
    }
    if has(Flag::Local) {
        return Reach::File;
    }
    let mut passed = statements.exports.iter();
    let is_passed = passed.any(|one| one.from.is_none() && one.there == symbol.own_name);
    let is_exported = [Flag::Exported, Flag::Default, Flag::Global];
    let is_exported = is_passed || is_exported.into_iter().any(has);
    let path = &symbol.place.path;
    let is_inner = match symbol.name == symbol.own_name {
        true => !has_only_declarations(path.as_str()) && is_module(path.as_str(), text),
        // It lies in a namespace. Whether a constructor can be used is a matter of its class.
        false => !has(Flag::Ambient) && symbol.kind != SymbolKind::Constructor,
    };
    match is_inner && !is_exported {
        true => Reach::File,
        false => Reach::Importers,
    }
}

/// How a file gets past `private`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Past {
    /// The compiler has nothing to say about it.
    Quiet,
    /// The compiler calls it a mistake. So only a file of no project can do this.
    Loud,
}

/// The files that use a private member with this name, and how, as far as their texts say it.
///
/// # Errors
/// The question is over.
pub fn past(context: &Context, name: &str) -> Answer<Vec<(ProjectPath, Past)>> {
    graph::each(
        context,
        |path, text| gets_past(path, text.as_str(), name),
        |_| true,
    )
}

/// Is a private member used here in a way that the language allows to everyone, `cart["total"]`, `"total" in cart` and
/// the type `Cart["total"]`, in one that no compiler sees, `(cart as any).total`, or where nobody checks it?
fn gets_past(path: &ProjectPath, text: &str, name: &str) -> Option<Past> {
    let word = Word::new(name, Language::TypeScript);
    let mut uses = Vec::new();
    for at in word.places(text) {
        let (before, behind) = (&text[..at], &text[at + name.len()..]);
        if is_past(before) || is_looked_for(before, behind) {
            return Some(Past::Quiet);
        }
        if can_be_member(before, behind) {
            uses.push(at);
        }
    }
    let is_mixed = is_mixed(path);
    if is_mixed && !uses.is_empty() {
        let code = mixed::code(path, text);
        uses.retain(|at| code.iter().any(|part| part.contains(at)));
    }
    let mut lines = uses.iter().map(|at| &text[..*at]);
    match uses.is_empty() {
        true => None,
        false if is_unchecked(path, text) || lines.any(is_ignored) => Some(Past::Quiet),
        // Only the tools of the framework check such a file.
        false => (!is_mixed).then_some(Past::Loud),
    }
}

/// Can a name between these two texts be the one of a member: `cart.total`, `{ total: sum }`,
/// `<Cart total={1} />`? This does not have to be sure.
fn can_be_member(before: &str, behind: &str) -> bool {
    let mut attributes = ["={", "=\"", "='"].iter();
    let is_attribute = attributes.any(|sign| behind.starts_with(sign));
    // `{ ["total"]: sum }`
    let is_mark = |sign: char| sign.is_whitespace() || "\"'`[]".contains(sign);
    let (rest, behind) = (
        before.trim_end_matches(is_mark),
        behind.trim_start_matches(is_mark),
    );
    // A comment can stand between the name and what is in front of it.
    let line = rest.rsplit('\n').next().unwrap_or_default();
    let is_next_line = before[rest.len()..].contains('\n');
    let is_behind_comment = rest.ends_with("*/") || is_next_line && line.contains("//");
    // `{ async *total() {} }`
    let mut object = rest;
    for word in ["*", "async", "get", "set"] {
        object = object.strip_suffix(word).unwrap_or(object).trim_end();
    }
    let is_key =
        object.ends_with(['{', ',']) && behind.starts_with([',', '}', ':', '=', '/', '(', '<']);
    let is_property = rest.ends_with('.') && !rest.ends_with("..");
    is_attribute || is_behind_comment || is_key || is_property
}

/// Is a name between these two texts looked for with `"total" in cart`?
fn is_looked_for(before: &str, behind: &str) -> bool {
    let behind = match before.chars().next_back() {
        Some(mark @ ('"' | '\'' | '`')) => behind.strip_prefix(mark).map(str::trim_start),
        _ => None,
    };
    let behind = behind.and_then(|behind| behind.strip_prefix("in"));
    behind.is_some_and(|behind| !behind.starts_with(in_name))
}

/// Is a name behind this text one that gets past `private`?
fn is_past(before: &str) -> bool {
    let Some(before) = before.strip_suffix(['"', '\'', '`']) else {
        let of = before.trim_end_matches(['.', '?', '!']).trim_end();
        let any = of.strip_suffix("any)");
        return any.is_some_and(|before| !before.ends_with(char::is_alphanumeric));
    };
    // `Cart["price" | "total"]`
    let mut before = before.trim_end();
    while let Some(rest) = before.strip_suffix(['|', '(', ')']) {
        let rest = rest.trim_end();
        let mark = rest.chars().next_back();
        let mark = mark.filter(|mark| matches!(mark, '"' | '\'' | '`'));
        let text = mark.and_then(|mark| {
            let inside = &rest[..rest.len() - 1];
            Some(inside[..inside.rfind(mark)?].trim_end())
        });
        before = text.unwrap_or(rest);
    }
    if before.ends_with("*/") {
        return true;
    }
    // In front of a list or of a key there is no value.
    let of = before.strip_suffix('[').map(str::trim_end);
    of.is_some_and(|of| {
        let is_none = of.is_empty() || of.ends_with("=>");
        !is_none && !of.ends_with(|sign: char| "=(,:{[&|;+-*%<}?".contains(sign))
    })
}

/// Does the compiler say nothing about mistakes in this file? So it is in JavaScript, and in `cart.vue` when
/// that does not say that it has TypeScript.
fn is_unchecked(path: &ProjectPath, text: &str) -> bool {
    let is_typed = || {
        let says = ["lang=\"ts", "lang='ts"];
        path.extension() == Some("astro") || says.iter().any(|one| text.contains(one))
    };
    let is_mixed = is_mixed(path) && !is_typed();
    is_mixed || is_script(path.as_str()) || text.contains("@ts-nocheck")
}

/// Does the compiler say nothing about mistakes in the line that begins like this, because there is a
/// `// @ts-ignore` above it?
fn is_ignored(before: &str) -> bool {
    let mut above = before.rsplit('\n').skip(1).map(str::trim);
    // Between that comment and its line there can be others.
    let last = above.find(|line| {
        let is_note = line.is_empty() || line.starts_with("//");
        !is_note || line.contains("@ts-")
    });
    last.is_some_and(|line| line.contains("@ts-"))
}

/// The class that `#total` belongs to: the nearest one around it that declares this name. No type has a say
/// in it.
pub fn home<'t>(hidden: Node<'t>) -> Node<'t> {
    let name = hidden.text();
    let declares = |class: &Node| {
        let mut members = class.children();
        is_class(*class) && members.any(|member| member.child(Part::Name).text() == name)
    };
    let home = hidden.above().find(declares);
    home.unwrap_or(hidden.missing())
}

impl Judge<'_> {
    /// What a place means to a private member when only its own file is loaded. Everything that other files
    /// could change stays open.
    pub(crate) fn alone(
        &self,
        file: &File,
        name: Node,
        look: impl Fn() -> Reply<Verdict>,
    ) -> Reply<Verdict> {
        let declared = file.tree.around(self.subject.begin);
        let class = declared.above().find(|at| is_class(*at));
        let Some(class) = class else {
            return Ok(OTHERS);
        };
        // What the compiler calls a mistake, unless it keeps quiet here.
        let mistake = || {
            let path = &self.subject.file;
            let text = self.checker.text(path);
            let before = &text.as_str()[..text.from_utf16(name.end())];
            match is_unchecked(path, text.as_str()) || is_ignored(before) {
                true => OTHERS,
                false => Verdict::Open(Why::Missing, MISTAKE),
            }
        };
        let of = match Role::of(name) {
            Role::Name | Role::Value | Role::Told(_) => return look(),
            // Nobody but the class makes something with this member, so no object that is written out has it.
            // But `{ total }` can be the parameter that is a member, too.
            Role::Key(object) if !is_pattern(object) => {
                let entry = name.parent();
                if entry.kind() == Kind::SHORTHAND_PROPERTY_ASSIGNMENT {
                    let value = self.checker.shorthand_value(file, entry)?;
                    if let Some(value) = value
                        && self.is_it(&value)?
                    {
                        return Ok(Verdict::Use);
                    }
                }
                return Ok(mistake());
            }
            Role::Attribute(_) => return Ok(mistake()),
            Role::Property(of) | Role::Indexed(of) => of,
            Role::Taken(pattern) => {
                let from = pattern.parent();
                let type_ = from.child(Part::Type);
                match (from.kind(), type_.is_missing()) {
                    // A pattern in a pattern: its value is only what counts when there is none.
                    (Kind::BINDING_ELEMENT, _) => from.missing(),
                    (_, true) => from.child(Part::Initializer),
                    (_, false) => type_,
                }
            }
            Role::Key(_) => return Ok(OTHERS),
        };
        if self.is_of(file, of, &Handle::new(file, class))? {
            return Ok(match look()? {
                Verdict::Use => Verdict::Use,
                _ => OTHERS,
            });
        }
        let is_inside = name.above().any(|at| at == class);
        let is_quoted = name.is_quoted() && !matches!(Role::of(name), Role::Taken(_));
        if is_inside || is_quoted {
            return Ok(OTHERS);
        }
        // Outside of the class nobody writes `cart.total`. When it looks like that, the compiler can have taken
        // another function than it does when it knows the other files.
        Ok(match look()? {
            Verdict::Other
            | Verdict::Undeclared(_)
            | Verdict::Unsaid(_)
            | Verdict::Open(Why::Missing, _) => mistake(),
            _ => OTHERS,
        })
    }

    /// Is this for sure the class itself or one of its objects? `this`, the name of the class, or something
    /// that says so where it is declared: `other: Cart`, `cart = new Cart()`.
    fn is_of(&self, file: &File, thing: Node, class: &Handle) -> Reply<bool> {
        let symbol_of = |node: Node| match node.is_missing() {
            true => Ok(None),
            false => self.checker.symbol_at(file, node.end() - 1),
        };
        let is_class = |symbol: &Option<program::Symbol>| {
            let symbol = symbol.as_ref();
            symbol.is_some_and(|symbol| symbol.declarations.contains(class))
        };
        let symbol = symbol_of(thing)?;
        if is_class(&symbol) {
            return Ok(true);
        }
        let declarations = symbol.map(|symbol| symbol.declarations);
        let Some([declared]) = declarations.as_deref() else {
            return Ok(false);
        };
        if declared.file() != file.key {
            return Ok(false);
        }
        let declared = file.node(declared);
        let (type_, value) = (
            declared.child(Part::Type),
            declared.child(Part::Initializer),
        );
        let named = match (type_.kind(), value.kind()) {
            // `Cart | undefined`
            (Kind::UNION_TYPE, _) => {
                for part in type_.children() {
                    if is_class(&symbol_of(part)?) {
                        return Ok(true);
                    }
                }
                return Ok(false);
            }
            (Kind::UNKNOWN, Kind::NEW_EXPRESSION) => value.child(Part::Expression),
            (Kind::UNKNOWN, Kind::THIS_KEYWORD) => value,
            _ => type_,
        };
        Ok(is_class(&symbol_of(named)?))
    }
}

const OTHERS: Verdict = Verdict::Open(Why::Undecided, "other files can say what this is");

/// What is said about a place where the class does not let anybody use its member. So that is no use when a
/// project checks the file.
pub const MISTAKE: &str = "only by mistake this can be the private member";

#[cfg(test)]
mod tests {
    use oma_code_core::testing::Project;

    use super::*;
    use crate::disk::Disk;
    use crate::parts;
    use crate::program::Compiler;
    use crate::subject::Source;
    use crate::testing::tree;

    /// Whatever these files declare: the outline says who can use it, and the syntax tree the same.
    #[test]
    fn who_can_use_it_as_the_outline_says() {
        let files = [
            (
                "module.ts",
                "export const all = 1; const own = 1; let passed; export { passed as sum };\n\
                 function add(a: number) { const inner = 1; }\n\
                 export default class Shop {} interface Item { price: number }\n\
                 enum Size { Small } type Name = string;",
            ),
            (
                "script.ts",
                "const all = 1; function add() { const inner = 1; }",
            ),
            (
                "types.d.ts",
                "export {}; declare const told: number; declare global { const all: number; }",
            ),
            (
                "class.ts",
                "export class Cart { private total = 1; #hidden = 1; price = 1;\n\
                 private static count = 1; private get sum() { return 1; } private add() {}\n\
                 constructor(private size: number, readonly name: string) {} protected cut() {} }",
            ),
            (
                "space.ts",
                "export namespace Shop { const tax = 1; export const all = tax; let shut; export { shut }; }\n\
                 namespace Inner { export class Cart {} }\n\
                 declare module \"kit\" { const price: number; }\n\
                 export declare namespace Told { interface Kept { depth: number } }",
            ),
            (
                "common.js",
                "const sizes = require(\"./x\"); function shut() {} module.exports = { shut };",
            ),
            ("old.js", "// require(\"./x\")\nvar all = 1;"),
        ];
        let project = Project::new(&files);
        let context = project.context();
        let disk = Disk::new(&context);
        let compiler = Compiler::start(&context, &disk).unwrap();
        let (mut seen, mut refused) = (Vec::new(), Vec::new());
        for (path, _) in files {
            let path = ProjectPath::new(path).unwrap();
            let text = context.read(&path).unwrap();
            let statements = Statements::read(text.as_str());
            let file = compiler.tree_of(&path).unwrap();
            let source = Source {
                path: &path,
                text: &text,
                tree: &file.tree,
                statements: &statements,
            };
            let (symbols, _) = parts(oma_code_syntax::outline(&context, &path).unwrap());
            for symbol in symbols {
                let Ok(asked) = source.asked(symbol.place.at) else {
                    refused.push(symbol.name);
                    continue;
                };
                let guess = guess(&symbol, text.as_str(), &statements);
                let name = format!("{path} {}: {guess:?}", symbol.name);
                let who = asked.subjects[0].reach;
                // For all of these all files are read.
                let others = [Reach::Holders, Reach::Renamed];
                let is_same = guess == Reach::Importers && others.contains(&who);
                assert!(
                    asked.is_constructor || is_same || guess == who,
                    "{name}, but {who:?}"
                );
                seen.push(name);
            }
        }
        for one in [
            "module.ts own: File",
            "module.ts passed: Importers",
            "script.ts all: Importers",
            "class.ts Cart/total: Private",
            "class.ts Cart/#hidden: File",
            "class.ts Cart/price: Holders",
            "space.ts Shop/tax: File",
            "space.ts Told/Kept: Importers",
            "common.js sizes: File",
            "old.js all: Importers",
        ] {
            assert!(seen.iter().any(|seen| seen == one), "{one} in {seen:#?}");
        }
        assert_eq!(refused, ["kit"]);
    }

    #[test]
    fn a_way_past_private() {
        let quiet = [
            "cart[\"total\"]",
            "cart['total']",
            "cart?.[ `total` ]",
            "carts[0][\"total\"]",
            "find()[\"total\"]",
            "type A = Cart[\"total\"]",
            "type A = Cart[\"price\" | \"total\"]",
            "type A = Cart[(\"price\" | 'size') | \"total\"]",
            "type A = Cart[| \"total\"]",
            "cart/* a */[/* b */ \"total\"]",
            "(cart as any).total",
            "(cart as any)?.total",
            "(cart as any)!.total",
            "cart.total; cart[\"total\"]",
            "\"total\" in cart",
            "if ('total'\n  in cart) {}",
        ];
        let loud = [
            "cart.total",
            "cart\n  ?.total",
            "cart. /* a */ total",
            "cart. // a\n  total",
            "(cart as Many).total",
            "const { total } = cart",
            "const { price, total: sum } = cart",
            "const {\n  // a\n  total } = cart",
            "const {\n  // a:\n  [\"total\"]: sum } = cart",
            "({ total, price }) => total",
            "({ total = 1 }) => total",
            "({ total /* a */ }) => total",
            "const { \"total\": sum } = cart",
            "const { [\"total\"]: sum } = cart",
            "const {\n  [ 'total' ]: sum,\n} = cart",
            "({ price, total() {} })",
            "({ total<T>() {} })",
            "({ async *total() {} })",
            "({ get total() { return 1; } })",
            "({ set total(value) {} })",
            "<Cart total={1} />",
            "<Cart price={1} total=\"1\" />",
            "<Cart price={1} total='1' />",
        ];
        let neither = [
            "total",
            "// the total",
            "price(); // the total",
            "total = 1",
            "total(cart)",
            "get(total)",
            "add(price, total)",
            "[price, ...total]",
            "{ sum: total }",
            "\"total\"",
            "[\"total\"]",
            "const names = [\"total\"]",
            "[\"price\", \"total\"]",
            "f([\"total\"])",
            "a ? [\"total\"] : b",
            "() => [\"total\"]",
            "Pick<Cart, \"total\">",
            "total in cart",
            "f([\"total\", inner])",
            "\"total\" instanceof Cart",
        ];
        let path = ProjectPath::new("a.ts").unwrap();
        for (texts, wanted) in [
            (&quiet[..], Some(Past::Quiet)),
            (&loud, Some(Past::Loud)),
            (&neither, None),
        ] {
            for text in texts {
                assert_eq!(gets_past(&path, text, "total"), wanted, "{text}");
            }
        }
    }

    #[test]
    fn code_that_nobody_checks() {
        let (quiet, loud) = (Some(Past::Quiet), Some(Past::Loud));
        for (path, text, wanted) in [
            ("a.js", "cart.total", quiet),
            ("a.mjs", "const { total } = cart", quiet),
            ("a.js", "total", None),
            ("a.ts", "// @ts-ignore\ncart.total", quiet),
            (
                "a.ts",
                "  /* @ts-expect-error */\n  // it is old\n\n  cart.total",
                quiet,
            ),
            ("a.tsx", "{/* @ts-ignore */}\n{cart.total}", quiet),
            ("a.ts", "// @ts-ignore\ncart.add();\ncart.total", loud),
            ("a.ts", "cart.total;\n// @ts-ignore\nadd(cart.total)", quiet),
            (
                "a.ts",
                "// @ts-nocheck\nimport a from \"b\";\ncart.total",
                quiet,
            ),
            ("a.ts", "// a\ncart.total", loud),
            ("a.vue", "<script>\ncart.total\n</script>", quiet),
            ("a.vue", "<p>the cart.total</p>", None),
            ("a.vue", "<script lang=\"ts\">\ncart.total\n</script>", None),
            (
                "a.vue",
                "<script lang=\"ts\">\n// @ts-ignore\ncart.total\n</script>",
                quiet,
            ),
            ("a.svelte", "<script lang='ts'>cart.total</script>", None),
            ("a.astro", "---\ncart.total\n---\n", None),
            ("a.mdx", "Its cart.total is `cart.total`.", None),
            ("a.mdx", "It is {cart.total}.", quiet),
        ] {
            let path = ProjectPath::new(path).unwrap();
            assert_eq!(gets_past(&path, text, "total"), wanted, "{path}: {text}");
        }
    }

    #[test]
    fn the_class_of_a_hidden_name() {
        let text = "class Cart { #total = 1; #size = 1;\n\
                    inner() { return class Box { #total = 2; sum(a) { a.#total; a.#size; a.#gone; } }; } }\n\
                    cart.#total;";
        let tree = tree("a.ts", text);
        let home = |name: &str, number: usize| {
            let (at, _) = text.match_indices(name).nth(number).unwrap();
            let end = u32::try_from(at + name.len()).unwrap();
            let home = home(tree.name_at(end));
            home.child(Part::Name).text().into_owned()
        };
        let homes = [0, 1, 2, 3].map(|number| home("#total", number));
        assert_eq!(homes, ["Cart", "Box", "Box", ""]);
        assert_eq!([0, 1].map(|number| home("#size", number)), ["Cart", "Cart"]);
        assert_eq!(home("#gone", 0), "");
    }
}
