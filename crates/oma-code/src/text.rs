//! A reply as a language model reads it. The first line says whether it is complete and how much there is,
//! because hosts cut off the end of a long text. What is certain comes next, and at the end what nobody could decide:
//! whoever reads that first takes all of it for a guess and searches again.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::iter::zip;

use oma_code_core::question::{Files, Question, Search, Symbols};
use oma_code_core::{
    About, Body, Declaration, Diagnostic, Elsewhere, Flag, Location, Match, Open, Position,
    Problem, ProjectPath, Reply, Severity, Shown, Status, Symbol, Use, UseKind, Why,
};
use serde::Serialize;
use serde_json::Value;

use crate::answer::Results;

/// A reply has at most so many bytes. Hosts cut off more than about this, and do not say what is missing.
const MOST: usize = 32_000;

/// So much of it is kept for places that could not be decided.
const MOST_OPEN: usize = 12_000;

/// So many of these come with their line, which often is enough to decide them. Of more there is one line for each file.
const FEW_OPEN: usize = 20;

/// So many lines of a file stand in one item, so that a part of them can fit.
const FEW_LINES: usize = 100;

/// So many files that nobody could look at are named in the first line.
const FEW_FILES: usize = 3;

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
    /// Stands above all files that have it.
    title: String,
    /// Stands above everything that is in it.
    file: Cow<'a, str>,
    text: String,
}

/// One and several of them.
type Noun = (&'static str, &'static str);

