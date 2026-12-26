//! Names that lead somewhere without `ty`, because the text alone tells it.

use std::rc::Rc;

use oma_code_core::{ProjectPath, Refusal};

use crate::environment::{Environments, ROUNDS};
use crate::files::Files;
use crate::origins::{Origin, Origins, Read};
use crate::scopes::Scope;
use crate::tokens::{Kind, Role, Tokens, in_name};
use crate::ty::{Spot, Target};

/// Can the text tell where this name leads? What is taken from a value needs a type, except when an import gives the value,
/// because then it can be a module.
pub fn can_be_told(files: &Files, spot: &Spot) -> bool {
    let is_imported = |tokens: Rc<Tokens>, token: usize| {
        let first = tokens.chain(token - 1).pop()?;
        let name = tokens.text(first).to_owned();
        let read = Read::new(&spot.path, tokens);
        let owners = read.owners(&name)?;
        let mut made = owners.made_by(owners.at(first)?.by);
        Some(made.any(|made| read.tokens.import_at(made).is_some()))
    };
    let is_told = files.tokens(&spot.path).ok().and_then(|tokens| {
        let token = tokens.at(spot.offset)?;
        match tokens.role_of(token) {
            Role::Attribute => is_imported(tokens, token),
            role => Some(!matches!(role, Role::Argument | Role::Comment)),
        }
    });
    is_told == Some(true)
}

/// Where the names at these places lead, as far as the text alone tells it.
pub fn told(
    files: &Files,
    environments: &Environments,
    spots: &[&Spot],
) -> Result<Vec<Option<Target>>, Refusal> {
    let paths: Vec<_> = spots.iter().map(|spot| spot.path.clone()).collect();
    let mut told = vec![None; spots.len()];
    let (step, _) = ROUNDS[0];
    for alike in environments.alike(files, &paths, &ProjectPath::root(), step)? {
        let origins = Origins::new(files, alike.around);
        let mut numbers = alike.numbers;
        numbers.sort_by_key(|at| &paths[*at]);
        for here in numbers.chunk_by(|one, other| paths[*one] == paths[*other]) {
            let Some(read) = origins.read(&paths[here[0]]) else {
                continue;
            };
            for at in here {
                told[*at] = target(files, &origins, &read, spots[*at].offset);
            }
        }
    }
    Ok(told)
}

fn target(files: &Files, origins: &Origins, read: &Read, offset: usize) -> Option<Target> {
    let tokens = &read.tokens;
    let token = tokens.at(offset)?;
    let origin = match tokens.kind(token)? {
        Kind::Name => origins.at(read, token),
        Kind::Text if origins.is_type(read, token)? => {
            let before = &tokens.source().as_str()[..offset];
            let begin = before.trim_end_matches(in_name).len();
            origins.in_type(read, token, begin)
        }
        _ => return None,
    };
    match origin {
        Origin::Made(path, name) if !is_stub(&path) => {
            only(&origins.read(&path)?, &name, Scope::Module)
        }
        Origin::Module(there) => match &files.folders.files_of(&there)[..] {
            [file] if !is_stub(file) => Some(Target::Module(file.clone())),
            _ => None,
        },
        Origin::Inner | Origin::Value => {
            let name = tokens.text(token);
            only(read, name, read.owners(name)?.at(token)?.by)
        }
        _ => None,
    }
}

/// `ty` looks for the source of a stub.
fn is_stub(path: &ProjectPath) -> bool {
    path.name().ends_with(".pyi")
}

/// The place where a name gets its value. Nothing when there are several, because the program does not come to all of them.
fn only(read: &Read, name: &str, by: Scope) -> Option<Target> {
    let owners = read.owners(name)?;
    let mut made = owners.made_by(by);
    let place = made.next().filter(|_| made.next().is_none())?;
    let offset = read.tokens.range(place).start;
    Some(Target::Inside(Spot::new(&read.path, offset)))
}

#[cfg(test)]
mod tests {
    use oma_code_core::Reason;
    use oma_code_core::testing::Project;

    use super::super::definition;
    use crate::testing::{at, parts, shown, without_ty};

    const CART: &str = "\
from typing import overload
class Cart:
    size = 1
def total(): ...
if total: weight = 1
else: weight = 2
@overload
def price(one: int): ...
def price(one): ...
";

