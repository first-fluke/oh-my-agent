//! Paths as the compiler writes them, and what lies there.
//!
//! The compiler names every file by its absolute path, with `/` on all systems and without `.` and `..`.
//! Configs and packages can lie outside of the project, so everything about them uses such paths.

use std::path::Path;
use std::sync::{Arc, OnceLock};

use memchr::memrchr;
use oma_code_core::{Context, ProjectPath, Refusal, SourceText};

use crate::folders::{Folders, Kind};
use crate::known::Known;
use crate::parts;

/// The path that `written` means in a folder.
pub fn join(folder: &str, written: &str) -> String {
    let folder = if is_absolute(written) { "" } else { folder };
    let root = drive(if folder.is_empty() { written } else { folder });
    let mut out = String::with_capacity(folder.len() + 1 + written.len());
    let above = if is_plain(folder) {
        out.push_str(folder);
        ""
    } else {
        out.push_str(root);
        folder.strip_prefix(root).unwrap_or(folder)
    };
    let inside = written.strip_prefix(root).unwrap_or(written);
    for part in above.split('/').chain(inside.split('/')) {
        match part {
            "" | "." => {}
            ".." => out.truncate(out.rfind('/').unwrap_or(0).max(root.len())),
            name => {
                if out.len() > root.len() {
                    out.push('/');
                }
                out.push_str(name);
            }
        }
    }
    out
}

/// Is it certain that this path is as [`join`] would write it? Nearly every folder is.
fn is_plain(folder: &str) -> bool {
    let mut pairs = folder.as_bytes().windows(2);
    let is_odd = |pair: &[u8]| pair[0] == b'/' && matches!(pair[1], b'/' | b'.');
    !folder.is_empty() && !folder.starts_with('.') && !folder.ends_with('/') && !pairs.any(is_odd)
}

/// The beginning of an absolute path: `/`, or `C:/`. Empty for a relative one.
fn drive(path: &str) -> &str {
    match path.as_bytes() {
        [b'/', ..] => &path[..1],
        [letter, b':', b'/', ..] if letter.is_ascii_alphabetic() => &path[..3],
        _ => "",
    }
}

pub fn is_absolute(path: &str) -> bool {
    !drive(path).is_empty()
}

/// The folder a path lies in; nothing for the root of the disk.
pub fn folder(path: &str) -> Option<&str> {
    let root = drive(path).len();
    let at = memrchr(b'/', path.as_bytes())?;
    let (above, name) = (&path[..at], &path[at + 1..]);
    match above.len() {
        length if length >= root => Some(above),
        _ if name.is_empty() => None,
        _ => Some(&path[..root]),
    }
}

/// The last part of a path.
pub fn name(path: &str) -> &str {
    memrchr(b'/', path.as_bytes()).map_or(path, |at| &path[at + 1..])
}

/// This path and all folders above it, the nearest first.
pub fn upward(path: &str) -> impl Iterator<Item = &str> {
    std::iter::successors(Some(path), |path| folder(path))
}

/// Does it lie in this folder, or somewhere below?
pub fn is_below(path: &str, folder: &str) -> bool {
    let rest = path.strip_prefix(folder);
    rest.is_some_and(|rest| folder.ends_with('/') || rest.starts_with('/'))
}

/// The path of a file in a project with this folder; nothing for one that lies elsewhere.
pub fn inside(root: &str, full: &str) -> Option<ProjectPath> {
    if full == root {
        return Some(ProjectPath::root());
    }
    let inside = is_below(full, root).then(|| &full[root.len()..])?;
    ProjectPath::new(inside.trim_start_matches('/')).ok()
}

/// Is it a part of an installed package?
pub fn is_installed(path: &str) -> bool {
    path.split('/').any(|part| part == "node_modules")
}

/// How folders are called into which builds write.
pub const OUTPUTS: [&str; 8] = ["dist", "build", "out", "lib", "es", "esm", "cjs", "umd"];

/// Does it lie in a folder that is called so? People write source into some of those as well, so this is for files
/// that Git ignores.
pub fn is_in_output(path: &str) -> bool {
    let mut folders = folder(path).unwrap_or_default().split('/');
    folders.any(|folder| OUTPUTS.contains(&folder))
}

/// Has this file nothing but declarations?
pub fn is_declaration(path: &str) -> bool {
    let endings = [".d.ts", ".d.mts", ".d.cts"];
    endings.iter().any(|ending| path.ends_with(ending))
}

