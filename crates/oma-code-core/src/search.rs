//! The questions that need no language: lines with a pattern, and names of files.

use std::sync::{Mutex, PoisonError};

use ignore::gitignore::{Gitignore, GitignoreBuilder};
use regex::{Regex, RegexBuilder};

use crate::{
    Answer, Context, Found, Match, Open, Place, ProjectPath, Reason, Refusal, SourceText, Unread,
    Why, parallel, question,
};

/// The files that a question names: all of these files and folders, or the whole project when there are
/// none. A pattern in `globs` leaves only the files that fit; with `ignored` those that Git ignores are
/// there, too.
///
/// # Errors
/// One of the paths does not exist or lies outside of the project, or a pattern is none.
pub fn select(
    context: &Context,
    paths: &[String],
    globs: &[String],
    ignored: bool,
) -> Answer<Vec<ProjectPath>> {
    let globs = Globs::new(globs)?;
    let within = paths.iter().map(|path| context.root().locate(path));
    let within: Vec<_> = within.collect::<Result<_, _>>()?;
    let (mut files, open) = if within.is_empty() && !ignored {
        let listed = context.listed()?;
        (listed.files.clone(), listed.open.clone())
    } else {
        let listed = context.list(&within, ignored)?;
        (listed.files, listed.open)
    };
    files.retain(|file| globs.fit(file));
    Ok(Found::new(files, open))
}

/// Answers `files`.
///
/// # Errors
/// As for [`select`].
pub fn files(context: &Context, asked: &question::Files) -> Answer<Vec<ProjectPath>> {
    let found = select(context, &asked.paths, &asked.globs, asked.ignored)?;
    Ok(found.cut(asked.limit.unwrap_or(usize::MAX)))
}

/// Answers `search`.
///
/// # Errors
/// The pattern is none, or as for [`select`].
pub fn search(context: &Context, asked: &question::Search) -> Answer<Vec<Match>> {
    let pattern = Pattern::new(asked)?;
    let limit = asked.limit.unwrap_or(usize::MAX);
    select(context, &asked.paths, &asked.globs, asked.ignored)?.and_then(|files| {
        let ahead = Mutex::new(Ahead::new(files.len()));
        let ahead = || ahead.lock().unwrap_or_else(PoisonError::into_inner);
        let bytes_of = context.bytes_of(&files);
        let looked = parallel(&files, |number, path| -> Result<Hits, Refusal> {
            context.check()?;
            let room = limit.saturating_sub(ahead().count);
            let hits = pattern.look(bytes_of(path), path, room);
            ahead().finish(number, hits.matches.len() + hits.omitted);
            Ok(hits)
        });
        let mut all = Hits::default();
        for hits in looked {
            let hits = hits?;
            all.matches.extend(hits.matches);
            all.omitted += hits.omitted;
            all.open.extend(hits.open);
        }
        Ok(Found::of(all.matches, all.open, all.omitted).cut(limit))
    })
}

/// Counts what the files at the beginning have, as far as all of them are done. When that is as much as
/// the question wants, the files behind them only count: their lines would be thrown away again.
struct Ahead {
    counts: Vec<Option<usize>>,
    done: usize,
    count: usize,
}

impl Ahead {
    fn new(files: usize) -> Self {
        Self {
            counts: vec![None; files],
            done: 0,
            count: 0,
        }
    }

    fn finish(&mut self, number: usize, count: usize) {
        self.counts[number] = Some(count);
        while let Some(Some(count)) = self.counts.get(self.done) {
            self.count += count;
            self.done += 1;
        }
    }
}

#[derive(Default)]
struct Hits {
    matches: Vec<Match>,
    /// Lines that were found and are not in `matches`, because there was no room.
    omitted: usize,
    open: Vec<Open>,
}

struct Pattern {
    regex: Regex,
    /// Can a match go over several lines?
    multiline: bool,
    /// Can only ASCII characters match by name? Then a file in another encoding is no problem.
    ascii: bool,
    around: u32,
}

