//! A reply as a language model reads it. The first line says whether it is complete and how much there is,
//! because hosts cut off the end of a long text.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::iter::zip;

use oma_code_core::question::{Files, Question, Search, Symbols};
use oma_code_core::{
    Body, Declaration, Diagnostic, Flag, Location, Match, Open, Position, ProjectPath, Reply,
    Severity, Shown, Status, Symbol, Use, UseKind,
};
use serde::Serialize;
use serde_json::Value;

use crate::answer::Results;

/// A reply has at most so many bytes. Hosts cut off more than about this, and do not say what is missing.
const MOST: usize = 32_000;

/// Places that could not be decided come first, and get so much of it.
const MOST_OPEN: usize = 12_000;

/// So many characters of a line are shown. Some generated files have everything in one.
const LINE: usize = 300;

/// So many lines of one match are shown.
const LINES: usize = 40;

/// So many bytes of the message of a compiler are shown.
const MESSAGE: usize = 1000;

/// These say something that the kind of a declaration does not. The others are for programs.
const FLAGS: [Flag; 6] = [
    Flag::Exported,
    Flag::Default,
    Flag::Private,
    Flag::Static,
    Flag::Abstract,
    Flag::Signature,
];

/// Something that a text shows or leaves out as a whole.
#[derive(Debug, Default)]
struct Item<'a> {
    /// Stands above everything that is in it.
    file: Cow<'a, str>,
    text: String,
}

/// One and several of them.
type Noun = (&'static str, &'static str);

/// Without the question a reply says a little less about what else to ask.
pub fn text(question: Option<&Question>, reply: &Reply<Results>) -> String {
    match reply {
        Reply::Complete {
            result,
            note,
            excluded,
        } => show(question, result, &[], 0, note.as_deref(), excluded),
        Reply::Incomplete {
            partial,
            open,
            omitted,
            note,
            excluded,
        } => show(question, partial, open, *omitted, note.as_deref(), excluded),
        Reply::Refused {
            reason,
            message,
            places,
        } => {
            let mut text = format!("No answer ({}): {message}\n", word(reason));
            for place in places {
                text.push_str(&format!("{place}\n"));
            }
            text
        }
    }
}

fn show(
    question: Option<&Question>,
    results: &Results,
    open: &[Shown<Open>],
    omitted: usize,
    note: Option<&str>,
    excluded: &[ProjectPath],
) -> String {
    let (noun, items) = items(question, results);
    let mut page = String::new();
    if !open.is_empty() {
        let files = open.chunk_by(|one, next| one.item.path == next.item.path);
        let places: Vec<_> = files.flat_map(open_places).collect();
        let shown = fill(&mut page, &places, MOST_OPEN);
        if shown < open.len() {
            page.push_str(&format!("\n… and {} more\n", open.len() - shown));
        }
        if !items.is_empty() {
            page.push_str("\nFound:\n");
        }
    }
    let begin = page.len();
    let mut shown = fill(&mut page, &items, MOST);
    let mut without_lines = false;
    if shown < items.len()
        && let Results::Uses(uses) = results
    {
        // To change something everywhere the places are enough.
        page.truncate(begin);
        without_lines = true;
        shown = fill_places(&mut page, uses, MOST);
    }

    let files: BTreeSet<_> = items.iter().map(|item| &item.file).collect();
    let mut first = match results {
        Results::Status(_) => "the state of oma-code".to_owned(),
        _ => count(items.len(), noun),
    };
    if !items.is_empty() && !files.contains(&Cow::Borrowed("")) {
        first.push_str(&format!(" in {}", count(files.len(), ("file", "files"))));
    }
    if let Results::Uses(uses) = results {
        first.push_str(&in_other_ways(uses));
    }
    if omitted > 0 {
        first.push_str(&format!(", and {omitted} more that `limit` left out"));
    }
    first.push('.');
    if items.is_empty() {
        first.push_str(question.map_or("", beyond));
    }
    if shown < items.len() {
        first.push_str(&format!(
            " Only the first {shown} are here, because all are too much text.{}",
            less(results)
        ));
    }
    let cut = matches!(results, Results::Bodies(bodies) if bodies.iter().any(|body| body.text.len() > MOST_BODY));
    if cut {
        first.push_str(" The text is too long and stops in the middle, the file has the rest.");
    }
    if without_lines {
        first.push_str(" These are the places without their lines, because there are so many.");
    }
    if let Some(note) = note {
        first.push_str(&format!(" {note}."));
    }
    if !open.is_empty() {
        let (places, these) = match open.len() {
            1 => ("1 place", "it"),
            _ => (&*format!("{} places", open.len()), "them"),
        };
        first.push_str(&format!(
            " {places} could not be decided and can belong to the answer. Look at {these}:"
        ));
    }
    let complete = open.is_empty() && omitted == 0 && shown == items.len() && !cut;
    let how = if complete { "Complete" } else { "INCOMPLETE" };
    let excluded = if excluded.is_empty() {
        String::new()
    } else {
        left_out(excluded)
    };
    format!("{how}: {first}\n{excluded}{page}")
}

