//! What a file does to the folders in which Python looks for modules, as with `sys.path.insert(0, "app")`.
//!
//! Most files name such a folder from their own place, like `Path(__file__).parent / "app"`. So the text often says which
//! one it is.

mod settings;

use std::cell::Cell;
use std::iter;
use std::ops::Range;
use std::sync::LazyLock;

use memchr::memmem::Finder;
use oma_code_core::ProjectPath;
use rustc_hash::FxHashSet as HashSet;

use crate::files::Files;
use crate::fixtures::fixture_name;
use crate::mentions::module_path;
use crate::origins::Read;
use crate::tokens::{Kind, Tokens, in_name};

pub use settings::{Mode, Settings, settings};

/// What a file does to these folders at one place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    /// The token with which it begins.
    pub at: usize,
    pub place: Place,
    /// The new folder. Nothing when the text does not say which one it is.
    pub folder: Option<ProjectPath>,
    pub when: When,
}

impl Change {
    /// The same when it is sure that it has happened, or when it is not.
    pub fn known(&self, is_sure: bool) -> Self {
        let place = match self.place {
            Place::First if !is_sure => Place::Unknown,
            Place::Last if !is_sure => Place::MaybeLast,
            place => place,
        };
        Self {
            place,
            ..self.clone()
        }
    }

    pub fn is_last(&self) -> bool {
        matches!(self.place, Place::Last | Place::MaybeLast)
    }

    /// Has somebody perhaps called a function that puts a folder at the end, whenever that was?
    pub fn is_called(&self) -> bool {
        self.place == Place::MaybeLast && matches!(self.when, When::Called | When::Fixture)
    }
}

/// Where a new folder stands among the others.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    First,
    Last,
    /// There as well, if anybody has put it there.
    MaybeLast,
    /// Nobody can tell.
    Unknown,
}

/// When a file does it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum When {
    /// As soon as somebody reads it.
    Always,
    /// Then as well, but a condition decides.
    Maybe,
    /// When somebody calls the function around it.
    Called,
    /// When a test wants the fixture around it. By then the files of all tests have been read.
    Fixture,
}

impl When {
    fn of(tokens: &Tokens, at: usize) -> Self {
        let function = tokens.enclosing_def(at);
        if is_always(tokens, at) {
            Self::Always
        } else if tokens.runs_at_once(at) {
            Self::Maybe
        } else if function.is_some_and(|function| fixture_name(tokens, function).is_some()) {
            Self::Fixture
        } else {
            Self::Called
        }
    }
}

/// Does the program come here whenever it reads the file?
pub fn is_always(tokens: &Tokens, at: usize) -> bool {
    tokens.statement(at) == at && tokens.above(at).next().is_none()
}

/// The files of a project that can do it, once all of them have been read.
pub struct Changing {
    files: HashSet<ProjectPath>,
    /// The last parts of the names under which others import them.
    names: HashSet<String>,
}

