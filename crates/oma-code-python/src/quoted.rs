//! Types between quotes, like `Cart` in `def make() -> "Cart"`. Whether a text is one goes by the place where it stands.

use crate::around::is_standard;
use crate::origins::{Origin, Origins, Read};
use crate::scopes::Scope;
use crate::tokens::{Kind, Tokens, in_name, name_at};

/// Which argument of a call it is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Argument<'t> {
    Number(usize),
    Name(&'t str),
}

/// Functions that take a name or a path as text.
const BY_TEXT: [&str; 10] = [
    "mock.patch",
    "mock.patch.dict",
    "mock.patch.multiple",
    "operator.attrgetter",
    "operator.methodcaller",
    "pytest.mark.parametrize",
    "pytest.param",
    "unittest.mock.patch",
    "unittest.mock.patch.dict",
    "unittest.mock.patch.multiple",
];

/// Types of Python that have others in square brackets.
const GENERIC: [&str; 6] = ["dict", "frozenset", "list", "set", "tuple", "type"];

impl Origins<'_> {
    /// What a name stands for in this text if that is a type. The offset is that of the name.
    pub fn in_type(&self, read: &Read, token: usize, offset: usize) -> Origin {
        let source = read.tokens.source().as_str();
        let content = read.tokens.content(token);
        let begin = read.tokens.range(token).start;
        let before = &source[content.start..offset];
        let first = before.rfind(|c| !in_name(c) && c != '.');
        let first = first.map_or(before, |at| {
            before[at..].trim_start_matches(|c| !in_name(c))
        });
        // `rf"Cart"` is no type. And what stands in quotes again, or behind a `\`, can be something else.
        let is_plain = source[begin..].starts_with(['"', '\'']);
        if !is_plain || source[content].contains(['"', '\'', '\\']) {
            return Origin::Unclear;
        }
        let mut names: Vec<_> = first.split_terminator('.').collect();
        names.push(name_at(source, offset));
        self.in_text(read, token, &names)
    }

    /// Is this text a type? Nothing when that depends on more than the text.
    pub fn is_type(&self, read: &Read, token: usize) -> Option<bool> {
        let tokens = &read.tokens;
        let is_there = tokens.is_in_type(token) || self.is_alias(read, token)?;
        let mut at = token;
        while let Some(open) = tokens.bracket(at) {
            if tokens.function(open).is_some() {
                break;
            }
            // In TypedDict("Data", {"item": "Cart"}) the call decides
            // whether a dictionary value is a type.
            if tokens.is(open, "{") && is_there {
                return None;
            }
            if tokens.is_behind_value(open) {
                let of = self.at(read, open - 1);
                let argument = argument(tokens, open, at);
                if tokens.is(open, "(") {
                    if self.plain_callable(&of) {
                        return Some(false);
                    }
                    return is_argument_type(&of, argument, at == token);
                }
                match typing(&of) {
                    Some("Literal") => return Some(false),
                    // Only the first one is a type.
                    Some("Annotated") if argument != Argument::Number(0) => return Some(false),
                    // `Alias = dict[str, "Cart"]`
                    Some(_) if !is_there => return Some(true),
                    Some(_) => {}
                    None if is_there && self.is_generic(&of) => {}
                    None => return None,
                }
            }
            at = open;
        }
        Some(is_there)
    }

    /// A project function or class can take ordinary strings. A decorator
    /// can replace it, and an assignment can give a typing function its name.
    fn plain_callable(&self, origin: &Origin) -> bool {
        let Origin::Made(path, name) = origin else {
            return false;
        };
        let Some(read) = self.read(path) else {
            return false;
        };
        let [at] = read.made(name)[..] else {
            return false;
        };
        matches!(read.tokens.before(at), "def" | "class") && read.tokens.decorators(at).is_empty()
    }

    /// Does this get a name as a type: `Alias: TypeAlias = "Cart"`, `type Alias = "Cart"`?
    fn is_alias(&self, read: &Read, token: usize) -> Option<bool> {
        let tokens = &read.tokens;
        let start = tokens.statement(token);
        if tokens.is(start, "type") && tokens.kind(start + 1) == Some(Kind::Name) {
            return Some(true);
        }
        let mut signs = (start..token).filter(|at| tokens.is(*at, "="));
        let Some(sign) = signs.find(|at| tokens.bracket(*at).is_none()) else {
            return Some(false);
        };
        // The assignment can follow a header on the same line.
        if !tokens.is_in_type(sign) {
            return Some(false);
        }
        // Follow a renamed import. A computed annotation or an assignment
        // such as Marker = TypeAlias needs a type to settle it.
        let chain = tokens.chain(sign);
        if tokens.before(*chain.last()?) != ":" {
            return None;
        }
        let of = self.at(read, sign - 1);
        match typing(&of) {
            Some(name) => Some(name == "TypeAlias"),
            None => is_builtin(&of).then_some(false),
        }
    }

    /// Is it a type that others can stand behind in square brackets? A class can also have keys there.
    fn is_generic(&self, origin: &Origin) -> bool {
        match origin {
            Origin::Foreign(name) => {
                let module = name.split('.').next().unwrap_or_default();
                module != "builtins" && is_standard(&[module])
            }
            Origin::Made(path, name) => self.read(path).is_some_and(|read| {
                let owners = read.owners(name);
                let made = owners
                    .iter()
                    .flat_map(|owners| owners.made_by(Scope::Module));
                let heads: Option<Vec<_>> = made.map(|class| read.tokens.head(class)).collect();
                // `class Box(Generic[Item])`, `class Box[Item]`
                let source = read.tokens.source().as_str();
                heads.is_some_and(|heads| heads.into_iter().all(|head| source[head].contains('[')))
            }),
            _ => false,
        }
    }
}