/// How many of these uses only name the symbol, in a text or in what a test puts in the place of its module.
fn in_other_ways(uses: &[Shown<Use>]) -> String {
    let number = |kind| uses.iter().filter(|found| found.item.kind == kind).count();
    match (number(UseKind::Text), number(UseKind::Mock)) {
        (0, 0) => String::new(),
        (texts, 0) => format!(", {texts} of them in texts"),
        (0, mocks) => format!(", {mocks} of them in mocks"),
        (texts, mocks) => format!(", {texts} of them in texts and {mocks} in mocks"),
    }
}

/// Where nobody has looked. Without this "nothing" is easily taken for "nowhere".
fn beyond(question: &Question) -> &'static str {
    match question {
        Question::Search(Search { ignored: false, .. })
        | Question::Files(Files { ignored: false, .. }) => {
            " Files that Git ignores count only with `ignored`, or when `paths` names them."
        }
        Question::Symbols(Symbols { path: None, .. }) => {
            " Only files of TypeScript, JavaScript, Python and Dart were looked at; `search` looks into every \
             text file."
        }
        _ => "",
    }
}

/// What to ask for when all is too much.
fn less(results: &Results) -> &'static str {
    match results {
        Results::Matches(_) | Results::Files(_) => " Ask for less with `paths` or `globs`.",
        Results::Diagnostics(_) => " Ask for less with `paths`.",
        Results::Symbols(_) => " Ask for less with `path`.",
        _ => "",
    }
}

fn left_out(excluded: &[ProjectPath]) -> String {
    const NAMES: usize = 20;
    let names = excluded.iter().take(NAMES).map(ProjectPath::to_string);
    let names = names.collect::<Vec<_>>().join(", ");
    let more = match excluded.len().saturating_sub(NAMES) {
        0 => String::new(),
        more => format!(" and {more} more"),
    };
    format!("The settings of the project exclude these, so nobody looked at them: {names}{more}\n")
}