impl Changing {
    pub fn new(files: impl Iterator<Item = ProjectPath>) -> Self {
        let files: HashSet<_> = files.collect();
        let names = files.iter().filter_map(|file| {
            let name = module_path(file).rsplit('/').next();
            name.map(str::to_owned)
        });
        Self {
            names: names.collect(),
            files,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }

    pub fn has(&self, path: &ProjectPath) -> bool {
        self.files.contains(path)
    }

    /// Can an import with this name lead to one of them?
    pub fn has_name(&self, name: &str) -> bool {
        self.names.contains(name)
    }
}

/// Has a text any words that can do it? Hardly any has, and the others need not be read as tokens.
pub fn is_changing(text: &str) -> bool {
    static SYS: LazyLock<Finder> = LazyLock::new(|| Finder::new("sys"));
    let mut places = SYS.find_iter(text.as_bytes());
    places.any(|at| {
        let behind = &text[at + 3..];
        if let Some(names) = behind.strip_prefix(" import ") {
            let end = if names.starts_with('(') { ')' } else { '\n' };
            return names.split(end).next().unwrap_or_default().contains("path");
        }
        if let Some(rest) = behind.strip_prefix(".path") {
            return !rest.starts_with(in_name);
        }
        let others = ["path_prepend", ", \"path\"", ", 'path'", " as "];
        others.iter().any(|other| behind.starts_with(other))
    })
}

/// So many values are followed to find out which folder is meant. A name can stand for itself.
const STEPS: usize = 100;

/// Everything that a file does to these folders, from the top to the bottom.
pub fn changes(files: &Files, path: &ProjectPath) -> Vec<Change> {
    if !files.is_changing(path) {
        return vec![];
    }
    let Ok(tokens) = files.tokens(path) else {
        return vec![];
    };
    let read = Read::new(path, tokens);
    let all = 0..read.tokens.len();
    all.filter_map(|at| change(files, &read, at)).collect()
}

fn change(files: &Files, read: &Read, at: usize) -> Option<Change> {
    let tokens = &*read.tokens;
    let new = |at, place, folder: Option<&Range<usize>>| {
        let folder = folder.and_then(|part| written(read, part.clone(), &Cell::new(STEPS)));
        Some(Change {
            at,
            place,
            folder: folder.and_then(|written| written.folder(files, &read.path)),
            when: When::of(tokens, at),
        })
    };
    let unknown = || new(at, Place::Unknown, None);
    if tokens.is(at, "syspath_prepend") && tokens.is(at + 1, "(") {
        let begin = tokens.value(at + 1);
        return new(begin, Place::First, parts(tokens, at + 1).first());
    }
    // Nobody follows what the file does with `from sys import path`, or what stands there after `patch("sys.path", folders)`
    // and `monkeypatch.setattr(sys, "path", folders)`.
    let is_taken = || {
        let import = tokens.import_at(at);
        import.is_some_and(|import| tokens.module(import) == "sys")
    };
    if matches!(tokens.text(at), "\"sys.path\"" | "'sys.path'")
        || tokens.is(at, "path") && is_taken()
    {
        return unknown();
    }
    let is_set = tokens.is(at + 1, ",") && matches!(tokens.text(at + 2), "\"path\"" | "'path'");
    let is_path = tokens.is(at + 1, ".") && tokens.is(at + 2, "path");
    let is_sys = |name: &str| {
        let mut names = tokens.imports().iter().flat_map(|import| &import.names);
        let is_name = |alias: Option<usize>| alias.is_some_and(|alias| tokens.is(alias, name));
        let is_other = names.any(|(parts, alias)| tokens.is(parts[0], "sys") && is_name(*alias));
        name.ends_with("sys") || is_other
    };
    if !(is_set || is_path) || !is_sys(tokens.text(at)) {
        return None;
    }
    if is_set {
        return unknown();
    }
    match (tokens.text(at + 3), tokens.text(at + 4)) {
        (".", "insert") => {
            let parts = parts(tokens, at + 5);
            let is_first = parts.first() == Some(&(at + 6..at + 7)) && tokens.is(at + 6, "0");
            let place = if is_first {
                Place::First
            } else {
                Place::Unknown
            };
            new(at, place, parts.get(1))
        }
        (".", "append") => new(at, Place::Last, parts(tokens, at + 5).first()),
        (".", "extend") | ("+=", _) => new(at, Place::Last, None),
        (".", "clear" | "pop" | "remove" | "reverse" | "sort") | ("=", _) => unknown(),
        ("[", _) => {
            let end = tokens.end_of_part(at + 4, &["]"])?;
            let is_set = tokens.is(end + 1, "=") || tokens.before(at) == "del";
            is_set.then(unknown)?
        }
        // `path = sys.path`
        _ if tokens.kind(at + 3) == Some(Kind::End) && tokens.before(at) == "=" => unknown(),
        _ => None,
    }
}

/// Has the program been at one place of a file when it comes to another one, or to its end? `false` when a condition or a
/// call decides, and nothing when it has not been there.
pub fn is_done(tokens: &Tokens, place: usize, now: Option<usize>) -> Option<bool> {
    let is_always = is_always(tokens, place);
    let Some(now) = now else {
        return Some(is_always);
    };
    if place < now {
        let around: Vec<_> = tokens.above(now).collect();
        let is_around = |at| around.contains(&at);
        return Some(tokens.statement(place) == place && tokens.above(place).all(is_around));
    }
    // The body of a function runs when the whole file has been read.
    let is_later =
        !tokens.runs_at_once(now) && tokens.enclosing_def(place) != tokens.enclosing_def(now);
    is_later.then_some(is_always)
}

/// A path as a file writes it.
enum Written {
    /// From the root of the project.
    Whole(ProjectPath),
    /// From the folder in which somebody starts the program.
    Open(String),
}

impl Written {
    fn above(self) -> Option<Self> {
        match self {
            Self::Whole(path) => (!path.is_root()).then(|| Self::Whole(path.folder())),
            Self::Open(_) => None,
        }
    }