impl Pattern {
    fn new(asked: &question::Search) -> Result<Self, Refusal> {
        let invalid = |message: String| Refusal::new(Reason::InvalidQuestion, message);
        if asked.pattern.is_empty() {
            return Err(invalid("the pattern is empty".to_owned()));
        }
        let written = if asked.literal {
            regex::escape(&asked.pattern)
        } else {
            asked.pattern.clone()
        };
        let regex = RegexBuilder::new(&written)
            .case_insensitive(asked.ignore_case)
            .multi_line(true)
            .crlf(true)
            .build()
            .map_err(|error| invalid(format!("the pattern is no regular expression: {error}")))?;
        let escapes = escapes(&written);
        let by_number = ['x', 'u', 'U', 'p', 'P'];
        Ok(Self {
            regex,
            // Whoever writes a line break in the pattern means it.
            multiline: asked.multiline || written.contains('\n') || escapes.contains(&'n'),
            ascii: written.is_ascii() && !by_number.iter().any(|escape| escapes.contains(escape)),
            around: asked.context,
        })
    }

    fn look(&self, bytes: Result<Vec<u8>, Unread>, path: &ProjectPath, room: usize) -> Hits {
        let bytes = match bytes {
            Ok(bytes) => bytes,
            // It was listed a moment ago and is gone now.
            Err(unread) if unread.reason == Reason::NoSuchFile => return Hits::default(),
            Err(unread) => {
                return Hits {
                    open: vec![unread.into()],
                    ..Hits::default()
                };
            }
        };
        if !is_text(&bytes) {
            return Hits::default();
        }
        let text = SourceText::from_bytes(bytes);
        let mut hits = self.look_in(&text, path, room);
        if !text.is_exact() && !self.ascii {
            let message = format!("{path} is not in UTF-8, so matches in it can be missing");
            hits.open
                .push(Open::file(path.clone(), Why::Unread, message));
        }
        hits
    }

    fn look_in(&self, text: &SourceText, path: &ProjectPath, room: usize) -> Hits {
        let whole = text.as_str();
        let mut hits = Hits::default();
        let mut at = 0;
        while at < whole.len()
            && let Some(found) = self.regex.find_at(whole, at)
        {
            let begin = text.position(found.start());
            let line = text.line_range(begin.line()).unwrap_or_default();
            if line.start == whole.len() {
                // The end behind the last line break is no line.
                break;
            }
            let mut last = begin.line();
            let mut start = Some(found.start());
            if self.multiline {
                last = text.position(found.end().max(found.start() + 1) - 1).line();
            } else if found.end() > line.end {
                // It goes on in the next line, which counts for nothing. The line by itself can have a
                // match all the same.
                let alone = self.regex.find(&whole[line.clone()]);
                start = alone.map(|found| line.start + found.start());
            }
            match start {
                Some(start) if hits.matches.len() < room => {
                    let place = Place {
                        path: path.clone(),
                        at: text.position(start),
                    };
                    hits.matches.push(self.show(text, place, last));
                }
                Some(_) => hits.omitted += 1,
                None => {}
            }
            at = text
                .line_range(last + 1)
                .map_or(whole.len(), |next| next.start);
        }
        hits
    }

    fn show(&self, text: &SourceText, place: Place, last: u32) -> Match {
        let lines = |from: u32, to: u32| {
            let all = (from..=to).filter_map(|line| text.line(line));
            all.map(str::to_owned).collect::<Vec<_>>()
        };
        let first = place.at.line();
        // The end behind the last line break is no line.
        let end = text.line_count() - u32::from(text.as_str().ends_with(['\n', '\r']));
        Match {
            place,
            text: lines(first, last).join("\n"),
            before: lines(first.saturating_sub(self.around).max(1), first - 1),
            after: lines(last + 1, last.saturating_add(self.around).min(end)),
        }
    }
}

/// The characters behind each backslash.
fn escapes(pattern: &str) -> Vec<char> {
    let mut characters = pattern.chars();
    let mut found = Vec::new();
    while let Some(character) = characters.next() {
        if character == '\\' {
            found.extend(characters.next());
        }
    }
    found
}

/// A file is text for Git when there is no zero byte at its beginning. UTF-16 has some, and a mark in
/// front that says so.
fn is_text(bytes: &[u8]) -> bool {
    const BEGINNING: usize = 8000;
    let beginning = &bytes[..bytes.len().min(BEGINNING)];
    bytes.starts_with(&[0xFF, 0xFE])
        || bytes.starts_with(&[0xFE, 0xFF])
        || memchr::memchr(0, beginning).is_none()
}

/// Patterns for files as somebody writes them in a question: `*.ts`, `src/**`, `!*.test.ts`. They are
/// written as in a `.gitignore`. A name stands for a folder with everything in it, too: `src`,
/// `packages/*/src`, `{lib,test}`. A wildcard in the last part looks only at the path of the file itself, as in
/// ripgrep: `*cart*` does not name `lib/cart_view/button.ts`, and `lib/*` only what is directly in `lib`.
/// What `!` leaves out goes with the whole folder: `!*cart*` takes all of `lib/cart_view` away.
struct Globs {
    files: Gitignore,
    /// The same patterns, as far as they name folders.
    folders: Gitignore,
    without: Gitignore,
}