/// Adds items as long as the page has at most so many bytes, and says how many these are.
fn fill(page: &mut String, items: &[Item<'_>], most: usize) -> usize {
    let mut file = None;
    for (number, item) in items.iter().enumerate() {
        let end = page.len();
        if file.replace(&item.file) != Some(&item.file) {
            page.push('\n');
            if !item.file.is_empty() {
                page.push_str(&item.file);
                page.push('\n');
            }
        }
        page.push_str(&item.text);
        page.push('\n');
        if page.len() > most {
            page.truncate(end);
            return number;
        }
    }
    items.len()
}

/// The same for places alone, all of a file in one line.
fn fill_places(page: &mut String, uses: &[Shown<Use>], most: usize) -> usize {
    let mut file = None;
    for (number, found) in uses.iter().enumerate() {
        let place = &found.item.place;
        let end = page.len();
        if file.replace(&place.path) == Some(&place.path) {
            page.push_str(&format!(", {}", place.at));
        } else {
            page.push_str(&format!("\n{place}"));
        }
        if page.len() > most {
            page.truncate(end);
            return number;
        }
    }
    page.push('\n');
    uses.len()
}

fn items<'a>(question: Option<&Question>, results: &'a Results) -> (Noun, Vec<Item<'a>>) {
    match results {
        Results::Matches(found) => (("matching line", "matching lines"), matches(found)),
        Results::Files(files) => {
            let name = |file: &ProjectPath| Item {
                text: file.to_string(),
                ..Item::default()
            };
            (("file", "files"), files.iter().map(name).collect())
        }
        Results::Symbols(symbols) => (DECLARATIONS, symbols.iter().map(symbol).collect()),
        Results::Bodies(bodies) => (DECLARATIONS, bodies.iter().map(body).collect()),
        Results::Declarations(found) => (DECLARATIONS, found.iter().map(declaration).collect()),
        Results::Lists(lists) => {
            let list = |(number, list): (usize, &Vec<Shown<Declaration>>)| {
                let places = list.iter().map(|found| {
                    let found = declaration(found);
                    format!("\n{}:{}", found.file, found.text)
                });
                let places: String = places.collect();
                let text = format!("place {}: {}{places}", number + 1, list.len());
                Item {
                    text,
                    ..Item::default()
                }
            };
            let lists = lists.iter().enumerate().map(list);
            (("place", "places"), lists.collect())
        }
        Results::Uses(uses) => (("use", "uses"), uses.iter().map(use_of).collect()),
        Results::Diagnostics(found) => {
            let least = match question {
                Some(Question::Diagnostics(asked)) => asked.severity,
                _ => None,
            };
            let noun = if least.unwrap_or(Severity::Error) == Severity::Error {
                ("error", "errors")
            } else {
                ("message", "messages")
            };
            (noun, found.iter().map(diagnostic).collect())
        }
        Results::Status(status) => (("line", "lines"), about(status)),
    }
}

const DECLARATIONS: Noun = ("declaration", "declarations");

fn count(number: usize, (one, several): Noun) -> String {
    match number {
        0 => format!("no {several}"),
        1 => format!("1 {one}"),
        _ => format!("{number} {several}"),
    }
}

/// Each with the lines around it, as far as the question asked for them. A line that belongs to two matches
/// is shown once.
fn matches(found: &[Match]) -> Vec<Item<'_>> {
    let mut items = Vec::new();
    // The file and the line of it that was shown last.
    let mut last = (None, 0);
    for (number, hit) in found.iter().enumerate() {
        let path = &hit.place.path;
        if last.0 != Some(path) {
            last = (Some(path), 0);
        }
        let first = hit.place.at.line();
        let mut lines = Vec::new();
        let from = first.saturating_sub(hit.before.len() as u32);
        for (line, text) in zip(from.., &hit.before).filter(|(line, _)| *line > last.1) {
            lines.push(format!("{line}- {}", around(text, 1)));
        }
        let own = hit.text.split('\n').count();
        for (line, text) in zip(first.., hit.text.split('\n').take(LINES)) {
            lines.push(if line == first {
                shown(hit.place.at, Some(text))
            } else {
                format!("{line}: {}", around(text, 1))
            });
        }
        if own > LINES {
            lines.push(format!("… and {} more lines", own - LINES));
        }
        last.1 = first + own as u32 - 1;
        let next = found
            .get(number + 1)
            .filter(|next| next.place.path == *path);
        let end = next.map_or(u32::MAX, |next| next.place.at.line());
        for (line, text) in zip(last.1 + 1.., &hit.after).take_while(|(line, _)| *line < end) {
            lines.push(format!("{line}- {}", around(text, 1)));
            last.1 = line;
        }
        items.push(Item {
            file: path.as_str().into(),
            text: lines.join("\n"),
        });
    }
    items
}

fn use_of(found: &Shown<Use>) -> Item<'_> {
    Item {
        file: found.item.place.path.as_str().into(),
        text: shown(found.item.place.at, found.text.as_deref()),
    }
}

fn declaration(found: &Shown<Declaration>) -> Item<'_> {
    let file = match &found.item.path {
        Location::Project(path) => path.as_str().into(),
        outside @ Location::Outside(_) => word(outside).into(),
    };
    Item {
        file,
        text: shown(found.item.at, found.text.as_deref()),
    }
}

