//! Names in files like `cart.vue` for which nothing there says where they come from.
//!
//! A tool like Nuxt can have brought them in, see `names/supplied.rs`. The compiler says which of them the file declares
//! or imports itself, once that is written as a module. All others are open.

use std::collections::{BTreeSet, HashMap};

use oma_code_core::{Open, ProjectPath, Refusal, SourceText, Why};

use super::Search;
use crate::api::Failure;
use crate::doubt::is_element;
use crate::judge::{Places, SUPPLIED, is_label};
use crate::mixed;
use crate::names::Names;
use crate::pinned::{Kind, symbols};
use crate::program::{Checker, Compiler, File, Reply, Symbol};
use crate::role::{Role, import_path, is_component};
use crate::statements::{DEFAULT, Reader, Token};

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
    let found = checker.decide(&all, |(path, place, symbol)| {
        let file = checker.file(path)?;
        let name = file.tree.name_at(place.end);
        match Role::of(name) {
            _ if name.is_missing() => {
                Ok(file.tree.root().has_mistake() && is_word(&file, place.start))
            }
            Role::Name if is_element(name) || is_label(name) => Ok(false),
            Role::Name => is_unsaid(checker, symbol.as_ref()),
            Role::Value => Ok(is_component(name)),
            // `const { total } = await import("#imports")`
            Role::Taken(_) => Ok(import_path(name).is_some_and(|path| path.starts_with('#'))),
            // `import * as all from "#imports"`
            Role::Property(of) | Role::Indexed(of) if of.kind() == Kind::IDENTIFIER => {
                let all = checker.symbol_at(&file, of.end() - 1)?;
                Ok(all.is_some() && is_unsaid(checker, all.as_ref())?)
            }
            Role::Key(_) if name.parent().kind() == Kind::SHORTHAND_PROPERTY_ASSIGNMENT => {
                let value = checker.shorthand_value(&file, name.parent())?;
                is_unsaid(checker, value.as_ref())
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

/// Does nothing in a module say what this is? The names that a tool brings in count more than those of the library, and
/// behind `#imports` it has all of them.
fn is_unsaid(checker: Checker, symbol: Option<&Symbol>) -> Reply<bool> {
    let Some(symbol) = symbol.filter(|symbol| !symbol.is_made_up()) else {
        return Ok(true);
    };
    for one in &symbol.declarations {
        if checker.is_built_in(one.file()) {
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

/// Does a word begin here? The tree of a file with a mistake can lack it, just like it has no comments and texts.
fn is_word(file: &File, begin: u32) -> bool {
    let text = SourceText::new(file.tree.root().text());
    let at = text.from_utf16(begin);
    let mut read = Reader {
        text: text.as_str(),
        at: 0,
    };
    loop {
        read.skip();
        let begin = read.at;
        let token = read.token();
        if begin >= at || token == Token::End {
            return begin == at && matches!(token, Token::Word(_));
        }
    }
}
