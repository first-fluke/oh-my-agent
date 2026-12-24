//! What the language server cannot judge: the words of an answer that is open, what only the engine finds, and
//! what it takes to find it.
//!
//! The cases stand in `traps/definitions.txt`. In their texts `~` stands in front of the name that is asked about,
//! and `^` in front of each declaration that the answer has to have. A text without `=== path` is that of `a.ts`.
//! What stands in the library is named by its file.

use std::collections::BTreeSet;
use std::fmt::Write;

use super::case::NO_LIMITS;
use super::*;

#[test]
fn small_cases() {
    let cases = include_str!("../../../traps/definitions.txt");
    let cases: Vec<_> = cases.split("##### ").skip(1).collect();
    let wrong: String = std::thread::scope(|scope| {
        let parts = cases.chunks(cases.len().div_ceil(4));
        let parts = parts
            .map(|part| scope.spawn(|| part.iter().map(|case| compare(case)).collect::<String>()));
        let parts: Vec<_> = parts.collect();
        parts.into_iter().map(|part| part.join().unwrap()).collect()
    });
    assert!(wrong.is_empty(), "{wrong}");
}

/// What is wrong in the answer to one case.
fn compare(case: &str) -> String {
    let (title, case) = case.split_once('\n').unwrap();
    // What else there is to say about the answer, each in a line of its own.
    let says = |line: &&str| {
        let begins = [
            "open: ",
            "leads to ",
            "lists all files",
            "searches all files",
            "loads ",
        ];
        begins.iter().any(|begin| line.starts_with(begin))
    };
    let wanted: Vec<_> = case.lines().take_while(says).collect();
    let rest = wanted
        .iter()
        .fold(case, |rest, line| &rest[line.len() + 1..]);
    let text = match rest.starts_with("=== ") {
        true => format!("\n{rest}"),
        false => format!("\n=== a.ts\n{rest}"),
    };
    let (mut files, mut asked, mut declared) = (Vec::new(), None, BTreeSet::new());
    for part in text.split("\n=== ").skip(1) {
        let (path, text) = part.split_once('\n').unwrap();
        let (mut bare, mut at) = (String::new(), Position::START);
        for one in text.chars() {
            let path = ProjectPath::new(path).unwrap();
            let (line, column) = match one {
                '~' => {
                    asked = Some(Place { path, at });
                    continue;
                }
                '^' => {
                    let path = Location::Project(path);
                    declared.insert(Declaration { path, at });
                    continue;
                }
                '\n' => (at.line() + 1, 1),
                _ => (at.line(), at.column() + 1),
            };
            at = Position::new(line, column).unwrap();
            bare.push(one);
        }
        files.push((path, bare));
    }
    let files: Vec<_> = files
        .iter()
        .map(|(path, text)| (*path, text.as_str()))
        .collect();
    let folder = Folder::new(&files);
    let context = folder.context();
    context.set_limits(NO_LIMITS);
    let (disk, texts) = (Disk::new(&context), Texts::new(&context));
    let mut compiler = Compiler::start(&context, &disk).unwrap();
    let own = Own::new(&disk);
    let configs = Configs::new(&disk, &own, compiler.is_exact());
    let ways = Ways::new(&disk, &own, &configs, &texts);
    let search = Search::new(&context, &disk, &own, &configs, &ways);
    let Said {
        declared: found,
        open,
    } = {
        let all = search.all(&mut compiler, &[asked.expect(title)]);
        all.unwrap().remove(0)
    };
    let level = match compiler.programs()[0].level {
        Level::Files => None,
        Level::Library => Some("loads the library"),
        Level::Browser => Some("loads the browser"),
        _ => Some("loads everything"),
    };
    let is_listed = disk.listing(disk.root()).is_some();
    let is_searched = !search.adding.borrow().is_empty();
    drop(compiler);
    context.finish();
    let said = open
        .iter()
        .map(|open| format!("open: {:?}: {}", open.why, open.message));
    // Those in installed packages lie in the folder, too, and the others in the library.
    let root = std::fs::canonicalize(folder.root().path()).unwrap();
    let mut library = BTreeSet::new();
    let found = found.into_iter().filter_map(|mut one| {
        if let Location::Outside(path) = &one.path {
            let Ok(inside) = path.strip_prefix(&root) else {
                let file = path.file_name().unwrap().to_string_lossy().into_owned();
                library.insert(format!("leads to {file}"));
                return None;
            };
            let inside = inside.to_string_lossy().replace('\\', "/");
            one.path = Location::Project(ProjectPath::new(&inside).unwrap());
        }
        Some(one)
    });
    let found: BTreeSet<_> = found.collect();
    let said = said.chain(library);
    let said = said.chain(is_listed.then(|| "lists all files".to_owned()));
    let said = said.chain(is_searched.then(|| "searches all files".to_owned()));
    let said: Vec<_> = said.chain(level.map(str::to_owned)).collect();
    let mut out = String::new();
    if found != declared || said != wanted {
        writeln!(
            out,
            "##### {title}\n{}\n{rest}found: {found:?}\n",
            said.join("\n")
        )
        .unwrap();
    }
    out
}