    fn join(self, other: Self) -> Option<Self> {
        match (self, other) {
            (_, Self::Whole(path)) => Some(Self::Whole(path)),
            (Self::Whole(path), Self::Open(rest)) => path.join(&rest).ok().map(Self::Whole),
            (Self::Open(path), Self::Open(rest)) => Some(Self::Open(format!("{path}/{rest}"))),
        }
    }

    /// The folder of the project that it is. Most programs start in the root. Nobody knows it when another folder around the
    /// file has it as well.
    fn folder(self, files: &Files, path: &ProjectPath) -> Option<ProjectPath> {
        let text = match self {
            Self::Whole(path) => return Some(path),
            Self::Open(text) => text,
        };
        let below = |folder: &ProjectPath| {
            let folder = folder.join(&text).ok()?;
            let is_there = files.context.root().absolute(&folder).is_dir();
            is_there.then_some(folder)
        };
        let above = iter::successors(Some(path.folder()), |folder| Some(folder.folder()));
        let mut others = above.take_while(|folder| !folder.is_root());
        let is_other = others.any(|folder| below(&folder).is_some());
        below(&ProjectPath::root()).filter(|_| !is_other)
    }
}

/// The path that a part of a file stands for.
fn written(read: &Read, part: Range<usize>, steps: &Cell<usize>) -> Option<Written> {
    let tokens = &*read.tokens;
    steps.set(steps.get().checked_sub(1)?);
    let Range { start, end } = part;
    let last = end.checked_sub(1).filter(|last| start <= *last)?;
    let is_sign = |at: &usize| tokens.is(*at, "/") && tokens.bracket(*at) == tokens.bracket(start);
    if let Some(sign) = (start..end).rfind(is_sign) {
        let inside = written(read, sign + 1..end, steps)?;
        return written(read, start..sign, steps)?.join(inside);
    }
    // Something in front of it, like a condition, can choose another value.
    if tokens.value(end) != start {
        return None;
    }
    let front = |dot: usize| written(read, start..dot, steps);
    match tokens.text(last) {
        ")" => {
            let open = tokens.bracket(last)?;
            if open == start {
                return written(read, start + 1..last, steps);
            }
            let name = open - 1;
            let mut parts = parts(tokens, open).into_iter();
            let mut next = || written(read, parts.next()?, steps);
            match tokens.text(name) {
                "str" | "abspath" | "realpath" | "normpath" | "fspath" => next(),
                "dirname" => next()?.above(),
                "resolve" | "absolute" | "as_posix" => front(name.checked_sub(1)?),
                "getcwd" | "cwd" => Some(Written::Open(".".to_owned())),
                "Path" | "join" | "joinpath" => {
                    let begin = match tokens.text(name) {
                        "joinpath" => front(name.checked_sub(1)?)?,
                        _ => next()?,
                    };
                    let mut parts = parts;
                    parts.try_fold(begin, |all, part| all.join(written(read, part, steps)?))
                }
                _ => None,
            }
        }
        // `Path(__file__).parents[1]`
        "]" => {
            let open = tokens.bracket(last)?;
            let count: usize = tokens.text(open + 1).parse().ok()?;
            let is_parents = open + 2 == last && tokens.before(open) == "parents";
            let path = front(open.checked_sub(2).filter(|_| is_parents)?)?;
            (0..=count).try_fold(path, |path, _| path.above())
        }
        "parent" if tokens.before(last) == "." => front(last - 1)?.above(),
        "pardir" => Some(Written::Open("..".to_owned())),
        _ if start != last => None,
        "__file__" => Some(Written::Whole(read.path.clone())),
        text if tokens.kind(last) == Some(Kind::Text) => {
            let content = &tokens.source().as_str()[tokens.content(last)];
            let is_plain = text.starts_with(['"', '\'']) && !content.contains('\\');
            (is_plain && !content.starts_with('/')).then(|| Written::Open(content.to_owned()))
        }
        name => {
            let owners = read.owners(name)?;
            let mut made = owners.made_by(owners.at(last)?.by);
            let place = made.next().filter(|_| made.next().is_none())?;
            let sign = tokens.end_of_part(place, &["="])?;
            let is_value = tokens.statement(place) == place;
            let end = tokens.around(place).end;
            is_value.then(|| written(read, sign + 1..end, steps))?
        }
    }
}

/// What stands between the commas of a call.
fn parts(tokens: &Tokens, open: usize) -> Vec<Range<usize>> {
    let mut parts = Vec::new();
    let mut begin = open + 1;
    while let Some(end) = tokens.end_of_part(begin, &[",", ")"]) {
        parts.extend((begin < end).then_some(begin..end));
        if tokens.is(end, ")") {
            break;
        }
        begin = end + 1;
    }
    parts
}

#[cfg(test)]
mod tests {
    use oma_code_core::Checked;
    use oma_code_core::testing::{Project, looks};

