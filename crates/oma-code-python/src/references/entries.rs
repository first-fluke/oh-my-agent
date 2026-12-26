//! What the settings of a package name by its whole path. `shop = "shop.cart:total"` under `[project.scripts]` starts a
//! program there, and no file with Python has to mention it.

use std::ops::Range;
use std::rc::Rc;

use oma_code_core::{
    Found, Language, Open, Place, ProjectPath, Refusal, SourceText, Use, UseKind, Why, Word,
};
use toml::Spanned;
use toml::de::{DeTable, DeValue};

use super::alone::{Judge, Verdict};
use crate::environment::{Environments, ROUNDS, layout};
use crate::files::{Files, Module, PACKAGE, joined};
use crate::mentions::{Asked, Mentions, Scope};
use crate::origins::{Origin, Origins};
use crate::tokens::{Kind, Tokens, in_name};

/// A whole path in one of these files.
#[derive(Debug, PartialEq)]
struct Entry {
    at: Range<usize>,
    /// A program or a plugin starts there. Nobody knows who reads the other texts.
    is_start: bool,
}

impl Entry {
    /// Nothing when a piece of the text is no path with two names. `shop.cart:total [extra]` has one.
    fn new(text: &str, piece: Range<usize>, is_start: bool) -> Option<Self> {
        let is_around = |c: char| c.is_whitespace() || matches!(c, '"' | '\'');
        let path = text[piece.clone()].trim_start_matches(is_around);
        let begin = piece.end - path.len();
        let path = path.split('[').next()?.trim_end_matches(is_around);
        let entry = Self {
            at: begin..begin + path.len(),
            is_start,
        };
        let names = entry.names(text);
        let is_name = |(_, name): &(usize, &str)| !name.is_empty() && name.chars().all(in_name);
        (names.len() > 1 && names.iter().all(is_name)).then_some(entry)
    }

    /// Its names, and where they stand.
    fn names<'t>(&self, text: &'t str) -> Vec<(usize, &'t str)> {
        let mut end = self.at.start;
        let names = text[self.at.clone()].split(['.', ':']).map(|part| {
            let name = part.trim_start();
            let begin = end + part.len() - name.len();
            end += part.len() + 1;
            (begin, name.trim_end())
        });
        names.collect()
    }

    /// How many names the module has with which it starts. Behind it stands what is called.
    fn module(&self, text: &str) -> Option<usize> {
        let path = text[self.at.clone()].split_once(':');
        path.map(|(module, _)| module.split('.').count())
    }
}

/// The uses in the files that say how packages are built, and what is open there.
pub fn uses(
    files: &Files,
    asked: &Asked,
    mentions: &Mentions,
    environments: &Environments,
) -> Result<(Vec<Use>, Vec<Open>), Refusal> {
    let (mut uses, mut open) = (Vec::new(), Vec::new());
    let can_be = match &asked.scope {
        Scope::Module => true,
        Scope::Member(owner) => !owner.is_dictionary,
        Scope::Parameter | Scope::Local => false,
    };
    if !can_be {
        return Ok((uses, open));
    }
    let words = mentions.names.iter();
    let words: Vec<_> = words
        .map(|name| Word::new(name, Language::Python))
        .collect();
    let look = |path: &ProjectPath, text: &SourceText| {
        let text = text.as_str();
        let has_name = words.iter().any(|word| word.is_in(text));
        let entries = has_name.then(|| entries(path, text));
        entries.filter(|entries| !entries.is_empty())
    };
    let mut all = files.all()?;
    all.retain(|path| PACKAGE.contains(&path.name()));
    let found = match files.context.scan_files(all, look, |_| true)? {
        Found::Complete(found) => found.into_items(),
        Found::Incomplete(some) => {
            open.extend_from_slice(some.open());
            some.into_items()
        }
    };
    let (paths, entries): (Vec<_>, Vec<_>) = found.into_iter().unzip();
    let (step, _) = ROUNDS[0];
    for alike in environments.alike(files, &paths, &ProjectPath::root(), step)? {
        let origins = Origins::new(files, Rc::clone(&alike.around));
        let judge = Judge::new(asked, &mentions.modules, &origins);
        for number in alike.numbers {
            let path = &paths[number];
            let source = files.context.read(path)?;
            let text = source.as_str();
            let own = layout(files, &path.folder());
            for entry in &entries[number] {
                let (names, module) = (entry.names(text), entry.module(text));
                let parts: Vec<_> = names.iter().map(|(_, name)| *name).collect();
                for (count, (offset, name)) in names.iter().enumerate() {
                    // A path begins with a module, and nobody asks for one.
                    let is_module =
                        count == 0 || entry.is_start && module.is_none_or(|module| count < module);
                    if is_module || !mentions.names.contains(*name) {
                        continue;
                    }
                    let verdict = match module.filter(|_| entry.is_start) {
                        Some(module) => {
                            // A package starts with its own modules.
                            let mut there = own.iter().filter(|folder| {
                                let kind = files.folders.module(folder, &parts[..module]);
                                kind > Some(Module::Folder)
                            });
                            let there = there.next().map(|folder| joined(folder, &parts[..module]));
                            let ways = |parts: &[&str]| match &there {
                                Some(there) => {
                                    let there = Origin::Module(there.clone());
                                    Some(vec![origins.further(there, parts, module)])
                                }
                                None => origins.in_path(path, parts),
                            };
                            judge.on_path(&parts, count, ways).unwrap_or(Verdict::Text)
                        }
                        None => judge.in_settings(path, &parts, count),
                    };
                    let at = source.position(*offset);
                    let path = path.clone();
                    match verdict {
                        Verdict::Use => uses.push(Use {
                            place: Place { path, at },
                            kind: UseKind::Text,
                        }),
                        Verdict::Other => {}
                        Verdict::Text | Verdict::Unclear => {
                            let message = "the name is given as text".to_owned();
                            open.push(Open::at(path, at, Why::Text, message));
                        }
                    }
                }
            }
        }
    }
    Ok((uses, open))
}

