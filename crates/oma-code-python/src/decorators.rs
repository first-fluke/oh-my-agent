//! What functions give below decorators of Python that hide it from `ty`.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::ops::Range;
use std::sync::Arc;
use std::{iter, mem};

use oma_code_core::{Found, Language, ProjectPath, Refusal, SourceText};

use crate::around::is_name;
use crate::files::Files;
use crate::mentions::Asked;
use crate::origins::{Origin, Origins, Read};
use crate::tokens::{Import, Kind, Role, Tokens};
use crate::ty::{Spot, Target, Ty};

/// Texts that [`reveal`] changed in `ty`, to be given back to [`restore`].
pub type Saved = BTreeMap<ProjectPath, Arc<SourceText>>;

/// A decorator may look up a field by name later. One exception is a
/// label stored on the wrapper it returns. Find the assignment itself.
pub fn label(origins: &Origins, read: &Read, token: usize, asked: &Asked) -> Option<Spot> {
    let [method] = &asked.declared[..] else {
        return None;
    };
    let tokens = &read.tokens;
    if !asked.is_function
        || !asked.is_member()
        || method.path != read.path
        || !tokens
            .decorators(tokens.at(method.offset)?)
            .contains(&token)
    {
        return None;
    }
    let call = tokens.called(token)?;
    let start = tokens.statement(token);
    if tokens.chain(call + 1).last() != Some(&(start + 1))
        || token != call + 2
        || !tokens.is(token + 1, ")")
        || tokens.around(token).end != token + 2
    {
        return None;
    }
    let Origin::Made(path, name) = origins.at(read, call) else {
        return None;
    };
    let there = origins.read(&path)?;
    let [factory] = there.made(&name)[..] else {
        return None;
    };
    let tokens = &there.tokens;
    let first = factory + 2;
    if tokens.before(factory) != "def"
        || !tokens.decorators(factory).is_empty()
        || !tokens.is(factory + 1, "(")
        || tokens.role_of(first) != Role::Parameter
    {
        return None;
    }

    let value = label_value(&there, factory, first)?;
    Some(Spot::new(&path, tokens.range(value).start))
}

/// The parameter is read just once, as the value of the label.
fn label_value(read: &Read, factory: usize, first: usize) -> Option<usize> {
    let tokens = &read.tokens;
    let mut reads = tokens.inside(factory).filter(|at| {
        *at != first && tokens.is(*at, tokens.text(first)) && tokens.before(*at) != "."
    });
    let value = reads.next()?;
    let store = tokens.around(value);
    let parameter = read.owners(tokens.text(first))?;
    if reads.next().is_some()
        || parameter.at(first)?.by != parameter.at(value)?.by
        || tokens.before(value) != "="
        || !(store.end == value + 1 || tokens.is(value + 1, "or"))
    {
        return None;
    }
    let target = store.start;
    // wrapper.title = label, or wrapper.__dict__["title"] = label or default
    let attribute = value == target + 4 && tokens.kind(target + 2) == Some(Kind::Name);
    let key = value == target + 7
        && tokens.is(target + 2, "__dict__")
        && tokens.is(target + 3, "[")
        && tokens.kind(target + 4) == Some(Kind::Text)
        && tokens.is(target + 5, "]");
    if !tokens.is(target + 1, ".") || !(attribute || key) {
        return None;
    }
    // The wrapper is defined here, labelled and returned. Any other use,
    // including looking up the label from inside the wrapper, needs review.
    let mut wrapper = tokens
        .inside(factory)
        .filter(|at| tokens.is(*at, tokens.text(target)));
    let declared = wrapper.next()?;
    let owner = read.owners(tokens.text(target))?;
    if tokens.before(declared) != "def"
        || owner.at(declared)?.by != owner.at(target)?.by
        || wrapper.next()? != target
        || !tokens.is(store.end + 1, "return")
        || wrapper.next()? != store.end + 2
        || tokens.around(store.end + 2).end != store.end + 3
        || wrapper.next().is_some()
    {
        return None;
    }
    Some(value)
}

