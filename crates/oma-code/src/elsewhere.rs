//! What is wrong in files that nobody asked about, because something that they use has changed: as text for a language
//! model. Whoever asks over MCP reads it, and so does an agent after an edit, because OMA's hook takes it as it is.
//!
//! One changed declaration can break hundreds of files, mostly in the same way. So each message stands once, above the
//! files that have it, the nearest file comes first, and of the many files that are left the text only says where they lie.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::iter::zip;

use oma_code_core::{Diagnostic, ProjectPath};

/// At most so many messages.
const MESSAGES: usize = 3;

/// At most so many files with their lines, all messages together.
const FILES: usize = 8;

/// At most so many lines of a file.
const LINES: usize = 5;

/// At most so many characters of a message.
const MESSAGE: usize = 160;

/// At most so many files are named without their lines. Of more it says how many are in which folder, and names at most
/// so many folders.
const NAMES: usize = 4;

/// The files that use something of others, and what is wrong there.
#[derive(Debug, Default)]
pub struct Report<'a> {
    /// The others. They have changed, or are gone.
    pub changed: Vec<&'a ProjectPath>,
    /// Does somebody know what they had before? Then all this is about what has changed since, and about errors that were
    /// not there.
    pub is_compared: bool,
    pub errors: Vec<&'a Diagnostic>,
    /// So many files are known to use it.
    pub files: usize,
    /// There can be more of them, because there was no time left to find them all.
    pub has_more: bool,
    /// Those of them that nobody has looked at, because there was no time left.
    pub unseen: Vec<&'a ProjectPath>,
    /// Those with errors of which nobody can say whether they are new, for the same reason.
    pub undecided: Vec<&'a ProjectPath>,
}

impl Report<'_> {
    /// Nothing when all is well there.
    pub fn text(&self) -> Option<String> {
        let mut lines = self.broken();
        if !self.undecided.is_empty() {
            let have = one_or_several(self.undecided.len(), "more file has", "more files have");
            lines.push(format!(
                "{have} errors, and there was no time left to find out whether they are new: {}.",
                names(&self.undecided).join(", ")
            ));
        }
        let what = self.what();
        if !self.unseen.is_empty() {
            let all = one_or_several(self.files, "file that uses", "files that use");
            let some = match self.unseen.len() {
                some if some < self.files => format!("{some} of the {all}"),
                _ => format!("the {all}"),
            };
            let look = "`code_diagnostics` with one of these folders looks there.";
            lines.push(format!(
                "There was no time left to look at {some} {what}: {}.{}",
                names(&self.unseen).join(", "),
                hint(&self.unseen, look)
            ));
        }
        if self.has_more {
            lines.push(format!(
                "There was no time left to find all files that use {what}."
            ));
        }
        (!lines.is_empty()).then(|| lines.join("\n"))
    }

    fn what(&self) -> &'static str {
        if self.is_compared {
            "what has changed"
        } else {
            "something of these"
        }
    }

    /// The errors, as far as they have room.
    fn broken(&self) -> Vec<String> {
        let Some(errors) = Errors::new(&self.changed, &self.errors) else {
            return Vec::new();
        };
        let (files, all) = (errors.files.len(), self.errors.len());
        let nearest = if files > 1 {
            ", the nearest first:"
        } else {
            ":"
        };
        let use_ = one_or_several(files, "other file that uses", "other files that use");
        let what = self.what();
        let mut lines = vec![if self.is_compared {
            let all = one_or_several(all, "new error", "new errors");
            format!("This change also breaks {use_} {what}: {all}{nearest}")
        } else {
            let all = one_or_several(all, "error", "errors");
            format!("Found {all} in {use_} {what}{nearest}")
        }];
        let (mut named, mut told) = (BTreeSet::new(), 0);
        for (group, files) in errors.chosen() {
            lines.push(format!("error {}{}", group.code(), group.message()));
            for (file, places) in &group.files[..files] {
                let path = errors.files[*file];
                named.insert(path);
                told += places.len();
                let mut places = places.clone();
                places.dedup();
                let more = places.len().saturating_sub(LINES);
                let places = places.iter().take(LINES).map(u32::to_string);
                let places = places.collect::<Vec<_>>().join(", ");
                let more = if more > 0 {
                    format!(" and {more} more")
                } else {
                    String::new()
                };
                lines.push(format!("  {path}:{places}{more}"));
            }
        }
        let mut rest = errors.files.clone();
        rest.retain(|path| !named.contains(path));
        rest.sort();
        if !rest.is_empty() {
            let look = "`code_diagnostics` with one of these folders names them.";
            lines.push(format!(
                "{}: {}.{}",
                one_or_several(rest.len(), "more file", "more files"),
                names(&rest).join(", "),
                hint(&rest, look)
            ));
        } else if told < all {
            let more = one_or_several(all - told, "more error", "more errors");
            lines.push(format!("{more} in these files."));
        }
        lines
    }
}

/// Errors with the same code and the same message.
struct Group<'a> {
    first: &'a Diagnostic,
    /// The numbers of the files that have it, and the line of each place there.
    files: Vec<(usize, Vec<u32>)>,
}

impl<'a> Group<'a> {
    /// A compiler can explain it on more lines, and these are different for each place.
    fn kind(found: &'a Diagnostic) -> (Option<&'a str>, &'a str) {
        let first = found.message.lines().next().unwrap_or_default();
        (found.code.as_deref(), first.trim())
    }

    fn code(&self) -> String {
        let code = self.first.code.as_deref();
        code.map(|code| format!("{code}: ")).unwrap_or_default()
    }

