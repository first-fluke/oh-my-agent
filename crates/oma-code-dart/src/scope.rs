//! What a plain name means inside of its file, before the library and the imports are asked.

use crate::syntax::ast::{Case, Class, ClassKind, Constructor, Flags, ForHeader, Kind, N, Ns};
use crate::world::{World, is_field};

impl<'a> World<'a> {
    /// What this name means where `from` stands, if something around it declares it: one declaration, or a getter and a
    /// setter, or the same variable in several alternatives of a pattern. None: the list of all values that every enum
    /// has without writing it, `values`.
    pub fn lexical(&self, name: &str, from: N<'a>) -> Option<Ns<'a>> {
        let mut child = from;
        // The part of a constructor that the name stands in.
        let mut piece = from;
        while let Some(node) = child.parent() {
            if matches!(node.kind, Kind::Constructor(_)) {
                piece = child;
            }
            // What stands behind `@` does not see what it is written on.
            if !matches!(child.kind, Kind::Annotation { .. }) {
                let mut found = Vec::new();
                match node.kind {
                    Kind::Class(class) => {
                        self.in_class(class, child, piece, name, &mut found);
                        if found.is_empty() && !is_in_head(class, child) {
                            let members = self.member(node, name);
                            let implicit = class.kind == ClassKind::Enum && name == "values";
                            if !members.is_empty() || implicit {
                                return Some(members);
                            }
                        }
                    }
                    _ => around(node, child, name, &mut found),
                }
                if !found.is_empty() {
                    return Some(self.arena.list(&found));
                }
            }
            child = node;
        }
        None
    }

    /// What a class declares beside its members.
    fn in_class(
        &self,
        class: &Class<'a>,
        child: N<'a>,
        piece: N<'a>,
        name: &str,
        found: &mut Vec<N<'a>>,
    ) {
        named(class.type_params, name, found);
        // The values of fields see the parameters of the primary constructor when they are set together with it, and so
        // does its body.
        let Some(Kind::Primary(primary)) = class.primary.map(|primary| primary.kind) else {
            return;
        };
        let sees = match child.kind {
            Kind::Fields(_) => !child.has(Flags::LATE | Flags::STATIC),
            Kind::Constructor(_) => child.has(Flags::PRIMARY_BODY),
            _ => false,
        };
        if sees && found.is_empty() {
            let body = match child.kind {
                Kind::Constructor(constructor) => constructor.body.node(),
                _ => None,
            };
            parameters(primary, piece.is(body), name, found);
            found.retain(|param| !is_field(class, param));
        }
    }
}

fn is_in_head<'a>(class: &Class<'a>, child: N<'a>) -> bool {
    let lists = [class.type_params, class.on, class.with, class.implements];
    child.is(class.extends) || lists.iter().any(|list| child.is_in(list))
}

/// What a node declares for the names in `child`, which stands in it.
fn around<'a>(node: N<'a>, child: N<'a>, name: &str, found: &mut Vec<N<'a>>) {
    match node.kind {
        Kind::Block(statements) => locals(statements, name, found),
        Kind::Case(case) => in_case(node, case, child, name, found),
        Kind::For(each) | Kind::ForElement(each) => match each.header {
            ForHeader::Each { target, of } if !child.is(Some(of)) => locals(&[target], name, found),
            ForHeader::Steps {
                first: Some(first), ..
            } => locals(&[first], name, found),
            _ => {}
        },
        Kind::If(test) | Kind::IfElement(test) => {
            if child.is(test.guard) || child.is(Some(test.then)) {
                found.extend(
                    test.pattern
                        .iter()
                        .flat_map(|pattern| variables(pattern, name)),
                );
            }
        }
        Kind::Function(function) | Kind::Closure(function) => {
            named(function.type_params, name, found);
            if found.is_empty() && !child.is(function.returns) && !child.is_in(function.params) {
                named(function.params, name, found);
            }
        }
        Kind::Constructor(constructor) if !child.is_in(constructor.params) => {
            parameters(constructor, child.is(constructor.body.node()), name, found);
        }
        Kind::Alias(alias) => named(alias.type_params, name, found),
        Kind::FunctionType { type_params, .. } => named(type_params, name, found),
        Kind::Catch { params, body, .. } if child.is(Some(body)) => named(params, name, found),
        _ => {}
    }
}

fn in_case<'a>(node: N<'a>, case: &Case<'a>, child: N<'a>, name: &str, found: &mut Vec<N<'a>>) {
    let in_body = child.is_in(case.body);
    if in_body {
        locals(case.body, name, found);
    }
    if !found.is_empty() || child.is(case.pattern) {
        return;
    }
    found.extend(case.pattern.iter().flat_map(|one| variables(one, name)));
    if in_body {
        let above = with_same_body(node).into_iter();
        let above = above.filter(|other| *other != node);
        found.extend(above.flat_map(|case| in_pattern(case, name)));
    }
}