/// `ty` does not know what a function gives below `@cached_property`, `@cache` or `@contextmanager`, unless the function
/// says it itself. Nor does it know a property whose setter says that it gives something. So `ty` gets the files in other
/// words, in which every name stays where it is: without these decorators, except that a property stays one, without what
/// setters give, and with `for cart in held() :` for `with held() as cart:` in the files of these places. After this it can
/// say more about them, if this gives back `Some`.
pub fn reveal(ty: &mut Ty, files: &Files, spots: &[Spot]) -> Result<Option<Saved>, Refusal> {
    if !is_hidden(ty, files, spots)? {
        return Ok(None);
    }
    let words = [
        "cached_property",
        "contextlib",
        "deleter",
        "functools",
        "setter",
    ];
    let found = match files.context.files_with(Language::Python, &words)? {
        Found::Complete(all) => all.into_items(),
        Found::Incomplete(some) => some.into_items(),
    };
    let mut texts = BTreeMap::new();
    let (mut managers, mut names) = (BTreeSet::new(), HashSet::new());
    for (path, _) in found {
        let tokens = files.tokens(&path)?;
        let known = ty.text(&path)?;
        let mut text = known.as_str().to_owned();
        let functions = (1..tokens.len()).filter(|at| tokens.before(*at) == "def");
        let hiding = functions.flat_map(|name| hiding(&tokens, name).map(move |one| (name, one)));
        for (function, (decorator, all)) in hiding {
            let all = written(&tokens, all);
            // Do not erase a spot that is being asked about.
            if spots
                .iter()
                .any(|spot| spot.path == path && all.contains(&spot.offset))
            {
                continue;
            }
            let mut instead = "";
            if tokens.is(decorator, "cached_property") {
                instead = "@property";
            } else if tokens.text(decorator).ends_with("contextmanager") {
                let spot = Spot::new(&path, tokens.range(function).start);
                managers.insert(Target::Inside(spot));
                names.insert(tokens.text(function).to_owned());
            }
            let replaced = blank(&tokens.source().as_str()[all.clone()], instead);
            text.replace_range(all, &replaced);
        }
        if text != known.as_str() {
            texts.insert(path, text);
        }
    }
    if texts.is_empty() {
        return Ok(None);
    }
    let (mut called, mut loops) = (Vec::new(), Vec::new());
    for path in spots.iter().map(|spot| &spot.path).collect::<BTreeSet<_>>() {
        let tokens = files.tokens(path)?;
        let known = ty.text(path)?;
        texts
            .entry(path.clone())
            .or_insert_with(|| known.as_str().to_owned());
        let withs = (0..tokens.len()).filter_map(|at| With::new(&tokens, at));
        for with in withs.filter(|with| names.contains(tokens.text(with.called))) {
            // Names in it do not stay where they are.
            let has = |spot: &Spot| spot.path == *path && with.all.contains(&spot.offset);
            if !spots.iter().any(has) {
                called.push(Spot::new(path, tokens.range(with.called).start));
                loops.push(with);
            }
        }
    }
    let mut before = Saved::new();
    write(ty, &texts, &mut before)?;
    let led = ty.definitions(&called)?.into_iter();
    for ((Spot { path, .. }, with), led) in called.iter().zip(loops).zip(led) {
        let led = led.unwrap_or_default();
        if !led.is_empty()
            && led.iter().all(|target| managers.contains(target))
            && let Some(text) = texts.get_mut(path)
        {
            text.replace_range(with.all, &with.as_loop);
        }
    }
    write(ty, &texts, &mut before)?;
    Ok(Some(before))
}

/// Restores the texts that [`reveal`] changed in `ty`.
pub fn restore(ty: &mut Ty, before: Saved) -> Result<(), Refusal> {
    for (path, text) in before {
        ty.write(&path, text)?;
    }
    Ok(())
}