/// Without the question a reply says a little less about what else to ask.
pub fn text(question: Option<&Question>, reply: &Reply<Results>) -> String {
    match reply {
        Reply::Complete { result, about } => show(question, result, &[], 0, about),
        Reply::Incomplete {
            partial,
            open,
            omitted,
            about,
        } => show(question, partial, open, *omitted, about),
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
    about: &About,
) -> String {
    let (noun, items) = items(question, results);
    let limit = question.and_then(limit).unwrap_or(usize::MAX);
    // The text about other files says for which of them there was no time.
    let (late, open): (Vec<_>, Vec<_>) = open.iter().partition(|one| one.item.why == Why::Late);
    let (without, others) = apart(&open);
    let (open_items, sizes) = open_places(&others[..others.len().min(limit)]);
    let mut kept = String::new();
    fill(&mut kept, &open_items, MOST_OPEN);
    let elsewhere = about.elsewhere.as_ref();
    let broken = elsewhere.and_then(|elsewhere| elsewhere.text.as_deref());
    let room = (MOST - kept.len()).saturating_sub(broken.map_or(0, str::len));
    let mut page = String::new();
    let mut shown = fill(&mut page, &items, room);
    let mut without_lines = false;
    if shown < items.len()
        && let Results::Uses(uses) = results
    {
        // To change something everywhere the places are enough.
        page.clear();
        without_lines = true;
        shown = fill_places(&mut page, uses, room);
    }
    if let Some(text) = broken {
        page.push_str(&format!("\n{text}\n"));
    }
    let fitting = fill(&mut page, &open_items, MOST);
    let shown_open: usize = sizes[..fitting].iter().sum();
    if shown_open < others.len() {
        let more = others.len() - shown_open;
        let how = if fitting < open_items.len() {
            format!(", and that is too much text.{}", less(results))
        } else {
            " that a larger `limit` shows".to_owned()
        };
        page.push_str(&format!("\n… and {more} more{how}\n"));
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
        first.push_str(&by_kind(uses));
    }
    if omitted > 0 {
        first.push_str(&format!(", and {omitted} more that a larger `limit` shows"));
    }
    if let (Results::Diagnostics(found), Some(elsewhere)) = (results, elsewhere) {
        let is_known = open.is_empty();
        first.push_str(&in_others(
            question,
            found,
            elsewhere,
            !late.is_empty(),
            is_known,
        ));
    }
    for (number, message) in without.iter().enumerate() {
        let and = if number == 0 { "but" } else { "and" };
        first.push_str(&format!(", {and} {}", message.trim_end_matches('.')));
    }
    first.push('.');
    if items.is_empty() {
        first.push_str(question.map_or("", beyond));
    }
    if shown < items.len() {
        let here = match shown {
            0 => "None of them is".to_owned(),
            1 => "Only the first is".to_owned(),
            _ => format!("Only the first {shown} are"),
        };
        first.push_str(&format!(
            " {here} here, because all are too much text.{}",
            less(results)
        ));
    }
    let cut = match results {
        Results::Bodies(bodies) => bodies[..shown]
            .iter()
            .find(|body| body.text.len() > MOST_BODY),
        _ => None,
    };
    if let Some(body) = cut {
        first.push_str(&format!(
            " The text of `{}` is too long and stops in the middle, the file has the rest.",
            body.symbol.name
        ));
    }
    if without_lines {
        first.push_str(" These are the places without their lines, because there are so many.");
    }
    if let Some(note) = &about.note {
        first.push_str(&format!(" {note}."));
    }
    let is_all = omitted == 0
        && shown == items.len()
        && shown_open == others.len()
        && cut.is_none()
        && late.is_empty();
    let undecided = "could not be decided and can belong to the answer";
    let some = how_many(others.iter().copied());
    first.push_str(&match (others.len(), items.is_empty()) {
        (0, _) => String::new(),
        (1, true) => format!(" {some} {undecided}. Look at it:"),
        (_, true) => format!(" {some} {undecided}. Look at them:"),
        (_, false) if !is_all => format!(" {some} {undecided}, too: see the end."),
        _ => {
            let what = if without.is_empty() {
                "What"
            } else {
                "What else"
            };
            format!(" {what} could not be decided is at the end and can belong to the answer, too.")
        }
    });
    let how = if !is_all || items.is_empty() && !open.is_empty() {
        "INCOMPLETE".to_owned()
    } else if open.is_empty() {
        "Complete".to_owned()
    } else {
        if about.excluded.is_empty() {
            first.push_str(" Nothing else is missing.");
        }
        format!("Complete except for {}", how_many(open))
    };
    let excluded = if about.excluded.is_empty() {
        String::new()
    } else {
        left_out(&about.excluded)
    };
    format!("{how}: {first}\n{excluded}{page}")
}

/// What the first line says about the files that use something of those in the question. What is wrong there stands below.
/// `is_known`: somebody can say which files these are.
fn in_others(
    question: Option<&Question>,
    found: &[Problem],
    elsewhere: &Elsewhere,
    is_late: bool,
    is_known: bool,
) -> String {
    let is_compared =
        matches!(question, Some(Question::Diagnostics(asked)) if !asked.baseline.is_empty());
    let (what, error) = match is_compared {
        true => ("what has changed", ("new error", "new errors")),
        false => ("something of these", ("error", "errors")),
    };
    let (broken, own): (Vec<_>, Vec<_>) = found.iter().partition(|one| one.elsewhere);
    let files: BTreeSet<_> = broken.iter().map(|one| &one.found.path).collect();
    let mut said = String::new();
    if !broken.is_empty() {
        let and = if own.is_empty() { "but" } else { "and" };
        let use_ = ("other file that uses", "other files that use");
        let (errors, files) = (count(broken.len(), error), count(files.len(), use_));
        said = format!(", {and} {errors} in {files} {what}");
    }
    said + &match elsewhere.files {
        _ if is_late => format!(". Not all files that use {what} were looked at: see the end"),
        _ if !broken.is_empty() => String::new(),
        _ if !is_known => String::new(),
        0 if is_compared => ". Nothing has changed for other files".to_owned(),
        0 => format!(". No other file uses {what}"),
        1 => format!(". The other file that uses {what} is fine"),
        files => format!(". The {files} other files that use {what} are fine"),
    }
}
/// How many of these uses do what: ` (2 reads, 1 call)`.
fn by_kind(uses: &[Shown<Use>]) -> String {
    let mut numbers = BTreeMap::new();
    for found in uses {
        *numbers.entry(found.item.kind).or_insert(0) += 1;
    }
    let numbers = numbers.into_iter();
    let numbers: Vec<_> = numbers.map(|(kind, of)| count(of, noun(kind))).collect();
    if numbers.is_empty() {
        String::new()
    } else {
        format!(" ({})", numbers.join(", "))
    }
}

/// What one and several uses of a kind are called.
fn noun(kind: UseKind) -> Noun {
    match kind {
        UseKind::Read => ("read", "reads"),
        UseKind::Write => ("write", "writes"),
        UseKind::Call => ("call", "calls"),
        UseKind::Type => ("type", "types"),
        UseKind::Label => ("named argument", "named arguments"),
        UseKind::Parameter => ("parameter", "parameters"),
        UseKind::Declaration => DECLARATIONS,
        UseKind::Import => ("import", "imports"),
        UseKind::Text => ("text", "texts"),
        UseKind::Mock => ("mock", "mocks"),
        UseKind::Use => ("other", "others"),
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

/// What to do when all is too much.
fn less(results: &Results) -> &'static str {
    match results {
        Results::Matches(_) | Results::Files(_) => " Ask for less with `paths` or `globs`.",
        Results::Diagnostics(_) => " Ask for less with `paths`.",
        Results::Symbols(_) => " Ask for less with `path`.",
        Results::Bodies(_) => " Ask for the others in another call.",
        Results::Uses(_) => " In a shell `oma-code references` with `--json` has all.",
        _ => "",
    }
}

/// So many results the question wants at most.
fn limit(question: &Question) -> Option<usize> {
    match question {
        Question::Search(asked) => asked.limit,
        Question::Files(asked) => asked.limit,
        Question::Symbols(asked) => asked.limit,
        Question::References(asked) => asked.limit,
        Question::Diagnostics(asked) => asked.limit,
        Question::Body(_)
        | Question::Definition(_)
        | Question::Definitions(_)
        | Question::Status(_) => None,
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
    let mut above = None;
    for (number, item) in items.iter().enumerate() {
        let end = page.len();
        let Item { title, file, .. } = item;
        let last = above.replace((title, file));
        if last != Some((title, file)) {
            page.push('\n');
            let is_known = last.is_some_and(|(last, _)| last == title);
            for line in [if is_known { "" } else { title }, file] {
                if !line.is_empty() {
                    page.push_str(line);
                    page.push('\n');
                }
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

/// The same for places alone, all of a file in one line: `src/a.ts: read 5:44, 8:31; import 1:10`.
fn fill_places(page: &mut String, uses: &[Shown<Use>], most: usize) -> usize {
    let mut number = 0;
    for file in uses.chunk_by(|one, next| one.item.place.path == next.item.place.path) {
        let mut file: Vec<_> = file.iter().map(|found| &found.item).collect();
        file.sort_by_key(|one| one.kind);
        let mut last = None;
        for Use { place, kind } in file {
            let (end, (word, _)) = (page.len(), noun(*kind));
            page.push_str(&match last.replace(kind) {
                None => format!("\n{}: {word} {}", place.path, place.at),
                Some(last) if last == kind => format!(", {}", place.at),
                Some(_) => format!("; {word} {}", place.at),
            });
            if page.len() > most {
                page.truncate(end);
                return number;
            }
            number += 1;
        }
    }
    page.push('\n');
    number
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
        Results::Bodies(bodies) => {
            let mut items: Vec<_> = bodies.iter().map(body).collect();
            for item in items.iter_mut().skip(1) {
                item.text.insert(0, '\n');
            }
            (DECLARATIONS, items)
        }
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
            let own = found.iter().filter(|one| !one.elsewhere);
            (noun, own.map(|one| diagnostic(&one.found)).collect())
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
            ..Item::default()
        });
    }
    items
}

/// `12:7 read: return total;`
fn use_of(found: &Shown<Use>) -> Item<'_> {
    let Use { place, kind } = &found.item;
    let (at, (word, _)) = (place.at, noun(*kind));
    let line = found.text.as_deref();
    let line = line.map(|line| format!(": {}", around(line, at.column())));
    Item {
        file: place.path.as_str().into(),
        text: format!("{at} {word}{}", line.unwrap_or_default()),
        ..Item::default()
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
        ..Item::default()
    }
}

/// A message about a whole file often names it, and says all.
fn says_all(open: &Open) -> bool {
    open.at.is_none() && open.message.contains(open.path.as_str())
}

/// `3 places and 1 file`. What has no line is about a whole file, unless that only lacks a name.
fn how_many<'a>(open: impl IntoIterator<Item = &'a Shown<Open>>) -> String {
    let is_place = |one: &&Shown<Open>| one.item.at.is_some() || one.item.why == Why::NoName;
    let (places, files): (Vec<_>, Vec<_>) = open.into_iter().partition(is_place);
    let some = [
        (places.len(), ("place", "places")),
        (files.len(), ("file", "files")),
    ];
    let some = some.into_iter().filter(|(number, _)| *number > 0);
    let some: Vec<_> = some.map(|(number, noun)| count(number, noun)).collect();
    some.join(" and ")
}

/// What the first line says about files that nobody could look at, and the places that are left for the end.
fn apart<'a>(open: &[&'a Shown<Open>]) -> (Vec<&'a str>, Vec<&'a Shown<Open>>) {
    let is_short = |open: &Open| says_all(open) && !open.message.contains('\n');
    let (files, others): (Vec<_>, Vec<_>) =
        open.iter().copied().partition(|one| is_short(&one.item));
    if files.len() > FEW_FILES {
        return (Vec::new(), open.to_vec());
    }
    let messages = files.iter().map(|one| one.item.message.as_str());
    (messages.collect(), others)
}

