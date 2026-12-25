//! Names in files like `cart.vue` for which nothing there says where they come from.
//!
//! A tool like Nuxt can have brought them in, see `names/supplied.rs`. The compiler says which of them the file declares
//! or imports itself, once that is written as a module. All others are open.

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap, HashSet};

use oma_code_core::{Open, ProjectPath, Refusal, Why};

use super::Search;
use crate::api::Failure;
use crate::doubt::is_element;
use crate::judge::{Places, SUPPLIED, is_label};
use crate::mixed;
use crate::names::Names;
use crate::pinned::{Kind, Part, symbols};
use crate::program::{Checker, Compiler, File, Reply, Symbol};
use crate::role::{Role, import_path, is_component};
use crate::statements::{DEFAULT, in_name};
use crate::tree::Node;

impl Search<'_> {
    /// Each place of the symbol's names in such files, unless the file itself says what stands there.
    pub(super) fn unimported(
        &self,
        compiler: &mut Compiler,
        names: &Names,
    ) -> Result<Vec<Open>, Failure> {
        let (mut open, mut homes) = (BTreeSet::new(), HashMap::new());
        let mut places = Places::new();
        for file in &names.unimported {
            let text = self.texts.text(file);
            let mut called = names.of(file);
            called.remove(DEFAULT);
            let found = mixed::places(file, text.as_str(), &called);
            let Some(modules) = mixed::modules(file, &text, &found) else {
                open.extend(found.into_keys().map(|at| (file, at)));
                continue;
            };
            let found = found.into_iter().map(|(at, name)| {
                let begin = text.to_utf16(at);
                let units = u32::try_from(name.encode_utf16().count()).unwrap_or(u32::MAX);
                begin..begin + units
            });
            let found: Vec<_> = found.collect();
            for module in modules {
                compiler.write(&module.path, &module.text);
                homes.insert(module.path.clone(), file);
                places.insert(module.path, found.clone());
            }
        }
        if !places.is_empty() {
            compiler.load_alone(places.keys().cloned().collect())?;
            let checker = Checker::new(compiler, &compiler.programs()[0]);
            for (module, begin) in unsaid(checker, &places)? {
                let file = homes[&module];
                open.insert((file, self.texts.text(file).from_utf16(begin)));
            }
        }
        let open = open.into_iter().map(|(file, at)| {
            let at = self.texts.text(file).position(at);
            Open::at(file.clone(), at, Why::Missing, SUPPLIED)
        });
        Ok(open.collect())
    }
}

/// Those of the places in some modules at which a name stands by itself, and nothing there says what it is.
fn unsaid(checker: Checker, places: &Places) -> Result<Vec<(ProjectPath, u32)>, Refusal> {
    let mut all = Vec::new();
    for ((path, places), symbols) in places.iter().zip(checker.symbols_at(places)?) {
        // The compiler can fail, and then it says nothing about any of them.
        let symbols = symbols.unwrap_or_else(|_| vec![None; places.len()]);
        let known = places.iter().zip(symbols);
        all.extend(known.map(|(place, symbol)| (path, place, symbol)));
    }
    let words: RefCell<HashMap<String, HashSet<u32>>> = RefCell::default();
    let found =
        checker.decide(&all, |(path, place, symbol)| {
            let file = checker.file(path)?;
            let name = file.tree.name_at(place.end);
            match Role::of(name) {
                _ if name.is_missing() => {
                    Ok(file.tree.root().has_mistake() && is_word(&file, place.start, &words))
                }
                Role::Name if is_element(name) || is_label(name) => Ok(false),
                Role::Name => is_unsaid(checker, &file.key, symbol.as_ref()),
                Role::Value => Ok(is_component(name)),
                // `const { total } = await import("#imports")` or `const { total } = all`
                Role::Taken(pattern) => {
                    if import_path(name).is_some_and(|path| path.starts_with('#')) {
                        return Ok(true);
                    }
                    let init = pattern.parent().child(Part::Initializer);
                    Ok(!init.is_missing()
                        && is_supplied_module(checker, &file, init, &mut Vec::new())?)
                }
                // `import * as all from "#imports"`, `(await import("#imports")).total`, `const all = await import("#imports"); all.total`
                Role::Property(of) | Role::Indexed(of) => {
                    is_supplied_module(checker, &file, of, &mut Vec::new())
                }
                Role::Key(_) if name.parent().kind() == Kind::SHORTHAND_PROPERTY_ASSIGNMENT => {
                    let value = checker.shorthand_value(&file, name.parent())?;
                    is_unsaid(checker, &file.key, value.as_ref())
                }
                _ => Ok(false),
            }
        })?;
    let open = all.iter().zip(found);
    let open = open.filter(|(_, found)| *found.as_ref().unwrap_or(&true));
    Ok(open
        .map(|((path, place, _), _)| ((*path).clone(), place.start))
        .collect())
}

