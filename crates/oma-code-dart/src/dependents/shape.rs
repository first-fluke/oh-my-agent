//! Compare a library's declarations, skipping the implementation of each function.
//! A file using them can mention a changed name anywhere, including its bodies.

use std::collections::BTreeMap;

use oma_code_core::dependents::{Shape, Surface, Taken, Uses};

use crate::syntax::arena::Arena;
use crate::syntax::ast::{ClassKind, DirectiveKind, Flags, Kind, N, Ns};
use crate::syntax::lexer::Lexer;
use crate::syntax::parser::{self, Need};
use crate::syntax::token::T;
use crate::world::directive;

pub(super) fn before(text: &str) -> Option<Surface> {
    let arena = Arena::default();
    let parsed = parser::file(&arena, 0, text, Need::Shape);
    if !parsed.mistakes.is_empty() {
        return None;
    }
    let mut surface = Surface::default();
    for edge in super::edges(parsed.declarations) {
        super::add(&mut surface, edge.uri, edge.brings);
    }
    let known = declarations(&arena, text, parsed.declarations, &mut surface, false);
    known.then_some(surface)
}

pub(super) fn user(text: &str, mut surface: Surface) -> Surface {
    let arena = Arena::default();
    let parsed = parser::file(&arena, 0, text, Need::Shape);
    declarations(&arena, text, parsed.declarations, &mut surface, true);
    surface
}

fn declarations<'a>(
    arena: &'a Arena,
    text: &'a str,
    nodes: Ns<'a>,
    surface: &mut Surface,
    read_uses: bool,
) -> bool {
    // Private names are visible to other files of this library.
    let mut parts = nodes.iter().filter_map(|node| directive(node));
    let shared = parts.any(|one| matches!(one.kind, DirectiveKind::Part | DirectiveKind::PartOf));
    let mut known = true;
    for &node in nodes {
        if matches!(node.kind, Kind::Directive(_)) {
            continue;
        }
        if read_uses {
            let body = slice(text, node.start, node.end);
            words(body, false, &mut surface.uses, None);
        }
        if let Kind::Class(class) = node.kind {
            let mut shape = signature(
                text,
                node.start,
                if class.body == 0 {
                    node.end
                } else {
                    class.body
                },
                false,
            );
            shape.is_type = true;
            let members = parser::members_of(arena, text, node, class);
            known &= members.broken.is_empty();
            let mut declared = BTreeMap::<String, Shape>::new();
            for member in members.all {
                let tree = parser::member_of(arena, text, node, class, member);
                member_shapes(text, tree, &mut declared);
            }
            include_members(&mut shape, declared, shared);
            let name = class.word();
            if class.kind == ClassKind::Extension && !name.is_empty() && !name.starts_with('_') {
                // Calling an extension method often doesn't mention the extension's name.
                for member in shape.members.keys().filter(|name| !name.starts_with('_')) {
                    surface
                        .exports
                        .insert(format!(".{member}"), name.to_owned());
                }
            }
            if !name.is_empty() {
                surface
                    .declared
                    .entry(name.to_owned())
                    .or_default()
                    .join(shape);
            }
        } else {
            member_shapes(text, node, &mut surface.declared);
        }
    }
    for name in surface.declared.keys() {
        // A library's own name takes precedence over the same name in an import.
        surface.uses.remove(name);
        if shared || !name.starts_with('_') {
            surface.exports.insert(name.clone(), name.clone());
        }
    }
    known
}

fn include_members(shape: &mut Shape, members: BTreeMap<String, Shape>, shared: bool) {
    // A public constructor can get a parameter's type from a private field.
    let visible = |name: &str| shared || !name.starts_with('_');
    for (name, member) in &members {
        if visible(name) {
            shape.uses.join(member.uses.clone());
        }
    }
    for (name, member) in members {
        if visible(&name) || shape.uses.get(&name).is_some() {
            if !visible(&name) {
                shape.uses.join(member.uses);
            }
            shape.members.insert(name, member.text);
        }
    }
}

fn member_shapes(text: &str, node: N, declared: &mut BTreeMap<String, Shape>) {
    if let Kind::Fields(fields) = node.kind {
        let Some(first) = fields.list.first() else {
            return;
        };
        let prefix = signature(text, node.start, first.start, false);
        for field in fields.list {
            let name = field.name();
            let mut shape = prefix.clone();
            if let Kind::Variable {
                value: Some(value), ..
            } = field.kind
                && matches!(value.kind, Kind::Closure(_))
            {
                shape.text.push(' ');
                shape.text += name;
                shape.join(signature(text, value.start, value.end, true));
            } else if fields.ty.is_none() || fields.flags.has(Flags::CONST) {
                shape.join(signature(text, field.start, field.end, false));
            } else {
                shape.text.push(' ');
                shape.text += name;
            }
            declared.entry(name.to_owned()).or_default().join(shape);
        }
        return;
    }
    let function = matches!(node.kind, Kind::Function(_) | Kind::Constructor(_));
    if !function && !matches!(node.kind, Kind::Alias(_) | Kind::EnumConstant(_)) {
        return;
    }
    let mut shape = signature(text, node.start, node.end, function);
    shape.is_type = matches!(node.kind, Kind::Alias(_));
    shape.is_value = !shape.is_type;
    declared
        .entry(node.name().to_owned())
        .or_default()
        .join(shape);
}

fn slice(text: &str, from: u32, to: u32) -> &str {
    text.get(from as usize..to as usize).unwrap_or_default()
}

fn signature(text: &str, from: u32, to: u32, function: bool) -> Shape {
    let mut shape = Shape {
        is_value: true,
        ..Shape::default()
    };
    let text = slice(text, from, to);
    words(text, function, &mut shape.uses, Some(&mut shape.text));
    shape
}

/// Read actual tokens, so comments, whitespace and strings containing a name cannot
/// introduce a use. In a signature, braces within parameters are named parameters.
fn words(text: &str, function: bool, uses: &mut Uses, mut signature: Option<&mut String>) {
    let mut lexer = Lexer::new(text, 0);
    let mut depth = 0;
    for i in 0.. {
        let token = lexer.token(i);
        if token.kind == T::End {
            break;
        }
        if function
            && depth == 0
            && matches!(
                token.kind,
                T::LBrace | T::Arrow | T::Colon | T::Eq | T::Semicolon
            )
        {
            break;
        }
        match token.kind {
            T::LParen => depth += 1,
            T::RParen => depth -= 1,
            _ => {}
        }
        let word = slice(text, token.start, token.end);
        if let Some(out) = signature.as_mut() {
            out.push(' ');
            out.push_str(word);
        }
        if token.kind != T::Name {
            continue;
        }
        if i > 0 && matches!(lexer.token(i - 1).kind, T::Dot | T::QuestionDot | T::DotDot) {
            uses.add(&format!(".{word}"), Taken::All);
            // A private field can supply a public type through `this._field`.
            if word.starts_with('_') {
                uses.add(word, Taken::All);
            }
        } else if lexer.token(i + 1).kind == T::Dot && lexer.token(i + 2).kind == T::Name {
            let part = lexer.token(i + 2);
            let member = slice(text, part.start, part.end);
            uses.add(word, Taken::part(member));
            uses.add(&format!("{word}.{member}"), Taken::All);
        } else {
            uses.add(word, Taken::All);
        }
    }
}