fn write(
    ty: &mut Ty,
    texts: &BTreeMap<ProjectPath, String>,
    before: &mut Saved,
) -> Result<(), Refusal> {
    for (path, text) in texts {
        let current = ty.text(path)?;
        if current.as_str() != text {
            before.entry(path.clone()).or_insert(current);
            ty.write(path, Arc::new(SourceText::new(text)))?;
        }
    }
    Ok(())
}

/// Replaces `original` with `instead` and spaces of the same byte length, keeping line endings in place.
fn blank(original: &str, instead: &str) -> String {
    let mut bytes: Vec<u8> = original
        .bytes()
        .map(|byte| {
            if matches!(byte, b'\n' | b'\r') {
                byte
            } else {
                b' '
            }
        })
        .collect();
    if !instead.is_empty()
        && bytes.len() >= instead.len()
        && !bytes[..instead.len()]
            .iter()
            .any(|byte| matches!(byte, b'\n' | b'\r'))
    {
        bytes[..instead.len()].copy_from_slice(instead.as_bytes());
    }
    String::from_utf8(bytes).expect("spaces and ascii")
}

/// How many variables in a row are followed to such a function.
const STEPS: usize = 5;

/// Does one of these places take something from what such a function gives? Its name stands in front of the place, or where
/// the variable there gets its value, or one that this value comes from.
fn is_hidden(ty: &mut Ty, files: &Files, spots: &[Spot]) -> Result<bool, Refusal> {
    let mut names = BTreeSet::new();
    for Spot { path, offset } in spots {
        let tokens = files.tokens(path)?;
        if let Some(name) = tokens.at(*offset) {
            let typed = tokens.typed(name);
            let begin = match tokens.before(typed) {
                "." => tokens.value(typed - 1),
                _ => typed,
            };
            // What gets an argument can be such a function itself.
            let end = typed + usize::from(typed != name);
            names.extend(values(&tokens, path, begin..end, typed));
        }
    }
    let (mut seen, mut asked) = (BTreeSet::new(), BTreeSet::new());
    for _ in 0..STEPS {
        names.retain(|name: &Spot| asked.insert(name.clone()));
        if names.is_empty() {
            break;
        }
        let led = ty.definitions(&Vec::from_iter(mem::take(&mut names)))?;
        for target in led.into_iter().flatten().flatten() {
            if !seen.insert(target.clone()) {
                continue;
            }
            let Target::Inside(Spot { path, offset }) = target else {
                continue;
            };
            let tokens = files.tokens(&path)?;
            let Some(name) = tokens.at(offset) else {
                continue;
            };
            if hiding(&tokens, name).next().is_some() {
                return Ok(true);
            }
            // Another file makes `ty` begin anew.
            let is_open = spots.iter().any(|spot| spot.path == path);
            if is_open && matches!(tokens.role_of(name), Role::Name | Role::Attribute) {
                asked.insert(Spot::new(&path, offset));
                names.extend(values(&tokens, &path, tokens.around(name), name));
            }
        }
    }
    Ok(false)
}

/// The names of values among these tokens, in the same bracket as this one or in none.
fn values(
    tokens: &Tokens,
    path: &ProjectPath,
    all: Range<usize>,
    name: usize,
) -> impl Iterator<Item = Spot> {
    let names = all.filter(move |at| {
        let text = tokens.text(*at);
        // A class has a large letter in front as a rule.
        let is_value = is_name(text)
            && !matches!(text, "self" | "cls")
            && !text.starts_with(char::is_uppercase);
        let bracket = tokens.bracket(*at);
        let is_beside = bracket.is_none() || bracket == tokens.bracket(name);
        is_value && is_beside && matches!(tokens.role_of(*at), Role::Name | Role::Attribute)
    });
    names.map(|at| Spot::new(path, tokens.range(at).start))
}