/// What `typing` calls this, or Python itself when others can stand behind it in square brackets.
pub fn typing(origin: &Origin) -> Option<&str> {
    let Origin::Foreign(name) = origin else {
        return None;
    };
    let (module, name) = name.split_once('.')?;
    let is_type = match module {
        "typing" | "typing_extensions" => !name.contains('.'),
        "builtins" => GENERIC.contains(&name),
        _ => false,
    };
    is_type.then_some(name)
}

/// The argument of a call in which a token stands.
fn argument(tokens: &Tokens, open: usize, at: usize) -> Argument<'_> {
    let mut last = open;
    let mut count = 0;
    for comma in open + 1..at {
        if tokens.is(comma, ",") && tokens.bracket(comma) == Some(open) {
            (last, count) = (comma, count + 1);
        }
    }
    if tokens.is(last + 2, "=") {
        Argument::Name(tokens.text(last + 1))
    } else {
        Argument::Number(count)
    }
}

fn is_builtin(origin: &Origin) -> bool {
    matches!(origin, Origin::Foreign(name) if name.starts_with("builtins."))
}

/// Does a function take this argument as a type? Nothing when that depends on more. A text in a list or in another
/// bracket is not the argument itself.
fn is_argument_type(of: &Origin, argument: Argument, is_itself: bool) -> Option<bool> {
    // The spelling of the callee cannot rule out a typing function.
    // A call through an alias or a subscript can still be a cast.
    let Some(known) = typing(of) else {
        // These APIs take names as text. Check the import, since another
        // object can have a callable with the same name.
        if matches!(of, Origin::Foreign(name) if BY_TEXT.contains(&&**name)) {
            return Some(false);
        }
        return is_builtin(of).then_some(false);
    };
    let is_type = match (known, argument) {
        ("cast", Argument::Number(0) | Argument::Name("typ"))
        | ("assert_type" | "NewType" | "TypeAliasType", Argument::Number(1)) => true,
        // Here it is the name that the type gets.
        (
            "NamedTuple" | "NewType" | "ParamSpec" | "TypeAliasType" | "TypeVar" | "TypeVarTuple"
            | "TypedDict",
            Argument::Number(0),
        ) => false,
        ("TypeVar", Argument::Number(_) | Argument::Name("bound" | "default")) => true,
        (
            "ForwardRef" | "NamedTuple" | "NewType" | "ParamSpec" | "TypeAliasType" | "TypeVar"
            | "TypeVarTuple" | "TypedDict",
            _,
        ) => return None,
        _ => false,
    };
    (is_itself || !is_type).then_some(is_type)
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use oma_code_core::ProjectPath;
    use oma_code_core::testing::Project;

    use super::*;
    use crate::environment::Environments;
    use crate::files::Files;
    use crate::setup::Step;
    use crate::testing::path;

    const HEAD: &str = r"
import typing as t
from collections.abc import Callable
from enum import Enum
from far import Mapped, cast as other
from typing import Annotated as Noted, Generic, Literal as Exactly, Optional, TypeAlias, TypeVar, cast
import shop
from shop import Cart
class Box(Generic[Item]): ...
class Case[Item]: ...
class Colour(Enum): ...
Own = Literal
carts = {}
";

    /// Is the text `"Cart"` or `"shop.Cart"` in this line a type, and does it mean that of the module `shop`?
    fn told(line: &str) -> (Option<bool>, bool) {
        let main = format!("{HEAD}{line}\n");
        let project = Project::new(&[("shop.py", "class Cart: ...\n"), ("main.py", &main)]);
        let context = project.context();
        let files = Files::new(&context);
        let environments = Environments::with(&files, |_| None);
        let main = [path("main.py")];
        let alike = environments.alike(&files, &main, &ProjectPath::root(), Step::Hidden);
        let origins = Origins::new(&files, Rc::clone(&alike.unwrap()[0].around));
        let read = origins.read(&main[0]).unwrap();
        let mut texts = 0..read.tokens.len();
        let is_ours = |at: &usize| {
            let range = read.tokens.range(*at);
            read.tokens.kind(*at) == Some(Kind::Text)
                && read.tokens.source().as_str()[range].contains("Cart")
        };
        let text = texts.find(is_ours).expect(line);
        let content = read.tokens.content(text);
        let offset = content.start + read.tokens.source().as_str()[content].find("Cart").unwrap();
        let ours = Origin::Made(path("shop.py"), "Cart".to_owned());
        (
            origins.is_type(&read, text),
            origins.in_type(&read, text, offset) == ours,
        )
    }

    #[test]
    fn texts_that_are_types() {
        for line in [
            "one: 'Cart' = 1",
            "one: 'shop.Cart' = 1",
            "one: Optional['Cart'] = 1",
            "one: dict[str, 'list[Cart] | None'] = {}",
            "one: Callable[['Cart'], None]",
            "one: ('Cart')",
            "one: Box['Cart']",
            "one: Case['Cart']",
            "one: Noted['Cart', 1]",
            "one: t.Annotated[list['Cart'], 'other']",
            "def one(cart: 'Cart' = None): ...",
            "def one(*carts: 'Cart') -> None: ...",
            "def one() -> 'Cart': ...",
            "class One:\n    cart: 'Cart'",
            "def one():\n    cart: 'Cart' = make()",
            "One: TypeAlias = 'Cart'",
            "One: t.TypeAlias = ('Cart')",
            "if True: One: TypeAlias = 'Cart'",
            "from typing import TypeAlias as Marker\nOne: Marker = 'Cart'",
            "type One = 'Cart'",
            "type One[Item] = 'dict[Item, Cart]'",
            "One = Optional['Cart']",
            "One = list[t.Union['Cart', None]]",
            "print(tuple['Cart', ...])",
            "class One(list['Cart']): ...",
            "cast('Cart', one)",
            "t.cast('type[Cart]', one)",
            "cast(typ='Cart', val=one)",
            "cast(list['Cart'], one)",
            "t.assert_type(one, 'Cart')",
            "TypeVar('One', 'Cart', 'Other')",
            "TypeVar('One', bound='Cart')",
            "TypeVar('One', bound=Optional['Cart'])",
            "t.NewType('One', 'Cart')",
        ] {
            assert_eq!(told(line), (Some(true), true), "{line}");
        }
    }

    #[test]
    fn other_texts() {
        for line in [
            "one = 'Cart'",
            "one: str = 'Cart'",
            "def one(cart='Cart'): ...",
            "def one(cart: str = 'Cart'): ...",
            "one: Exactly['Cart']",
            "one: Optional[t.Literal['Cart', 'Other']]",
            "one: Noted[int, 'Cart']",
            "one: Noted[int, Field('Cart')]",
            "print('Cart')",
            "one = ['Cart', 1]",
            "one = {'Cart': 1}",
            "if one == 'Cart': ...",
            "assert one, 'Cart'",
            "lambda one: 'Cart'",
            "return 'Cart'",
            "Cart = TypeVar('Cart')",
            "Cart = t.NewType('Cart', int)",
            "Cart = t.NamedTuple('Cart', [])",
            "cast(int, 'Cart')",
            "print({'one': 'Cart'})",
            "import pytest as p\np.mark.parametrize('Cart', [])",
            "from unittest.mock import patch as replace\nreplace('shop.Cart')",
            "def show(value): ...\nshow('Cart')",
            "Box('Cart')",
        ] {
            assert_eq!(told(line).0, Some(false), "{line}");
        }
    }

    /// A key, or something that a package that is not there or another name hides.
    #[test]
    fn texts_that_can_be_types() {
        for line in [
            "carts['Cart']",
            "Colour['Cart']",
            "one: Colour['Cart']",
            "one: Mapped['Cart']",
            "one: Own['Cart']",
            "one: far.Literal['Cart']",
            "one: {'Cart': 1}",
            "One: far.TypeAlias = Mapped['Cart']",
            "One: (TypeAlias) = 'Cart'",
            "Marker = TypeAlias\nOne: Marker = 'Cart'",
            "t.ForwardRef('Cart')",
            "t.NamedTuple('One', [('cart', 'Cart')])",
            "t.TypedDict('One', {'cart': Mapped['Cart']})",
            "def one(cast): cast('Cart', 1)",
            "other('Cart', one)",
            "make[int]('Cart')",
            "t.TypedDict('One', {'cart': 'Cart'})",
            "convert = cast\nconvert('Cart', one)",
            "def one(f): f('Cart', 1)",
            "tools = (cast,)\ntools[0]('Cart', one)",
            "def one(pytest): pytest.mark.parametrize('Cart', [])",
            "@wrap\ndef show(value): ...\nshow('Cart')",
        ] {
            assert_eq!(told(line).0, None, "{line}");
        }
    }

    /// A text can have the name in a way that nothing here reads.
    #[test]
    fn names_that_are_hidden() {
        for line in [
            "one: \"list['Cart']\"",
            "one: r'Cart'",
            "one: 'list[\\\nCart]'",
            "class One:\n    Cart = 1\n    cart: 'Cart'",
            "def one[Cart](cart: 'Cart'): ...",
        ] {
            assert!(!told(line).1, "{line}");
        }
    }
}