/// What could not be decided, and how many places there are in each item. The reason is often the same for many files, so it
/// stands once above all of them. Few places come with their line, like uses, and of more there is one line for each file,
/// or some when it has very many.
fn open_places<'a>(open: &[&'a Shown<Open>]) -> (Vec<Item<'a>>, Vec<usize>) {
    // In the order in which the reasons come.
    let mut reasons = BTreeMap::<_, (usize, Vec<_>)>::new();
    for (number, &one) in open.iter().enumerate() {
        let is_enough = says_all(&one.item);
        let reason = if is_enough { "" } else { &*one.item.message };
        let (_, places) = reasons.entry(reason).or_insert((number, Vec::new()));
        places.push(one);
    }
    let mut reasons: Vec<_> = reasons.into_iter().collect();
    reasons.sort_by_key(|(_, (first, _))| *first);
    let is_few = open.len() <= FEW_OPEN;
    let mut items = Vec::new();
    for (reason, (_, places)) in &mut reasons {
        let title = match *reason {
            "" => "Open:".to_owned(),
            _ => format!("Open, {reason}:"),
        };
        // Those about whole files come first, because a file with its places has a heading of its own.
        places.sort_by_key(|one| (one.item.at.is_some(), &one.item.path, one.item.at));
        let together = |one: &&Shown<Open>, next: &&Shown<Open>| {
            !is_few && one.item.at.is_some() && one.item.path == next.item.path
        };
        for places in places.chunk_by(together) {
            let Open {
                path, at, message, ..
            } = &places[0].item;
            let mut add = |file: &'a str, text: String, number: usize| {
                let item = Item {
                    title: title.clone(),
                    file: file.into(),
                    text,
                };
                items.push((item, number));
            };
            match at {
                None if reason.is_empty() => add("", message.clone(), 1),
                None => add("", path.to_string(), 1),
                Some(at) if is_few => {
                    add(path.as_str(), shown(*at, places[0].text.as_deref()), 1);
                }
                Some(_) => {
                    let line = |one: &Shown<Open>| one.item.at.map_or(0, Position::line);
                    let lines = places.chunk_by(|one, next| line(one) == line(next));
                    for lines in lines.collect::<Vec<_>>().chunks(FEW_LINES) {
                        let numbers = lines.iter().map(|places| line(places[0]).to_string());
                        let numbers = numbers.collect::<Vec<_>>().join(", ");
                        let number = lines.iter().map(|places| places.len()).sum();
                        add("", format!("{path}: {numbers}"), number);
                    }
                }
            }
        }
    }
    items.into_iter().unzip()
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
        ..Item::default()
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
        ..Item::default()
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
