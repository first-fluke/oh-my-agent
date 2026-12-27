//! Texts that name a file among other words: a program that a test starts has `from shop import cart`, a command has
//! `python -m shop.cart`, and `scripts/cart.py` is the path of one. Nobody knows who reads such a text.
//!
//! One that is nothing else than `shop.cart.total` is none of these. Where that leads is for `references`.
//!
//! `shop.cart` is the file, whatever comes behind it. One name alone can be that of many things: `config.yaml` is nothing
//! in `config.py`, so the file has to have the next name then.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use oma_code_core::{Language, ProjectPath, SourceText, Word};
use rustc_hash::FxHashMap as HashMap;

use crate::files::{Files, Module};
use crate::mentions::{Asked, is_dotted, is_usual, knows};
use crate::tokens::{Import, Kind, Tokens, in_name, name_at};
use crate::ty::Spot;

/// So many letters in front of a name are read at most. No path is longer, but a text can be.
const MOST: usize = 300;

/// The files that a question is about, as a text can call them.
pub struct Named<'q> {
    files: &'q Files<'q>,
    all: Vec<Own<'q>>,
    /// Do the modules have these names?
    known: RefCell<HashMap<(&'q str, String), bool>>,
}

struct Own<'q> {
    module: &'q str,
    /// The folders of the module and its own name.
    names: Vec<&'q str>,
    /// So many of them at the end are its name in an import: the first package and all that comes behind it.
    count: usize,
    is_package: bool,
    word: Word<'q>,
}

impl<'q> Named<'q> {
    pub fn new(files: &'q Files, asked: &'q Asked) -> Self {
        let is_package = |path: &str| {
            let (folder, name) = path.rsplit_once('/').unwrap_or(("", path));
            files.folders.at(folder, name) == Some(Module::Package)
        };
        let modules = asked.modules().iter().filter(|module| !module.is_empty());
        let all = modules.map(|module| {
            let names: Vec<_> = module.split('/').collect();
            let above = (1..names.len()).rev();
            let above = above.take_while(|end| is_package(&names[..*end].join("/")));
            Own {
                module,
                count: above.count() + 1,
                is_package: is_package(module),
                word: Word::new(names[names.len() - 1], Language::Python),
                names,
            }
        });
        Self {
            files,
            all: all.collect(),
            known: RefCell::default(),
        }
    }

    /// The places in the texts of a file that name one of them.
    pub fn find(&self, path: &ProjectPath, tokens: &Tokens) -> Vec<Spot> {
        let source = tokens.source().as_str();
        let mut texts = BTreeMap::new();
        for at in self.all.iter().flat_map(|own| own.word.places(source)) {
            match tokens.at(at) {
                Some(token) if tokens.kind(token) == Some(Kind::Text) => {
                    texts.insert(tokens.content(token).start, Some(token));
                }
                Some(_) => {}
                // A comment is no piece of a template.
                None => {
                    texts.extend(tokens.piece(at).map(|piece| (piece.start, None)));
                }
            }
        }
        if texts.is_empty() {
            return vec![];
        }
        let loads = tokens.loaded().iter();
        let loads: Vec<_> = loads.filter_map(|load| load.range(tokens)).collect();
        let mut found = BTreeSet::new();
        for (start, token) in texts {
            // What a call loads by its name is known better.
            if loads.iter().any(|load| load.contains(&start)) {
                continue;
            }
            let end = token.map_or_else(
                || tokens.piece(start).map_or(start, |piece| piece.end),
                |token| tokens.content(token).end,
            );
            let text = &source[start..end];
            let places = match token {
                Some(token) if is_alone(tokens, token) => {
                    self.places(&examples(text), Around::Nothing)
                }
                Some(token) => {
                    let front = token.checked_sub(2).filter(|_| tokens.before(token) == ",");
                    let is_run = front.is_some_and(|front| {
                        tokens.kind(front) == Some(Kind::Text)
                            && &source[tokens.content(front)] == "-m"
                    });
                    let around = if is_run { Around::Run } else { Around::Quotes };
                    self.places(text, around)
                }
                None if source[..start].ends_with('}') => self.places(text, Around::Brace),
                None => self.places(text, Around::Nothing),
            };
            found.extend(places.into_iter().map(|at| start + at));
        }
        found.iter().map(|at| Spot::new(path, *at)).collect()
    }

