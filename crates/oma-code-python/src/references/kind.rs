//! What happens to the target in a place that uses it. The tokens around the name say all of it.

use oma_code_core::UseKind;

use crate::mentions::Asked;
use crate::tokens::{Kind, Role, Tokens};

/// So far this looks for what gives a name its value. A table with thousands of rows is one statement, and each row can
/// have a use.
const LONGEST: usize = 1000;

/// `token` stands for the target.
pub fn kind(tokens: &Tokens, token: usize, asked: &Asked) -> UseKind {
    let statement = tokens.statement(token);
    let is_text = tokens.kind(token) == Some(Kind::Text);
    match tokens.role_of(token) {
        _ if tokens.is(statement, "__all__") => return UseKind::Import,
        _ if is_text => {}
        Role::Import => return UseKind::Import,
        Role::Argument if tokens.in_pattern(token) => return UseKind::Read,
        Role::Argument => return UseKind::Label,
        Role::Parameter if asked.fixture.is_some() => return UseKind::Parameter,
        Role::Parameter | Role::Declared => return UseKind::Declaration,
        _ => {}
    }
    // `cart["total"]` gets at the value of a key as `cart.total` does at that of an attribute.
    let key = tokens.bracket(token).filter(|open| {
        let is_alone = open + 1 == token && tokens.is(token + 1, "]");
        is_text && !asked.is_class && is_alone && tokens.is_behind_value(*open)
    });
    // Where the brackets around it begin to count, and what stands behind it.
    let (first, next) = key.map_or((token, token + 1), |open| (open, token + 2));
    if tokens.in_pattern(token) {
        return in_pattern(tokens, token, is_text);
    }
    if is_called(tokens, statement, next, asked.is_class) {
        return UseKind::Call;
    }
    if is_in_type(tokens, statement, first) {
        return UseKind::Type;
    }
    if is_text && key.is_none() {
        // `{"total": 1}` makes a dictionary that has it.
        let around = tokens.bracket(token);
        let is_entry = tokens.is(next, ":") && around.is_some_and(|open| tokens.is(open, "{"));
        return if is_entry {
            UseKind::Write
        } else {
            UseKind::Text
        };
    }
    if matches!(tokens.text(statement), "global" | "nonlocal") {
        return UseKind::Use;
    }
    // In the body of a class the names are its attributes.
    let is_attribute = || {
        let is_name = tokens.before(token) != "." && key.is_none();
        is_name && tokens.is_in_class(token)
    };
    if tokens.has_type(token) {
        // `total: int` alone gives it no value.
        let mut signs = tokens.around(token);
        let has_value = signs.any(|at| tokens.is(at, "=") && tokens.bracket(at).is_none());
        return match has_value && !is_attribute() {
            true => UseKind::Write,
            false => UseKind::Declaration,
        };
    }
    if !is_target(tokens, first, next) {
        UseKind::Read
    } else if !tokens.is_update(next) && is_attribute() {
        UseKind::Declaration
    } else {
        UseKind::Write
    }
}

/// What `case` does with it: `case Cart()`, `case Color.RED`, `case {"total": 1}`, and `case [total, *_]`, which gives it a
/// value.
fn in_pattern(tokens: &Tokens, token: usize, is_text: bool) -> UseKind {
    match tokens.text(token + 1) {
        "(" => UseKind::Type,
        "." => UseKind::Read,
        _ if is_text || tokens.before(token) == "." => UseKind::Read,
        _ => UseKind::Write,
    }
}

/// `total()`, `@total`, and for a class `Cart[int]()`.
fn is_called(tokens: &Tokens, statement: usize, next: usize, is_class: bool) -> bool {
    match tokens.text(next) {
        "(" => true,
        "[" if is_class => {
            let mut behind = next + 1..tokens.len();
            let end = behind.find(|at| tokens.is(*at, "]") && tokens.bracket(*at) == Some(next));
            end.is_some_and(|end| tokens.is(end + 1, "("))
        }
        // The end of a statement has no text.
        "" => tokens.is(statement, "@") && tokens.bracket(next - 1).is_none(),
        _ => false,
    }
}

/// Does it say what something is: a value, a parameter or a class, or what `except` catches?
fn is_in_type(tokens: &Tokens, statement: usize, first: usize) -> bool {
    let mut outer = first;
    while let Some(open) = tokens.bracket(outer) {
        if tokens.has_bases(open) {
            return true;
        }
        if tokens.function(open).is_some() {
            break;
        }
        if tokens.is(open, "(") && tokens.is_behind_value(open) {
            // `Annotated[int, limit(total)]`
            return false;
        }
        outer = open;
    }
    let mut before = statement..outer;
    let is_caught = tokens.is(statement, "except")
        && !before.any(|at| tokens.bracket(at).is_none() && matches!(tokens.text(at), ":" | "as"));
    is_caught || tokens.is_in_type(outer)
}

/// Does it get a value here, or lose the one it has?
fn is_target(tokens: &Tokens, first: usize, next: usize) -> bool {
    if matches!(tokens.text(next), "." | "[") {
        return false;
    }
    if tokens.is(next, ":=") || tokens.is_update(next) || tokens.before(tokens.value(next)) == "as"
    {
        return true;
    }
    let mut outer = first;
    loop {
        let mut before = tokens.beside(outer).take(LONGEST);
        let word = before.find(|at| matches!(tokens.text(*at), "for" | "in" | "del"));
        if word.is_some_and(|at| !tokens.is(at, "in")) || tokens.before(outer) == "as" {
            return true;
        }
        match tokens.bracket(outer) {
            // `for (name, total) in all`
            Some(open) if !tokens.is(open, "{") && !tokens.is_behind_value(open) => outer = open,
            Some(_) => return false,
            None => break,
        }
    }
    let behind = outer..tokens.around(outer).end;
    let mut signs = behind
        .take(LONGEST)
        .filter(|at| tokens.bracket(*at).is_none());
    let sign = signs.find(|at| matches!(tokens.text(*at), "=" | ":"));
    sign.is_some_and(|sign| tokens.is(sign, "="))
}

#[cfg(test)]
mod tests;
