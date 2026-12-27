//! The calls that get the name of a module as a text, like `import_module(f"{SHOP}.cart")`, and what that text can be.

use std::cell::OnceCell;
use std::collections::BTreeSet;
use std::ops::Range;
use std::{iter, mem};

use rustc_hash::FxHashMap as HashMap;

use super::{Kind, Tokens, in_name};
use crate::scopes::simple;

/// Functions that get the name of a module as a text and give back the module.
pub const LOADERS: [&str; 3] = ["import_module", "importorskip", "__import__"];
/// So much is read for one call at most: tokens, and letters of the texts that they make. A sum of names of sums of names can
/// have more parts than anybody can count.
const MOST: usize = 10_000;
/// So many names and brackets lead from one to the next at most.
const DEEPEST: usize = 50;
/// What a file calls itself and its package. Only its place tells which names these are.
pub const OWN: [&str; 2] = ["__name__", "__package__"];

/// A call of one of the [`LOADERS`], which is as good as an import.
#[derive(Debug)]
pub struct Load {
    /// The first token of the argument with the name of the module, or the next one when it has none, like `f"cart"`.
    pub argument: usize,
    /// The names that this can be, as far as the file says it. For `import_module("cart" if is_new else "basket")` these are
    /// two, and for `import_module(NAME)` each one that the file gives to `NAME`. One can begin with one of the [`OWN`]:
    /// `__package__.cart` lies in the package of the file, and `__package__..cart` in the one around that.
    pub modules: Vec<String>,
    /// The texts that these names are made of, wherever they stand.
    pub texts: BTreeSet<usize>,
}

impl Load {
    /// Where the argument with the name stands, from the sign in front of it to the one behind it.
    pub fn range(&self, tokens: &Tokens) -> Option<Range<usize>> {
        let end = tokens.end_of_part(self.argument, &[",", ")"])?;
        Some(tokens.range(self.argument - 1).end..tokens.range(end).start)
    }
}

impl Tokens {
    /// The names under which the file can call the [`LOADERS`]: also `load` behind `from importlib import import_module as load`
    /// or `load = importlib.import_module`.
    pub fn loaders(&self) -> BTreeSet<&str> {
        let imported = self.imports.iter().flat_map(|import| &import.names);
        let imported = imported.filter(|(parts, _)| LOADERS.contains(&self.text(parts[0])));
        let imported = imported.filter_map(|(_, alias)| Some(self.text((*alias)?)));
        let mut all: BTreeSet<_> = LOADERS.into_iter().chain(imported).collect();
        // Behind `load` comes `get = load`.
        let mut fresh = all.clone();
        for _ in 0..DEEPEST {
            let given = self.given(|at| fresh.contains(self.text(at)));
            fresh.clear();
            for (name, value) in given {
                let mut names = self.either(&value).into_iter();
                let is_loader = names.any(|value| {
                    let last = self.only_name(&value);
                    last.is_some_and(|last| all.contains(self.text(last)))
                });
                if is_loader && all.insert(name) {
                    fresh.insert(name);
                }
            }
            if fresh.is_empty() {
                break;
            }
        }
        all
    }

    /// The calls of the [`LOADERS`].
    pub fn loaded(&self) -> &[Load] {
        self.loaded.get_or_init(|| {
            let source = self.source.as_str();
            if !LOADERS.iter().any(|name| source.contains(name)) {
                return vec![];
            }
            let loaders = self.loaders();
            let is_call = |at: &usize| {
                self.is(*at, "(")
                    && loaders.contains(self.before(*at))
                    && self.function(*at).is_none()
            };
            let given = OnceCell::new();
            let mut texts = Texts {
                tokens: self,
                given: &given,
                open: Vec::new(),
                left: 0,
                seen: BTreeSet::new(),
            };
            let brackets = (0..self.len()).filter(is_call);
            let all = brackets.filter_map(|bracket| self.load(bracket, &mut texts));
            all.collect()
        })
    }

    /// Does this text say which module a call of one of the [`LOADERS`] gets, or a plugin of pytest is?
    pub fn names_module(&self, token: usize) -> bool {
        let is_argument = |load: &Load| {
            let end = self.end_of_part(load.argument, &[",", ")"]);
            let argument = load.argument..end.unwrap_or_default();
            load.texts.contains(&token) || argument.contains(&token)
        };
        self.is(self.statement(token), "pytest_plugins") || self.loaded().iter().any(is_argument)
    }