    /// The places in the text of some settings, like `"shop/cart.py" = ["E501"]`. A comment is known by its sign.
    pub fn in_settings(&self, text: &str) -> BTreeSet<usize> {
        let is_said = |at: &usize| {
            let line = text[..*at].rsplit('\n').next().unwrap_or_default();
            !line.trim_start().starts_with(['#', ';']) && !line.contains(" #")
        };
        let places = self.all.iter().flat_map(|own| {
            let places = own.word.places(text);
            places.filter(move |at| own.is_file(text, *at) || self.is_module(own, text, *at, false))
        });
        places.filter(is_said).collect()
    }

    /// The same in one text.
    fn places(&self, text: &str, around: Around) -> Vec<usize> {
        let mut found = Vec::new();
        let is_whole = around != Around::Nothing && around != Around::Brace && is_dotted(text);
        for own in &self.all {
            let is_named = |at: &usize| {
                // In `WARNING:shop.cart` a path begins behind the sign.
                let is_path = is_whole && !text[..*at].contains(':');
                own.is_file(text, *at)
                    || is_whole && around == Around::Run && own.is_called(&[text], false)
                    || !is_path && self.is_module(own, text, *at, around == Around::Brace)
            };
            found.extend(own.word.places(text).filter(is_named));
        }
        if text.contains("import") {
            found.extend(self.in_program(text));
        }
        found
    }

    /// Is this name the end of `shop.cart` in a sentence or a command? Behind a brace nobody knows what comes first, as
    /// in `f"{shop}.cart"`.
    fn is_module(&self, own: &Own<'q>, text: &str, at: usize, is_behind_brace: bool) -> bool {
        let begin = text.ceil_char_boundary(at.saturating_sub(MOST));
        let front = text[begin..at].rsplit(|c| !(in_name(c) || c == '.'));
        let front = front.into_iter().next().unwrap_or_default();
        let before = &text[..at - front.len()];
        let is_open = is_behind_brace && before.is_empty() && front.starts_with('.');
        let names = |front: &str| {
            let mut names: Vec<_> = front.split('.').collect();
            names.pop();
            names.push(own.name());
            own.is_called(&names, is_open).then_some(names.len())
        };
        let whole = names(&front[usize::from(is_open)..]);
        // In `\nshop.cart` and `-mshop.cart` the first letter belongs to the sign.
        let is_sign = before.ends_with('\\') || before.ends_with('-') && front.starts_with('m');
        let rest = front.char_indices().nth(1).filter(|_| is_sign);
        let rest = || names(&front[rest?.0..]);
        match whole.or_else(rest) {
            None => return false,
            Some(1) => {}
            Some(_) => return true,
        }
        let behind = &text[at + own.name().len()..];
        let next = |sign: char| {
            let next = name_at(behind.strip_prefix(sign)?, 0);
            (!next.is_empty()).then_some(next)
        };
        if let Some(next) = next('.') {
            return self.has(own, next);
        }
        // Without one it is a word like all others, but not in `uvicorn cart:app` and `python -m cart`.
        let command = before.trim_end();
        let is_run = command.len() < before.len() && command.ends_with("-m");
        is_open || is_run || next(':').is_some_and(|next| self.has(own, next))
    }

    /// The places in the imports of a program between quotes.
    fn in_program(&self, text: &str) -> Vec<usize> {
        let code = Tokens::of_imports(&Arc::new(SourceText::new(unescaped(text))));
        let mut found = Vec::new();
        for import in code.imports().iter().filter(|one| is_import(&code, one)) {
            let shown = |all: &[usize]| all.iter().map(|at| code.text(*at)).collect::<Vec<_>>();
            let module = shown(&import.module);
            let taken = import.names.iter().map(|(parts, _)| parts[0]);
            let taken = shown(&taken.collect::<Vec<_>>());
            let is_open = import.dots > 0;
            for own in &self.all {
                // Nobody knows where the dots lead.
                let can_be = |names: &[&str], next: &[&str]| {
                    let has = || next.iter().any(|next| self.has(own, next));
                    !is_open || names.len() > 1 || next.is_empty() || has()
                };
                let mut add = |names: &[&str], token: usize, next: &[&str]| {
                    if own.is_called(names, is_open) && can_be(names, next) {
                        found.push(code.range(token).start);
                    }
                };
                for (at, token) in import.module.iter().enumerate() {
                    let next = module.get(at + 1).map_or(&taken[..], std::slice::from_ref);
                    add(&module[..=at], *token, next);
                }
                for (parts, _) in &import.names {
                    let names = shown(parts);
                    if import.is_from() {
                        add(&[&module[..], &names[..1]].concat(), parts[0], &[]);
                        continue;
                    }
                    for (at, token) in parts.iter().enumerate() {
                        let next = names.get(at + 1).map_or(&[][..], std::slice::from_ref);
                        add(&names[..=at], *token, next);
                    }
                }
            }
        }
        found
    }