/// Does nothing in this module say what this is? The names that a tool brings in count more than those of the library,
/// and behind `#imports` it has all of them. Declarations from other virtual `.vue.oma.*` modules are ignored so
/// `declare global` in one Vue file cannot hide names in another.
fn is_unsaid(checker: Checker, own: &str, symbol: Option<&Symbol>) -> Reply<bool> {
    let Some(symbol) = symbol.filter(|symbol| !symbol.is_made_up()) else {
        return Ok(true);
    };
    for one in &symbol.declarations {
        if checker.is_built_in(one.file()) || one.file() != own {
            continue;
        }
        let file = checker.file_by(one.file())?;
        let path = import_path(file.tree.node(one.index()));
        let is_supplied = path.is_some_and(|path| path.starts_with('#'));
        if !is_supplied || !symbol.flags.has(symbols::ALIAS) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Does `node` evaluate to a module imported from a `#…` specifier, either directly (`(await import("#imports"))`) or
/// through a local namespace or alias binding? Built-in globals (like `window`) and declarations in other files return
/// `false`.
fn is_supplied_module(
    checker: Checker,
    file: &File,
    mut node: Node,
    seen: &mut Vec<u32>,
) -> Reply<bool> {
    loop {
        node = match node.kind() {
            Kind::PARENTHESIZED_EXPRESSION
            | Kind::NON_NULL_EXPRESSION
            | Kind::AWAIT_EXPRESSION
            | Kind::AS_EXPRESSION
            | Kind::SATISFIES_EXPRESSION => node.child(Part::Expression),
            Kind::PARENTHESIZED_TYPE => node.child(Part::Type),
            Kind::TYPE_QUERY | Kind::TYPE_REFERENCE => match node.children().next() {
                Some(inner) => inner,
                None => return Ok(false),
            },
            _ => break,
        };
    }
    match node.kind() {
        Kind::CALL_EXPRESSION => {
            let called = node.child(Part::Expression);
            let is_load = called.kind() == Kind::IMPORT_KEYWORD || called.text() == "require";
            let arg = node.child(Part::Arguments).children().next();
            Ok(is_load && arg.is_some_and(|arg| arg.is_quoted() && arg.text().starts_with('#')))
        }
        Kind::IMPORT_TYPE => {
            let has_qualifier = node
                .children()
                .any(|one| matches!(one.kind(), Kind::IDENTIFIER | Kind::QUALIFIED_NAME));
            let path = node.below().find(|one| one.is_quoted());
            Ok(!has_qualifier && path.is_some_and(|path| path.text().starts_with('#')))
        }
        Kind::IDENTIFIER => {
            let Some(symbol) = checker.symbol_at(file, node.end() - 1)? else {
                return Ok(false);
            };
            if symbol.is_made_up() {
                return Ok(false);
            }
            for one in &symbol.declarations {
                if checker.is_built_in(one.file()) || one.file() != file.key {
                    continue;
                }
                if seen.contains(&one.index()) {
                    continue;
                }
                seen.push(one.index());
                let declared = file.tree.node(one.index());
                match declared.kind() {
                    Kind::NAMESPACE_IMPORT | Kind::IMPORT_EQUALS_DECLARATION => {
                        if import_path(declared).is_some_and(|path| path.starts_with('#')) {
                            return Ok(true);
                        }
                    }
                    Kind::VARIABLE_DECLARATION => {
                        let init = declared.child(Part::Initializer);
                        if !init.is_missing() && is_supplied_module(checker, file, init, seen)? {
                            return Ok(true);
                        }
                    }
                    _ => {}
                }
            }
            Ok(false)
        }
        _ => Ok(false),
    }
}

/// Does a word begin here? The tree of a file with a mistake can lack it, just like it has no comments and texts.
/// Each file is tokenized at most once.
fn is_word(file: &File, begin: u32, cache: &RefCell<HashMap<String, HashSet<u32>>>) -> bool {
    let mut cache = cache.borrow_mut();
    let words = cache
        .entry(file.key.clone())
        .or_insert_with(|| word_starts(&file.tree.root().text()));
    words.contains(&begin)
}

/// UTF-16 starting offsets of every identifier word in `text`, skipping comments and string literals while descending
/// into `${…}` expressions inside template literals.
fn word_starts(text: &str) -> HashSet<u32> {
    let mut words = HashSet::new();
    let bytes = text.as_bytes();
    let mut at = 0usize;
    let mut utf16 = 0u32;
    let mut template_depths: Vec<usize> = Vec::new();
    let mut in_template = false;

    let advance = |at: &mut usize, utf16: &mut u32, count: usize| {
        for ch in text[*at..*at + count].chars() {
            *utf16 += u32::try_from(ch.len_utf16()).unwrap_or(1);
        }
        *at += count;
    };

    while at < bytes.len() {
        if in_template {
            match bytes[at] {
                b'\\' => {
                    advance(&mut at, &mut utf16, 1);
                    if let Some(ch) = text[at..].chars().next() {
                        advance(&mut at, &mut utf16, ch.len_utf8());
                    }
                }
                b'`' => {
                    advance(&mut at, &mut utf16, 1);
                    in_template = false;
                }
                b'$' if bytes.get(at + 1) == Some(&b'{') => {
                    advance(&mut at, &mut utf16, 2);
                    template_depths.push(0);
                    in_template = false;
                }
                _ => {
                    let ch = text[at..].chars().next().unwrap();
                    advance(&mut at, &mut utf16, ch.len_utf8());
                }
            }
            continue;
        }

        if bytes[at] == b'/' && bytes.get(at + 1) == Some(&b'/') {
            let end = text[at..].find('\n').map_or(bytes.len() - at, |n| n + 1);
            advance(&mut at, &mut utf16, end);
            continue;
        }
        if bytes[at] == b'/' && bytes.get(at + 1) == Some(&b'*') {
            let end = text[at + 2..]
                .find("*/")
                .map_or(bytes.len() - at, |n| n + 4);
            advance(&mut at, &mut utf16, end);
            continue;
        }

        let ch = text[at..].chars().next().unwrap();
        match ch {
            '\'' | '"' => {
                let mark = ch;
                advance(&mut at, &mut utf16, 1);
                let mut escaped = false;
                while at < bytes.len() {
                    let next = text[at..].chars().next().unwrap();
                    advance(&mut at, &mut utf16, next.len_utf8());
                    if !escaped && (next == mark || next == '\n') {
                        break;
                    }
                    escaped = !escaped && next == '\\';
                }
            }
            '`' => {
                advance(&mut at, &mut utf16, 1);
                in_template = true;
            }
            '{' => {
                if let Some(depth) = template_depths.last_mut() {
                    *depth += 1;
                }
                advance(&mut at, &mut utf16, 1);
            }
            '}' => {
                advance(&mut at, &mut utf16, 1);
                if let Some(depth) = template_depths.last_mut() {
                    if *depth == 0 {
                        template_depths.pop();
                        in_template = true;
                    } else {
                        *depth -= 1;
                    }
                }
            }
            _ if in_name(ch) => {
                words.insert(utf16);
                let end = text[at..]
                    .find(|sign| !in_name(sign))
                    .unwrap_or(bytes.len() - at);
                advance(&mut at, &mut utf16, end);
            }
            _ => advance(&mut at, &mut utf16, ch.len_utf8()),
        }
    }
    words
}

#[cfg(test)]
mod tests {
    use oma_code_core::SourceText;

    use super::*;

    #[test]
    fn words_inside_template_expressions() {
        let text = "const html = `<b>🚀${useCart({ a: `inner ${other()}` })}</b>`; // useCart\nconst s = \"useCart\";";
        let source = SourceText::new(text);
        let words = word_starts(text);
        let first = source.to_utf16(text.find("useCart({").unwrap());
        let nested = source.to_utf16(text.find("other()").unwrap());
        let in_comment = source.to_utf16(text.find("// useCart").unwrap() + 3);
        let in_string = source.to_utf16(text.find("\"useCart\"").unwrap() + 1);
        let in_template_text = source.to_utf16(text.find("inner").unwrap());
        assert!(words.contains(&first));
        assert!(words.contains(&nested));
        assert!(!words.contains(&in_comment));
        assert!(!words.contains(&in_string));
        assert!(!words.contains(&in_template_text));
    }
}