impl Globs {
    fn new(written: &[String]) -> Result<Self, Refusal> {
        let invalid = |glob: &str, why: &str| {
            let message = format!("`{glob}` is no pattern for files: {why}");
            Refusal::new(Reason::InvalidQuestion, message)
        };
        let list = || GitignoreBuilder::new("");
        let (mut files, mut folders, mut without) = (list(), list(), list());
        for glob in written {
            let (is_without, pattern) = match glob.strip_prefix('!') {
                Some(pattern) => (true, pattern),
                None => (false, glob.as_str()),
            };
            let pattern = pattern.strip_prefix("./").unwrap_or(pattern);
            // These say something else in a `.gitignore`, or nothing at all.
            if pattern.trim_matches([' ', '/']).is_empty() || pattern.starts_with(['#', '!']) {
                return Err(invalid(glob, "it names nothing"));
            }
            let mut add = |pattern: &str| {
                if is_without {
                    return without.add_line(None, pattern).map(drop);
                }
                files.add_line(None, pattern)?;
                of_folders(pattern)
                    .map_or(Ok(()), |pattern| folders.add_line(None, &pattern).map(drop))
            };
            add(pattern).map_err(|error| invalid(glob, &error.to_string()))?;
            // `app/[id]/*.ts` means the folder with this name as well, which web frameworks ask for. As a
            // pattern alone it stands for `i` or `d`, and the empty answer would look like a proof.
            if pattern.contains('[') && !pattern.contains('\\') {
                // Not everything can be such a name: `[{]`.
                let _ = add(&pattern.replace('[', "\\[").replace(']', "\\]"));
            }
        }
        let build = |list: GitignoreBuilder| {
            let list = list.build();
            list.map_err(|error| Refusal::new(Reason::InvalidQuestion, error.to_string()))
        };
        Ok(Self {
            files: build(files)?,
            folders: build(folders)?,
            without: build(without)?,
        })
    }

    fn fit(&self, path: &ProjectPath) -> bool {
        let path = path.as_str();
        let within = |list: &Gitignore| list.matched_path_or_any_parents(path, false).is_ignore();
        !within(&self.without)
            && (self.files.is_empty()
                || self.files.matched(path, false).is_ignore()
                || within(&self.folders))
    }
}

/// The pattern as it names folders. With a wildcard in the last part it names none. In `{docs,*.md}` only one
/// name has such a wildcard: there a character comes in front of it that no path has.
fn of_folders(pattern: &str) -> Option<String> {
    let bytes = pattern.as_bytes();
    // What has a meaning: nothing in a class, and nothing behind a backslash.
    let mut signs = Vec::new();
    let mut at = 0;
    while let Some(byte) = bytes.get(at) {
        let length = match byte {
            b'\\' => 2,
            b'[' => class(&bytes[at..]),
            _ => 1,
        };
        if (*byte, length) != (b'[', 1) {
            signs.push((at, *byte));
        }
        at += length;
    }
    let mut folders = pattern.to_owned();
    // From the end to the beginning: is this in the last part? A brace keeps whether that is so behind it, and
    // whether it is so in front of each name in it.
    let mut is_last = true;
    let mut braces = Vec::new();
    for (at, sign) in signs.into_iter().rev() {
        match (sign, braces.last_mut()) {
            (b'/', _) => is_last = false,
            (b'*' | b'?' | b'[', None) if is_last => return None,
            (b'*' | b'?' | b'[', Some(_)) if is_last => folders.insert(at, '\0'),
            (b'}', _) => braces.push((is_last, true)),
            (b',', Some((behind, each))) => {
                *each &= is_last;
                is_last = *behind;
            }
            (b'{', Some((_, each))) => {
                is_last &= *each;
                braces.pop();
            }
            _ => {}
        }
    }
    Some(folders)
}

