//! For which files Git has another text than the disk, although nobody has changed them.
//!
//! At a checkout Git can send a text through a program (`filter`) or write it in another encoding
//! (`working-tree-encoding`). Lines in files with the name `.gitattributes`, and in some others, say for which files.
//! They are read like those of `.gitignore`. Other lines are no matter here: they change the ends of lines, and with
//! these the size of a file, or put something in the place of `$Id$`.

use std::env;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use memchr::memmem;

use crate::ProjectPath;
use crate::git::Repository;
use crate::gitignore::Gitignore;
use crate::settings::{self, Setting};

/// Any folder can have a file with this name.
pub(crate) const ATTRIBUTES: &str = ".gitattributes";

/// Where the settings of the system lie, and its attributes: for the Git of Apple, of Homebrew on new and old Macs, and of
/// MacPorts.
const SYSTEM: [&str; 4] = [
    "/etc",
    "/opt/homebrew/etc",
    "/usr/local/etc",
    "/opt/local/etc",
];

/// The Git of Apple has more settings where its programs lie.
const APPLE: [&str; 2] = [
    "/Library/Developer/CommandLineTools/usr/share/git-core/gitconfig",
    "/Applications/Xcode.app/Contents/Developer/usr/share/git-core/gitconfig",
];

/// With these Git reads other settings or attributes than those in its files.
const ELSEWHERE: [&str; 3] = [
    "GIT_CONFIG_COUNT",
    "GIT_CONFIG_PARAMETERS",
    "GIT_ATTR_SOURCE",
];

/// So many files with settings can name each other. Behind them is one that names itself.
const MOST_SETTINGS: usize = 50;

/// The lines that count for the files of a worktree.
#[derive(Debug, Default)]
pub(crate) struct Attributes {
    /// The folders in which the lines stand, with a slash behind, from the top of the worktree on, and what the lines
    /// fit. All of it is in small letters, because Git does not care about them on a Mac.
    lines: Vec<(String, Gitignore)>,
}

impl Attributes {
    /// The lines in the files of these folders, and in those that count for the whole worktree. Nothing when it is not
    /// sure what Git would read.
    pub(crate) fn read(top: &Path, folders: &[String], repository: &Repository) -> Option<Self> {
        let mut all = Self::default();
        for folder in folders {
            all.add(&top.join(folder).join(ATTRIBUTES), folder)?;
        }
        for file in for_everything(repository, &settings::folders()?)? {
            all.add(&file, "")?;
        }
        Some(all)
    }

    fn add(&mut self, file: &Path, folder: &str) -> Option<()> {
        let lines = lines(&read(file)?)?;
        if !lines.is_empty() {
            let folder = folder.to_ascii_lowercase();
            self.lines.push((folder, Gitignore::new(lines)));
        }
        Some(())
    }

    /// Can Git have another text for this file than the disk? `prefix` leads from the top of the worktree to the project.
    pub(crate) fn can_differ(&self, prefix: &str, path: &ProjectPath) -> bool {
        if self.lines.is_empty() {
            return false;
        }
        let path = format!("{prefix}{path}").to_ascii_lowercase();
        self.lines.iter().any(|(folder, lines)| {
            let path = path.strip_prefix(folder);
            path.is_some_and(|path| lines.ignore(path, false).is_some())
        })
    }
}

/// What is in a file. That is nothing when there is none.
fn read(file: &Path) -> Option<Vec<u8>> {
    match std::fs::read(file) {
        Ok(text) => Some(text),
        Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
            Some(Vec::new())
        }
        Err(_) => None,
    }
}

/// The patterns of all lines that name a program or an encoding, whatever they say about it. Nothing when one of them is
/// more than a pattern: a name for several attributes, or a path in quotes.
fn lines(text: &[u8]) -> Option<Vec<u8>> {
    let text = text.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(text);
    let mut patterns = Vec::new();
    for line in text.split(|&byte| byte == b'\n') {
        let line = line.trim_ascii();
        let end = line.iter().position(u8::is_ascii_whitespace);
        let (pattern, attributes) = line.split_at(end.unwrap_or(line.len()));
        let names = ["filter", "working-tree-encoding"];
        let has = |name: &str| memmem::find(attributes, name.as_bytes()).is_some();
        match pattern.first() {
            None | Some(b'#') => {}
            _ if !names.into_iter().any(has) => {}
            Some(b'[' | b'"' | b'!') => return None,
            Some(_) => {
                patterns.extend(pattern.to_ascii_lowercase());
                patterns.push(b'\n');
            }
        }
    }
    Some(patterns)
}

