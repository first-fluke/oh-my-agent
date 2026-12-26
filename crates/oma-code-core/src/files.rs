//! Which files a project has.

use std::fs::FileType;
use std::io::ErrorKind;
use std::path::Path;
use std::sync::Arc;

use crate::git::Repository;
use crate::gitignore::Gitignore;
use crate::threads::parallel_from;
use crate::{Context, Open, ProjectPath, Refusal, Why};

/// Where version control keeps its own data: no files of the project.
const STORES: [&str; 4] = [".git", ".hg", ".jj", ".svn"];

/// The files of a project, in the order of their paths.
#[derive(Debug, Default)]
pub(crate) struct Listed {
    /// What Git tracks, and what it would add.
    pub(crate) files: Vec<ProjectPath>,
    /// What Git ignores and a compiler reads all the same, see [`speaks_for_the_project`].
    pub(crate) ignored: Vec<ProjectPath>,
    /// Folders and files that could not be looked at.
    pub(crate) open: Vec<Open>,
}

/// Lists these files and folders, or the whole project when none is given; with `everything` also what Git
/// ignores.
///
/// Links are not followed. Left out are packages in `node_modules` that Git does not track, and other
/// worktrees of the same repository, which have the same files once more.
pub(crate) fn list(
    context: &Context,
    within: &[ProjectPath],
    everything: bool,
) -> Result<Listed, Refusal> {
    let walk = Walk::new(context, everything);
    let whole = [ProjectPath::root()];
    let within = if within.is_empty() { &whole } else { within };
    let mut all = Listed::default();
    let mut folders = Vec::new();
    for start in within {
        if context.root().absolute(start).is_file() {
            all.files.push(start.clone());
        } else {
            folders.push(walk.start(start));
        }
    }
    let mut repositories: Vec<_> = walk.repository.clone().into_iter().collect();
    let look = |folder: Folder, seen: &mut Seen| match context.check() {
        Ok(()) => walk.look(&folder, seen),
        Err(_) => Vec::new(),
    };
    for seen in parallel_from(folders, look) {
        all.files.extend(seen.listed.files);
        all.ignored.extend(seen.listed.ignored);
        all.open.extend(seen.listed.open);
        repositories.extend(seen.repositories);
    }
    context.check()?;
    all.open.sort_by(|one, other| one.path.cmp(&other.path));
    sort(&mut all.files);
    if !everything {
        for (at, repository) in &repositories {
            walk.add_tracked(at, repository, within, &mut all);
        }
    }
    sort(&mut all.ignored);
    Ok(all)
}

fn sort(files: &mut Vec<ProjectPath>) {
    files.sort_unstable();
    files.dedup();
}

/// Is this a file that a compiler reads for the whole project, although it was generated and Git ignores
/// it? Declarations of TypeScript can speak for everyone, its configs say which files belong together, and
/// Dart notes where its packages lie.
fn speaks_for_the_project(path: &str) -> bool {
    [
        ".d.ts",
        ".d.mts",
        ".d.cts",
        ".dart_tool/package_config.json",
    ]
    .iter()
    .any(|end| path.ends_with(end))
        || is_config(path.rsplit('/').next().unwrap_or(path))
}

/// TypeScript looks for these in each folder.
fn is_config(name: &str) -> bool {
    ["tsconfig.json", "jsconfig.json"]
        .iter()
        .any(|config| name.eq_ignore_ascii_case(config))
}

/// The rules for ignored files in one folder, and those around it. The nearest one that fits decides.
struct Rules {
    list: Gitignore,
    /// How long the path of its folder is, with the slash behind it.
    at: usize,
    above: Option<Arc<Self>>,
}

impl Rules {
    /// Those that a user has for all repositories.
    fn of_user(at: usize) -> Arc<Self> {
        Arc::new(Self {
            list: Gitignore::of_user(),
            at,
            above: None,
        })
    }

    /// Adds the rules in a file, if there are any.
    fn read(self: Arc<Self>, file: &Path, at: usize) -> Arc<Self> {
        let list = Gitignore::read(file);
        if list.is_empty() {
            return self;
        }
        Arc::new(Self {
            list,
            at,
            above: Some(self),
        })
    }