    use super::*;
    use crate::diagnostics::diagnostics;
    use crate::testing::{parts as answer, path};

    /// Behind `# = ` stands what a line does: where it puts a folder, and which one. `?` stands for one that nobody knows.
    fn check(text: &str) {
        let file = "tests/deep/test_a.py";
        let files = [
            "app/inner/a.py",
            "lib/a.py",
            "tests/lib/a.py",
            "tests/own/a.py",
        ];
        let mut files: Vec<_> = files.into_iter().map(|file| (file, "")).collect();
        files.push((file, text));
        let project = Project::new(&files);
        let context = project.context();
        let files = Files::new(&context);
        let tokens = files.tokens(&path(file)).unwrap();
        let mut found = vec![String::new(); text.lines().count()];
        for change in changes(&files, &path(file)) {
            let line = tokens
                .source()
                .position(tokens.range(change.at).start)
                .line();
            let folder = change
                .folder
                .map_or("?".to_owned(), |path| path.to_string());
            found[line as usize - 1] = format!("{:?} {folder}", change.place).to_lowercase();
        }
        for (line, found) in text.lines().zip(found) {
            let needed = line.split_once("  # = ").map_or("", |(_, needed)| needed);
            assert_eq!(found, needed, "{line}");
        }
    }

    #[test]
    fn folders_that_a_text_names() {
        check(
            r#"
import os, pathlib, sys
from pathlib import Path
sys.path.insert(0, "app")  # = first app
sys.path.insert(0, 'app/../app/inner')  # = first app/inner
sys.path.insert(0, "lib")  # = first ?
sys.path.insert(0, "own")  # = first ?
sys.path.insert(0, "..")  # = first ?
sys.path.insert(0, "gone")  # = first ?
sys.path.insert(0, "/app")  # = first ?
sys.path.insert(0, "app\\inner")  # = first ?
sys.path.insert(0, f"app")  # = first ?
sys.path.insert(0, os.getcwd())  # = first ?
sys.path.insert(0, os.path.dirname(__file__))  # = first tests/deep
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))  # = first tests
sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "..", "app"))  # = first app
sys.path.insert(0, os.path.abspath(os.path.join(os.path.dirname(__file__), "../lib")))  # = first tests/lib
sys.path.insert(0, os.path.join(os.path.dirname(__file__), os.pardir, os.pardir))  # = first .
sys.path.insert(0, str(Path(__file__).parent))  # = first tests/deep
sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "lib"))  # = first tests/lib
sys.path.insert(0, str(pathlib.Path(__file__).parents[2] / "app" / "inner"))  # = first app/inner
sys.path.insert(0, Path(__file__).parents[2].joinpath("app", "inner").as_posix())  # = first app/inner
sys.path.insert(0, str((Path(__file__).parent / "../..").resolve()))  # = first .
sys.path.insert(0, str(Path(__file__).parents[7]))  # = first ?
sys.path.insert(0, str(Path(__file__).parents[-1]))  # = first ?
sys.path.insert(0, os.path.join(os.path.dirname(__file__), *names))  # = first ?
sys.path.insert(0, "app" if names else "lib")  # = first ?
sys.path.insert(0, names or str(Path(__file__).parent))  # = first ?
sys.path.insert(0, make(__file__))  # = first ?
sys.path.insert(0, "app" "/inner")  # = first ?
"#,
        );
    }

    #[test]
    fn folders_with_a_name() {
        check(
            r#"
import os, sys
from pathlib import Path
from other import FAR
ROOT = Path(__file__).resolve().parents[2]
APP: Path = ROOT / "app"
LIB = "lib"
OWN = OWN / "app"
TWO = "app"
TWO = "lib"
def test_a(tmp_path, given=ROOT):
    inner = os.path.join(str(APP), "inner")
    sys.path.insert(0, inner)  # = first app/inner
    sys.path.insert(0, str(ROOT))  # = first .
    sys.path.insert(0, str(ROOT / LIB))  # = first lib
    sys.path.insert(0, str(given))  # = first ?
    sys.path.insert(0, str(tmp_path))  # = first ?
    for each in [APP]:
        sys.path.insert(0, str(each))  # = first ?
sys.path.insert(0, OWN)  # = first ?
sys.path.insert(0, TWO)  # = first ?
sys.path.insert(0, FAR)  # = first ?
sys.path.insert(0, ROOT.gone)  # = first ?
"#,
        );
    }

    #[test]
    fn places_of_the_folders() {
        check(
            r#"
import sys
import sys as _sys
import sys as runtime
_sys.path.insert(0, "app")  # = first app
runtime.path.insert(0, "app")  # = first app
monkeypatch.syspath_prepend("app")  # = first app
sys.path.append("app")  # = last app
sys.path.append(far)  # = last ?
sys.path.insert(1, "app")  # = unknown app
sys.path.insert(len(sys.path), "app")  # = unknown app
sys.path.pop(0)  # = unknown ?
sys.path.remove("app")  # = unknown ?
del sys.path[0]  # = unknown ?
sys.path = ["app"] + sys.path  # = unknown ?
sys.path[:0] = ["app"]  # = unknown ?
monkeypatch.setattr(sys, "path", ["app"])  # = unknown ?
patch("sys.path", ["app"])  # = unknown ?
from sys import argv, path  # = unknown ?
from sys import argv
folders = sys.path  # = unknown ?
folders = sys.path[1:]
sys.path += ["app"]  # = last ?
sys.path.extend(["app"])  # = last ?
if "app" in sys.path or sys.path == [] or sys.path[0] == "app": ...
own.path.insert(0, "app")
"#,
        );
    }

    #[test]
    fn words_that_can_change_the_folders() {
        for text in [
            "sys.path",
            "_sys.path[0]",
            "patch('sys.path')",
            "import sys as runtime",
            "from sys import argv, path\n",
            "from sys import (\n    argv,\n    path,\n)",
            "setattr(sys, \"path\", [])",
            "setattr(sys, 'path', [])",
            "monkeypatch.syspath_prepend('app')",
            "import sys\nsystem = sys.argv\nsys.path",
        ] {
            assert!(is_changing(text), "{text}");
        }
        for text in [
            "",
            "import sys",
            "sys.path_hooks",
            "system.path",
            "os.path",
            "from sys import argv\npath = argv",
            "setattr(sys, 'argv', [])",
        ] {
            assert!(!is_changing(text), "{text}");
        }
    }

    #[test]
    fn a_folder_that_doubles_with_every_name() {
        let double = |at| format!("F{at} = os.path.join(F{0}, F{0})\n", at + 1);
        let all: String = (0..50).map(double).collect();
        check(&format!("{all}sys.path.insert(0, F0)  # = first ?\n"));
    }

    /// Without this folder the module is not there, or it is another one.
    #[test]
    fn errors_behind_a_new_folder() {
        let put = "import sys\nsys.path.insert(0, 'app')\n";
        let test = format!("{put}from stock import Cart\nCart.gone\n");
        let files = [
            ("app/stock.py", "class Cart: ...\n"),
            ("test_a.py", &*test),
            ("stock.py", "class Cart:\n    gone = 1\n"),
        ];
        for files in [&files[..2], &files] {
            let project = Project::new(files);
            let context = project.context();
            let asked = [("test_a.py", None)];
            let found = looks(&asked, |first, next| diagnostics(&context, first, next));
            let (checked, open) = answer(found.unwrap());
            assert!(open.is_empty());
            let [Checked::Analysed(found)] = &checked[..] else {
                panic!("the file is checked");
            };
            let found = found.iter().map(|found| found.span.from.line());
            assert_eq!(found.collect::<Vec<_>>(), [4]);
        }
    }
}