    fn message(&self) -> String {
        let (_, message) = Self::kind(self.first);
        match message.char_indices().nth(MESSAGE) {
            Some((end, _)) => format!("{}…", &message[..end]),
            None => message.to_owned(),
        }
    }
}

struct Errors<'a> {
    /// The nearest first.
    files: Vec<&'a ProjectPath>,
    groups: Vec<Group<'a>>,
}

impl<'a> Errors<'a> {
    fn new(changed: &[&ProjectPath], errors: &[&'a Diagnostic]) -> Option<Self> {
        let is_about_tests = changed.iter().all(|path| is_test(path));
        let files: BTreeSet<_> = errors.iter().map(|found| &found.path).collect();
        let mut files: Vec<_> = files.into_iter().collect();
        files.sort_by_cached_key(|path| {
            let steps = changed.iter().map(|one| steps(one, path)).min();
            (is_test(path) && !is_about_tests, steps)
        });
        let numbers: HashMap<_, _> = zip(files.iter().copied(), 0..).collect();

        let mut errors = errors.to_vec();
        errors.sort_by_key(|found| (numbers[&found.path], found.span.from));
        let mut groups = Vec::<Group>::new();
        let mut known = HashMap::new();
        for found in errors {
            let (file, line) = (numbers[&found.path], found.span.from.line());
            let number = *known.entry(Group::kind(found)).or_insert(groups.len());
            if number == groups.len() {
                groups.push(Group {
                    first: found,
                    files: Vec::new(),
                });
            }
            let files = &mut groups[number].files;
            match files.last_mut() {
                Some((last, lines)) if *last == file => lines.push(line),
                _ => files.push((file, vec![line])),
            }
        }
        // Of those that begin in the same file, one that is in more files says more.
        groups.sort_by_key(|group| (group.files[0].0, Reverse(group.files.len())));
        (!files.is_empty()).then_some(Self { files, groups })
    }

    /// Which groups there is room for, and with how many of their files. One with a file that has no other place in the
    /// text comes first.
    fn chosen(&self) -> impl Iterator<Item = (&Group<'a>, usize)> {
        let (mut chosen, mut named) = (BTreeMap::new(), BTreeSet::new());
        let mut room = FILES;
        while room > 0 && chosen.len() < MESSAGES.min(self.groups.len()) {
            let left = || (0..self.groups.len()).filter(|number| !chosen.contains_key(number));
            let has_new = |number: &usize| {
                let mut files = self.groups[*number].files.iter();
                files.any(|(file, _)| !named.contains(file))
            };
            let Some(number) = left().find(has_new).or_else(|| left().next()) else {
                break;
            };
            let files = &self.groups[number].files;
            let files = &files[..files.len().min(room)];
            named.extend(files.iter().map(|(file, _)| *file));
            room -= files.len();
            chosen.insert(number, files.len());
        }
        let chosen = chosen.into_iter();
        chosen.map(|(number, files)| (&self.groups[number], files))
    }
}

/// Files by their names, or where they lie when there are too many.
fn names(files: &[&ProjectPath]) -> Vec<String> {
    if files.len() <= NAMES {
        return files.iter().map(|path| path.to_string()).collect();
    }
    let folders = |path: &&ProjectPath| path.as_str().matches('/').count();
    let mut depth = files.iter().map(folders).max().unwrap_or_default().max(1);
    let folders = loop {
        let mut folders = BTreeMap::new();
        for path in files {
            *folders.entry(folder(path, depth)).or_insert(0) += 1;
        }
        if folders.len() <= NAMES || depth == 1 {
            break folders;
        }
        depth -= 1;
    };
    let mut folders: Vec<_> = folders.into_iter().collect();
    folders.sort_by_key(|(_, number)| Reverse(*number));
    if folders.len() > NAMES {
        let others = folders.split_off(NAMES - 1);
        let others = others.iter().map(|(_, number)| number).sum();
        folders.push(("elsewhere", others));
    }
    let folders = folders.iter();
    folders
        .map(|(folder, number)| format!("{folder} ({number})"))
        .collect()
}

/// What to do when only the folders have names.
fn hint(files: &[&ProjectPath], what: &str) -> String {
    if files.len() > NAMES {
        format!(" {what}")
    } else {
        String::new()
    }
}

/// The folder of a file, or the one above it that lies so deep.
fn folder(path: &ProjectPath, depth: usize) -> &str {
    let path = path.as_str();
    let ends = path.match_indices('/').map(|(at, _)| at);
    let end = ends.take(depth).last();
    end.map_or(".", |end| &path[..end])
}

/// So many folders up and down it is from one file to the other.
fn steps(from: &ProjectPath, to: &ProjectPath) -> usize {
    let folders = |path: &'_ ProjectPath| {
        let path = path.as_str();
        let folder = path.rsplit_once('/').map_or("", |(folder, _)| folder);
        let folders = folder.split('/').filter(|name| !name.is_empty());
        folders.map(str::to_owned).collect::<Vec<_>>()
    };
    let (from, to) = (folders(from), folders(to));
    let common = zip(&from, &to).take_while(|(one, other)| one == other);
    from.len() + to.len() - 2 * common.count()
}

fn is_test(path: &ProjectPath) -> bool {
    let mut parts = path.as_str().split('/');
    let name = parts.next_back().unwrap_or_default();
    let begins = |part: &str| part.starts_with("test_") || part.starts_with("test-");
    parts.any(|part| begins(part) || ["test", "tests", "__tests__"].contains(&part))
        || begins(name)
        || [".test.", ".spec.", "_test."]
            .iter()
            .any(|mark| name.contains(mark))
}

fn one_or_several(number: usize, one: &str, several: &str) -> String {
    let noun = if number == 1 { one } else { several };
    format!("{number} {noun}")
}

#[cfg(test)]
mod tests;