/// All whole paths in a file.
fn entries(path: &ProjectPath, text: &str) -> Vec<Entry> {
    let mut all = Vec::new();
    match path.name() {
        "pyproject.toml" => {
            // What stands behind a mistake counts as well.
            let (table, _) = DeTable::parse_recoverable(text);
            let table = Spanned::new(table.span(), DeValue::Table(table.into_inner()));
            in_table(text, &[], &table, &mut all);
        }
        "setup.cfg" => in_sections(text, &mut all),
        _ => in_texts(&Tokens::of(text), &mut all),
    }
    all
}

/// Those in a value of `pyproject.toml` that stands under these keys.
fn in_table(text: &str, above: &[&str], value: &Spanned<DeValue>, all: &mut Vec<Entry>) {
    let is_start = matches!(
        above,
        ["project", "scripts" | "gui-scripts", _]
            | ["project", "entry-points", _, _, ..]
            | ["tool", "poetry", "scripts", _]
            | ["tool", "poetry", "scripts", _, "callable" | "reference"]
            | ["tool", "poetry", "plugins", _, _, ..]
    );
    // `{ reference = "bin/shop.sh", type = "file" }`
    let is_file = |table: &DeTable| {
        let kind = table.get("type");
        matches!(above, ["tool", "poetry", "scripts", _])
            && kind.is_some_and(|kind| kind.get_ref().as_str() == Some("file"))
    };
    match value.get_ref() {
        DeValue::String(_) => all.extend(Entry::new(text, value.span(), is_start)),
        DeValue::Array(values) => {
            for value in values.iter() {
                in_table(text, above, value, all);
            }
        }
        DeValue::Table(table) if !is_file(table) => {
            for (key, value) in table {
                all.extend(Entry::new(text, key.span(), false));
                in_table(text, &[above, &[key.get_ref()]].concat(), value, all);
            }
        }
        _ => {}
    }
}

/// Those in `setup.cfg`. Under `[options.entry_points]`, and with pbr under `[entry_points]`, each line is one: `shop =
/// shop.cart:total`.
fn in_sections(text: &str, all: &mut Vec<Entry>) {
    let (mut is_start, mut end) = (false, 0);
    for line in text.split_inclusive('\n') {
        let begin = end;
        end += line.len();
        if let Some(name) = line.strip_prefix('[') {
            let name = name.split(']').next();
            is_start = matches!(name, Some("options.entry_points" | "entry_points"));
            continue;
        }
        let code = line.split(" #").next().unwrap_or_default();
        if code.trim_start().starts_with(['#', ';']) {
            continue;
        }
        let from = code.rfind('=').map_or(0, |at| at + 1);
        let mut at = begin + from;
        for piece in code[from..].split(',') {
            // `version = attr: shop.__version__`, but also `shop = shop.cart: total`.
            let path = piece.rsplit_once(": ").filter(|_| !is_start);
            let path = path.map_or(piece, |(_, path)| path).trim_start();
            let path = path.strip_prefix("attr:").unwrap_or(path);
            at += piece.len();
            all.extend(Entry::new(text, at - path.len()..at, is_start));
            at += 1;
        }
    }
}

/// Those in `setup.py` that start something, like `"shop = shop.cart:total"`. The other texts there count like those of
/// every file.
fn in_texts(tokens: &Tokens, all: &mut Vec<Entry>) {
    let source = tokens.source().as_str();
    for token in (0..tokens.len()).filter(|token| tokens.kind(*token) == Some(Kind::Text)) {
        let content = tokens.content(token);
        for (at, _) in source[content.clone()].match_indices('=') {
            let begin = content.start + at + 1;
            let behind = &source[begin..content.end];
            let is_end = |c: char| !in_name(c) && !matches!(c, '.' | ':' | ' ' | '\t');
            let end = begin + behind.find(is_end).unwrap_or(behind.len());
            all.extend(Entry::new(source, begin..end, true));
        }
    }
}