    /// Where the marked name in a file leads that knows `shop/cart.py`. Nothing when only `ty` can tell it.
    fn led(text: &str) -> Option<String> {
        let (line, mut plain) = (text.lines().find(|line| line.contains('|')), String::new());
        plain.push_str(&text.replace('|', ""));
        let project = Project::new(&[
            ("shop/__init__.py", "from .cart import total as sum\n"),
            ("shop/cart.py", CART),
            ("shop/far.py", "total = 1\n"),
            ("shop/far.pyi", "total: int\n"),
            ("main.py", &plain),
        ]);
        let place = at(&project, "main.py", line.expect("a mark"));
        match definition(&without_ty(&project), &[place]) {
            Ok(found) => {
                let (found, open) = parts(found);
                assert_eq!(open, [], "{text}");
                Some(shown(&found[0]))
            }
            Err(refusal) => {
                assert_eq!(refusal.reason, Reason::NotInstalled, "{text}");
                None
            }
        }
    }

    #[test]
    fn names_that_the_text_explains() {
        let total = "shop/cart.py:4:5";
        for (text, expected) in [
            ("from shop.cart import |total", total),
            ("from shop.cart import total as |sum", total),
            ("from shop.cart import total\nprint(|total())", total),
            ("from shop import |sum", total),
            ("from shop import *\n|sum()", total),
            ("import shop\nshop.|sum()", total),
            ("import shop.cart\nshop.cart.|total()", total),
            ("import shop.cart\nshop.|cart.total()", "shop/cart.py:1:1"),
            (
                "import shop.cart\n|shop.cart.total()",
                "shop/__init__.py:1:1",
            ),
            ("import shop.|cart as c", "shop/cart.py:1:1"),
            ("import |shop.cart as c", "shop/__init__.py:1:1"),
            ("import shop.cart as |c", "shop/cart.py:1:1"),
            ("from shop.|cart import total", "shop/cart.py:1:1"),
            ("from |shop.cart import total", "shop/__init__.py:1:1"),
            (
                "from shop.cart import Cart\nx: '|Cart' = 1",
                "shop/cart.py:2:7",
            ),
            (
                "import shop.cart\nx: 'list[shop.cart.|Cart]'",
                "shop/cart.py:2:7",
            ),
            ("def f(a, *b): return |b", "main.py:1:11"),
            ("def |f(a): ...", "main.py:1:5"),
            ("def f(a):\n  b = a\n  return lambda: |b", "main.py:2:3"),
            ("def f():\n  def g(): ...\n  |g()", "main.py:2:7"),
            ("def f():\n  from shop.cart import total\n  |total()", total),
            ("[|a for a in b]", "main.py:1:8"),
            ("lambda a, b=1: |b", "main.py:1:11"),
            ("a = 1\nclass B:\n  c = |a", "main.py:1:1"),
        ] {
            assert_eq!(led(text).as_deref(), Some(expected), "{text}");
        }
    }

    #[test]
    fn imports_and_modules_used_as_attributes() {
        for text in [
            "class A:\n    from shop.cart import Cart\nA.|Cart",
            "class A:\n    from shop.cart import Cart as C\n    def f(self): return self.|C()",
            "class A:\n    from shop.cart import Cart\nclass B(A): pass\nB.|Cart",
            "class A:\n    from shop.cart import Cart\nclass B(A):\n    def f(self): return super().|Cart()",
            "class A:\n    import shop.cart as backend\nA.backend.|Cart",
            "import shop.cart\nclass A:\n    backend = shop.cart\nA.backend.|Cart",
            "from shop import cart\nclass A:\n    class B:\n        mod = cart\nA.B.mod.|Cart",
            "def run(): ...\nimport shop.cart as cart\nrun.mod = cart\nrun.mod.|Cart",
            "import enum\nfrom shop import cart\nclass Kind(enum.Enum): B = cart\nKind.B.value.|Cart",
        ] {
            assert_eq!(led(text), None, "{text}");
        }
    }

    /// A value stands in front of the name, it is not in the project, or it has several places.
    #[test]
    fn names_that_need_ty() {
        for text in [
            "from shop.cart import Cart\nCart().|size",
            "from shop.cart import Cart\nCart.|size",
            "class A:\n  b = 1\n  def c(self): self.|b",
            "def f(a): a.|b",
            "from shop.cart import |weight",
            "from shop.cart import |price",
            "from shop.far import |total",
            "import shop.|far",
            "from shop.|gone import total",
            "import |json",
            "|print()",
            "def f(a): ...\nf(|a=1)",
            "a = 1\na = 2\n|a",
            "'|total'",
        ] {
            assert_eq!(led(text), None, "{text}");
        }
    }
}