/// A path without the ending of a source file: `src/cart` for `src/cart.d.mts`.
pub fn bare(path: &str) -> &str {
    let Some((rest, ending)) = path.rsplit_once('.') else {
        return path;
    };
    match ending.strip_prefix(['c', 'm']).unwrap_or(ending) {
        "ts" | "tsx" | "js" | "jsx" => rest.strip_suffix(".d").unwrap_or(rest),
        _ => path,
    }
}

/// The disk during one question: what was looked up once stays as it was.
pub struct Disk<'c> {
    context: &'c Context,
    folders: Arc<Folders>,
    links: Known<Option<ProjectPath>>,
    files: OnceLock<Vec<ProjectPath>>,
}

/// Endings of files with source, in the order in which the compiler tries them.
pub const ENDINGS: [&str; 11] = [
    ".ts", ".tsx", ".d.ts", ".mts", ".cts", ".d.mts", ".d.cts", ".js", ".jsx", ".mjs", ".cjs",
];

/// Try replacing a source ending before appending one. Most import paths have no ending to replace.
fn source_paths(path: &str) -> impl Iterator<Item = String> {
    let stem = bare(path);
    let same = path.ends_with(".json").then(|| path.to_owned());
    let bases = [Some(stem), (stem != path).then_some(path)];
    let tries = bases.into_iter().flatten().flat_map(with_ending);
    same.into_iter().chain(tries)
}

fn with_ending(path: &str) -> impl Iterator<Item = String> {
    ENDINGS.iter().map(move |ending| format!("{path}{ending}"))
}

impl<'c> Disk<'c> {
    pub fn new(context: &'c Context) -> Self {
        let root = with_slashes(context.root().path());
        Self {
            context,
            folders: Arc::new(Folders::new(root, context.reader())),
            links: Known::default(),
            files: OnceLock::new(),
        }
    }

    /// All files of the project in the order of their paths. To list them costs more than to say where a name
    /// is declared, so nobody asks for them without need.
    pub fn files(&self) -> &[ProjectPath] {
        self.files.get_or_init(|| {
            // Without a list the question is over, and whoever checks that next says so.
            let files = self.context.files().map(|files| parts(files).0);
            files.unwrap_or_default()
        })
    }

    /// Every `package.json`. A question about the files `near` need not visit each folder for that, see [`Context::named`].
    pub fn manifests(&self, near: &[ProjectPath]) -> Vec<ProjectPath> {
        const NAME: &str = "package.json";
        if near.is_empty() {
            let files = self.files().iter();
            return files.filter(|file| file.name() == NAME).cloned().collect();
        }
        let files = self.context.named(&[NAME], near);
        let mut files = files.map(|found| parts(found).0).unwrap_or_default();
        files.retain(|file| file.name() == NAME);
        files
    }

    /// What `look` finds in the texts of these files, which several threads read. Nothing for those that nobody can read.
    pub fn look_into<T: Send>(
        &self,
        files: &[ProjectPath],
        look: impl Fn(&str) -> T + Sync,
    ) -> Vec<Option<T>> {
        let look = |_: &ProjectPath, text: &SourceText| Some(look(text.as_str()));
        let seen = self.context.look_into(files, look).unwrap_or_default();
        seen.into_iter().map(|seen| seen.ok().flatten()).collect()
    }

    /// The folder of the project.
    pub fn root(&self) -> &str {
        self.folders.root()
    }

    /// What lies where, for the compiler with its threads.
    pub fn folders(&self) -> &Arc<Folders> {
        &self.folders
    }

    /// How the compiler calls a file of the project.
    pub fn full(&self, path: &ProjectPath) -> String {
        let root = self.root();
        let is_apart = !path.as_str().is_empty() && !root.ends_with('/');
        let slash = if is_apart { "/" } else { "" };
        [root, slash, path.as_str()].concat()
    }

    /// The file of the project with this absolute path; nothing for one that lies elsewhere.
    pub fn inside(&self, full: &str) -> Option<ProjectPath> {
        inside(self.root(), full)
    }

    pub fn is_file(&self, full: &str) -> bool {
        self.folders.kind(full) == Kind::File
    }

    pub fn is_folder(&self, full: &str) -> bool {
        self.folders.kind(full) == Kind::Folder
    }

