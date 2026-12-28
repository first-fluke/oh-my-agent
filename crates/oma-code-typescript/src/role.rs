//! What a name is for the code around it, as far as the syntax tree says it.

use crate::doubt::is_function;
use crate::pinned::{Kind, Part};
use crate::statements::DEFAULT;
use crate::tree::Node;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Role<'t> {
    /// A property of this: `cart.total`, `cart["total"]`, `Shop.Cart`.
    Property(Node<'t>),
    /// A property of this type: `Cart["total"]`.
    Indexed(Node<'t>),
    /// A key of this object: `{ total: 1 }`, `{ total }`, `{ total() {} }`.
    Key(Node<'t>),
    /// One of these attributes: `<Cart total={1} />`.
    Attribute(Node<'t>),
    /// This pattern takes it out of something: `const { total } = cart`, `({ total: sum }) => sum`.
    Taken(Node<'t>),
    /// A text that names a property of this, although nobody gets the property there: `"total" in cart`,
    /// `spyOn(cart, "total")`, `Pick<Cart, "total">`.
    Told(Node<'t>),
    /// It is found by its name alone, like a variable, or it is the name of a declaration.
    Name,
    /// It is no name, but a text or a number.
    Value,
}

/// What can stand in an object with a name in front.
const ENTRIES: [Kind; 5] = [
    Kind::PROPERTY_ASSIGNMENT,
    Kind::SHORTHAND_PROPERTY_ASSIGNMENT,
    Kind::METHOD_DECLARATION,
    Kind::GET_ACCESSOR,
    Kind::SET_ACCESSOR,
];

impl<'t> Role<'t> {
    pub fn of(name: Node<'t>) -> Self {
        let parent = name.parent();
        let is_value = name.is_quoted() || name.kind() == Kind::NUMERIC_LITERAL;
        // `{ ["total"]: 1 }` is the same as `{ total: 1 }`.
        let is_computed = is_value && parent.kind() == Kind::COMPUTED_PROPERTY_NAME;
        let (entry, own) = match is_computed {
            true => (parent.parent(), parent),
            false => (parent, name),
        };
        let is = |part| entry.child(part) == own;
        match entry.kind() {
            Kind::PROPERTY_ACCESS_EXPRESSION if is(Part::Name) => {
                Self::Property(entry.child(Part::Expression))
            }
            Kind::QUALIFIED_NAME if is(Part::Right) && !is_documented(entry) => {
                Self::Property(entry.child(Part::Left))
            }
            Kind::ELEMENT_ACCESS_EXPRESSION if is_value && is(Part::ArgumentExpression) => {
                Self::Property(entry.child(Part::Expression))
            }
            Kind::LITERAL_TYPE => match (indexed(entry), picked(entry)) {
                (Some(of), _) => Self::Indexed(of),
                (None, Some(of)) => Self::Told(of),
                (None, None) => Self::Value,
            },
            Kind::BINARY_EXPRESSION if name.is_quoted() && is(Part::Left) && looks_for(entry) => {
                Self::Told(entry.child(Part::Right))
            }
            Kind::CALL_EXPRESSION if name.is_quoted() => {
                spied(entry, name).map_or(Self::Value, Self::Told)
            }
            Kind::JSX_ATTRIBUTE if is(Part::Name) => Self::Attribute(entry.parent()),
            // `{ ...rest }` is no property of the object.
            Kind::BINDING_ELEMENT if !entry.child(Part::DotDotDotToken).is_missing() => Self::Name,
            Kind::BINDING_ELEMENT if key(entry) == own => Self::Taken(entry.parent()),
            kind if ENTRIES.contains(&kind) && is(Part::Name) && is_object(entry.parent()) => {
                Self::Key(entry.parent())
            }
            Kind::IMPORT_SPECIFIER | Kind::EXPORT_SPECIFIER => Self::Name,
            _ if is_value && !is(Part::Name) => Self::Value,
            _ => Self::Name,
        }
    }

    /// Is it a text or a number for the compiler, whatever it names?
    pub fn is_text(self) -> bool {
        matches!(self, Self::Value | Self::Told(_))
    }
}

/// `@param cart.total`: this is the name of what is documented.
fn is_documented(name: Node) -> bool {
    let tags = [Kind::JS_DOC_PARAMETER_TAG, Kind::JS_DOC_PROPERTY_TAG];
    let mut above = name.above();
    let outer = above.find(|at| at.kind() != Kind::QUALIFIED_NAME);
    outer.is_some_and(|outer| tags.contains(&outer.kind()))
}

fn is_object(node: Node) -> bool {
    node.kind() == Kind::OBJECT_LITERAL_EXPRESSION
}

/// The name of the property that a part of `{ total, price: sum }` is about. A list has no such names.
pub fn key(entry: Node) -> Node {
    if entry.kind() != Kind::BINDING_ELEMENT {
        return entry.child(Part::Name);
    }
    let property = entry.child(Part::PropertyName);
    match (entry.parent().kind(), property.is_missing()) {
        (Kind::OBJECT_BINDING_PATTERN, true) => entry.child(Part::Name),
        (Kind::OBJECT_BINDING_PATTERN, false) => property,
        _ => entry.missing(),
    }
}

/// The same without brackets around it: `"total"` in `{ ["total"]: 1 }`.
pub fn bare_key(entry: Node) -> Node {
    let name = key(entry);
    match name.kind() {
        Kind::COMPUTED_PROPERTY_NAME => name.child(Part::Expression),
        _ => name,
    }
}

/// The name that a key spells, also in `{ ["total"]: 1 }`. Empty for `{ [total]: 1 }`: that can be any name.
pub fn spelled(entry: Node) -> String {
    let (name, bare) = (key(entry), bare_key(entry));
    match name == bare || bare.is_quoted() {
        true => bare.text().into_owned(),
        false => String::new(),
    }
}

/// The type `Cart` when this is the text in `Cart["total"]`, or one of those in `Cart["total" | "price"]`.
fn indexed(literal: Node) -> Option<Node> {
    let part = whole_union(literal);
    let access = part.parent();
    (access.child(Part::IndexType) == part && !part.is_missing())
        .then(|| access.child(Part::ObjectType))
}

/// Is this key only one name, as in `Cart["total"]`? Of each name in `Cart["total" | "price"]` the compiler does not say what
/// it means.
pub fn is_spelled(key: Node) -> bool {
    key.kind() == Kind::LITERAL_TYPE && key.children().all(|name| name.is_quoted())
}

/// All of `"total" | "price"` around one of these texts.
fn whole_union(literal: Node) -> Node {
    let inside = [Kind::UNION_TYPE, Kind::PARENTHESIZED_TYPE];
    let mut part = literal;
    while inside.contains(&part.parent().kind()) {
        part = part.parent();
    }
    part
}

/// The type `Cart` when this is the text in `Pick<Cart, "total">`, `Omit<Cart, "total">` or
/// `Exclude<keyof Cart, "total">`, or one of several there.
fn picked(literal: Node) -> Option<Node> {
    let names = whole_union(literal);
    let of = names.parent();
    let called = match of.kind() {
        Kind::TYPE_REFERENCE => of.children().next()?,
        // `interface Order extends Omit<Cart, "total"> {}`
        Kind::EXPRESSION_WITH_TYPE_ARGUMENTS => of.child(Part::Expression),
        _ => return None,
    };
    let called = called.text();
    let mut given = of.child(Part::TypeArguments).children();
    let first = given.next().filter(|_| given.next() == Some(names))?;
    match &*called {
        "Pick" | "Omit" => Some(first),
        "Exclude" | "Extract" if first.kind() == Kind::TYPE_OPERATOR => {
            // `readonly` and `unique` stand only in front of other types.
            first.children().next()
        }
        _ => None,
    }
}

/// `"total" in cart`
fn looks_for(test: Node) -> bool {
    test.child(Part::OperatorToken).kind() == Kind::IN_KEYWORD
}

/// `cart` in `vi.spyOn(cart, "total")`, for this text. The tools for tests call it all the same.
fn spied<'t>(call: Node<'t>, text: Node<'t>) -> Option<Node<'t>> {
    let called = call.child(Part::Expression);
    let name = match called.kind() {
        Kind::PROPERTY_ACCESS_EXPRESSION => called.child(Part::Name),
        _ => called,
    };
    let mut given = call.child(Part::Arguments).children();
    let first = given.next().filter(|_| given.next() == Some(text))?;
    (name.text() == "spyOn").then_some(first)
}

/// Is this object a pattern without a declaration: `({ total } = cart)`, `for ({ total } of carts)`, also
/// inside of another one?
pub fn is_pattern(object: Node) -> bool {
    let mut inner = object;
    for outer in object.above() {
        match outer.kind() {
            Kind::BINARY_EXPRESSION => {
                let assigns = outer.child(Part::OperatorToken).kind() == Kind::EQUALS_TOKEN;
                return assigns && outer.child(Part::Left) == inner;
            }
            Kind::FOR_IN_STATEMENT | Kind::FOR_OF_STATEMENT => {
                return outer.child(Part::Initializer) == inner;
            }
            Kind::PROPERTY_ASSIGNMENT if outer.child(Part::Initializer) == inner => {}
            Kind::OBJECT_LITERAL_EXPRESSION
            | Kind::ARRAY_LITERAL_EXPRESSION
            | Kind::SPREAD_ASSIGNMENT
            | Kind::SPREAD_ELEMENT => {}
            _ => return false,
        }
        inner = outer;
    }
    false
}

/// Is this text an import path, as in `from "./cart"`, `import("./cart")` and `require("./cart")`?
pub fn is_import_path(text: Node) -> bool {
    let outer = text.parent();
    match outer.kind() {
        Kind::LITERAL_TYPE => outer.parent().kind() == Kind::IMPORT_TYPE,
        Kind::CALL_EXPRESSION => {
            let called = outer.child(Part::Expression);
            called.kind() == Kind::IMPORT_KEYWORD || called.text() == "require"
        }
        Kind::IMPORT_DECLARATION
        | Kind::JS_IMPORT_DECLARATION
        | Kind::EXPORT_DECLARATION
        | Kind::EXTERNAL_MODULE_REFERENCE => true,
        _ => false,
    }
}

/// The type `import("./cart").Cart` or `import("./cart").Shop.Cart` around one of its names.
pub fn import_type(name: Node) -> Option<Node> {
    let mut above = name.above();
    let outer = above.find(|at| at.kind() != Kind::QUALIFIED_NAME);
    outer.filter(|outer| outer.kind() == Kind::IMPORT_TYPE)
}

/// Does this text name a component, as in `resolveComponent("CartItem")`? Nuxt puts the component in its place.
pub fn is_component(text: Node) -> bool {
    let call = text.parent();
    call.kind() == Kind::CALL_EXPRESSION
        && call.child(Part::Expression).text() == "resolveComponent"
}

/// The name in another module that an ambient declaration stands for by its type alone: `total` in
/// `const sum: typeof import("./cart")["total"]`, and `Cart` in `type Row = import("./cart").Cart`. So a tool that
/// brings names in says what they are.
pub fn stands_for<'t>(declaration: Node<'t>, in_declaration: bool) -> Option<Node<'t>> {
    if !is_ambient(declaration, in_declaration) {
        return None;
    }
    let of = declaration.child(Part::Type);
    let is_module = |node: Node| node.kind() == Kind::IMPORT_TYPE;
    let last = |module: Node<'t>| {
        let kinds = [Kind::IDENTIFIER, Kind::QUALIFIED_NAME];
        let mut names = module.children().filter(|one| kinds.contains(&one.kind()));
        match names.next() {
            Some(name) if name.kind() == Kind::QUALIFIED_NAME => name.child(Part::Right),
            name => name.unwrap_or(module.missing()),
        }
    };
    let name = match (declaration.kind(), of.kind()) {
        (Kind::VARIABLE_DECLARATION, Kind::INDEXED_ACCESS_TYPE) => {
            let module = of.child(Part::ObjectType);
            let is_whole = is_module(module) && module.is_typeof() && last(module).is_missing();
            let name = of.child(Part::IndexType).children().next()?;
            name.is_quoted().then_some(name).filter(|_| is_whole)?
        }
        (Kind::VARIABLE_DECLARATION, Kind::IMPORT_TYPE) if of.is_typeof() => last(of),
        (Kind::TYPE_ALIAS_DECLARATION, Kind::IMPORT_TYPE) if !of.is_typeof() => last(of),
        _ => return None,
    };
    let is_value = !declaration.child(Part::Initializer).is_missing();
    (!name.is_missing() && !is_value).then_some(name)
}

/// Is this declaration ambient (in a `.d.ts` file, inside `declare global`, or top-level `declare`)?
fn is_ambient(declaration: Node, in_declaration: bool) -> bool {
    let statement = match declaration.kind() {
        Kind::VARIABLE_DECLARATION => declaration.parent().parent(),
        _ => declaration,
    };
    let holder = statement.parent();
    match holder.kind() {
        Kind::MODULE_BLOCK => {
            let module = holder.parent();
            let is_global = module.kind() == Kind::MODULE_DECLARATION
                && module.child(Part::Name).text() == "global";
            in_declaration || is_global
        }
        Kind::SOURCE_FILE => {
            in_declaration
                || statement
                    .child(Part::Modifiers)
                    .children()
                    .any(|word| word.kind() == Kind::DECLARE_KEYWORD)
        }
        _ => false,
    }
}

/// The import path of the statement in which a name stands: of an import, of an export, or of
/// `const { total } = await import("./cart")`. And that of `import("./cart").Cart`.
pub fn import_path(name: Node) -> Option<String> {
    if let Some(type_) = import_type(name) {
        let path = type_.below().find(|node| node.is_quoted())?;
        return Some(path.text().into_owned());
    }
    let statement = [
        Kind::IMPORT_DECLARATION,
        Kind::JS_IMPORT_DECLARATION,
        Kind::EXPORT_DECLARATION,
        Kind::IMPORT_EQUALS_DECLARATION,
        Kind::VARIABLE_DECLARATION,
    ];
    // `const Page = ({ total }) => import("./cart")`: what is inside of a function is no part of the declaration around it.
    let own = std::iter::once(name).chain(name.above());
    let own = own.take_while(|at| !is_function(*at));
    let statement = own.take(6).find(|at| statement.contains(&at.kind()))?;
    let path = match statement.kind() {
        Kind::IMPORT_EQUALS_DECLARATION => {
            let module = statement.child(Part::ModuleReference);
            module.child(Part::Expression)
        }
        Kind::VARIABLE_DECLARATION => {
            // `require("./cart").Cart`, too.
            let value = statement.child(Part::Initializer);
            let mut inside = std::iter::once(value).chain(value.below());
            inside.find_map(loaded_path)?
        }
        _ => statement.child(Part::ModuleSpecifier),
    };
    path.is_quoted().then(|| path.text().into_owned())
}

/// What an import or export takes from its module: `total` in `{ total as sum }`, and `default` in
/// `import Cart from "./cart"`. Nothing when it is the module itself. `name` is the new name, or the part that has it.
pub fn taken_by(name: Node) -> Option<String> {
    let part = match name.kind() {
        Kind::IDENTIFIER => name.parent(),
        _ => name,
    };
    let there = match part.kind() {
        Kind::IMPORT_CLAUSE => return Some(DEFAULT.to_owned()),
        Kind::IMPORT_SPECIFIER | Kind::EXPORT_SPECIFIER | Kind::BINDING_ELEMENT => {
            match part.child(Part::PropertyName) {
                same if same.is_missing() => part.child(Part::Name),
                there => there,
            }
        }
        // `typeof import("./cart").total`
        Kind::IMPORT_TYPE => name,
        _ => return None,
    };
    Some(there.text().into_owned())
}

/// The path in `import("./cart")` and in `require("./cart")`.
pub fn loaded_path(call: Node) -> Option<Node> {
    let called = call.child(Part::Expression);
    let loads = called.kind() == Kind::IMPORT_KEYWORD || called.text() == "require";
    let path = call.child(Part::Arguments).children().next();
    path.filter(|_| loads)
}

/// The path of the module that a call loads. A part that is made while the program runs is a `${}` in it. Nothing when
/// nobody can say in which folder the path begins.
pub fn module_path(call: Node) -> Option<String> {
    let path = loaded_path(call)?;
    if path.is_quoted() {
        return Some(path.text().into_owned());
    }
    let mut parts = path.children();
    let mut text = parts.next()?.text().into_owned();
    let is_certain = text.starts_with('.') && text.contains('/');
    if path.kind() != Kind::TEMPLATE_EXPRESSION || !is_certain {
        return None;
    }
    for part in parts {
        text += "${}";
        text += &part.children().last()?.text();
    }
    Some(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{self, tree};
    use crate::tree::Tree;

    fn marked(text: &str) -> (Tree, u32) {
        testing::marked("a.tsx", text)
    }

    /// What the name is, and the text of what it belongs to.
    fn role(text: &str) -> String {
        let (tree, end) = marked(text);
        let name = tree.name_at(end);
        assert!(!name.is_missing(), "{text}");
        let of = |node: Node| {
            let source: Vec<_> = tree.root().text().encode_utf16().collect();
            let range = node.begin() as usize..node.end() as usize;
            String::from_utf16(&source[range])
                .unwrap()
                .trim()
                .to_owned()
        };
        match Role::of(name) {
            Role::Property(node) => format!("property {}", of(node)),
            Role::Indexed(node) => format!("indexed {}", of(node)),
            Role::Key(node) => format!("key {}", of(node)),
            Role::Attribute(node) => format!("attribute {}", of(node)),
            Role::Taken(node) => format!("taken {}", of(node)),
            Role::Told(node) => format!("told {}", of(node)),
            Role::Name => "name".to_owned(),
            Role::Value => "value".to_owned(),
        }
    }

    #[test]
    fn what_a_name_is_for() {
        for (text, wanted) in [
            ("cart.total|", "property cart"),
            ("cart?.total|", "property cart"),
            ("a.cart.total|", "property a.cart"),
            ("cart|.total", "name"),
            ("cart[\"total|\"]", "property cart"),
            ("cart?.[`total|`]", "property cart"),
            ("cart[1|]", "property cart"),
            ("cart[total|]", "name"),
            (
                "class A { #b = 1; c() { return this.#b| } }",
                "property this",
            ),
            ("let a: Shop.Cart|;", "property Shop"),
            ("let a: Shop|.Cart;", "name"),
            ("let a: Cart[\"total|\"];", "indexed Cart"),
            ("let a: Cart[(\"total|\" | \"price\")];", "indexed Cart"),
            (
                "let a: Cart[\"total\"][\"sum|\"];",
                "indexed Cart[\"total\"]",
            ),
            ("let a: \"total|\";", "value"),
            ("let a = { total|: 1 };", "key { total: 1 }"),
            ("let a = { \"total|\": 1 };", "key { \"total\": 1 }"),
            ("let a = { [\"total|\"]: 1 };", "key { [\"total\"]: 1 }"),
            ("let a = { [total|]: 1 };", "name"),
            ("let a = { total| };", "key { total }"),
            ("let a = { total|() {} };", "key { total() {} }"),
            (
                "let a = { get total|() { return 1 } };",
                "key { get total() { return 1 } }",
            ),
            ("let a = { b: total| };", "name"),
            ("let a = { b: \"total|\" };", "value"),
            ("let a = <Cart total|={1} />;", "attribute total={1}"),
            ("let a = <Cart total=\"total|\" />;", "value"),
            ("let a = <Cart| total={1} />;", "name"),
            ("let a = <Shop.Cart| />;", "property Shop"),
            ("let { total| } = cart;", "taken { total }"),
            ("let { total|: sum } = cart;", "taken { total: sum }"),
            ("let { total: sum| } = cart;", "name"),
            (
                "let { \"total|\": sum } = cart;",
                "taken { \"total\": sum }",
            ),
            ("let { a: { total| } } = cart;", "taken { total }"),
            ("let [total|] = cart;", "name"),
            ("let { ...total| } = cart;", "name"),
            ("class A { total| = 1 }", "name"),
            ("class A { \"total|\" = 1 }", "name"),
            ("import { \"a b|\" as c } from \"./d\";", "name"),
            ("run(\"total|\");", "value"),
            ("run(total|);", "name"),
        ] {
            assert_eq!(role(text), wanted, "{text}");
        }
    }

    /// Nobody gets the property by such a text.
    #[test]
    fn what_a_text_names() {
        for (text, wanted) in [
            ("let a: Pick<Cart, \"total|\">;", "told Cart"),
            ("let a: Omit<Cart, \"total|\" | \"price\">;", "told Cart"),
            ("let a: Pick<Cart, (\"total|\")>;", "told Cart"),
            ("interface A extends Omit<Cart, \"total|\"> {}", "told Cart"),
            ("let a: Exclude<keyof Cart, \"total|\">;", "told Cart"),
            ("let a: Extract<keyof Cart, \"total|\">;", "told Cart"),
            (
                "let a: Exclude<\"total|\" | \"price\", \"price\">;",
                "value",
            ),
            ("let a: Exclude<Names, \"total|\">;", "value"),
            ("let a: Record<\"total|\", Cart>;", "value"),
            ("let a: Other<Cart, \"total|\">;", "value"),
            ("\"total|\" in cart;", "told cart"),
            ("\"total|\" === cart;", "value"),
            ("vi.spyOn(cart, \"total|\");", "told cart"),
            ("spyOn(cart, \"total|\", \"get\");", "told cart"),
            ("spyOn(cart, \"price\", \"total|\");", "value"),
            ("vi.fn(cart, \"total|\");", "value"),
        ] {
            assert_eq!(role(text), wanted, "{text}");
        }
    }

    #[test]
    fn which_key_is_one_name() {
        for (key, wanted) in [
            ("\"total\"", true),
            ("'total'", true),
            ("(\"total\")", false),
            ("\"total\" | \"price\"", false),
            ("K", false),
            ("keyof Cart", false),
            ("0", false),
        ] {
            let tree = tree("a.ts", &format!("type A<K> = Cart[{key}];"));
            let mut all = tree.root().below();
            let access = all.find(|node| node.kind() == Kind::INDEXED_ACCESS_TYPE);
            let key = access.unwrap().child(Part::IndexType);
            assert_eq!(is_spelled(key), wanted, "{}", key.source());
        }
    }

    #[test]
    fn which_name_a_key_spells() {
        for (entry, wanted) in [
            ("total: 1", "total"),
            ("total", "total"),
            ("\"total\": 1", "total"),
            ("[\"total\"]: 1", "total"),
            ("[`total`]: 1", "total"),
            ("[total]: 1", ""),
            ("[Cart.total]: 1", ""),
            ("[\"to\" + tal]: 1", ""),
            ("[\"total\"]() {}", "total"),
            ("...total", ""),
        ] {
            let tree = tree("a.ts", &format!("({{ {entry} }});"));
            let mut all = tree.root().below();
            let object = all.find(|node| is_object(*node)).unwrap();
            assert_eq!(
                spelled(object.children().next().unwrap()),
                wanted,
                "{entry}"
            );
        }
        let tree = tree(
            "a.ts",
            "const { [\"total\"]: sum, [name]: one, more } = cart;",
        );
        let entries = tree.root().below();
        let entries = entries.filter(|node| node.kind() == Kind::BINDING_ELEMENT);
        let names: Vec<_> = entries.map(spelled).collect();
        assert_eq!(names, ["total", "", "more"]);
    }

    #[test]
    fn what_stands_for_a_name_of_a_module() {
        for (text, in_declaration, wanted) in [
            ("const a|: typeof import(\"b\")[\"c\"];", true, "c"),
            ("const a|: typeof import(\"b\").c;", true, "c"),
            ("const a|: typeof import(\"b\").c.d;", true, "d"),
            ("type A| = import(\"b\").C;", true, "C"),
            ("type A|<T> = import(\"b\").C<T>;", true, "C"),
            ("const a|: typeof import(\"b\");", true, ""),
            ("const a|: typeof import(\"b\").c[\"d\"];", true, ""),
            ("const a|: typeof import(\"b\")[c];", true, ""),
            ("const a|: import(\"b\").C;", true, ""),
            ("const a|: typeof import(\"b\").c = 1;", true, ""),
            ("type A| = typeof import(\"b\").c;", true, ""),
            ("type A| = import(\"b\").C[];", true, ""),
            (
                "declare global { const a|: typeof import(\"b\")[\"c\"]; }",
                false,
                "c",
            ),
            ("declare global { type A| = import(\"b\").C; }", false, "C"),
            ("declare const a|: typeof import(\"b\")[\"c\"];", false, "c"),
            ("declare type A| = import(\"b\").C;", false, "C"),
            ("let a|: typeof import(\"b\")[\"c\"];", false, ""),
            ("type A| = import(\"b\").C;", false, ""),
            (
                "function f() { let a|: typeof import(\"b\")[\"c\"]; }",
                false,
                "",
            ),
        ] {
            let (tree, end) = marked(text);
            let name = stands_for(tree.name_at(end).parent(), in_declaration);
            let name = name.map(|name| name.text().into_owned());
            assert_eq!(name.unwrap_or_default(), wanted, "{text}");
        }
    }

    #[test]
    fn what_is_a_pattern() {
        for (text, wanted) in [
            ("({ total| } = cart);", true),
            ("({ total|: sum } = cart);", true),
            ("({ a: { total| } } = cart);", true),
            ("[{ total| }] = carts;", true),
            ("for ({ total| } of carts) {}", true),
            ("a = { total| };", false),
            ("a = [{ total| }];", false),
            ("a = b ?? { total| };", false),
            ("for (const a of [{ total| }]) {}", false),
            ("run({ total| });", false),
        ] {
            let (tree, end) = marked(text);
            let Role::Key(object) = Role::of(tree.name_at(end)) else {
                panic!("{text}");
            };
            assert_eq!(is_pattern(object), wanted, "{text}");
        }
    }

    #[test]
    fn what_is_an_import_path() {
        for (text, wanted) in [
            ("import { total } from \"./cart|\";", true),
            ("import \"./cart|\";", true),
            ("export * from \"./cart|\";", true),
            ("import cart = require(\"./cart|\");", true),
            ("const cart = require(\"./cart|\");", true),
            ("import(\"./cart|\");", true),
            ("let cart: typeof import(\"./cart|\");", true),
            ("load(\"./cart|\");", false),
            ("let cart: \"./cart|\";", false),
            ("import { \"cart|\" as total } from \"./cart\";", false),
        ] {
            let (tree, end) = marked(text);
            assert_eq!(is_import_path(tree.name_at(end)), wanted, "{text}");
        }
    }

    #[test]
    fn the_path_of_a_module_that_a_call_loads() {
        for (text, wanted) in [
            ("import(\"./cart\")", Some("./cart")),
            ("require(`./cart`)", Some("./cart")),
            ("import(`./${name}`)", Some("./${}")),
            ("import(`../${a}/b-${c}.json`)", Some("../${}/b-${}.json")),
            ("import(`./${a ? `b/${c}.json` : \"d\"}`)", Some("./${}")),
            ("import(`${name}.json`)", None),
            ("import(`.${name}/cart`)", None),
            ("import(\"./\" + name)", None),
            ("import(name)", None),
            ("load(\"./cart\")", None),
        ] {
            let tree = tree("a.ts", text);
            let mut all = tree.root().below();
            let call = all.find(|node| node.kind() == Kind::CALL_EXPRESSION);
            assert_eq!(module_path(call.unwrap()).as_deref(), wanted, "{text}");
        }
    }

    #[test]
    fn the_import_path_around_a_name() {
        for (text, wanted) in [
            ("import { total| } from \"./cart\";", Some("./cart")),
            ("import { a as total| } from \"./cart\";", Some("./cart")),
            ("import total| from \"./cart\";", Some("./cart")),
            ("import * as total| from \"./cart\";", Some("./cart")),
            ("export { total| } from \"./cart\";", Some("./cart")),
            ("export * as total| from \"./cart\";", Some("./cart")),
            ("import total| = require(\"./cart\");", Some("./cart")),
            ("import total| = Shop.total;", None),
            ("export { total| };", None),
            ("const { total| } = require(\"./cart\");", Some("./cart")),
            ("const { a: total| } = require(\"./cart\");", Some("./cart")),
            ("const total| = require(\"./cart\").total;", Some("./cart")),
            (
                "const { total| } = await import(\"./cart\");",
                Some("./cart"),
            ),
            (
                "const total = (await import(\"./cart\")).total|;",
                Some("./cart"),
            ),
            ("const total| = load(\"./cart\");", None),
            ("const load = ({ total| }) => import(\"./cart\");", None),
            ("const a = { b(total|) { require(\"./cart\"); } };", None),
            ("total|();", None),
            ("let a: import(\"./cart\").Cart|;", Some("./cart")),
            ("let a: import(\"./cart\").Shop|.Cart;", Some("./cart")),
            ("let a: import(\"./cart\").Shop.Cart|;", Some("./cart")),
            ("let a: typeof import(\"./cart\").total|;", Some("./cart")),
            ("let a: import(\"./list\").List<Cart|>;", None),
            ("let a: import(\"./list\").List<Shop.Cart|>;", None),
        ] {
            let (tree, end) = marked(text);
            let path = import_path(tree.name_at(end));
            assert_eq!(path.as_deref(), wanted, "{text}");
        }
    }

    #[test]
    fn what_an_import_takes_from_its_module() {
        for (text, wanted) in [
            ("import { total| } from \"./cart\";", Some("total")),
            ("import { total as sum| } from \"./cart\";", Some("total")),
            ("import sum| from \"./cart\";", Some("default")),
            ("import * as cart| from \"./cart\";", None),
            ("import cart| = require(\"./cart\");", None),
            (
                "export { default as sum| } from \"./cart\";",
                Some("default"),
            ),
            ("export * as cart| from \"./cart\";", None),
            (
                "const { total: sum| } = require(\"./cart\");",
                Some("total"),
            ),
            (
                "const { \"total\": sum| } = require(\"./cart\");",
                Some("total"),
            ),
            ("const cart| = require(\"./cart\");", None),
            ("let a: typeof import(\"./cart\").total|;", Some("total")),
        ] {
            let (tree, end) = marked(text);
            let taken = taken_by(tree.name_at(end));
            assert_eq!(taken.as_deref(), wanted, "{text}");
        }
    }
}