    fn ignore(&self, path: &str, is_folder: bool) -> bool {
        let mut all = std::iter::successors(Some(self), |rules| rules.above.as_deref());
        all.find_map(|here| here.list.ignore(&path[here.at..], is_folder))
            .unwrap_or(false)
    }
}

/// A folder on the way.
struct Folder {
    /// From the top, without a slash at the end.
    path: String,
    /// None when everything is listed.
    rules: Option<Arc<Rules>>,
    ignored: bool,
}

/// What a thread has seen on its way.
#[derive(Default)]
struct Seen {
    listed: Listed,
    repositories: Vec<(String, Repository)>,
}

struct Walk<'a> {
    context: &'a Context,
    /// The top of the repository that the project belongs to, or the root of the project outside of one.
    /// Paths in this module begin there, because the rules above the root count as well.
    top: &'a Path,
    /// What leads from there to the root: nothing, or like `packages/app/`.
    prefix: String,
    /// The repository, with the empty path as its folder.
    repository: Option<(String, Repository)>,
    everything: bool,
}

impl<'a> Walk<'a> {
    fn new(context: &'a Context, everything: bool) -> Self {
        let root = context.root().path();
        let found = root
            .ancestors()
            .find_map(|folder| Some((folder, Repository::at(folder)?)));
        let top = found.as_ref().map_or(root, |(top, _)| top);
        let inside = root.strip_prefix(top).unwrap_or(Path::new(""));
        let prefix = inside
            .iter()
            .flat_map(|name| [name.to_string_lossy(), "/".into()])
            .collect();
        Self {
            context,
            top,
            prefix,
            repository: found.map(|(_, repository)| (String::new(), repository)),
            everything,
        }
    }

    /// The folder in which a walk begins, with the rules of all folders above it.
    fn start(&self, folder: &ProjectPath) -> Folder {
        let path = format!("{}{}", self.prefix, folder.as_str());
        let path = path.trim_end_matches('/').to_owned();
        let rules = (!self.everything).then(|| self.rules_above(&path));
        Folder {
            path,
            rules,
            ignored: false,
        }
    }

    fn rules_above(&self, path: &str) -> Arc<Rules> {
        let mut rules = Rules::of_user(0);
        if let Some((_, repository)) = &self.repository {
            rules = rules.read(&repository.exclude(), 0);
        }
        let mut at = 0;
        for name in path.split('/').filter(|name| !name.is_empty()) {
            rules = rules.read(&self.top.join(&path[..at]).join(".gitignore"), at);
            let end = at + name.len();
            if rules.ignore(&path[..end], true) {
                // Somebody asks about a folder that is ignored, like a project below a home folder that is
                // a repository itself. The rules that ignore it say nothing about what is in it.
                return Rules::of_user(0);
            }
            at = end + 1;
        }
        rules
    }

