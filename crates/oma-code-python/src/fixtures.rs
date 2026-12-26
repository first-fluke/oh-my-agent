//! What pytest does with names: a test gets its parameters from the fixtures that are called like them.

use std::ops::Range;

use oma_code_core::{Language, Word};

use crate::origins::Read;
use crate::tokens::{Kind, Role, Tokens};

/// The fixtures of pytest-mock.
const MOCKERS: [&str; 5] = [
    "mocker",
    "class_mocker",
    "module_mocker",
    "package_mocker",
    "session_mocker",
];

/// Where the name of a fixture stands that this `def` declares: in the decorator, or it is that of the function.
pub fn fixture_name(tokens: &Tokens, name: usize) -> Option<usize> {
    let mut all = tokens.decorators(name);
    let decorator = all.find(|token| {
        tokens.kind(*token) == Some(Kind::Name) && tokens.text(*token).contains("fixture")
    })?;
    let given = all.find(|token| {
        tokens.is(*token, "name")
            && tokens.is(token + 1, "=")
            && tokens.bracket(*token) == Some(decorator + 1)
    });
    Some(given.map_or(name, |given| given + 2))
}

/// The test or fixture with this parameter: pytest can give it a value. That goes by the usual names of tests, and by
/// the usual decorators.
pub fn asking(tokens: &Tokens, parameter: usize) -> Option<usize> {
    let function = tokens.function(tokens.bracket(parameter)?)?;
    let is_test = tokens.text(function).starts_with("test");
    (is_test || fixture_name(tokens, function).is_some()).then_some(function)
}

/// Does the test itself say what this parameter gets: `@pytest.mark.parametrize("cart", [1])`? Then it does not ask
/// for the fixture with this name.
pub fn is_given(tokens: &Tokens, test: usize, name: &str) -> bool {
    let word = Word::new(name, Language::Python);
    let marked = [Some(test), tokens.class_around(test)];
    let mut marks = marked
        .into_iter()
        .flatten()
        .flat_map(|name| tokens.decorators(name));
    marks.any(|mark| {
        tokens.is(mark, "parametrize")
            && given(tokens, decorator(tokens, mark)).any(|token| {
                tokens.kind(token) == Some(Kind::Text)
                    && word.places(tokens.text(token)).next().is_some()
            })
    })
}

/// A pytest test or fixture can ask for the monkeypatch fixture, or for the one of pytest-mock. A
/// parameter supplied by parametrize can be a different object.
pub fn patches(read: &Read, called: usize) -> Option<bool> {
    let tokens = &read.tokens;
    // `mocker.patch.dict` takes a path like `mocker.patch`.
    let called = match tokens.text(called) {
        "dict" | "multiple" if tokens.before(called) == "." => called.checked_sub(2)?,
        _ => called,
    };
    let object = called.checked_sub(2)?;
    let name = tokens.text(object);
    let is_known = match name {
        "monkeypatch" => matches!(tokens.text(called), "setattr" | "delattr"),
        _ => MOCKERS.contains(&name) && tokens.is(called, "patch"),
    };
    if !is_known || tokens.before(called) != "." || tokens.before(object) == "." {
        return None;
    }
    let owners = read.owners(name)?;
    let mut made = owners.made_by(owners.at(object)?.by);
    let at = made.next()?;
    let test = asking(tokens, at)?;
    Some(
        made.next().is_none()
            && tokens.role_of(at) == Role::Parameter
            && !is_given(tokens, test, name),
    )
}

/// Can this text in a decorator be the name of a fixture that a test will ask for: `@pytest.fixture(params=["cart"])`?
pub fn can_ask(tokens: &Tokens, token: usize) -> bool {
    let decorator = decorator(tokens, token);
    let is_of_pytest = decorator.clone().any(|at| {
        let name = tokens.text(at);
        tokens.kind(at) == Some(Kind::Name) && (name == "parametrize" || name.contains("fixture"))
    });
    let is_setting =
        tokens.before(token) == "=" && matches!(tokens.before(token - 1), "scope" | "name" | "id");
    is_of_pytest && !is_setting && !given(tokens, decorator).contains(&token)
}

