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

/// Patterns for files as somebody writes them in a question: `*.ts`, `src/**`, `!*.test.ts`. They mean what
/// they mean in a `.gitignore`, so the name of a folder stands for everything in it.
struct Globs {
    only: Gitignore,
    without: Gitignore,
}

impl Globs {
    fn new(written: &[String]) -> Result<Self, Refusal> {
        let invalid = |glob: &str, why: &str| {
            let message = format!("`{glob}` is no pattern for files: {why}");
            Refusal::new(Reason::InvalidQuestion, message)
        };
        let (mut only, mut without) = (GitignoreBuilder::new(""), GitignoreBuilder::new(""));
        for glob in written {
            let (list, pattern) = match glob.strip_prefix('!') {
                Some(pattern) => (&mut without, pattern),
                None => (&mut only, glob.as_str()),
            };
            let pattern = pattern.strip_prefix("./").unwrap_or(pattern);
            // These say something else in a `.gitignore`, or nothing at all.
            if pattern.trim_matches([' ', '/']).is_empty() || pattern.starts_with(['#', '!']) {
                return Err(invalid(glob, "it names nothing"));
            }
            let mut add = |pattern: &str| {
                let added = list.add_line(None, pattern);
                added
                    .map(drop)
                    .map_err(|error| invalid(glob, &error.to_string()))
            };
            add(pattern)?;
            // `app/[id]/*.ts` means the folder with this name as well, which web frameworks ask for. As a
            // pattern alone it stands for `i` or `d`, and the empty answer would look like a proof.
            if pattern.contains('[') && !pattern.contains('\\') {
                add(&pattern.replace('[', "\\[").replace(']', "\\]"))?;
            }
        }
        let build = |list: GitignoreBuilder| {
            let list = list.build();
            list.map_err(|error| Refusal::new(Reason::InvalidQuestion, error.to_string()))
        };
        Ok(Self {
            only: build(only)?,
            without: build(without)?,
        })
    }

    fn fit(&self, path: &ProjectPath) -> bool {
        let fits = |list: &Gitignore| {
            let found = list.matched_path_or_any_parents(path.as_str(), false);
            found.is_ignore()
        };
        !fits(&self.without) && (self.only.is_empty() || fits(&self.only))
    }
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
        let list = |globs: &[&str], paths: &[&str], ignored| {
            let owned = |all: &[&str]| all.iter().map(|one| (*one).to_owned()).collect();
            let asked = question::Files {
                globs: owned(globs),
                paths: owned(paths),
                ignored,
                limit: None,
            };
            match files(&project.context(), &asked) {
                Ok(Found::Complete(all)) => all
                    .items()
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(" "),
                Ok(Found::Incomplete(_)) => panic!("it is complete"),
                Err(refusal) => format!("{:?}", refusal.reason),
            }
        };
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
    fn places_count_from_one() {
        let project = Project::new(&[("a.txt", "\nab")]);
        let Ok(Found::Complete(all)) = search(&project.context(), &asked("b")) else {
            panic!("it is complete");
        };
        assert_eq!(Some(all.items()[0].place.at), Position::new(2, 2));
    }
}