    /// The call with this bracket. Nothing when it has no end.
    fn load(&self, bracket: usize, texts: &mut Texts) -> Option<Load> {
        let end = self.end_of_part(bracket + 1, &[")"])?;
        // `name="cart"`, or the one with this number.
        let find = |names: &[&str], number: usize| {
            let is_name = |at: &usize| {
                names.contains(&self.text(*at))
                    && self.is(at + 1, "=")
                    && self.bracket(*at) == Some(bracket)
            };
            let named = (bracket + 1..end).find(is_name).map(|name| name + 2);
            named.or_else(|| {
                let next = |part: &usize| Some(self.end_of_part(*part, &[","])? + 1);
                iter::successors(Some(bracket + 1), next).nth(number)
            })
        };
        let whole = |argument: usize| {
            let end = self.end_of_part(argument, &[",", ")"])?;
            Some(self.range(argument - 1).end..self.range(end).start)
        };
        let mut read = |argument: usize| {
            texts.left = MOST;
            Some(texts.of(whole(argument)?))
        };
        let argument = find(&["name", "modname"], 0)?;
        let mut modules = read(argument)?;
        // `__import__("cart", globals(), locals(), ["total"], 1)`
        let level = find(&["level"], 4).and_then(whole);
        let level = level.map(|level| self.source.as_str()[level].trim().parse::<usize>());
        if !matches!(level, None | Some(Ok(0))) {
            let dots = level.and_then(Result::ok);
            let dots = dots.filter(|dots| *dots <= DEEPEST);
            let dots = dots.map(|dots| ".".repeat(dots));
            let modules_of = |dots: String| {
                let all = modules.iter().map(|name| dots.clone() + name);
                all.filter_map(|name| in_package(&name, OWN[1])).collect()
            };
            modules = dots.map(modules_of).unwrap_or_default();
        } else if modules.iter().any(|name| name.starts_with('.')) {
            let package = find(&["package"], 1).and_then(read);
            let package = package.unwrap_or_default();
            let pairs = modules
                .iter()
                .flat_map(|name| package.iter().map(move |package| (name, package)));
            let pairs = pairs.take(MOST);
            modules = pairs
                .filter_map(|(name, package)| in_package(name, package))
                .collect();
        }
        Some(Load {
            argument,
            modules: modules.into_iter().collect(),
            texts: mem::take(&mut texts.seen),
        })
    }

    /// What the statements with one of these tokens give to a name. For an attribute that is its last one.
    fn given(&self, is_sought: impl Fn(usize) -> bool) -> Vec<(&str, Range<usize>)> {
        let mut given = Vec::new();
        let mut next = 0;
        while let Some(at) = (next..self.len()).find(|at| is_sought(*at)) {
            let statement = self.around(at);
            next = statement.end;
            let end = self.all.get(next).map(|end| end.from as usize);
            let end = end.unwrap_or(self.source.as_str().len());
            let all = self.range(simple(self, &statement, at)).start..end;
            // What a name has already is a part of the new value.
            let is_more = self.parts(&all, &["+="]).len() > 1;
            // `ONE = TWO = "cart"`
            let mut targets = self.parts(&all, &["=", "+="]);
            let value = targets.pop().unwrap_or_default();
            let values = self.listed(if is_more { all } else { value });
            for names in targets.into_iter().map(|target| self.listed(target)) {
                // `ONE, TWO = "cart", "basket"`
                if names.len() != values.len() {
                    continue;
                }
                for (name, value) in iter::zip(names, &values) {
                    // `NAME: Final = "cart"`
                    let name = self.parts(&name, &[":"]).swap_remove(0);
                    let name = self.only_name(&name);
                    given.extend(name.map(|name| (self.text(name), value.clone())));
                }
            }
        }
        given
    }

    /// The first token that begins at this offset or behind it.
    fn from(&self, offset: usize) -> usize {
        self.all
            .partition_point(|token| (token.from as usize) < offset)
    }

    /// The next place where something stands, behind spaces and comments.
    pub fn next_code(&self, all: Range<usize>) -> usize {
        let mut rest = &self.source.as_str()[all.clone()];
        loop {
            // A backslash joins two lines.
            rest = rest.trim_start_matches(|c: char| c.is_whitespace() || c == '\\');
            if !rest.starts_with('#') {
                return all.end - rest.len();
            }
            rest = &rest[rest.find('\n').unwrap_or(rest.len())..];
        }
    }