/// The decorators that hide what a function gives, by the names in them, each with what has to go so that `ty` knows it.
/// When the function says it itself, only a setter hides something.
fn hiding(tokens: &Tokens, name: usize) -> impl Iterator<Item = (usize, Range<usize>)> {
    let given = given(tokens, name).filter(|_| tokens.before(name) == "def");
    let all = given.as_ref().map_or(0..0, |_| tokens.decorators(name));
    let given = given.unwrap_or_default();
    let begins = all.filter(|at| tokens.is(*at, "@") && tokens.before(*at).is_empty());
    let names = begins.map(|begin| {
        let mut name = begin + 1;
        while tokens.is(name + 1, ".") {
            name += 2;
        }
        name
    });
    names.filter_map(move |name| {
        if given.is_empty() {
            return hides(tokens, name).then(|| (name, tokens.around(name)));
        }
        let is_setter =
            tokens.before(name) == "." && matches!(tokens.text(name), "setter" | "deleter");
        let gives = !tokens.is(given.start + 1, "None");
        (is_setter && gives).then(|| (name, given.clone()))
    })
}

/// What a function says that it gives, with the arrow in front.
fn given(tokens: &Tokens, name: usize) -> Option<Range<usize>> {
    let mut signs = (name..tokens.around(name).end).filter(|at| tokens.bracket(*at).is_none());
    let start = signs.find(|at| matches!(tokens.text(*at), "->" | ":"))?;
    let mut signs = iter::once(start).chain(signs);
    Some(start..signs.find(|at| tokens.is(*at, ":"))?)
}

/// Is this one of the decorators? A `cached_property` does the same wherever it comes from.
fn hides(tokens: &Tokens, name: usize) -> bool {
    let module = match tokens.text(name) {
        "cached_property" => return true,
        "cache" | "lru_cache" => "functools",
        "contextmanager" | "asynccontextmanager" => "contextlib",
        _ => return false,
    };
    let gives = |import: &Import| {
        let mut names = import
            .names
            .iter()
            .map(|(parts, alias)| alias.unwrap_or(parts[0]));
        tokens.module(import) == module && names.any(|given| tokens.is(given, tokens.text(name)))
    };
    match tokens.before(name) {
        "." => tokens.is(name - 2, module),
        _ => tokens.imports().iter().any(gives),
    }
}

/// `with held() as cart:`
struct With {
    /// All of it without the colon.
    all: Range<usize>,
    /// The name `held`.
    called: usize,
    /// `for cart in held() `, as long as all of it.
    as_loop: String,
}

impl With {
    /// The statement that begins with this token. Nothing for one that has not exactly one name for a value.
    fn new(tokens: &Tokens, begin: usize) -> Option<Self> {
        if !tokens.is(begin, "with") {
            return None;
        }
        let statement = tokens.around(begin);
        let is_sign = |at: &usize| tokens.bracket(*at).is_none();
        let mut signs = (begin + 1..statement.end).filter(is_sign);
        let colon = signs.find(|at| tokens.is(*at, ":"))?;
        let signs = |sign| {
            let all = (begin + 1..colon).filter(is_sign);
            all.filter(move |at| tokens.is(*at, sign))
        };
        let mut names = signs("as");
        let (Some(sign), None) = (names.next(), names.next()) else {
            return None;
        };
        let start = signs(",").take_while(|at| *at < sign).last();
        let end = signs(",").find(|at| *at > sign).unwrap_or(colon);
        let called = tokens
            .called(sign - 1)
            .filter(|_| tokens.is(sign - 1, ")") && sign + 1 < end)?;
        let text = |all| &tokens.source().as_str()[written(tokens, all)];
        let value = text(start.unwrap_or(begin) + 1..sign);
        let name = text(sign + 1..end);
        let as_loop = format!("for {name} in {value}");
        let all = written(tokens, begin..colon);
        // `with(held())as cart:` has too few spaces.
        let rest = all.len().checked_sub(as_loop.len())?;
        Some(Self {
            all,
            called,
            as_loop: as_loop + &" ".repeat(rest),
        })
    }
}