    /// The names of everything in a folder, in lower case. Nothing where nobody may list it.
    pub fn names(&self, full: &str) -> Option<Vec<String>> {
        self.folders.names(full)
    }

    /// Can something lie at this path, whatever its ending is? Nearly every file that is not there lies in a folder that is
    /// not there either.
    pub fn can_have(&self, path: &str) -> bool {
        folder(path).is_none_or(|at| self.is_folder(at)) && self.folders.can_have(path)
    }

    /// The source file at a path, which can lack its ending or name a folder.
    pub fn source(&self, path: &str) -> Option<String> {
        if !self.folders.can_have(path) {
            return None;
        }
        let is_file = |path: &String| self.is_file(path);
        source_paths(path).find(is_file).or_else(|| {
            let index = self.is_folder(path).then(|| join(path, "index"))?;
            with_ending(&index).find(is_file)
        })
    }

    /// Is there a folder in which the compiler looks for the packages of this file?
    pub fn has_packages(&self, file: &str) -> bool {
        let mut folders = upward(file).skip(1);
        folders.any(|folder| self.is_folder(&join(folder, "node_modules")))
    }

    /// All files of the project, when they are listed already and that says what is in this folder. The list
    /// has nothing about packages in `node_modules`, and nothing about what lies around the project.
    pub fn listing(&self, folder: &str) -> Option<&[ProjectPath]> {
        let root = self.root();
        let inside = folder.strip_prefix(root).unwrap_or_default();
        let is_part = folder == root || is_below(folder, root);
        let files = self.files.get();
        let files = files.filter(|_| is_part && !is_installed(inside));
        files.map(Vec::as_slice)
    }

    /// Has the listing this file?
    pub fn is_listed(&self, path: &ProjectPath) -> bool {
        self.files().binary_search(path).is_ok()
    }

    /// Is this file of the listing one that Git ignores?
    pub fn is_ignored(&self, path: &ProjectPath) -> bool {
        self.context.is_ignored(path)
    }

    /// What a link leads to, when that lies in the project. Nothing for what is no link.
    pub fn link(&self, full: &str) -> Option<ProjectPath> {
        self.links.get(full, || {
            let is_link = std::fs::symlink_metadata(full).is_ok_and(|data| data.is_symlink());
            let to = is_link.then(|| self.context.root().locate(full).ok());
            to.flatten()
        })
    }

    /// The path of a file as the disk has it, also where that does not tell upper from lower case.
    pub fn spelled(&self, path: &ProjectPath) -> Option<ProjectPath> {
        self.context.root().locate(path.as_str()).ok()
    }

    /// The path of a folder without links on the way. The compiler knows an installed package by it.
    pub fn real(&self, folder: &str) -> String {
        self.folders.real(folder)
    }

    /// The text of a file, wherever it lies. It is the same for all parts of the question.
    ///
    /// # Errors
    /// The file does not exist or cannot be read.
    pub fn text(&self, full: &str) -> Result<Arc<SourceText>, Refusal> {
        self.context.read_outside(Path::new(full))
    }
}

pub fn with_slashes(path: &Path) -> String {
    let text = path.to_string_lossy();
    if cfg!(windows) {
        text.replace('\\', "/")
    } else {
        text.into_owned()
    }
}

#[cfg(test)]
mod tests {
    use oma_code_core::testing::Project;

    use super::*;

    #[test]
    fn source_paths_in_order_without_repeats() {
        let cart = ENDINGS.map(|end| format!("cart{end}"));
        assert_eq!(source_paths("cart").collect::<Vec<_>>(), cart);
        let more = ENDINGS.map(|end| format!("cart.js{end}"));
        assert!(source_paths("cart.js").eq(cart.into_iter().chain(more)));
        let json = ENDINGS.map(|end| format!("cart.json{end}"));
        assert!(source_paths("cart.json").eq(["cart.json".to_owned()].into_iter().chain(json)));
    }