    /// What stands between these signs, where no bracket is around them.
    fn parts(&self, all: &Range<usize>, signs: &[&str]) -> Vec<Range<usize>> {
        let tokens = self.from(all.start)..self.from(all.end);
        let around = self.all.get(tokens.start).and_then(|first| first.within());
        let is_sign =
            |at: &usize| self.all[*at].within() == around && signs.contains(&self.text(*at));
        let signs = tokens.filter(is_sign).map(|at| self.range(at));
        let mut begin = all.start;
        let parts = signs.map(|sign| mem::replace(&mut begin, sign.end)..sign.start);
        let mut parts: Vec<_> = parts.collect();
        parts.push(begin..all.end);
        parts
    }

    /// The values of which this gives one: `a` and `c` for `a if b else c`, and both sides of `a or b`.
    fn either(&self, all: &Range<usize>) -> Vec<Range<usize>> {
        let parts = self.parts(all, &["if", "else"]);
        match parts.len() {
            1 => self.parts(all, &["or", "and"]),
            _ => parts.into_iter().step_by(2).collect(),
        }
    }

    /// The parts of `"cart", "basket"`, also in brackets.
    fn listed(&self, all: Range<usize>) -> Vec<Range<usize>> {
        self.parts(&self.unwrapped(&all).unwrap_or(all), &[","])
    }

    /// What stands in a bracket that has all of this in it.
    fn unwrapped(&self, all: &Range<usize>) -> Option<Range<usize>> {
        let first = self.from(all.start);
        if !matches!(self.text(first), "(" | "[") {
            return None;
        }
        let last = self.end_of_part(first + 1, &[")", "]"])?;
        let is_all = last + 1 == self.from(all.end);
        is_all.then(|| self.range(first).end..self.range(last).start)
    }

    /// The last name of `shop.names.CART`, when nothing else stands here.
    fn only_name(&self, all: &Range<usize>) -> Option<usize> {
        let chain = self.chain(self.from(all.end));
        (chain.last() == Some(&self.from(all.start))).then(|| chain[0])
    }
}

/// The whole name of `..cart` when it is named in this package. `importlib` puts them together in the same way.
fn in_package(name: &str, package: &str) -> Option<String> {
    let rest = name.trim_start_matches('.');
    let above = match name.len() - rest.len() {
        0 => return Some(name.to_owned()),
        _ if OWN.contains(&package) => return Some(format!("{package}{name}")),
        dots => dots - 1,
    };
    let mut packages = iter::successors(Some(package), |inner| Some(inner.rsplit_once('.')?.0));
    let package = packages.nth(above)?;
    Some(match rest {
        "" => package.to_owned(),
        rest => format!("{package}.{rest}"),
    })
}

/// Where the values stand that a file gives to its names.
type Given<'t> = HashMap<&'t str, Vec<Range<usize>>>;

/// Reads which texts an expression can give. What it does not know it leaves out.
struct Texts<'t> {
    tokens: &'t Tokens,
    /// Most calls ask for no name.
    given: &'t OnceCell<Given<'t>>,
    /// Where those begin that are being read, each one because of the one before.
    open: Vec<usize>,
    /// So much can still be read.
    left: usize,
    /// All texts that have been read for the call.
    seen: BTreeSet<usize>,
}

impl<'t> Texts<'t> {
    fn of(&mut self, all: Range<usize>) -> BTreeSet<String> {
        let length = self.tokens.from(all.end) - self.tokens.from(all.start);
        self.left = self.left.saturating_sub(1);
        // A table of thousands of values is no text, so it takes nothing from the others.
        if self.open.len() == DEEPEST || length >= self.left {
            return BTreeSet::new();
        }
        self.left -= length;
        self.open.push(all.start);
        let tokens = self.tokens;
        // What binds least comes first.
        let [grown, sum] = ["+=", "+"].map(|sign| tokens.parts(&all, &[sign]));
        let values = tokens.either(&all);
        let texts = if grown.len() > 1 {
            self.sum(grown)
        } else if values.len() > 1 {
            let texts = values.into_iter().map(|value| self.of(value));
            texts.flatten().collect()
        } else if sum.len() > 1 {
            self.sum(sum)
        } else {
            self.one(&all)
        };
        self.open.pop();
        texts
    }