/// The files with attributes that count for all files of the repository: its own one, and those of the user and of the
/// system. A setting can name another one, also in a file that other settings include. Whether the condition for that
/// holds is not asked here, so there can be too many. Nothing when one cannot be found.
fn for_everything(repository: &Repository, [home, own]: &[PathBuf; 2]) -> Option<Vec<PathBuf>> {
    if ELSEWHERE.iter().any(|name| env::var_os(name).is_some()) {
        return None;
    }
    let mut waiting: Vec<_> = APPLE.map(PathBuf::from).into();
    waiting.extend(SYSTEM.map(|folder| Path::new(folder).join("gitconfig")));
    waiting.extend([own.join("config"), home.join(".gitconfig")]);
    let others = ["GIT_CONFIG_SYSTEM", "GIT_CONFIG_GLOBAL"];
    waiting.extend(
        others
            .into_iter()
            .filter_map(env::var_os)
            .map(PathBuf::from),
    );
    waiting.extend(repository.settings());
    let mut found = vec![repository.attributes(), own.join("attributes")];
    found.extend(SYSTEM.map(|folder| Path::new(folder).join("gitattributes")));
    let mut number = 0;
    while let Some(next) = waiting.pop() {
        number += 1;
        if number > MOST_SETTINGS {
            return None;
        }
        for Setting {
            section,
            name,
            value,
        } in settings::parse(&read(&next)?)?
        {
            match (section.as_str(), name.as_str()) {
                ("core", "attributesfile") => {
                    let file = settings::file(&value, home)?;
                    found.push(Some(file).filter(|file| file.is_absolute())?);
                }
                ("include" | "includeif", "path") => {
                    waiting.push(next.parent()?.join(settings::file(&value, home)?));
                }
                // They can lie in a commit.
                ("attr", _) => return None,
                _ => {}
            }
        }
    }
    Some(found)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Project;

    #[test]
    fn lines_that_name_a_program_or_an_encoding() {
        let differs = |text: &str, path: &str| {
            let lines = Gitignore::new(lines(text.as_bytes())?);
            let all = Attributes {
                lines: vec![("app/".to_owned(), lines)],
            };
            Some(all.can_differ("App/", &ProjectPath::of_disk(path)))
        };
        let cases = [
            // The lines, paths of files that can differ, and others.
            (
                "*.a filter=lfs diff=lfs merge=lfs -text",
                "x.a b/x.A",
                "x.b",
            ),
            ("*.a text eol=lf diff\n* text=auto", "", "x.a"),
            (
                "\u{feff}*.a\tworking-tree-encoding=UTF-16\r\n",
                "x.a",
                "x.b",
            ),
            ("*.a filter=x\n*.a -filter", "x.a", ""),
            ("  /b/*.a !filter", "b/x.a", "x.a b/b/x.a"),
            ("b/** filter=x", "b/x b/c/x", "x"),
            ("b filter=x\n# *.a filter=x", "b c/b", "b/x x.a"),
            ("filter.a text\n\n", "", "filter.a"),
            ("[attr]lfs diff\n*.a lfs", "", "x.a"),
        ];
        for (text, different, same) in cases {
            for (paths, expected) in [(different, true), (same, false)] {
                for path in paths.split_whitespace() {
                    assert_eq!(differs(text, path), Some(expected), "{text}: {path}");
                }
            }
        }
        for unsure in [
            "[attr]a filter=x",
            "\"a b\" filter=x",
            "!a filter=x",
            "[ab].c filter",
        ] {
            assert_eq!(differs(unsure, "x"), None, "{unsure}");
        }
    }

    #[test]
    fn the_files_that_count_for_everything() {
        let project = Project::new(&[
            (".git/HEAD", ""),
            (
                ".git/config",
                "[core]\nbare = false\n[include]\npath = more/one",
            ),
            (".git/more/one", "[includeIf \"onbranch:x\"]\npath = ../two"),
            (".git/two", "[core]\nattributesFile = ~/three"),
            ("home/.gitconfig", "[core]\nattributesFile = ~/four"),
            ("home/.config/git/config", "[core]\nattributesFile = ~/five"),
        ]);
        let root = project.root().path();
        let repository = Repository::at(root).unwrap();
        let folders = [root.join("home"), root.join("home/.config/git")];
        let all = || {
            let all = for_everything(&repository, &folders)?.into_iter();
            let inside = all.filter_map(|file| {
                Some(file.strip_prefix(root).ok()?.to_str()?.replace('\\', "/"))
            });
            let mut inside: Vec<_> = inside.collect();
            inside.sort();
            Some(inside)
        };
        let expected = [
            ".git/info/attributes",
            "home/.config/git/attributes",
            "home/five",
            "home/four",
            "home/three",
        ];
        assert_eq!(all().unwrap(), expected);
        for unsure in [
            "[include]\npath = two",
            "[core]\nattributesFile = three",
            "[core]\nattributesFile = ~you/three",
            "[attr]\ntree = HEAD",
            "[include]\npath = ~you/two",
            "[",
        ] {
            project.write(".git/two", unsure);
            assert_eq!(all(), None, "{unsure}");
        }
        project.write(".git/two", "[include]\npath = nothing");
        assert_eq!(all().unwrap().len(), 4);
    }
}
