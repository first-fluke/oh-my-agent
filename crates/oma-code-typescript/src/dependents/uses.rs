//! Which names some code of TypeScript uses, and how much of each.

use std::collections::BTreeSet;

use oma_code_core::dependents::{Taken, Uses};
use tsrs_ast::Kind as K;

use super::shape::{At, access, first_of, path_of, plain, property_name, root_of};

/// How a module is called that some code loads without a name for it. No name of the language has a space in it.
pub fn module_name(path: &str) -> String {
    format!("{MODULE}{path}")
}

pub const MODULE: &str = "import ";

/// The path in `import("./cart")` and `require("./cart")`.
pub fn loaded(node: At) -> Option<&'static str> {
    if node.kind() != K::CallExpression {
        return None;
    }
    let callee = node.as_call_expression().expression;
    let is_load = callee.kind() == K::ImportKeyword || plain(callee) == "require";
    let path = node.arguments().first().filter(|_| is_load)?;
    let is_text = matches!(
        path.kind(),
        K::StringLiteral | K::NoSubstitutionTemplateLiteral
    );
    is_text.then(|| path.text())
}

/// How much somebody takes of a module that is loaded here: `const { total } = await import("./cart")` and
/// `(await import("./cart")).total`.
pub fn taken_of(node: At) -> Taken {
    let mut value = node;
    while let Some(above) = value.parent() {
        match above.kind() {
            K::AwaitExpression | K::ParenthesizedExpression => value = above,
            K::PropertyAccessExpression => {
                let part = access(above).1.text();
                let is_promise = ["then", "catch", "finally"].contains(&part);
                return if is_promise {
                    taken_later(above)
                } else {
                    Taken::part(part)
                };
            }
            K::VariableDeclaration => return taken_by(above.as_variable_declaration().name),
            _ => break,
        }
    }
    Taken::All
}

/// `import("./cart").then(({ total }) => total)` and `import("./cart").then((cart) => cart.total)`
fn taken_later(then: At) -> Taken {
    let call = then
        .parent()
        .filter(|call| call.kind() == K::CallExpression);
    let handler = call.and_then(|call| call.arguments().first().copied());
    let is_function = |one: &At| matches!(one.kind(), K::ArrowFunction | K::FunctionExpression);
    let handler = handler.filter(is_function);
    let Some((body, first)) =
        handler.and_then(|one| Some((one.body()?, *one.parameters().first()?)))
    else {
        return Taken::All;
    };
    let name = first.as_parameter_declaration().name;
    if name.kind() != K::Identifier {
        return taken_by(name);
    }
    let mut uses = Uses::default();
    used(body, &mut uses);
    let taken = uses.get(name.text()).cloned();
    taken.unwrap_or(Taken::Parts(BTreeSet::new()))
}

/// The parts that a pattern takes. A variable gets everything.
fn taken_by(name: At) -> Taken {
    if name.kind() != K::ObjectBindingPattern {
        return Taken::All;
    }
    let mut parts = BTreeSet::new();
    for one in name.elements() {
        let part = one.property_name().or(one.name()).map_or("", plain);
        if one.as_binding_element().dot_dot_dot_token().is_some() || part.is_empty() {
            return Taken::All;
        }
        parts.insert(part.to_owned());
    }
    Taken::Parts(parts)
}

/// Adds every name that a node uses.
pub fn used(node: At, uses: &mut Uses) {
    match node.kind() {
        K::Identifier => uses.add(node.text(), Taken::All),
        K::PropertyAccessExpression | K::QualifiedName => {
            let (whole, part) = access(node);
            match root_of(whole) {
                Some(root) => uses.add(root, Taken::part(part.text())),
                None => used(whole, uses),
            }
        }
        K::ImportType => {
            let type_ = node.as_import_type_node();
            if let Some(path) = path_of(type_.argument) {
                let taken = type_.qualifier.map(first_of);
                uses.add(&module_name(path), taken.map_or(Taken::All, Taken::part));
            }
            node.type_arguments()
                .iter()
                .for_each(|one| used(*one, uses));
        }
        K::ImportDeclaration | K::JSImportDeclaration | K::ExportDeclaration => {}
        _ => {
            let load = loaded(node);
            if let Some(path) = load {
                uses.add(&module_name(path), taken_of(node));
            }
            // A key is no use, but `{ total }` is one.
            let is_own = node.kind() != K::ShorthandPropertyAssignment;
            let names = [node.name().filter(|_| is_own), property_name(node)];
            let is_name = |child| names.contains(&Some(child)) || load.is_some();
            node.for_each_child(&mut |child| {
                if child.kind() != K::Identifier || !is_name(child) {
                    used(child, uses);
                }
                false
            });
        }
    }
}