    #[test]
    fn a_path_in_a_folder() {
        assert_eq!(join("/r/a", "../b/./c.ts"), "/r/b/c.ts");
        assert_eq!(join("/r/a", "/x//y/"), "/x/y");
        assert_eq!(join("/r/a", "."), "/r/a");
        assert_eq!(join("/", "a"), "/a");
        assert_eq!(join("/r", "../../.."), "/");
        assert_eq!(join("C:/r", "../b"), "C:/b");
        assert_eq!(join("C:/r", "D:/b"), "D:/b");
        assert_eq!(join("a", "../../b"), "b");
        assert_eq!(join("/r/../a/", "b"), "/a/b");
        assert_eq!(join("/r/.a//b", "../c"), "/r/.a/c");
        assert_eq!(join("./a", "b"), "a/b");
        assert_eq!(join("", "./b/"), "b");
        assert_eq!(join("a/..", ""), "");
        assert_eq!(join("C:/", "../b"), "C:/b");
        assert_eq!(join("C:/r", ".."), "C:/");
    }

    #[test]
    fn parts_of_a_path() {
        let all: Vec<_> = upward("/r/a/b.ts").collect();
        assert_eq!(all, ["/r/a/b.ts", "/r/a", "/r", "/"]);
        let all: Vec<_> = upward("C:/r/a").collect();
        assert_eq!(all, ["C:/r/a", "C:/r", "C:/"]);
        assert_eq!(name("/r/a/b.ts"), "b.ts");
        assert!(is_below("/r/a", "/r") && is_below("/r", "/"));
        assert!(!is_below("/ra", "/r") && !is_below("/r", "/r"));
        assert!(is_absolute("C:/a") && is_absolute("/a") && !is_absolute("a:b"));
    }

    #[test]
    fn a_path_without_its_ending() {
        for path in ["a.ts", "a.d.ts", "a.mts", "a.d.cts", "a.tsx", "a.cjs", "a"] {
            assert_eq!(bare(path), "a", "{path}");
        }
        assert_eq!(bare("a.json"), "a.json");
        assert_eq!(bare("a.test.ts"), "a.test");
        assert_eq!(bare("../a.b/c"), "../a.b/c");
    }

    #[test]
    fn what_lies_on_the_disk() {
        let project = Project::new(&[("src/a.ts", "one")]);
        let context = project.context();
        let disk = Disk::new(&context);
        let file = disk.full(&ProjectPath::new("src/a.ts").unwrap());
        assert!(disk.is_file(&file) && !disk.is_folder(&file));
        assert!(disk.is_folder(folder(&file).unwrap()));
        assert_eq!(disk.text(&file).unwrap().as_str(), "one");
        assert_eq!(disk.inside(&file).unwrap().as_str(), "src/a.ts");
        assert_eq!(disk.inside(disk.root()), Some(ProjectPath::root()));
        assert_eq!(disk.inside(&format!("{}2/a.ts", disk.root())), None);
        let missing = join(disk.root(), "b.ts");
        assert!(!disk.is_file(&missing) && disk.text(&missing).is_err());
        assert_eq!(disk.link(&file), None);
        // A file that comes during the question does not change its answer.
        project.write("b.ts", "");
        assert!(!disk.is_file(&missing));
    }

    #[test]
    fn files_that_are_listed() {
        let project = Project::new(&[
            ("src/b.ts", ""),
            ("a.ts", ""),
            ("node_modules/kit/index.d.ts", ""),
        ]);
        let context = project.context();
        let disk = Disk::new(&context);
        let listed = |folder: &str| disk.listing(&join(disk.root(), folder)).map(<[_]>::len);
        // Nobody has asked for the files yet.
        assert_eq!(listed(""), None);
        let files: Vec<_> = disk.files().iter().map(ProjectPath::as_str).collect();
        assert_eq!(files, ["a.ts", "src/b.ts"]);
        assert_eq!((listed(""), listed("src")), (Some(2), Some(2)));
        assert_eq!((listed("node_modules/kit"), listed("..")), (None, None));
    }

    #[cfg(unix)]
    #[test]
    fn a_link_into_the_project() {
        let project = Project::new(&[("packages/ui/a.ts", ""), ("node_modules/x", "")]);
        let context = project.context();
        let disk = Disk::new(&context);
        let at = |name: &str| format!("{}/node_modules/{name}", disk.root());
        std::os::unix::fs::symlink("../packages/ui", at("ui")).unwrap();
        std::os::unix::fs::symlink("/", at("out")).unwrap();
        std::os::unix::fs::symlink("../gone", at("gone")).unwrap();
        assert_eq!(disk.link(&at("ui")).unwrap().as_str(), "packages/ui");
        assert_eq!(disk.link(&at("out")), None);
        assert_eq!(disk.link(&at("gone")), None);
        assert_eq!(disk.link(&at("x")), None);
    }
}
