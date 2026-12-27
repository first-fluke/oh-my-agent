//! The value that something has by its written type.

use std::ops::Range;

use super::{Inside, Value, Values};
use crate::origins::{Origin, Read};
use crate::tokens::{Tokens, in_name};

/// Types of Python whose objects hold nothing, or do not say it.
const PLAIN: [&str; 11] = [
    "bool",
    "bytearray",
    "bytes",
    "complex",
    "dict",
    "float",
    "frozenset",
    "int",
    "list",
    "set",
    "str",
];
/// Modules with types that hold others.
const MODULES: [&str; 6] = [
    "builtins",
    "collections",
    "collections.abc",
    "contextlib",
    "typing",
    "typing_extensions",
];
/// Types that give what they hold one after the other.
const EACH: [&str; 21] = [
    "AbstractSet",
    "AsyncGenerator",
    "AsyncIterable",
    "AsyncIterator",
    "Collection",
    "Deque",
    "FrozenSet",
    "Generator",
    "Iterable",
    "Iterator",
    "List",
    "MutableSequence",
    "MutableSet",
    "Reversible",
    "Sequence",
    "Set",
    "ValuesView",
    "deque",
    "frozenset",
    "list",
    "set",
];
/// Types that have what they hold behind keys.
const KEYED: [&str; 7] = [
    "DefaultDict",
    "Dict",
    "Mapping",
    "MutableMapping",
    "OrderedDict",
    "defaultdict",
    "dict",
];
/// Types that stand behind `with`.
const MANAGERS: [&str; 4] = [
    "AbstractAsyncContextManager",
    "AbstractContextManager",
    "AsyncContextManager",
    "ContextManager",
];

impl Values<'_, '_> {
    /// What a function gives, as it is written behind `->`.
    pub(super) fn written(
        &self,
        read: &Read,
        name: usize,
        itself: Option<&Value>,
    ) -> Option<Value> {
        let tokens = &read.tokens;
        let arrow = tokens.end_of_part(tokens.statement(name), &["->"])?;
        let types = arrow + 1..tokens.end_of_part(arrow, &[":"])?;
        self.typed(read, types.start, text_of(tokens, &types)?, itself)
    }

    /// What has this type: an object of `Cart` for `Cart`, `"Cart"`, `Cart | None` and `Optional[Cart]`. The names in it mean
    /// what they mean at a token, and what has the type `Self` is like the object itself.
    pub(super) fn typed(
        &self,
        read: &Read,
        at: usize,
        text: &str,
        itself: Option<&Value>,
    ) -> Option<Value> {
        let inner = |text: &str| self.limited(|| self.typed(read, at, text, itself));
        let mut parts = split(text, '|');
        parts.retain(|part| *part != "None");
        let [part] = parts[..] else {
            return None;
        };
        for quote in ['"', '\''] {
            let quoted = part.strip_prefix(quote);
            if let Some(quoted) = quoted.and_then(|part| part.strip_suffix(quote)) {
                return inner(quoted).filter(|_| !quoted.contains(['"', '\'', '\\']));
            }
        }
        let (name, inside) = match part.split_once('[') {
            Some((name, inside)) => (name, split(inside.strip_suffix(']')?, ',')),
            None => (part, vec![]),
        };
        let names: Vec<_> = name.split('.').map(str::trim).collect();
        let is_name = |name: &&str| !name.is_empty() && name.chars().all(in_name);
        if !names.iter().all(is_name) {
            return None;
        }
        let whole = match self.meant(read, at, &names) {
            Origin::Foreign(whole) => whole,
            Origin::Made(path, name) => {
                let there = self.origins.read(&path)?;
                return match self.joined(&there, &there.made(&name), true)? {
                    Value::Class(class) => Some(Value::Object(class)),
                    _ => None,
                };
            }
            _ => return None,
        };
        let outside = || {
            let there = self.stubs().find(&whole)?;
            there.is_class().then(|| Value::Outside(whole.clone()))
        };
        let (module, name) = whole.rsplit_once('.')?;
        if !MODULES.contains(&module) {
            return outside();
        }
        let holds = |inside: fn(Box<Value>) -> Inside, one: Option<&&str>| {
            let one = one.and_then(|one| inner(one)).map(Box::new);
            Some(Value::Builtin(one.map_or(Inside::Unknown, inside)))
        };
        match (name, &inside[..]) {
            ("tuple" | "Tuple", [one, "..."]) => holds(Inside::Each, Some(one)),
            ("tuple" | "Tuple", _) => Some(Value::Builtin(Inside::Unknown)),
            ("Optional" | "Final" | "ClassVar", [one]) | ("Annotated", [one, ..]) => inner(one),
            ("Self", []) => itself.cloned(),
            ("type" | "Type", [one]) => match inner(one)? {
                Value::Object(class) => Some(Value::Class(class)),
                _ => None,
            },
            (name, [one, ..]) if EACH.contains(&name) => holds(Inside::Each, Some(one)),
            (name, [_, one]) if KEYED.contains(&name) => holds(Inside::Keyed, Some(one)),
            (name, [one, ..]) if MANAGERS.contains(&name) => {
                Some(Value::Manager(Box::new(inner(one)?)))
            }
            (name, []) if PLAIN.contains(&name) && module == "builtins" => {
                Some(Value::Builtin(Inside::Unknown))
            }
            // These say nothing.
            ("Any" | "object", _) => None,
            _ => outside(),
        }
    }

    /// What some names mean in a type at a token. The types of Python only know those of Python.
    pub(super) fn meant(&self, read: &Read, at: usize, names: &[&str]) -> Origin {
        if read.module.is_none() {
            return self.origins.in_text(read, at, names);
        }
        let whole = self.stubs().whole(read, names);
        whole.map_or(Origin::Unclear, Origin::Foreign)
    }
}

/// These tokens as they are written.
pub(super) fn text_of<'t>(tokens: &'t Tokens, all: &Range<usize>) -> Option<&'t str> {
    let last = all.end.checked_sub(1).filter(|last| *last >= all.start)?;
    let range = tokens.range(all.start).start..tokens.range(last).end;
    Some(&tokens.source().as_str()[range])
}

/// What stands between these signs, outside of brackets and quotes.
pub(super) fn split(text: &str, sign: char) -> Vec<&str> {
    let (mut depth, mut quote, mut begin) = (0_usize, None, 0);
    let mut parts = Vec::new();
    for (at, c) in text.char_indices() {
        match (c, quote) {
            (c, Some(open)) => quote = (c != open).then_some(open),
            ('"' | '\'', None) => quote = Some(c),
            ('[' | '(', None) => depth += 1,
            (']' | ')', None) => depth = depth.saturating_sub(1),
            (c, None) if c == sign && depth == 0 => {
                parts.push(text[begin..at].trim());
                begin = at + 1;
            }
            _ => {}
        }
    }
    parts.push(text[begin..].trim());
    // There can be a comma behind the last one.
    parts.retain(|part| !part.is_empty());
    parts
}