    /// Lists one folder, and gives those inside of it.
    fn look(&self, folder: &Folder, seen: &mut Seen) -> Vec<Folder> {
        let mut inner = Vec::new();
        let full = self.top.join(&folder.path);
        let entries = match read_folder(&full) {
            Ok(entries) => entries,
            // What was there a moment ago and is gone now belongs to nobody.
            Err(error) if error.kind() == ErrorKind::NotFound => return inner,
            Err(error) => {
                if !folder.ignored {
                    let path = self.project_path(&folder.path);
                    let message = format!("cannot list {path}: {error}");
                    seen.listed
                        .open
                        .push(Open::file(path, Why::Unread, message));
                }
                return inner;
            }
        };
        let has = |name: &str| entries.iter().any(|entry| entry.name == name);
        if folder.ignored && (has("CACHEDIR.TAG") || has("pyvenv.cfg")) {
            // A cache, or the packages of Python.
            return inner;
        }
        let begin = if folder.path.is_empty() {
            String::new()
        } else {
            format!("{}/", folder.path)
        };
        let mut rules = folder.rules.clone();
        if has(".git")
            && !folder.path.is_empty()
            && let Some(other) = Repository::at(&full)
        {
            if let Some((_, own)) = &self.repository
                && other.is_other_worktree_of(own)
            {
                return inner;
            }
            // A submodule or another repository has rules of its own, and those around it end here.
            rules = rules.map(|_| Rules::of_user(begin.len()).read(&other.exclude(), begin.len()));
            if !folder.ignored {
                seen.repositories.push((begin.clone(), other));
            }
        }
        if has(".gitignore") {
            rules = rules.map(|rules| rules.read(&full.join(".gitignore"), begin.len()));
        }
        for Entry { name, kind, exact } in entries {
            let path = format!("{begin}{name}");
            let is_folder = kind.is_dir();
            let is_skipped = name == "node_modules" && !self.everything;
            if STORES.contains(&name.as_str()) || (is_folder && is_skipped) {
                continue;
            }
            let ignored = folder.ignored
                || rules
                    .as_ref()
                    .is_some_and(|all| all.ignore(&path, is_folder));
            if is_folder && exact {
                inner.push(Folder {
                    path,
                    rules: rules.clone(),
                    ignored,
                });
            } else if !exact && !ignored && (is_folder || kind.is_file()) {
                let path = self.project_path(&path);
                let message = format!("the name of {path} is not Unicode");
                seen.listed
                    .open
                    .push(Open::file(path, Why::Unread, message));
            } else if kind.is_file() && !ignored {
                seen.listed.files.push(self.project_path(&path));
            } else if exact
                && speaks_for_the_project(&path)
                && (kind.is_file() || is_config(&name) && full.join(&name).is_file())
            {
                // A link to a config counts like one.
                seen.listed.ignored.push(self.project_path(&path));
            }
        }
        inner
    }

    /// Adds the files that Git tracks although a rule ignores them. The walk has found all others.
    fn add_tracked(
        &self,
        folder: &str,
        repository: &Repository,
        within: &[ProjectPath],
        all: &mut Listed,
    ) {
        let Some(tracked) = repository.tracked() else {
            let message = "Git's index cannot be read: files that it tracks although a rule ignores \
                them can be missing";
            let path = self.project_path(folder.trim_end_matches('/'));
            all.open.push(Open::file(path, Why::Unread, message));
            return;
        };
        let more: Vec<_> = tracked
            .iter()
            .map(|file| format!("{folder}{file}"))
            .filter(|path| path.starts_with(&self.prefix))
            .map(|path| self.project_path(&path))
            .filter(|path| all.files.binary_search(path).is_err())
            .filter(|path| within.iter().any(|folder| path.is_within(folder)))
            // It can be deleted. And where the system does not care about upper and lower case, the disk
            // can have another spelling than Git: then the walk has found the file under that one.
            .filter_map(|path| self.context.root().locate(path.as_str()).ok())
            .filter(|path| self.context.root().absolute(path).is_file())
            .collect();
        if !more.is_empty() {
            all.ignored.retain(|path| !more.contains(path));
            all.files.extend(more);
            sort(&mut all.files);
        }
    }

    fn project_path(&self, path: &str) -> ProjectPath {
        ProjectPath::of_disk(path.strip_prefix(&self.prefix).unwrap_or_default())
    }
}

struct Entry {
    name: String,
    kind: FileType,
    /// Is the name written like this on the disk? Not when it is no Unicode.
    exact: bool,
}

