//! What happens to the target in a place that uses it. The syntax tree says all of it.

use oma_code_core::UseKind;

use crate::pinned::{Kind, Part};
use crate::role::{Role, is_pattern};
use crate::tree::Node;

/// What takes a name from another module, or hands one on.
const PASSING: [Kind; 7] = [
    Kind::IMPORT_CLAUSE,
    Kind::IMPORT_EQUALS_DECLARATION,
    Kind::IMPORT_SPECIFIER,
    Kind::NAMESPACE_IMPORT,
    Kind::EXPORT_ASSIGNMENT,
    Kind::EXPORT_SPECIFIER,
    Kind::NAMESPACE_EXPORT,
];

/// `name` stands for the target. `is_member`: that is a property, and no variable with the same name.
pub fn kind(name: Node, is_member: bool) -> UseKind {
    let entry = name.parent();
    if entry.is_missing() {
        return UseKind::Use;
    }
    let whole = match Role::of(name) {
        Role::Property(_) => entry,
        Role::Name | Role::Value => name,
        Role::Attribute(_) => return UseKind::Write,
        Role::Taken(_) => return UseKind::Read,
        Role::Indexed(_) => return UseKind::Type,
        Role::Told(_) => return UseKind::Text,
        Role::Key(object) => {
            // `{ total }` takes the value of the variable and gives it to the property. A pattern turns that around.
            let is_variable = !is_member && entry.kind() == Kind::SHORTHAND_PROPERTY_ASSIGNMENT;
            return match is_pattern(object) == is_variable {
                true => UseKind::Write,
                false => UseKind::Read,
            };
        }
    };
    // `["total"]` in a class declares the same as `total`.
    let is_text = name.kind() != Kind::IDENTIFIER;
    let is_computed = entry.kind() == Kind::COMPUTED_PROPERTY_NAME && is_text;
    let own = if is_computed { entry } else { whole };
    let (mut inner, mut outer) = (whole, whole.parent());
    while is_same(outer) {
        (inner, outer) = (outer, outer.parent());
    }
    match outer.kind() {
        kind if PASSING.contains(&kind) => UseKind::Import,
        _ if own.parent().child(Part::Name) == own => declared(name),
        Kind::CALL_EXPRESSION | Kind::NEW_EXPRESSION if outer.child(Part::Expression) == inner => {
            UseKind::Call
        }
        Kind::DECORATOR
        | Kind::TAGGED_TEMPLATE_EXPRESSION
        | Kind::JSX_OPENING_ELEMENT
        | Kind::JSX_SELF_CLOSING_ELEMENT => UseKind::Call,
        Kind::TYPE_REFERENCE
        | Kind::TYPE_QUERY
        | Kind::TYPE_PREDICATE
        | Kind::IMPORT_TYPE
        | Kind::EXPRESSION_WITH_TYPE_ARGUMENTS => UseKind::Type,
        Kind::DELETE_EXPRESSION => UseKind::Write,
        _ if inner.is_assigned() => UseKind::Write,
        _ if is_said(inner) => UseKind::Use,
        _ => UseKind::Read,
    }
}

/// `@param total` only talks about it.
fn declared(name: Node) -> UseKind {
    match is_said(name) {
        true => UseKind::Use,
        false => UseKind::Declaration,
    }
}

/// Does this stand for the same as what is in it: `(total as number)`, `total!`, and `Shop.Cart` for `Shop`?
fn is_same(outer: Node) -> bool {
    match outer.kind() {
        Kind::PARENTHESIZED_EXPRESSION
        | Kind::NON_NULL_EXPRESSION
        | Kind::AS_EXPRESSION
        | Kind::SATISFIES_EXPRESSION
        | Kind::TYPE_ASSERTION_EXPRESSION
        | Kind::QUALIFIED_NAME => true,
        // `total<number>`, and not `extends Cart<number>`
        Kind::EXPRESSION_WITH_TYPE_ARGUMENTS => outer.parent().kind() != Kind::HERITAGE_CLAUSE,
        _ => false,
    }
}

