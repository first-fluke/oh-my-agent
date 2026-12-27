use super::*;
use crate::kin::Kin;
use crate::mentions::Scope;

/// What happens to the name in front of the only `$` of a text. What begins with a capital letter is a class.
fn kind_of(text: &str, fixture: Option<&str>) -> UseKind {
    let (before, behind) = text.split_once('$').expect("a place is marked");
    let name = before.rsplit(|sign: char| !sign.is_alphanumeric()).next();
    let asked = Asked {
        name: name.unwrap().to_owned(),
        declared: Vec::new(),
        scope: Scope::Module,
        kin: Kin::default(),
        is_class: name.unwrap().starts_with(char::is_uppercase),
        is_function: false,
        fixture: fixture.map(str::to_owned),
        open: Vec::new(),
    };
    let tokens = Tokens::of(&format!("{before}{behind}"));
    let token = tokens.at(before.len() - 1).expect(text);
    kind(&tokens, token, &asked)
}

#[test]
fn what_happens_to_the_target() {
    for (wanted, texts) in [
        (
            UseKind::Read,
            &[
                "print(cart.total$)",
                "print(a, total$, sep='')",
                "cart$.total = 1",
                "cart$.total()",
                "total$[0] = 1",
                "total$.a += 1",
                "del total$.a",
                "a = b = total$",
                "a = total$ + 1",
                "a[total$] = 1",
                "a = [total$, 1]",
                "a = {total$: 1}",
                "a = {'b': total$}",
                "a = b if total$ else c",
                "if total$: a = 1",
                "while total$ == 1: a = 1",
                "f'{total$}'",
                "f'{total$=}'",
                "for a in total$: b = 1",
                "a = [b for b in total$]",
                "a = [total$ for b in c]",
                "with total$ as a: ...",
                "def a(b=total$): ...",
                "a = lambda b=total$: b",
                "class Order:\n    a = total$",
                "class Order(make(Cart$)): ...",
                "def a(b: Annotated[int, limit(total$)]): ...",
                "isinstance(a, Cart$)",
                "Cart$.make()",
                "raise Lost$",
                "match total$:\n    case 1: ...",
                "case Cart(total$=1): ...",
                "case Color.RED$: ...",
                "case Color$.RED: ...",
                "case {'total$': a}: ...",
                "case a if total$: ...",
                "cart['total$']",
                "a = cart['total$'].b",
            ][..],
        ),
        (
            UseKind::Write,
            &[
                "cart.total$ = 1",
                "cart['total$'] = 1",
                "cart['total$'] += 1",
                "total$ = 1",
                "total$ += 1",
                "total$ //= 2",
                "total$ >>= 2",
                "a = total$ = 1",
                "a, total$ = 1, 2",
                "(a, total$) = b",
                "[a, *total$] = b",
                "for total$ in all: ...",
                "for a, (b, cart.total$) in all: ...",
                "a = [b for total$ in c]",
                "with a as total$: ...",
                "with a as cart.total$: ...",
                "with a as (b, total$): ...",
                "except Lost as total$: ...",
                "if (total$ := 1) > 0: ...",
                "del total$",
                "del a, cart.total$",
                "del cart['total$']",
                "total$: int = 1",
                "self.total$: int = 1",
                "case total$: ...",
                "case [total$, *_]: ...",
                "case Cart(total=total$): ...",
                "case Cart() as total$: ...",
                "a = {'total$': 1}",
                "class Order:\n    total$ += 1",
            ],
        ),
        (
            UseKind::Call,
            &[
                "total$()",
                "a = cart.total$(1)",
                "cart['total$']()",
                "await total$()",
                "with total$() as a: ...",
                "@total$\ndef a(): ...",
                "@cart.total$\ndef a(): ...",
                "@total$(1)\ndef a(): ...",
                "a: int = total$()",
                "Cart$()",
                "Cart$[int]()",
                "raise Lost$()",
                "class Order(make$(Cart)): ...",
            ],
        ),
        (
            UseKind::Type,
            &[
                "a: Cart$ = 1",
                "a: list[Cart$]",
                "a: 'Cart$'",
                "a: list['Cart$']",
                "def a(b: Cart$): ...",
                "def a(b: shop.Cart$ | None = None): ...",
                "def a(b: 'list[Cart$]' = 1): ...",
                "def a() -> Cart$: ...",
                "def a[T: Cart$](b: T): ...",
                "class Order(Cart$): ...",
                "class Order(Base[Cart$]): ...",
                "class Order[T: Cart$]: ...",
                "except Cart$: ...",
                "except (Lost, shop.Cart$) as a: ...",
                "case Cart$(): ...",
                "case shop.Cart$(total=1): ...",
            ],
        ),
        (
            UseKind::Label,
            &[
                "pay(total$=1)",
                "cart.pay(1, total$=1)",
                "class Order(Cart, total$=1): ...",
            ],
        ),
        (
            UseKind::Declaration,
            &[
                "def total$(): ...",
                "class Cart$: ...",
                "def a(total$): ...",
                "total$: int",
                "class Order(Cart):\n    total$ = 1",
                "class Order(Cart):\n    a, total$ = 1, 2",
                "class Order(Cart):\n    total$: int",
                "class Order(Cart):\n    total$: int = 1",
                "class Order(Cart):\n    def total$(self): ...",
                "class Order(Cart): total$ = 1",
            ],
        ),
        (
            UseKind::Import,
            &[
                "from cart import total$",
                "from cart import total$ as a",
                "from cart import (a, total$)",
                "__all__ = ['total$']",
                "__all__ += ['total$']",
            ],
        ),
        (
            UseKind::Text,
            &[
                "getattr(cart, 'total$')",
                "cart.get('total$')",
                "'total$' in cart",
                "patch('shop.cart.total$')",
                "cast('Cart$', a)",
                "__slots__ = ('total$',)",
            ],
        ),
        (UseKind::Use, &["global total$", "nonlocal a, total$"]),
    ] {
        for text in texts {
            assert_eq!(kind_of(text, None), wanted, "{text}");
        }
    }
}

#[test]
fn a_parameter_that_asks_for_a_fixture() {
    for (text, wanted) in [
        ("def test_a(total$): ...", UseKind::Parameter),
        ("def test_a(cart, total$: int): ...", UseKind::Parameter),
        ("assert total$ == 1", UseKind::Read),
        ("usefixtures('total$')", UseKind::Text),
    ] {
        assert_eq!(kind_of(text, Some("total")), wanted, "{text}");
    }
}