fn read_folder(folder: &Path) -> std::io::Result<Vec<Entry>> {
    let entry = |entry: std::io::Result<std::fs::DirEntry>| {
        let entry = entry?;
        let (name, exact) = match entry.file_name().into_string() {
            Ok(name) => (name, true),
            Err(name) => (name.to_string_lossy().into_owned(), false),
        };
        Ok(Entry {
            name,
            kind: entry.file_type()?,
            exact,
        })
    };
    std::fs::read_dir(folder)?.map(entry).collect()
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use super::*;
    use crate::testing::Project;
    use crate::{Found, Root};

    /// Runs Git in a folder of the project, without the settings of whoever runs the tests.
    fn git(project: &Project, folder: &str, arguments: &str) -> String {
        let mut git = Command::new("git");
        for name in ["GIT_DIR", "GIT_INDEX_FILE", "GIT_WORK_TREE"] {
            git.env_remove(name);
        }
        let settings = ["user.name=t", "user.email=t@t", "init.defaultBranch=main"];
        git.args(settings.iter().flat_map(|setting| ["-c", setting]))
            .args(arguments.split(' '))
            .current_dir(project.root().path().join(folder));
        let output = git.output().unwrap();
        let complaint = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "git {arguments}: {complaint}");
        String::from_utf8(output.stdout).unwrap()
    }

    /// What Git says about the files of a worktree.
    fn known_to_git(project: &Project, folder: &str) -> Vec<String> {
        let arguments = "ls-files -z --cached --others --exclude-standard";
        let text = git(project, folder, arguments);
        let mut files: Vec<_> = text.split_terminator('\0').map(str::to_owned).collect();
        files.sort();
        files.dedup();
        files
    }

    fn list_in(context: &Context) -> Vec<String> {
        let listed = list(context, &[], false).unwrap();
        assert_eq!(listed.open, []);
        names(&listed.files)
    }

    fn names(files: &[ProjectPath]) -> Vec<String> {
        files.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn the_rules_count_without_git_too() {
        let project = Project::new(&[
            (".gitignore", "*.out\n/gen/\n!keep.out\n"),
            ("a.ts", ""),
            ("a.out", ""),
            ("keep.out", ""),
            ("gen/b.ts", ""),
            ("src/gen/c.ts", ""),
            ("src/.gitignore", "*.tmp\n!d.out\n"),
            ("src/d.out", ""),
            ("src/d.tmp", ""),
            ("node_modules/e/index.js", ""),
            (".github/f.yml", ""),
        ]);
        let expected = [
            ".github/f.yml",
            ".gitignore",
            "a.ts",
            "keep.out",
            "src/.gitignore",
            "src/d.out",
            "src/gen/c.ts",
        ];
        assert_eq!(list_in(&project.context()), expected);
    }

    #[test]
    fn the_files_are_those_that_git_knows() {
        let project = Project::new(&[
            (".gitignore", "*.out\ngen/\nnode_modules/\n"),
            ("a.ts", ""),
            ("tracked.out", ""),
            ("other.out", ""),
            ("gen/tracked.ts", ""),
            ("gen/other.ts", ""),
            ("gen/deleted.ts", ""),
            ("node_modules/tracked/index.js", ""),
            ("node_modules/other/index.js", ""),
            ("private.txt", ""),
            ("new/größe.ts", ""),
        ]);
        git(&project, "", "init -q");
        project.write(".git/info/exclude", "private.txt\n");
        git(&project, "", "add .");
        let tracked = "tracked.out gen/tracked.ts gen/deleted.ts node_modules/tracked/index.js";
        git(&project, "", &format!("add -f {tracked}"));
        let gone = project.root().path().join("gen/deleted.ts");
        std::fs::remove_file(gone).unwrap();
        project.write("untracked.ts", "");

        let mut expected = known_to_git(&project, "");
        assert!(expected.contains(&"tracked.out".to_owned()));
        assert!(!expected.contains(&"private.txt".to_owned()));
        expected.retain(|file| file != "gen/deleted.ts");
        assert_eq!(list_in(&project.context()), expected);

        // The other forms that an index can have: version 3, version 4, and in two parts.
        for form in [
            "add -N -f other.out",
            "update-index --index-version 4",
            "update-index --split-index",
        ] {
            git(&project, "", form);
            let mut expected = known_to_git(&project, "");
            expected.retain(|file| file != "gen/deleted.ts");
            assert_eq!(list_in(&project.context()), expected, "{form}");
        }
    }

    /// Lines that nobody would write, in a hundred folders, and what Git makes of them.
    #[test]
    fn rules_mean_what_git_says() {
        const PIECES: &str =
            r"a|b|a|b|.|-|*|*|**|**/|/**|?|/|/|[a-b]|[!a]|[]a]|\|[[:alpha:]-]|{a,b}| ";
        let pieces: Vec<_> = PIECES.split('|').collect();
        let mut state = 1_u32;
        let mut pick = |most: usize| {
            state = state.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            (state >> 16) as usize % most
        };
        let project = Project::new(&[]);
        for number in 0..100 {
            let mut line = || {
                let not = if pick(4) == 0 { "!" } else { "" };
                let line: String = (0..=pick(5)).map(|_| pieces[pick(pieces.len())]).collect();
                // Before 2.52 Git says that `a**/b` fits `ab`.
                let plain = line.split(['*', '?', '[', '\\']).next().unwrap_or_default();
                let is_clear = plain.is_empty() || plain.ends_with('/');
                let is_clear = is_clear || !line[plain.len()..].starts_with("**");
                is_clear.then(|| format!("{not}{line}\n"))
            };
            let lines: String = std::iter::repeat_with(&mut line)
                .flatten()
                .take(4)
                .collect();
            project.write(&format!("{number}/.gitignore"), &lines);
            for folder in ["", "a/", "b/", "a.b/", "a/a/", "a/b/", "b/a/b/"] {
                for name in ["ab", "a-", "-b", ".a", "ba.b"] {
                    project.write(&format!("{number}/{folder}{name}"), "");
                }
            }
        }
        git(&project, "", "init -q");
        let (ours, theirs) = (list_in(&project.context()), known_to_git(&project, ""));
        let differs = |path: &&String| !(ours.contains(path) && theirs.contains(path));
        let first = ours.iter().chain(&theirs).find(differs);
        let rules = first.map(|path| {
            let folder = path.split('/').next().unwrap_or_default();
            let file = project.root().path().join(folder).join(".gitignore");
            (path, std::fs::read_to_string(file).unwrap())
        });
        assert_eq!(rules, None);
        // Neither all nor nothing.
        assert!((1000..3000).contains(&ours.len()), "{}", ours.len());
    }

    #[test]
    fn an_index_that_nobody_can_read() {
        let project = Project::new(&[("a.ts", ""), (".git/HEAD", ""), (".git/index", "DIRC")]);
        let listed = list(&project.context(), &[], false).unwrap();
        assert_eq!(names(&listed.files), ["a.ts"]);
        assert_eq!(listed.open.len(), 1);
    }

    #[test]
    fn a_project_below_the_top_of_its_repository() {
        let project = Project::new(&[
            (".gitignore", "*.out\n/app/gen\n"),
            ("app/a.ts", ""),
            ("app/a.out", ""),
            ("app/tracked.out", ""),
            ("app/gen/b.ts", ""),
            ("app/.gitignore", "*.tmp\n"),
            ("app/b.tmp", ""),
            ("lib/tracked.out", ""),
        ]);
        git(&project, "", "init -q");
        git(&project, "", "add -f app/tracked.out lib/tracked.out");
        let root = Root::open(&project.root().path().join("app")).unwrap();
        let expected = known_to_git(&project, "app");
        assert_eq!(expected, [".gitignore", "a.ts", "tracked.out"]);
        assert_eq!(list_in(&project.context_in(root)), expected);
    }

    #[test]
    fn a_project_that_the_repository_around_it_ignores() {
        let project = Project::new(&[
            (".gitignore", "*\n"),
            ("work/app/.gitignore", "*.out\n"),
            ("work/app/a.ts", ""),
            ("work/app/a.out", ""),
        ]);
        git(&project, "", "init -q");
        let root = Root::open(&project.root().path().join("work/app")).unwrap();
        assert_eq!(list_in(&project.context_in(root)), [".gitignore", "a.ts"]);
    }

    #[test]
    fn other_repositories_inside() {
        let project = Project::new(&[
            (".gitignore", "*.out\n"),
            ("a.ts", ""),
            ("sub/.gitignore", "*.tmp\n"),
            ("sub/b.ts", ""),
            ("sub/b.out", ""),
            ("sub/b.tmp", ""),
            ("sub/tracked.tmp", ""),
        ]);
        git(&project, "", "init -q");
        git(&project, "sub", "init -q");
        git(&project, "sub", "add -f tracked.tmp");
        git(&project, "", "add a.ts");
        git(&project, "", "commit -q -m a --no-verify --no-gpg-sign");
        // Another worktree has the same files again.
        git(&project, "", "worktree add -q trees/one");
        let expected = [
            ".gitignore",
            "a.ts",
            "sub/.gitignore",
            "sub/b.out",
            "sub/b.ts",
            "sub/tracked.tmp",
        ];
        assert_eq!(list_in(&project.context()), expected);
        // And seen from there, it is a project like every other.
        let root = Root::open(&project.root().path().join("trees/one")).unwrap();
        assert_eq!(list_in(&project.context_in(root)), ["a.ts"]);
    }

    #[test]
    fn what_a_compiler_reads_although_git_ignores_it() {
        let project = Project::new(&[
            (
                ".gitignore",
                ".nuxt/\n*.gen.d.ts\nnode_modules/\n.venv/\n.dart_tool/\n",
            ),
            ("a.d.ts", ""),
            ("b.gen.d.ts", ""),
            (".nuxt/types/c.d.mts", ""),
            (".nuxt/c.ts", ""),
            (".nuxt/tsconfig.json", ""),
            (".nuxt/tsconfig.app.json", ""),
            ("node_modules/d/index.d.ts", ""),
            (".venv/pyvenv.cfg", ""),
            (".venv/lib/e.d.ts", ""),
            (".dart_tool/package_config.json", ""),
            (".dart_tool/version", ""),
        ]);
        let context = project.context();
        let Ok(Found::Complete(files)) = context.files() else {
            panic!("everything can be read");
        };
        let ignored = |path: &&ProjectPath| context.is_ignored(path);
        let ignored: Vec<_> = files.items().iter().filter(ignored).cloned().collect();
        let expected = [
            ".dart_tool/package_config.json",
            ".nuxt/tsconfig.json",
            ".nuxt/types/c.d.mts",
            "b.gen.d.ts",
        ];
        assert_eq!(names(&ignored), expected);
        assert_eq!(files.items().len(), expected.len() + 2);
    }

    #[test]
    fn only_some_places() {
        let project = Project::new(&[
            (".gitignore", "gen/\n*.out\n"),
            ("src/a.ts", ""),
            ("src/a.out", ""),
            ("src/deep/b.ts", ""),
            ("gen/c.ts", ""),
            ("gen/c.out", ""),
        ]);
        let context = project.context();
        let within = |paths: &[&str], everything| {
            let paths: Vec<_> = paths
                .iter()
                .map(|path| ProjectPath::of_disk(path))
                .collect();
            names(&list(&context, &paths, everything).unwrap().files)
        };
        assert_eq!(within(&["src"], false), ["src/a.ts", "src/deep/b.ts"]);
        assert_eq!(within(&["src/deep", "src/a.out", "src"], false).len(), 3);
        // Who names an ignored folder wants to see it.
        assert_eq!(within(&["gen"], false), ["gen/c.out", "gen/c.ts"]);
        assert_eq!(within(&[], true).len(), 6);
    }

    #[cfg(unix)]
    #[test]
    fn links_and_closed_folders() {
        use std::os::unix::fs::{PermissionsExt, symlink};

        let project = Project::new(&[("a.ts", ""), ("closed/b.ts", "")]);
        let root = project.root().path();
        symlink("a.ts", root.join("link.ts")).unwrap();
        symlink("a.ts", root.join("tsconfig.json")).unwrap();
        symlink("gone", root.join("jsconfig.json")).unwrap();
        symlink(".", root.join("again")).unwrap();
        let allow = |mode| std::fs::Permissions::from_mode(mode);
        std::fs::set_permissions(root.join("closed"), allow(0)).unwrap();
        let listed = list(&project.context(), &[], false).unwrap();
        std::fs::set_permissions(root.join("closed"), allow(0o700)).unwrap();
        // Whoever is allowed everything, like root in a container, can list it all the same.
        if names(&listed.files) != ["a.ts", "closed/b.ts"] {
            assert_eq!(names(&listed.files), ["a.ts"]);
            assert_eq!(listed.open[0].path.as_str(), "closed");
        }
        assert_eq!(names(&listed.ignored), ["tsconfig.json"]);
    }
}