/// The decorator that this token belongs to. Nothing for another statement.
fn decorator(tokens: &Tokens, token: usize) -> Range<usize> {
    let start = tokens.statement(token);
    let end = (start..tokens.len()).find(|at| tokens.kind(*at) == Some(Kind::End));
    if tokens.is(start, "@") {
        start..end.unwrap_or(tokens.len())
    } else {
        start..start
    }
}

/// The names in `parametrize("cart, size", values)`. With `indirect` the values are not for the test, but for the
/// fixtures with these names.
fn given(tokens: &Tokens, mut decorator: Range<usize>) -> Range<usize> {
    let is_indirect = decorator.clone().any(|at| tokens.is(at, "indirect"));
    let mark = decorator.find(|at| tokens.is(*at, "parametrize"));
    let Some(call) = mark.map(|mark| mark + 1).filter(|_| !is_indirect) else {
        return 0..0;
    };
    let is_end = |at: &usize| tokens.is(*at, ",") && tokens.bracket(*at) == Some(call);
    call..decorator.clone().find(is_end).unwrap_or(decorator.end)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_of_a_fixture() {
        for (before, name) in [
            ("", None),
            ("@pytest.fixture\n", Some("cart")),
            ("@fixture()\n@other\n", Some("cart")),
            ("@pytest.fixture(name='shop')\n", Some("'shop'")),
            (
                "@pytest.fixture(scope='session', name=NAME)\n",
                Some("NAME"),
            ),
            ("@pytest.fixture(params=make(name='shop'))\n", Some("cart")),
            ("@other(name='shop')\n", None),
        ] {
            let tokens = Tokens::of(&format!("{before}def cart(): ...\n"));
            let cart = (0..tokens.len()).find(|token| tokens.is(*token, "cart"));
            let found = fixture_name(&tokens, cart.unwrap());
            assert_eq!(found.map(|token| tokens.text(token)), name, "{before}");
        }
    }

    #[test]
    fn what_a_test_gives() {
        for (before, is) in [
            ("@pytest.mark.parametrize('cart', [1])", true),
            ("@pytest.mark.parametrize('size, cart', [(1, 2)])", true),
            ("@parametrize(('size', 'cart'), [(1, 2)])", true),
            ("@parametrize(argnames='cart', argvalues=[1])", true),
            (
                "@parametrize('cart', [1])\n@parametrize('size', [1], indirect=True)",
                true,
            ),
            // These values are for the fixture.
            ("@parametrize('cart', [1], indirect=True)", false),
            // And this is a value.
            ("@parametrize('size', ['cart'])", false),
            ("@parametrize('carts', [1])", false),
            ("@parametrize('size')", false),
            ("@usefixtures('cart')", false),
            ("@parametrize", false),
        ] {
            for test in [
                "def test(cart): 'cart'",
                "class A:\n  def test(cart): 'cart'",
            ] {
                let tokens = Tokens::of(&format!("{before}\n{test}\n"));
                let test = (0..tokens.len()).find(|token| tokens.is(*token, "test"));
                assert_eq!(is_given(&tokens, test.unwrap(), "cart"), is, "{before}");
            }
        }
    }

    #[test]
    fn texts_that_can_ask() {
        for (code, is) in [
            ("@pytest.fixture(params=['cart', 1])", true),
            (
                "@fixture(params=[pytest.param('cart', marks=slow), 1])",
                true,
            ),
            ("@parametrize('one', ['cart'])", true),
            ("@parametrize('one', [lf('cart')])", true),
            ("@parametrize('cart', [1], indirect=True)", true),
            ("@parametrize('cart', [1])", false),
            // One can be called `session`.
            ("@pytest.fixture(scope='cart')", false),
            ("@pytest.fixture(name='cart')", false),
            ("@fixture(params=[param(1, id='cart')])", false),
            ("@get('/', tags=['cart'])", false),
            ("parametrize('one', ['cart'])", false),
        ] {
            let tokens = Tokens::of(&format!("{code}\ndef test(one): 'cart'\n"));
            let text = (0..tokens.len()).find(|token| tokens.is(*token, "'cart'"));
            assert_eq!(can_ask(&tokens, text.unwrap()), is, "{code}");
        }
    }
}