/// The cases of a `switch` that lead to the same body as this one, with itself. They declare the same variables.
fn with_same_body<'a>(node: N<'a>) -> Vec<N<'a>> {
    let Some(Kind::Switch { cases, .. }) = node.parent().map(|parent| parent.kind) else {
        return vec![node];
    };
    let leads_on = |case: &&N| matches!(case.kind, Kind::Case(case) if case.body.is_empty());
    let Some(at) = cases.iter().position(|case| *case == node) else {
        return vec![node];
    };
    let above = cases[..at].iter().rev().take_while(leads_on).count();
    let below = cases[at..].iter().take_while(leads_on).count();
    cases[at - above..]
        .iter()
        .copied()
        .take(above + below + 1)
        .collect()
}

/// In the body of a constructor `this.x` and `super.x` declare nothing: there the field is meant.
fn parameters<'a>(
    constructor: &Constructor<'a>,
    in_body: bool,
    name: &str,
    found: &mut Vec<N<'a>>,
) {
    named(constructor.params, name, found);
    found.retain(|param| !in_body || !param.has(Flags::THIS | Flags::SUPER));
}

fn named<'a>(list: &[N<'a>], name: &str, found: &mut Vec<N<'a>>) {
    found.extend(list.iter().filter(|node| node.name() == name));
}

/// What these statements declare for the block that they stand in.
fn locals<'a>(statements: &[N<'a>], name: &str, found: &mut Vec<N<'a>>) {
    for &statement in statements {
        let mut statement = statement;
        while let Kind::Labeled {
            statement: labeled, ..
        } = statement.kind
        {
            statement = labeled;
        }
        match statement.kind {
            Kind::Locals(variables) => named(variables.list, name, found),
            Kind::Function(_) => named(&[statement], name, found),
            Kind::PatternDeclaration { pattern, .. } => found.extend(variables(pattern, name)),
            _ => {}
        }
    }
}

/// The variables of this name that a pattern declares.
fn variables<'a>(pattern: N<'a>, name: &str) -> Vec<N<'a>> {
    let mut all = Vec::new();
    all_variables(pattern, &mut all);
    all.retain(|variable| variable.name() == name && name != "_");
    all
}

/// The same for the pattern of a case.
fn in_pattern<'a>(case: N<'a>, name: &str) -> Vec<N<'a>> {
    match case.kind {
        Kind::Case(case) => {
            let patterns = case.pattern.iter();
            patterns.flat_map(|one| variables(one, name)).collect()
        }
        _ => Vec::new(),
    }
}

/// Every place that declares this variable of a pattern. The alternatives of `A(:final x) || B(:final x)` declare it
/// together, and so do the cases of a `switch` that lead to the same body.
pub fn declared_with<'a>(variable: N<'a>) -> Vec<N<'a>> {
    let name = variable.name();
    let all = variable.ancestors().find_map(|node| match node.kind {
        Kind::Case(_) => {
            let cases = with_same_body(node).into_iter();
            Some(cases.flat_map(|case| in_pattern(case, name)).collect())
        }
        Kind::If(test) | Kind::IfElement(test) => {
            let patterns = test.pattern.iter();
            Some(patterns.flat_map(|one| variables(one, name)).collect())
        }
        Kind::PatternDeclaration { pattern, .. } => Some(variables(pattern, name)),
        _ => None,
    });
    // `_` declares nothing that has a name.
    let all: Vec<N> = all.unwrap_or_default();
    if all.is_empty() { vec![variable] } else { all }
}

/// Every variable that a pattern declares.
fn all_variables<'a>(pattern: N<'a>, found: &mut Vec<N<'a>>) {
    match pattern.kind {
        Kind::VariablePattern { assigns: false, .. } => found.push(pattern),
        Kind::ConstantPattern(_) | Kind::RelationalPattern(_) => {}
        _ => pattern.each_child(|child| all_variables(child, found)),
    }
}

/// The class that a declaration is a member of.
pub fn class_of<'a>(member: N<'a>) -> Option<N<'a>> {
    let mut parent = member.parent()?;
    if matches!(parent.kind, Kind::Fields(_) | Kind::Primary(_)) {
        parent = parent.parent()?;
    }
    let Kind::Class(class) = parent.kind else {
        return None;
    };
    let is_one = match member.kind {
        Kind::Parameter(_) => is_field(class, member),
        Kind::TypeParameter { .. } => false,
        _ => true,
    };
    is_one.then_some(parent)
}

/// The class that a node stands in.
pub fn class_around<'a>(node: N<'a>) -> Option<N<'a>> {
    node.ancestors()
        .find(|node| matches!(node.kind, Kind::Class(_)))
}