    fn sum(&mut self, parts: Vec<Range<usize>>) -> BTreeSet<String> {
        let parts = parts.into_iter().map(|part| self.of(part)).collect();
        self.joined(parts)
    }

    /// The same when none of these signs divides it.
    fn one(&mut self, all: &Range<usize>) -> BTreeSet<String> {
        let tokens = self.tokens;
        if let Some(name) = tokens.only_name(all) {
            let is_alone = name == tokens.from(all.start);
            let name = tokens.text(name);
            if !OWN.contains(&name) {
                return self.named(name);
            }
            // `shop.__name__` is that of something else.
            return is_alone.then(|| name.to_owned()).into_iter().collect();
        }
        if let Some(inside) = tokens.unwrapped(all) {
            return self.of(inside);
        }
        let mut pieces = Vec::new();
        let mut at = tokens.next_code(all.clone());
        while at < all.end {
            let Some((piece, end)) = self.text(at) else {
                return BTreeSet::new();
            };
            pieces.push(piece);
            at = tokens.next_code(end..all.end);
        }
        self.joined(pieces)
    }

    /// All that the file gives to a name. In `NAME = NAME + ".cart"` that is what it has from elsewhere.
    fn named(&mut self, name: &'t str) -> BTreeSet<String> {
        let given = self.given.get_or_init(|| {
            let tokens = self.tokens;
            let is_sign =
                |at| matches!(tokens.text(at), "=" | "+=") && tokens.bracket(at).is_none();
            let mut given = Given::default();
            for (name, value) in tokens.given(is_sign) {
                given.entry(name).or_default().push(value);
            }
            given
        });
        let mut texts = BTreeSet::new();
        for value in given.get(name).into_iter().flatten() {
            if self.left == 0 {
                break;
            }
            if !self.open.contains(&value.start) {
                texts.append(&mut self.of(value.clone()));
            }
        }
        texts
    }

    /// The text between quotes that begins here, and where it ends. Nothing when it can be no name of a module.
    fn text(&mut self, begin: usize) -> Option<(BTreeSet<String>, usize)> {
        let tokens = self.tokens;
        let source = tokens.source.as_str();
        let plain = |text: &str| {
            let is_plain = text.chars().all(|c| in_name(c) || c == '.');
            is_plain.then(|| BTreeSet::from([text.to_owned()]))
        };
        if let Some(token) = tokens.at(begin) {
            let is_text = tokens.kind(token) == Some(Kind::Text) && !tokens.is_bytes(token);
            let text = is_text.then(|| &source[tokens.content(token)])?;
            self.seen.insert(token);
            return Some((plain(text)?, tokens.range(token).end));
        }
        // One like `f"{SHOP}.cart"` is no token. Only the code in its braces has some.
        let rest = source[begin..].trim_start_matches(['f', 'F', 'r', 'R']);
        let mut quotes = ["\"\"\"", "'''", "\"", "'"].into_iter();
        let quotes = quotes.find(|quotes| rest.starts_with(quotes))?;
        let mut pieces = Vec::new();
        let mut at = source.len() - rest.len() + quotes.len();
        loop {
            let end = at + source[at..].find(|c| !in_name(c) && c != '.')?;
            pieces.push(plain(&source[at..end])?);
            if source[end..].starts_with(quotes) {
                return Some((self.joined(pieces), end + quotes.len()));
            }
            let field = tokens.at(end).filter(|field| tokens.is(*field, "{"))?;
            let close = tokens.range(tokens.end_of_part(field + 1, &["}"])?);
            pieces.push(self.of(end + 1..close.start));
            at = close.end;
        }
    }