    /// Does the module have something with this name, as far as its text tells it?
    fn has(&self, own: &Own<'q>, name: &str) -> bool {
        let key = (own.module, name.to_owned());
        if let Some(known) = self.known.borrow().get(&key) {
            return *known;
        }
        let folders = &self.files.folders;
        // Nobody can read a file that is gone, and nobody here knows what a star brings along.
        let is_in = |file: &ProjectPath| {
            let tokens = self.files.tokens(file);
            tokens.map_or(true, |tokens| {
                let mut imports = tokens.imports().iter();
                let is_any = knows(&tokens, "__getattr__") || imports.any(|import| import.star);
                is_any || knows(&tokens, name)
            })
        };
        let has = is_usual(name)
            || folders.at(own.module, name).is_some()
            || folders.files_of(own.module).iter().any(is_in);
        self.known.borrow_mut().insert(key, has);
        has
    }
}

/// What stands around a text or a piece of one.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Around {
    /// It is a whole text.
    Quotes,
    /// The same, and `"-m"` stands in front of it in a list of arguments.
    Run,
    /// It is what follows a brace in a template.
    Brace,
    Nothing,
}

impl Own<'_> {
    fn name(&self) -> &str {
        self.names[self.names.len() - 1]
    }

    /// Can an import have these names for it? Unless something stands in front of them that nobody knows, they have to begin
    /// with the first package.
    fn is_called(&self, names: &[&str], is_open: bool) -> bool {
        self.names.ends_with(names) && (is_open || names.len() >= self.count)
    }

    /// Is this name the end of the path of the file, as in `shop/cart.py` and `cart.py`?
    fn is_file(&self, text: &str, at: usize) -> bool {
        const SIGNS: [char; 2] = ['/', '\\'];
        let behind = &text[at + self.name().len()..];
        let ending = if self.is_package {
            let inside = behind.trim_start_matches(SIGNS);
            let inside = Some(inside).filter(|inside| inside.len() < behind.len());
            inside.and_then(|inside| inside.strip_prefix("__init__."))
        } else {
            behind.strip_prefix('.')
        };
        let mut rest = &text[..at];
        // `my-cart.py` is another one.
        if !ending.is_some_and(|ending| matches!(name_at(ending, 0), "py" | "pyi"))
            || rest.ends_with(['-', '.', '*'])
        {
            return false;
        }
        let mut folders = self.names.iter().rev().skip(1);
        while let Some(front) = rest.strip_suffix(SIGNS) {
            let front = front.trim_end_matches('\\');
            let folder = front.rsplit(|c| !(in_name(c) || matches!(c, '-' | '.')));
            let folder = folder.into_iter().next().unwrap_or_default();
            rest = &front[..front.len() - folder.len()];
            // What is in front of `{here}/cart.py`, `../cart.py` or `$HERE/cart.py` nobody knows.
            if matches!(folder, "" | "." | "..") || rest.ends_with(['%', '$']) {
                break;
            }
            match folders.next() {
                Some(own) if *own == folder => {}
                Some(_) => return false,
                None => break,
            }
        }
        true
    }
}

/// Is a text the whole statement? Then it only describes something.
fn is_alone(tokens: &Tokens, token: usize) -> bool {
    let mut all = tokens.around(token);
    all.all(|at| tokens.kind(at) == Some(Kind::Text))
}

/// Only the examples of such a text, which are run as tests, with every letter at its place.
fn examples(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        let code = line.trim_start();
        let code = [">>> ", "... "]
            .iter()
            .find_map(|sign| code.strip_prefix(sign));
        let code = code.unwrap_or(&line[line.trim_end_matches('\n').len()..]);
        out.extend(std::iter::repeat_n(' ', line.len() - code.len()));
        out.push_str(code);
    }
    out
}

/// A program between quotes as Python reads it, with every letter at its place: `\n` ends a line.
fn unescaped(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut letters = text.chars();
    while let Some(letter) = letters.next() {
        if letter != '\\' {
            out.push(letter);
            continue;
        }
        out.push(' ');
        match letters.next() {
            Some('n' | 'r') => out.push('\n'),
            Some(sign @ ('"' | '\'')) => out.push(sign),
            Some(other) => out.extend(std::iter::repeat_n(' ', other.len_utf8())),
            None => {}
        }
    }
    out
}

/// Is this a whole statement? A sentence can begin with "import" as well.
fn is_import(code: &Tokens, import: &Import) -> bool {
    matches!(code.before(import.all.start), "" | ":")
        && matches!(code.text(import.all.end), "" | ")" | ",")
}