/// How long a class like `[a-z]` is. A `]` at its beginning is one of its characters, and a `[` that nothing
/// ends stands for itself.
fn class(text: &[u8]) -> usize {
    let is_not = matches!(text.get(1), Some(b'!' | b'^'));
    let first = 2 + usize::from(is_not);
    let rest = text.get(first..).unwrap_or_default();
    memchr::memchr(b']', rest).map_or(1, |length| first + length + 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Position;
    use crate::testing::Project;

    fn asked(pattern: &str) -> question::Search {
        question::Search {
            pattern: pattern.to_owned(),
            ..question::Search::default()
        }
    }

    /// Where the matches begin, and how many are missing.
    fn ask(project: &Project, asked: &question::Search) -> (Vec<String>, usize, usize) {
        let place = |found: Match| found.place.to_string();
        match search(&project.context(), asked).unwrap() {
            Found::Complete(all) => (all.into_items().into_iter().map(place).collect(), 0, 0),
            Found::Incomplete(some) => {
                let (open, omitted) = (some.open().len(), some.omitted());
                (
                    some.into_items().into_iter().map(place).collect(),
                    open,
                    omitted,
                )
            }
        }
    }

    fn found(project: &Project, asked: &question::Search) -> Vec<String> {
        let (found, open, omitted) = ask(project, asked);
        assert_eq!((open, omitted), (0, 0));
        found
    }

    #[test]
    fn a_line_is_one_match() {
        let text = "one two two\r\n\ttwo\n\none\rtwo";
        let project = Project::new(&[("a.txt", text), ("b/c.txt", "ä two")]);
        let expected = ["a.txt:1:5", "a.txt:2:2", "a.txt:5:1", "b/c.txt:1:3"];
        assert_eq!(found(&project, &asked("two")), expected);
        assert_eq!(found(&project, &asked("^two$")), ["a.txt:5:1"]);
        assert_eq!(found(&project, &asked("^$")), ["a.txt:3:1"]);
        assert_eq!(found(&project, &asked("x*")).len(), 6);
    }

    #[test]
    fn a_match_does_not_go_over_a_line() {
        let project = Project::new(&[("a.txt", "one\ntwo  \n\nb one\n two")]);
        assert_eq!(found(&project, &asked(r"one\s+two")), [] as [&str; 0]);
        // The first match begins at the end of a line and reaches into the next one.
        assert_eq!(
            found(&project, &asked(r"\s+(two|one)")),
            ["a.txt:4:2", "a.txt:5:1"]
        );
        let over = question::Search {
            multiline: true,
            context: 1,
            ..asked(r"one\s+two")
        };
        assert_eq!(found(&project, &over), ["a.txt:1:1", "a.txt:4:3"]);
        // A line break in the pattern says the same.
        assert_eq!(found(&project, &asked(r"two *\n\n")), ["a.txt:2:1"]);
        assert_eq!(found(&project, &asked(r"\\n")), [] as [&str; 0]);

        let Ok(Found::Complete(all)) = search(&project.context(), &over) else {
            panic!("it is complete");
        };
        let first = &all.items()[0];
        assert_eq!(first.text, "one\ntwo  ");
        assert_eq!(
            (first.before.len(), first.after.as_slice()),
            (0, &[String::new()][..])
        );
    }

    #[test]
    fn lines_around_a_match() {
        let project = Project::new(&[("a.txt", "1\n2\n3\n4\n5\n")]);
        let around = |pattern, context| {
            let asked = question::Search {
                context,
                ..asked(pattern)
            };
            let Ok(Found::Complete(all)) = search(&project.context(), &asked) else {
                panic!("it is complete");
            };
            let found = all.into_items().remove(0);
            [found.before.join(""), found.after.join("")]
        };
        assert_eq!(around("3", 1), ["2", "4"]);
        assert_eq!(around("3", 9), ["12", "45"]);
        assert_eq!(around("5", 1), ["4", ""]);
        assert_eq!(around("1", 0), ["", ""]);
    }

    #[test]
    fn a_limit_keeps_the_first_and_counts_the_rest() {
        let names: Vec<_> = (0..100).map(|number| format!("{number:03}.txt")).collect();
        let files: Vec<_> = names.iter().map(|name| (name.as_str(), "a\na\n")).collect();
        let project = Project::new(&files);
        let limited = question::Search {
            limit: Some(3),
            ..asked("a")
        };
        let (found, open, omitted) = ask(&project, &limited);
        assert_eq!(found, ["000.txt:1:1", "000.txt:2:1", "001.txt:1:1"]);
        assert_eq!((open, omitted), (0, 197));
    }

    #[test]
    fn what_is_text() {
        let project = Project::new(&[("a.txt", "a")]);
        let write = |name: &str, bytes: &[u8]| {
            std::fs::write(project.root().path().join(name), bytes).unwrap();
        };
        write("binary.png", b"\x89PNG\0a");
        write("latin.txt", b"a \xE4");
        write("wide.txt", b"\xFF\xFE\x20\0\x61\0");
        assert_eq!(
            found(&project, &asked("a")),
            ["a.txt:1:1", "latin.txt:1:1", "wide.txt:1:2"]
        );
        // Nobody can say whether the pattern is in the file whose encoding is not known.
        for pattern in ["ä", r"\p{L}{2}"] {
            assert_eq!(ask(&project, &asked(pattern)), (vec![], 1, 0), "{pattern}");
        }
    }

    #[test]
    fn a_pattern_can_be_plain_text() {
        let project = Project::new(&[("a.txt", "a.b\naxb\nA.B")]);
        let with = |literal, ignore_case| question::Search {
            literal,
            ignore_case,
            ..asked("a.b")
        };
        assert_eq!(found(&project, &with(false, false)).len(), 2);
        assert_eq!(found(&project, &with(true, false)), ["a.txt:1:1"]);
        assert_eq!(
            found(&project, &with(true, true)),
            ["a.txt:1:1", "a.txt:3:1"]
        );
        for wrong in ["", "(", "(?=a)"] {
            let refusal = search(&project.context(), &asked(wrong)).unwrap_err();
            assert_eq!(refusal.reason, Reason::InvalidQuestion, "{wrong}");
        }
    }

    /// The files with their names, or why there is no answer.
    fn list(project: &Project, globs: &[&str], paths: &[&str], ignored: bool) -> String {
        let owned = |all: &[&str]| all.iter().map(|one| (*one).to_owned()).collect();
        let asked = question::Files {
            globs: owned(globs),
            paths: owned(paths),
            ignored,
            limit: None,
        };
        match files(&project.context(), &asked) {
            Ok(Found::Complete(all)) => {
                let names = all.items().iter().map(ToString::to_string);
                names.collect::<Vec<_>>().join(" ")
            }
            Ok(Found::Incomplete(_)) => panic!("it is complete"),
            Err(refusal) => format!("{:?}", refusal.reason),
        }
    }

    #[test]
    fn names_of_files() {
        let project = Project::new(&[
            (".gitignore", "gen/"),
            ("a.ts", ""),
            ("src/b.ts", ""),
            ("src/b.test.ts", ""),
            ("src/deep/c.py", ""),
            ("gen/d.ts", ""),
            ("app/[id]/e.vue", ""),
            ("app/i/f.vue", ""),
        ]);
        let list = |globs: &[&str], paths: &[&str], ignored| list(&project, globs, paths, ignored);
        assert_eq!(list(&["*.ts"], &[], false), "a.ts src/b.test.ts src/b.ts");
        assert_eq!(list(&["*.ts", "!*.test.ts"], &[], false), "a.ts src/b.ts");
        assert_eq!(
            list(&["*.{ts,py}"], &["src"], false),
            "src/b.test.ts src/b.ts src/deep/c.py"
        );
        assert_eq!(list(&["/*.ts"], &[], false), "a.ts");
        assert_eq!(list(&["./src/*.ts"], &[], false), "src/b.test.ts src/b.ts");
        assert_eq!(
            list(&["src"], &[], false),
            "src/b.test.ts src/b.ts src/deep/c.py"
        );
        assert_eq!(list(&["!src", "!app"], &[], false), ".gitignore a.ts");
        assert_eq!(
            list(&["app/[id]/*"], &[], false),
            "app/[id]/e.vue app/i/f.vue"
        );
        assert_eq!(list(&[], &["app/[id]"], false), "app/[id]/e.vue");
        assert_eq!(list(&["d.ts"], &[], true), "gen/d.ts");
        assert_eq!(list(&[], &["gen"], false), "gen/d.ts");
        assert_eq!(list(&["*.{ts"], &[], false), "InvalidQuestion");
        assert_eq!(list(&["!"], &[], false), "InvalidQuestion");
        assert_eq!(list(&[], &["nothing"], false), "NoSuchFile");
        assert_eq!(list(&[], &[".."], false), "OutsideProject");
    }

    #[test]
    fn what_a_pattern_for_files_names() {
        let project = Project::new(&[
            ("app/[id]/page.ts", ""),
            ("app/d/page.ts", ""),
            ("cart.ts", ""),
            ("docs/old.md/a.txt", ""),
            ("docs/plan.md", ""),
            ("lib/cart.ts", ""),
            ("lib/cart_view/button.ts", ""),
            ("lib/cart_view/deep/icon.ts", ""),
            ("lib/shop/my_cart.ts", ""),
            ("lib/shop/sum.ts", ""),
            ("packages/cart/src/total.ts", ""),
            ("packages/todo.md", ""),
        ]);
        let of_lib = "lib/cart.ts lib/cart_view/button.ts lib/cart_view/deep/icon.ts lib/shop/my_cart.ts \
             lib/shop/sum.ts";
        let of_view = "lib/cart_view/button.ts lib/cart_view/deep/icon.ts";
        for (glob, expected) in [
            // A wildcard in the last part: the files whose own path fits.
            ("*cart*", "cart.ts lib/cart.ts lib/shop/my_cart.ts"),
            ("**/*cart*", "cart.ts lib/cart.ts lib/shop/my_cart.ts"),
            ("cart*", "cart.ts lib/cart.ts"),
            ("lib/*cart*", "lib/cart.ts"),
            ("lib/*", "lib/cart.ts"),
            ("lib/**/*cart*", "lib/cart.ts lib/shop/my_cart.ts"),
            ("lib/cart_vie?", ""),
            ("lib/cart_vie[a-z]", ""),
            ("lib/[!a]art_view", ""),
            ("packages/*", "packages/todo.md"),
            ("packages/*/src/*.ts", "packages/cart/src/total.ts"),
            ("*.md", "docs/plan.md packages/todo.md"),
            // A name: a folder with everything in it as well.
            ("lib", of_lib),
            ("cart.ts", "cart.ts lib/cart.ts"),
            ("cart_view", of_view),
            ("lib/cart_view", of_view),
            ("*/cart_view", of_view),
            ("packages/*/src", "packages/cart/src/total.ts"),
            (
                "{docs,packages}",
                "docs/old.md/a.txt docs/plan.md packages/cart/src/total.ts packages/todo.md",
            ),
            // A class, or the folder with this very name.
            ("app/[id]", "app/[id]/page.ts"),
            ("app/[id]/*", "app/[id]/page.ts app/d/page.ts"),
            ("lib/[{c]art.ts", "lib/cart.ts"),
            // All that is in a folder.
            ("lib/", of_lib),
            ("lib/**", of_lib),
            ("lib/**/*", of_lib),
            ("*_view/", of_view),
            (
                "*",
                "app/[id]/page.ts app/d/page.ts cart.ts docs/old.md/a.txt docs/plan.md lib/cart.ts \
                lib/cart_view/button.ts lib/cart_view/deep/icon.ts lib/shop/my_cart.ts lib/shop/sum.ts \
                packages/cart/src/total.ts packages/todo.md",
            ),
            // Each name in braces is one by itself.
            (
                "{shop,*.md}",
                "docs/plan.md lib/shop/my_cart.ts lib/shop/sum.ts packages/todo.md",
            ),
            ("lib/{cart_view,s*}", of_view),
            ("lib/{cart*,shop}/deep", "lib/cart_view/deep/icon.ts"),
            ("{lib/{s*,cart},docs}_view", of_view),
            ("lib/*{_edit,_view/deep}", "lib/cart_view/deep/icon.ts"),
            // What is left out goes with the whole folder.
            (
                "!*cart*",
                "app/[id]/page.ts app/d/page.ts docs/old.md/a.txt docs/plan.md lib/shop/sum.ts \
                packages/todo.md",
            ),
        ] {
            assert_eq!(list(&project, &[glob], &[], false), expected, "{glob}");
        }
        let of_carts = list(&project, &["*cart*", "packages", "!lib/s*"], &[], false);
        assert_eq!(
            of_carts,
            "cart.ts lib/cart.ts packages/cart/src/total.ts packages/todo.md"
        );
    }

    #[test]
    fn a_search_in_files_with_a_name() {
        let project = Project::new(&[
            ("lib/cart.ts", "pay();"),
            ("lib/cart_view/button.ts", "pay();"),
        ]);
        let within = |glob: &str| question::Search {
            globs: vec![glob.to_owned()],
            ..asked("pay")
        };
        assert_eq!(found(&project, &within("*cart*")), ["lib/cart.ts:1:1"]);
        let of_view = ["lib/cart_view/button.ts:1:1"];
        assert_eq!(found(&project, &within("lib/cart_view")), of_view);
    }

    #[test]
    fn places_count_from_one() {
        let project = Project::new(&[("a.txt", "\nab")]);
        let Ok(Found::Complete(all)) = search(&project.context(), &asked("b")) else {
            panic!("it is complete");
        };
        assert_eq!(Some(all.items()[0].place.at), Position::new(2, 2));
    }
}
