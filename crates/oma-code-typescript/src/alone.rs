//! What a file says by itself about the names that it declares.
//!
//! What a module does not export stays in its file, and `#total` stays in its class. `private` leaves to
//! everyone outside of the class only `cart["total"]`, and what no compiler sees, `(cart as any).total`. So
//! these questions need nothing of other files, or one look into their texts.

use oma_code_core::{Answer, Context, Flag, Language, ProjectPath, Symbol, SymbolKind, Why, Word};

use crate::class::is_class;
use crate::graph::{self, has_only_declarations, is_module};
use crate::judge::{Judge, Verdict};
use crate::names::Reach;
use crate::pinned::{Kind, Part};
use crate::program::{self, File, Handle, Reply};
use crate::role::{Role, is_pattern};
use crate::statements::Statements;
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

/// The files that use a private member with this name in one of the ways that are left to them.
///
/// # Errors
/// The question is over.
pub fn past(context: &Context, name: &str) -> Answer<Vec<ProjectPath>> {
    let found = graph::each(context, |_, text| {
        gets_past(text.as_str(), name).then_some(())
    });
    Ok(found?.map(|files| files.into_iter().map(|(file, ())| file).collect()))
}

/// Is a private member used here in a way that the language allows to everyone, `cart["total"]` and the type
/// `Cart["total"]`, or in one that no compiler sees, `(cart as any).total`?
pub fn gets_past(text: &str, name: &str) -> bool {
    let word = Word::new(name, Language::TypeScript);
    word.places(text).any(|at| is_past(&text[..at]))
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

/// Does the compiler say nothing about mistakes in the line that begins like this? So it is in JavaScript, and
/// behind `// @ts-ignore`.
fn is_unchecked(path: &ProjectPath, before: &str) -> bool {
    let is_script = path.extension().is_some_and(|end| end.contains("js"));
    let mut above = before.rsplit('\n').skip(1).map(str::trim);
    // Between that comment and its line there can be others.
    let last = above.find(|line| {
        let is_note = line.is_empty() || line.starts_with("//");
        !is_note || line.contains("@ts-")
    });
    is_script || before.contains("@ts-nocheck") || last.is_some_and(|line| line.contains("@ts-"))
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
        let of = match Role::of(name) {
            Role::Name | Role::Value => return look(),
            // Nobody but the class makes something with this member, so no object that is written out has it.
            // But `{ total }` can be the parameter that is a member, too.
            Role::Key(object) if !is_pattern(object) => {
                let entry = name.parent();
                if entry.kind() != Kind::SHORTHAND_PROPERTY_ASSIGNMENT {
                    return Ok(Verdict::Other);
                }
                let value = self.checker.shorthand_value(file, entry)?;
                let is_it = value.is_some_and(|value| self.is_it(&value));
                return Ok(if is_it { Verdict::Use } else { Verdict::Other });
            }
            Role::Attribute(_) => return Ok(Verdict::Other),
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
        // Outside of the class nobody writes `cart.total`, unless the compiler keeps quiet about it.
        let path = &self.subject.file;
        let text = self.checker.text(path);
        if is_unchecked(path, &text.as_str()[..text.from_utf16(name.end())]) {
            return Ok(OTHERS);
        }
        Ok(match look()? {
            Verdict::Open(Why::Missing, _) => Verdict::Other,
            verdict => verdict,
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
        let declared = file.tree.node(declared.index());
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

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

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
                 declare module \"kit\" { const price: number; }",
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
        let mut compiler = Compiler::start(&context, &disk).unwrap();
        let mut seen = Vec::new();
        for (path, _) in files {
            let path = ProjectPath::new(path).unwrap();
            let text = context.read(&path).unwrap();
            let statements = Statements::read(text.as_str());
            let trees = compiler.trees(BTreeSet::from([path.clone()])).unwrap();
            let source = Source {
                path: &path,
                text: &text,
                tree: &trees[0].tree,
                statements: &statements,
            };
            let (symbols, _) = parts(oma_code_syntax::outline(&context, &path).unwrap());
            for symbol in symbols {
                let asked = source.asked(symbol.place.at).unwrap();
                let guess = guess(&symbol, text.as_str(), &statements);
                let name = format!("{path} {}: {guess:?}", symbol.name);
                let who = asked.subjects[0].reach;
                // For both of these all files are read.
                let is_same = guess == Reach::Importers && who == Reach::Holders;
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
            "common.js sizes: File",
            "old.js all: Importers",
        ] {
            assert!(seen.iter().any(|seen| seen == one), "{one} in {seen:#?}");
        }
    }

    #[test]
    fn a_way_past_private() {
        for text in [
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
        ] {
            assert!(gets_past(text, "total"), "{text}");
        }
        for text in [
            "cart.total",
            "\"total\"",
            "[\"total\"]",
            "const names = [\"total\"]",
            "[\"price\", \"total\"]",
            "({ [\"total\"]: 1 })",
            "f([\"total\"])",
            "a ? [\"total\"] : b",
            "() => [\"total\"]",
            "Pick<Cart, \"total\">",
            "(cart as Many).total",
        ] {
            assert!(!gets_past(text, "total"), "{text}");
        }
    }

    #[test]
    fn a_line_that_nobody_checks() {
        for (path, text, wanted) in [
            ("a.ts", "cart.", false),
            ("a.js", "cart.", true),
            ("a.mjs", "cart.", true),
            ("a.ts", "// @ts-ignore\ncart.", true),
            (
                "a.ts",
                "  /* @ts-expect-error */\n  // it is old\n\n  cart.",
                true,
            ),
            ("a.ts", "{/* @ts-ignore */}\n{cart.", true),
            ("a.ts", "// @ts-ignore\ncart.add();\ncart.", false),
            ("a.ts", "// @ts-nocheck\nimport a from \"b\";\ncart.", true),
            ("a.ts", "// a\ncart.", false),
        ] {
            let path = ProjectPath::new(path).unwrap();
            assert_eq!(is_unchecked(&path, text), wanted, "{path}: {text}");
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