/// What is open in one file. The reason often says where to look, and stands once above all places that have it.
fn open_places(open: &[Shown<Open>]) -> Vec<Item<'_>> {
    let mut first = BTreeMap::new();
    for (number, open) in open.iter().enumerate() {
        first.entry(&open.item.message).or_insert(number);
    }
    let mut open: Vec<_> = open.iter().enumerate().collect();
    open.sort_by_key(|(_, open)| first[&open.item.message]);
    let items = open.into_iter().map(|(number, open)| {
        let Open { path, message, .. } = &open.item;
        let mut item = Item {
            file: path.as_str().into(),
            text: message.clone(),
        };
        if let Some(at) = open.item.at {
            item.text = shown(at, open.text.as_deref());
            if first.len() == 1 {
                item.file = format!("{path}, {message}:").into();
            } else if first[message] == number {
                item.text.insert_str(0, &format!("{message}:\n"));
            }
        }
        item
    });
    items.collect()
}

fn symbol(symbol: &Symbol) -> Item<'_> {
    let lines = if symbol.start_line == symbol.end_line {
        symbol.start_line.to_string()
    } else {
        format!("{}-{}", symbol.start_line, symbol.end_line)
    };
    let flags = FLAGS.iter().filter(|flag| symbol.flags.contains(flag));
    let words: String = flags.map(|flag| word(flag) + " ").collect();
    Item {
        file: symbol.place.path.as_str().into(),
        text: format!("{lines}: {words}{} {}", word(&symbol.kind), symbol.name),
    }
}

/// In bytes.
const MOST_BODY: usize = MOST - 2000;

fn body(body: &Body) -> Item<'_> {
    let mut item = symbol(&body.symbol);
    item.text.push('\n');
    item.text.push_str(beginning(&body.text, MOST_BODY));
    item
}

fn diagnostic(found: &Diagnostic) -> Item<'_> {
    let code = found.code.as_deref().map(|code| format!(" {code}"));
    let message = beginning(&found.message, MESSAGE).trim_end();
    let more = if found.message.len() > MESSAGE {
        " …"
    } else {
        ""
    };
    Item {
        file: found.path.as_str().into(),
        text: format!(
            "{}: {}{}: {message}{more}",
            found.span.from,
            word(&found.severity),
            code.unwrap_or_default()
        ),
    }
}

fn about(status: &Status) -> Vec<Item<'_>> {
    let mut lines = vec![
        format!("oma-code {}", status.version),
        format!("project: {}", status.project.display()),
    ];
    for engine in &status.engines {
        let version = engine
            .version
            .as_deref()
            .map(|version| format!(" {version}"));
        let state = if engine.ready { "ready" } else { "not ready" };
        let why = engine.message.as_deref().map(|why| format!(": {why}"));
        lines.push(format!(
            "{}: {}{} is {state}{}",
            engine.language,
            engine.engine,
            version.unwrap_or_default(),
            why.unwrap_or_default()
        ));
    }
    let memory = status.memory;
    lines.push(format!(
        "memory: all questions together use {} of {} MB",
        memory.used_mb, memory.total_mb
    ));
    let line = |text| Item {
        text,
        ..Item::default()
    };
    lines.into_iter().map(line).collect()
}

/// `12:7: const total = 1;`
fn shown(at: Position, line: Option<&str>) -> String {
    match line {
        Some(line) => format!("{at}: {}", around(line, at.column())),
        None => at.to_string(),
    }
}

/// The part of a long line around a column.
fn around(line: &str, column: u32) -> Cow<'_, str> {
    let count = line.chars().count();
    if count <= LINE {
        return line.into();
    }
    let from = (column as usize).saturating_sub(LINE / 3).min(count - LINE);
    let part: String = line.chars().skip(from).take(LINE).collect();
    let before = if from > 0 { "… " } else { "" };
    let after = if from + LINE < count { " …" } else { "" };
    format!("{before}{part}{after}").into()
}

/// At most so many bytes from the beginning, whole lines if possible.
fn beginning(text: &str, most: usize) -> &str {
    if text.len() <= most {
        return text;
    }
    let part = &text[..text.floor_char_boundary(most)];
    part.rfind('\n').map_or(part, |end| &part[..end])
}

/// What it is called in JSON, so that both forms have the same words.
fn word(value: &impl Serialize) -> String {
    match serde_json::to_value(value) {
        Ok(Value::String(word)) => word,
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests;