    /// What these give behind each other, where each can be one of several texts.
    fn joined(&mut self, parts: Vec<BTreeSet<String>>) -> BTreeSet<String> {
        let all = parts.into_iter().reduce(|all, part| {
            let pairs = all
                .iter()
                .flat_map(|one| part.iter().map(move |next| (one, next)));
            let texts = pairs.map_while(|(one, next)| {
                self.left = self.left.checked_sub(one.len() + next.len() + 1)?;
                Some(one.to_owned() + next)
            });
            texts.collect()
        });
        all.unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn modules(text: &str) -> String {
        let tokens = Tokens::of(text);
        let loaded = tokens.loaded().iter();
        let modules = loaded.map(|load| load.modules.join(" "));
        modules.collect::<Vec<_>>().join(", ")
    }

    #[test]
    fn the_texts_that_an_argument_can_give() {
        for (argument, all) in [
            ("'cart'", "cart"),
            ("name='cart', package=None", "cart"),
            ("'shop' '.cart'", "shop.cart"),
            ("'shop' # far\n  '.' \\\n  'cart' # 'far'\n", "shop.cart"),
            ("('shop' + ('.' + 'cart'))", "shop.cart"),
            // One of several
            ("'cart' if far else 'basket'", "basket cart"),
            ("'a' if far else 'b' if far else 'c'", "a b c"),
            (
                "('a' if far else 'b') + ('c' if far else 'd')",
                "ac ad bc bd",
            ),
            ("'a' + 'b' if far else 'c'", "ab c"),
            ("far or 'cart'", "cart"),
            // The braces of such a text
            ("f'cart'", "cart"),
            ("f'cart', None", "cart"),
            ("name=f'cart'", "cart"),
            ("f'{SHOP}.cart'", "shop.cart"),
            (
                "rf\"\"\"{SHOP}.{'a' if far else 'b'}\"\"\" '.c'",
                "shop.a.c shop.b.c",
            ),
            ("f'{SHOP + f\".{SHOP}\"}.cart'", "shop.shop.cart"),
            ("f'{SHOP!s}.cart'", "shop.cart"),
            // The names of the file
            ("SHOP", "shop"),
            ("shop.names.SHOP + '.cart'", "shop.cart"),
            // Nobody knows them, or no module has such a name.
            ("", ""),
            ("far", ""),
            ("far('cart')", ""),
            ("'cart'.lower()", ""),
            ("'cart' + far", ""),
            ("'%s.cart' % SHOP", ""),
            ("f'{far}.cart'", ""),
            ("f'{SHOP}.{far}'", ""),
            ("f'{{SHOP}}'", ""),
            ("f'{\"cart\"!r}'", ""),
            ("f'a\\x62'", ""),
            ("b'cart'", ""),
            ("bf'cart'", ""),
            ("'the cart'", ""),
            ("'cart', 'basket'", "cart"),
            ("*['cart']", ""),
            // A name with a dot in front lies in a package.
            ("'.cart', 'shop'", "shop.cart"),
            ("'.cart', package=SHOP", "shop.cart"),
            ("package='shop', name='.cart'", "shop.cart"),
            ("'..cart', 'shop.inner'", "shop.cart"),
            ("'...cart', 'shop.inner'", ""),
            ("'.', 'shop'", "shop"),
            ("'.cart' if far else 'cart', 'shop'", "cart shop.cart"),
            ("'.cart'", ""),
            ("'.cart', far", ""),
            // Only the place of the file tells what it is called.
            ("'.cart', __package__", "__package__.cart"),
            ("'..cart', __name__", "__name__..cart"),
            ("'.cart', shop.__name__", ""),
            ("f'{__name__}.cart'", "__name__.cart"),
            ("__package__ + '.cart'", "__package__.cart"),
            ("shop.__name__ + '.cart'", ""),
            // Also with a number for the dots
            ("'cart', globals(), locals(), [], 0", "cart"),
            (
                "'cart', globals(), locals(), ['far'], 1",
                "__package__.cart",
            ),
            ("'cart', globals(), level=2", "__package__..cart"),
            ("'cart', globals(), level=far", ""),
            ("'cart', globals(), level=1000000000000", ""),
        ] {
            let text = format!("SHOP = 'shop'\nimport_module({argument})\n");
            assert_eq!(modules(&text), all, "{argument}");
        }
        assert_eq!(modules("import_module('cart'"), "");
    }

    #[test]
    fn the_values_that_a_name_can_have() {
        for (values, all) in [
            ("NAME = 'cart'", "cart"),
            (
                "NAME = 'cart'\ndef far():\n    NAME = 'basket'",
                "basket cart",
            ),
            ("NAME: Final = 'cart'", "cart"),
            ("SHOP = 'shop'; NAME = f'{SHOP}.cart'", "shop.cart"),
            (
                "if far: NAME = 'cart'\nelse: NAME = 'basket'",
                "basket cart",
            ),
            ("self.NAME = 'cart'", "cart"),
            // Several of them in one statement
            ("ONE = NAME = 'cart'", "cart"),
            ("NAME = TWO = 'cart'", "cart"),
            ("ONE, NAME = 'cart', 'basket'", "basket"),
            ("(NAME, TWO) = ('cart', 'basket')", "cart"),
            ("NAME, TWO = ONE, NAME = 'cart', f'basket'", "basket cart"),
            ("NAME, *TWO = 'cart', 'basket', 'far'", ""),
            ("NAME = 'cart', 'basket'", ""),
            // It grows.
            ("NAME = 'shop'\nNAME = NAME + '.cart'", "shop shop.cart"),
            ("NAME = 'shop'\nNAME += '.cart'", "shop shop.cart"),
            ("NAME = 'a'\nNAME += 'b' if far else 'c'", "a ab ac"),
            ("NAME += '.cart'", ""),
            // One leads to the other.
            ("NAME = TWO\nTWO = NAME", ""),
            ("NAME = TWO\nTWO = NAME\nTWO = 'cart'", "cart"),
            // Something else
            ("NAME = far", ""),
            ("NAMES['NAME'] = 'cart'", ""),
            ("far(NAME='cart')", ""),
            ("NAME == 'cart'", ""),
        ] {
            let text = format!("{values}\nimport_module(NAME)\n");
            assert_eq!(modules(&text), all, "{values}");
        }
    }

    /// These are all that somebody has to change when the module gets another name.
    #[test]
    fn the_texts_of_a_name() {
        for (text, all) in [
            ("import_module('cart')", "'cart'"),
            ("import_module('.cart', 'shop', 'far')", "'.cart' 'shop'"),
            ("NAME = 'cart'; FAR = 'far'\nimport_module(NAME)", "'cart'"),
            ("SHOP = 'shop'\nimport_module(f'{SHOP}.cart')", "'shop'"),
            (
                "ONE = 'cart'\nTWO = ONE if 'far' else 'basket'\nimport_module('shop.' + TWO)",
                "'cart' 'basket' 'shop.'",
            ),
        ] {
            let tokens = Tokens::of(text);
            let [load] = tokens.loaded() else {
                panic!("{text}")
            };
            let texts: Vec<_> = load.texts.iter().map(|token| tokens.text(*token)).collect();
            assert_eq!(texts.join(" "), all, "{text}");
        }
    }

    /// Each name is a sum of the next one, again and again.
    #[test]
    fn a_text_of_more_pieces_than_anybody_can_count() {
        let sum = |name: String| [name.as_str(); 50].join(" + ");
        let sums = (0..100).map(|at| format!("N{at} = {}\n", sum(format!("N{}", at + 1))));
        let sums = sums.collect::<String>() + "N100 = 'cart'\n";
        assert_eq!(modules(&format!("{sums}import_module(N0)")), "");
        // The others still have their texts.
        let table = format!("NAME = [{}]\n", "'far', ".repeat(MOST));
        let text = format!("{sums}{table}NAME = 'cart'\nimport_module(NAME)");
        assert_eq!(modules(&text), "cart");
        let texts = (0..2000).map(|at| format!("NAME = 'a{at}'\n"));
        let text = texts.collect::<String>() + "import_module(NAME)";
        assert_eq!(modules(&text).split(' ').count(), 2000);
        let brackets = |sign: &str| sign.repeat(MOST);
        let text = format!("import_module({}'cart'{})", brackets("("), brackets(")"));
        assert_eq!(modules(&text), "");
    }

    #[test]
    fn the_names_of_a_loader() {
        for (names, all) in [
            ("", ""),
            ("from importlib import import_module as load", "load"),
            ("load = importlib.import_module", "load"),
            ("load: Any = importlib.import_module", "load"),
            (
                "from pytest import importorskip as skip\nget = skip\nload = get",
                "get load skip",
            ),
            ("get = load\nload = get\nload = __import__", "get load"),
            ("load, far = import_module, 'cart'", "load"),
            ("load = importlib.import_module if far else None", "load"),
            ("load = far or __import__", "load"),
            ("if far: load = import_module", "load"),
            ("load = import_module('cart')", ""),
            ("load = far", ""),
        ] {
            let tokens = Tokens::of(names);
            let loaders = tokens.loaders().into_iter();
            let others = loaders.filter(|name| !LOADERS.contains(name));
            assert_eq!(others.collect::<Vec<_>>().join(" "), all, "{names}");
        }
        let text = "from importlib import import_module as load\nget = load\nget('cart')\ndef load('far'): ...\n";
        assert_eq!(modules(text), "cart");
    }
}