/// Where these tokens stand in the file.
fn written(tokens: &Tokens, all: Range<usize>) -> Range<usize> {
    tokens.range(all.start).start..tokens.range(all.end - 1).end
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The text of a file without the decorators that hide something.
    fn hidden(text: &str) -> Vec<(String, String)> {
        let tokens = Tokens::of(text);
        let text = |at| tokens.text(at).to_owned();
        let all =
            (0..tokens.len()).flat_map(|name| hiding(&tokens, name).map(move |one| (name, one)));
        all.map(|(function, (name, _))| (text(function), text(name)))
            .collect()
    }

    #[test]
    fn decorators_that_hide_something() {
        let text = "import functools\nfrom contextlib import contextmanager\nfrom shop import cache, cached_property\n\
                    class Shop:\n    @cached_property\n    def cart(self): ...\n    @functools.cache\n    def size(self): ...\n\
                    @functools.lru_cache(\n    maxsize=1,\n)\n@contextmanager\nasync def held(a: int = 1): ...\n\
                    @contextmanager\ndef told() -> int: ...\n@cache\ndef own(): ...\n@other(cached_property)\ndef given(): ...\n\
                    @a.setter\ndef a(self, a: int) -> list[int]: ...\n@b.setter\ndef b(self, b) -> None: ...\n\
                    @c.setter\ndef c(self, c): ...\n@setter\ndef d() -> int: ...\n@e.setter\ndef e() -> int\ne: int";
        let pairs = [
            ("cart", "cached_property"),
            ("size", "cache"),
            ("held", "lru_cache"),
            ("held", "contextmanager"),
            ("a", "setter"),
        ];
        let pairs = pairs.map(|(function, name)| (function.to_owned(), name.to_owned()));
        assert_eq!(hidden(text), pairs);
    }

    #[test]
    fn loops_for_with() {
        for (text, as_loop) in [
            ("with held() as cart: ...", Some("for cart in held()")),
            (
                "async with a.held(\n    1,\n) as (b, c): ...",
                Some("for (b, c) in a.held(\n    1,\n)"),
            ),
            ("with  held()  as  cart : ...", Some("for cart in held()")),
            ("with(held())as cart: ...", None),
            ("with held(): ...", None),
            ("with held as cart: ...", None),
            (
                "with other(1), held() as cart, last: ...",
                Some("for cart in held()"),
            ),
            ("with held() as a, held() as b: ...", None),
            ("with (held() as a): ...", None),
            // Somebody is still writing it.
            ("with held() as : ...", None),
            ("with held() as cart", None),
            ("with as cart:", None),
            (
                "with foo(\"한글\")\nwith held() as cart: ...",
                Some("for cart in held()"),
            ),
        ] {
            let tokens = Tokens::of(text);
            let withs: Vec<_> = (0..tokens.len())
                .filter_map(|at| With::new(&tokens, at))
                .collect();
            // Statements never overlap.
            assert!(withs.len() <= 1, "{text}");
            let shown = withs.into_iter().next().map(|with| {
                assert_eq!(tokens.text(with.called), "held");
                assert_eq!(with.as_loop.len(), with.all.len());
                with.as_loop.trim_end().to_owned()
            });
            assert_eq!(shown.as_deref(), as_loop, "{text}");
        }
    }

    #[test]
    fn blank_preserves_newlines_and_length() {
        let multi = "@functools.lru_cache(\r\n    maxsize=1,\r\n)";
        let cleared = blank(multi, "");
        assert_eq!(cleared.len(), multi.len());
        assert_eq!(
            cleared.match_indices("\r\n").count(),
            multi.match_indices("\r\n").count()
        );
        let prop = blank("@functools.cached_property", "@property");
        assert_eq!(prop.len(), "@functools.cached_property".len());
        assert!(prop.starts_with("@property "));
    }
}