/// Does it stand in a comment, or at the end of an element, as in `</Cart.Item>`?
fn is_said(value: Node) -> bool {
    let mut above = value.above();
    above.any(|outer| [Kind::JS_DOC, Kind::JSX_CLOSING_ELEMENT].contains(&outer.kind()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::marked;

    #[test]
    fn what_happens_to_the_target() {
        for (wanted, texts) in [
            (
                UseKind::Read,
                &[
                    "run(cart.total|);",
                    "cart|.total = 1;",
                    "cart|.total();",
                    "run(total|);",
                    "a[total|] = 1;",
                    "a = total| + 1;",
                    "if (!total|) {}",
                    "typeof total|;",
                    "`${total|}`;",
                    "cart[\"total|\"];",
                    "(cart.total| as number).b();",
                    "a = [total|];",
                    "a = { ...total| };",
                    "a = { [total|]: 1 };",
                    "a = { b: total| };",
                    "function a(b = total|) {}",
                    "for (a of total|) {}",
                    "delete total|.b;",
                    "new Cart(total|);",
                    "class A extends mixin(Cart|) {}",
                    "<Cart total={total|} />;",
                    "<Cart {...total|} />;",
                    "<Shop|.Cart />;",
                    "a = Color.Red|;",
                    // A pattern takes it out of something.
                    "const { total| } = cart;",
                    "const { total|: sum } = cart;",
                    "const { \"total|\": sum } = cart;",
                    "function a({ total| }: Cart) {}",
                    "for (const { total| } of carts) {}",
                    "({ total|: sum } = cart);",
                ][..],
            ),
            (
                UseKind::Write,
                &[
                    "cart.total| = 1;",
                    "cart[\"total|\"] = 1;",
                    "total| += 1;",
                    "total| ??= 1;",
                    "cart.total|++;",
                    "--total|;",
                    "(cart.total| as number) = 1;",
                    "(<number>cart.total|) = 1;",
                    "cart.total|! += 1;",
                    "[total|] = list;",
                    "[a, ...total|] = list;",
                    "({ a: total| } = cart);",
                    "for (cart.total| of list) {}",
                    "for (total| in list) {}",
                    "delete cart.total|;",
                    "delete (cart as any).total|;",
                    "a = { total|: 1 };",
                    "a = { \"total|\": 1 };",
                    "a = { [\"total|\"]: 1 };",
                    "a = { total|() {} };",
                    "a = { get total|() { return 1 } };",
                    "<Cart total|={1} />;",
                    "<Cart total| />;",
                ],
            ),
            (
                UseKind::Call,
                &[
                    "total|();",
                    "cart.total|();",
                    "cart?.total|?.();",
                    "cart[\"total|\"]();",
                    "total|<number>();",
                    "(total|)();",
                    "total|!();",
                    "(total| as any)();",
                    "cart.total|`a`;",
                    "new Cart|();",
                    "new Cart|;",
                    "new Shop.Cart|();",
                    "new Cart|<number>();",
                    "class A { @total| b = 1; }",
                    "@Cart|() class A {}",
                    "class A extends mixin|(Cart) {}",
                    "<Cart| />;",
                    "<Cart|></Cart>;",
                    "<Shop.Cart| a={1} />;",
                    "class A extends B { constructor() { super|(); } }",
                ],
            ),
            (
                UseKind::Type,
                &[
                    "let a: Cart|;",
                    "let a: Shop.Cart|[];",
                    "let a: Shop|.Cart;",
                    "let a: Cart[\"total|\"];",
                    "let a: typeof total|;",
                    "let a: typeof cart.total|;",
                    "let a: keyof Cart|;",
                    "let a: import(\"./cart\").Cart|;",
                    "let a: Color.Red|;",
                    "run<Cart|>();",
                    "a = b as Cart|;",
                    "class A extends Cart| {}",
                    "class A extends Shop.Cart|<number> {}",
                    "class A implements Cart| {}",
                    "interface A extends Cart| {}",
                    "function a(b: any): b| is Cart {}",
                ],
            ),
            (
                UseKind::Declaration,
                &[
                    "interface Cart| {}",
                    "class A extends B { total| = 1 }",
                    "class A extends B { \"total|\" = 1 }",
                    "class A extends B { [\"total|\"] = 1 }",
                    "class A extends B { total|() {} }",
                    "class A extends B { get total|() { return 1 } }",
                    "interface A { total|: number }",
                    "class A { constructor(readonly total|: number) {} }",
                    "namespace Shop| {}",
                    "function total|(a: string): void;",
                    "enum Color| { Blue }",
                ],
            ),
            (
                UseKind::Import,
                &[
                    "import { total| } from \"./cart\";",
                    "import { total| as sum } from \"./cart\";",
                    "import total| from \"./cart\";",
                    "import * as total| from \"./cart\";",
                    "import a = Shop.Cart|;",
                    "export { total| };",
                    "export { total| as sum } from \"./cart\";",
                    "export * as total| from \"./cart\";",
                    "export default total|;",
                    "export = total|;",
                ],
            ),
            (
                UseKind::Text,
                &["let a: Pick<Cart, \"total|\">;", "\"total|\" in cart;"],
            ),
            (
                UseKind::Use,
                &[
                    "<Cart></Cart|>;",
                    "<Shop.Cart></Shop.Cart|>;",
                    "<Shop.Cart></Shop|.Cart>;",
                    "/** {@link total|} */ let a;",
                    "/** {@link cart.total|} */ let a;",
                    "/** @see total| */ let a;",
                    "/** @param total| what it costs */ function a(total) {}",
                ],
            ),
        ] {
            for text in texts {
                // `<number>total` would be an element.
                let path = if text.contains("</") || text.contains("/>") {
                    "a.tsx"
                } else {
                    "a.ts"
                };
                let (tree, end) = marked(path, text);
                let name = tree.name_at(end);
                let name = match name.is_missing() {
                    true => tree.around(end - 1),
                    false => name,
                };
                assert_eq!(kind(name, true), wanted, "{text}");
                assert_eq!(kind(name, false), wanted, "{text}");
            }
        }
    }

    #[test]
    fn a_name_that_stands_for_a_property_and_for_a_variable() {
        for (text, property, variable) in [
            ("a = { total| };", UseKind::Write, UseKind::Read),
            ("({ total| } = cart);", UseKind::Read, UseKind::Write),
            ("({ total| = 1 } = cart);", UseKind::Read, UseKind::Write),
            ("[{ total| }] = carts;", UseKind::Read, UseKind::Write),
        ] {
            let (tree, end) = marked("a.ts", text);
            let name = tree.name_at(end);
            assert_eq!(kind(name, true), property, "{text}");
            assert_eq!(kind(name, false), variable, "{text}");
        }
    }
}
