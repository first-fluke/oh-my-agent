//! Names in files like `cart.vue` for which nothing there says where they come from.
//!
//! A tool like Nuxt can have brought them in, see `names/supplied.rs`. The compiler says which of them the file declares
//! or imports itself, once that is written as a module, and `mixed/declared.rs` which are its props. All others are open.

use std::cell::RefCell;
use std::ops::Range;

use oma_code_core::{Open, ProjectPath, Refusal, Why};
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

use super::Search;
use crate::doubt::is_element;
use crate::engine::Failure;
use crate::judge::{Places, SUPPLIED, is_label};
use crate::mixed::{Declared, Reach};
use crate::names::Names;
use crate::pinned::{Kind, Part, symbols};
use crate::program::{Checker, Compiler, File, Reply, Symbol};
use crate::role::{Role, import_path, is_component};
use crate::statements::in_name;
use crate::tree::{At, Node};

impl Search<'_> {
    /// Each place of the symbol's names in such files, unless the file itself says what stands there.
    pub(super) fn unimported(
        &self,
        compiler: &mut Compiler,
        names: &Names,
    ) -> Result<Vec<Open>, Failure> {
        let reach = Reach {
            elements: true,
            by_value: false,
            everyone: names.for_everyone,
        };
        let pages = self.write_pages(compiler, names.unimported.iter(), names, reach);
        // What a tool brings in is no attribute, so nothing is in none of the modules.
        let mut open = pages.unread;
        if !pages.places.is_empty() {
            compiler.load_alone(pages.places.keys().cloned().collect())?;
            let checker = Checker::new(compiler, &compiler.programs()[0]);
            let unsaid = unsaid(checker, &pages.places)?;
            for places in unsaid.chunk_by(|one, other| one.0 == other.0) {
                let module = &places[0].0;
                let file = pages.homes[module];
                let text = self.texts.text(file);
                let script = compiler.tree_of(&pages.scripts[file].module)?;
                let module = compiler.tree_of(module)?;
                let page = Declared::of(file, text.as_str(), &script.tree, &module.tree);
                let places = places.iter();
                let places = places.map(|(_, place)| (text.from_utf16(place.start), place.end));
                let places = places.filter(|(at, end)| !page.is_prop(*at, *end));
                open.extend(places.map(|(at, _)| (file, at)));
            }
        }
        let open = open.into_iter().map(|(file, at)| {
            let at = self.texts.text(file).position(at);
            Open::at(file.clone(), at, Why::Missing, SUPPLIED)
        });
        Ok(open.collect())
    }
}

/// The generated declarations identify a source module even when nobody imports it in the script itself.
/// Ignore anything that can refer to several exports, and never guess a module from a file name.
pub(super) fn imports(
    disk: &crate::disk::Disk,
    compiler: &Compiler,
    around: super::Around,
    page: &ProjectPath,
    script: &crate::tree::Tree,
    parts: &[Range<u32>],
) -> Result<String, Failure> {
    let graph = around.graph;
    let home = graph.own().app(page);
    let headers = [
        ".nuxt/types/imports.d.ts",
        "auto-imports.d.ts",
        "src/auto-imports.d.ts",
    ];
    let Some(project) = around.configs.of(page) else {
        return Ok(String::new());
    };
    let mut known = HashMap::default();
    for header in headers {
        let Ok(path) = home.join(header) else {
            continue;
        };
        if !disk.is_listed(&path) {
            continue;
        }
        // A tool can have a project of its own. Only declarations included by the page's project bind names there.
        let included = around.configs.contains(&project, &disk.full(&path));
        let file = compiler.tree_of(&path)?;
        let root = file.tree.root();
        if root.has_mistake() {
            return Ok(String::new());
        }
        for one in root.below() {
            let Some(there) = crate::role::stands_for(one, true) else {
                continue;
            };
            let global = |node: Node| {
                node.kind() == Kind::MODULE_DECLARATION && node.child(Part::Name).text() == "global"
            };
            if !one.above().any(global) || there.parent().kind() == Kind::QUALIFIED_NAME {
                continue;
            }
            let Some(from) = one.child(Part::Type).below().find(|word| word.is_quoted()) else {
                continue;
            };
            let spec = from.text();
            if !spec.starts_with('.') || graph.targets(&spec, &path).len() != 1 {
                continue;
            }
            let Ok(target) = path.folder().join(&spec) else {
                continue;
            };
            let here = one.child(Part::Name).text().into_owned();
            if !there.text().chars().all(in_name) || here.is_empty() {
                continue;
            }
            let is_type = one.kind() == Kind::TYPE_ALIAS_DECLARATION;
            let import = (target, there.text().into_owned(), is_type, included);
            known
                .entry(here)
                .and_modify(|first| *first = None)
                .or_insert(Some(import));
        }
    }
    let mut extra = String::new();
    if known.is_empty() {
        return Ok(extra);
    }
    let mut used = std::collections::BTreeSet::new();
    for name in script.root().below().filter(|name| name.is_word()) {
        let word = name.text();
        if !known.contains_key(&*word)
            || !parts.iter().any(|part| part.contains(&name.word().start))
        {
            continue;
        }
        let one = name.parent();
        if crate::mixed::gives_name(one) && one.child(Part::Name) == name {
            known.remove(&*word);
        } else if Role::of(name) == Role::Name {
            used.insert(word);
        }
    }
    for name in used {
        let Some(Some((target, there, is_type, included))) = known.get(&*name) else {
            continue;
        };
        if !*included {
            // The compiler may also have read a sibling header. Keep a missing binding open in this page.
            if *is_type {
                extra.push_str(&format!("\ntype {name} = any;"));
            } else {
                extra.push_str(&format!("\ndeclare const {name}: any;"));
            }
            continue;
        }
        let depth = page.as_str().matches('/').count();
        let front = if depth == 0 {
            "./".to_owned()
        } else {
            "../".repeat(depth)
        };
        let from = serde_json::Value::String(format!("{front}{target}"));
        let kind = if *is_type { "type " } else { "" };
        extra.push_str(&format!(
            "\nimport {kind}{{ {there} as {name} }} from {from};"
        ));
    }
    Ok(extra)
}

/// Those of the places in some modules at which a name stands by itself, and nothing there says what it is.
fn unsaid(checker: Checker, places: &Places) -> Result<Vec<(ProjectPath, Range<u32>)>, Refusal> {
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
                Role::Value | Role::Told(_) => Ok(is_component(name)),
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
        .map(|((path, place, _), _)| ((*path).clone(), (*place).clone()))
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
        let path = import_path(file.node(one));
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
    seen: &mut Vec<At>,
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
                let declared = file.node(one);
                if seen.contains(&declared.at()) {
                    continue;
                }
                seen.push(declared.at());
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
    let mut words = HashSet::default();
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
