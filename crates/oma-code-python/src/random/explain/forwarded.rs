//! Check a narrower case than the source resolver: a single forwarding call at every
//! step and a written parameter at the end. A field or a second destination needs review.

use crate::mentions::Asked;
use crate::origins::{Origin, Origins, Read};
use crate::tokens::{Kind, Role, Tokens};
use crate::ty::Spot;
use crate::values::{Value, Values};

pub(super) fn parameter(
    origins: &Origins,
    read: &Read,
    called: usize,
    asked: &Asked,
) -> Option<String> {
    let values = Values::new(origins);
    let name = &asked.name;
    let declared = |read: &Read, token| match origins.at(read, token) {
        Origin::Made(path, name) => origins.is_declared(&path, &name),
        _ => false,
    };
    let class = match values.named(read, called)? {
        Value::Class(class) if declared(read, called) => class,
        Value::Function(spot, _) => {
            let there = origins.read(&spot.path)?;
            let function = there.tokens.at(spot.offset)?;
            let decorators = values.decorators(&there, function)?;
            if !(decorators.is_empty() && declared(read, called)
                || decorators == ["builtins.staticmethod"]
                    && called >= 2
                    && read.tokens.before(called) == "."
                    && declared(read, called - 2))
            {
                return None;
            }
            let next = forwarded(&there.tokens, function, name)?;
            if !declared(&there, next) {
                return None;
            }
            let Value::Class(class) = values.named(&there, next)? else {
                return None;
            };
            class
        }
        _ => return None,
    };
    let related = |class: &Spot| asked.owns(class) || asked.kin.above.classes.contains(class);
    if related(&class) || values.ancestors(&class).iter().any(related) {
        return None;
    }
    for constructor in values.constructors(&class)? {
        let there = origins.read(&constructor.path)?;
        let tokens = &there.tokens;
        let function = tokens.at(constructor.offset)?;
        if let Some(parameter) = tokens.taking(function, name) {
            let at = tokens.source().position(tokens.range(parameter).start);
            return Some(format!(
                "the keyword reaches the parameter at {}:{at}",
                there.path
            ));
        }
        let next = forwarded(tokens, function, name)?;
        if !tokens.is(next, "__init__")
            || !matches!(values.before(&there, next - 1), Some(Value::Super(_)))
        {
            return None;
        }
    }
    None
}

/// Where does the one unpacking of the catch-all parameter go? Removing a different
/// literal key leaves this one alone. Other reads and writes are not evidence.
fn forwarded(tokens: &Tokens, function: usize, name: &str) -> Option<usize> {
    if tokens.taking(function, name).is_some() {
        return None;
    }
    let rest = tokens
        .around(function)
        .find(|at| tokens.before(*at) == "**" && tokens.role_of(*at) == Role::Parameter)?;
    let end = tokens.end_of_part(rest, &[",", ")"])?;
    if !(end == rest + 1
        || end == rest + 3 && tokens.is(rest + 1, ":") && tokens.is(rest + 2, "Any"))
    {
        return None;
    }
    if tokens
        .inside(function)
        .any(|at| matches!(tokens.text(at), "eval" | "exec" | "vars" | "locals"))
    {
        return None;
    }
    let mut call = None;
    for at in tokens
        .inside(function)
        .filter(|at| *at != rest && tokens.is(*at, tokens.text(rest)))
    {
        if tokens.statement(at) != tokens.statement(function)
            && tokens.enclosing_def(at)? != tokens.statement(function)
        {
            return None;
        }
        if tokens.before(at) == "**"
            && matches!(tokens.text(at + 1), "," | ")")
            && matches!(tokens.before(at - 1), "(" | ",")
            && call.is_none()
        {
            let open = tokens.bracket(at)?;
            if !tokens.is(open, "(") || tokens.has_bases(open) {
                return None;
            }
            call = Some(tokens.called(at)?);
            continue;
        }
        if !tokens.is(at + 1, ".")
            || !tokens.is(at + 2, "pop")
            || !tokens.is(at + 3, "(")
            || tokens.kind(at + 4) != Some(Kind::Text)
            || !matches!(tokens.text(at + 5), "," | ")")
        {
            return None;
        }
        let key = &tokens.source().as_str()[tokens.content(at + 4)];
        if key == name || key.contains('\\') {
            return None;
        }
    }
    call
}
