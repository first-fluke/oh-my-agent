//! What a question about a few files knows of the others, without a look into every folder.
//!
//! Each package of a project has a file with its settings, like `pyproject.toml`, and a question about one file has to know
//! where all of them lie. To look into every folder for that costs more than the rest of such a question. But what somebody
//! has added to Git stands in its index. What nobody has added yet is looked for where it can matter: above the files of the
//! question, above and beside the packages that are known, and in every folder there that is new.

use std::collections::HashSet;
use std::iter;
use std::path::Path;
use std::sync::Arc;

use crate::files::ShortWalk;
use crate::git::{Paths, Repository, Tracked};
use crate::place::is_called;
use crate::{Context, Found, ProjectPath, Refusal, parallel};

/// What Git tracks in a project, see [`Context::index`].
#[derive(Debug, Default)]
pub struct Index {
    /// The paths in the project, in their order.
    files: Arc<Paths>,
    /// The repositories that these are from, by what leads there from the top of the outermost one: nothing, or like
    /// `vendor/own/`.
    begins: Vec<String>,
}

impl Index {
    pub(crate) fn of(context: &Context) -> Option<Self> {
        let walk = ShortWalk::new(context);
        let (_, top, root) = walk.repository()?;
        let mut index = Self::default();
        index.add(context.tracked()?, String::new(), (top, root))?;
        Some(index.sorted())
    }

    /// The same with the repositories around these files of which the outermost one knows nothing.
    pub(crate) fn with_those_around(
        self: Arc<Self>,
        context: &Context,
        near: &[ProjectPath],
    ) -> Option<Arc<Self>> {
        let folders: HashSet<_> = near.iter().flat_map(|path| above(path.as_str())).collect();
        let inner = folders.iter().filter(|folder| !folder.is_empty());
        let mut inner = inner.map(|folder| context.root().path().join(folder).join(".git"));
        if !inner.any(|git| git.exists()) {
            return Some(self);
        }
        // When a rule ignores its folder, it is no part of the project.
        let walk = ShortWalk::new(context);
        let (_, top, root) = walk.repository()?;
        let (_, mut inner) = walk
            .files(|folder| folders.contains(&folder[root.len()..]))
            .ok()?;
        inner.retain(|(begin, _)| !self.begins.contains(begin));
        if inner.is_empty() {
            return Some(self);
        }
        let mut index = Self {
            files: self.files.clone(),
            begins: self.begins.clone(),
        };
        for (begin, repository) in inner {
            index.add(&repository.tracked(None)?, begin, (top, root))?;
        }
        Some(Arc::new(index.sorted()))
    }

    /// Adds what a repository tracks, as far as it lies below the `root` of the project, and the same for its submodules.
    /// Nothing when nobody can read one of them.
    fn add(&mut self, tracked: &Tracked, begin: String, (top, root): (&Path, &str)) -> Option<()> {
        // The outermost one can begin above the project. Each other one lies in it.
        let (above, front) = match begin.strip_prefix(root) {
            Some(front) => ("", front),
            None => (root, ""),
        };
        let Tracked {
            files, submodules, ..
        } = tracked;
        if front.is_empty() && above.is_empty() && self.files.len() == 0 {
            self.files = files.clone();
        } else {
            let own = Arc::make_mut(&mut self.files);
            for path in files.iter().filter_map(|path| path.strip_prefix(above)) {
                if front.is_empty() {
                    own.push(path);
                } else {
                    own.push(&format!("{front}{path}"));
                }
            }
        }
        let submodules = submodules.iter().map(|path| format!("{begin}{path}/"));
        let submodules: Vec<_> = submodules.filter(|it| it.starts_with(root)).collect();
        self.begins.push(begin);
        for begin in submodules {
            // One that nobody has checked out is an empty folder.
            if let Some(inner) = Repository::at(&top.join(&begin)) {
                self.add(&inner.tracked(None)?, begin, (top, root))?;
            }
        }
        Some(())
    }

    /// A single index is already sorted. In a project with submodules one index follows another.
    fn sorted(self) -> Self {
        if self.begins.len() == 1 || self.paths().is_sorted_by(|one, other| one < other) {
            return self;
        }
        let mut paths: Vec<_> = self.files.iter().collect();
        paths.sort_unstable();
        paths.dedup();
        let mut files = Paths::with_capacity(paths.len(), self.files.size());
        for path in paths {
            files.push(path);
        }
        Self {
            files: Arc::new(files),
            begins: self.begins,
        }
    }

    /// The files, in the order of their paths. Some can be gone from the disk.
    pub fn paths(&self) -> impl Iterator<Item = &str> {
        self.files.iter()
    }

    /// Is this one of them?
    pub fn has(&self, path: &str) -> bool {
        let number = self.files.find(|it| it < path);
        self.files.get(number) == Some(path)
    }

    /// Those that lie somewhere in this folder.
    pub fn inside(&self, folder: &str) -> impl Iterator<Item = &str> {
        let begin = match folder {
            "" => String::new(),
            _ => format!("{folder}/"),
        };
        let first = self.files.find(|path| path < begin.as_str());
        // `skip` would go through all that stand before them, for each folder that somebody asks about.
        let paths = (first..self.files.len()).map(|number| &self.files[number]);
        paths.take_while(move |path| path.starts_with(&begin))
    }
}

/// See [`Context::named`]. Nothing when only the list of all files can tell it.
pub(crate) fn named(
    context: &Context,
    names: &[&str],
    near: &[ProjectPath],
) -> Result<Option<Found<Vec<ProjectPath>>>, Refusal> {
    let Some(index) = context.index(near) else {
        return Ok(None);
    };
    let has_name = |path: &str| is_called(path, names);
    let known = index.paths().filter(|path| has_name(path));
    let known: HashSet<_> = known.collect();
    let packages = known.iter().filter_map(|path| outer(path));
    let packages: HashSet<_> = packages.collect();
    let around = near.iter().flat_map(|path| above(path.as_str()));
    let around = around.chain(packages.iter().flat_map(|folder| above(folder)));
    let around: HashSet<_> = around.collect();
    let beside: HashSet<_> = packages.iter().filter_map(|it| outer(it)).collect();
    let goes_into = |folder: &str| {
        let is_new = |name: &&str| {
            let file = format!("{folder}/{name}");
            !known.contains(&*file) && context.root().path().join(&file).is_file()
        };
        around.contains(folder)
            || index.inside(folder).next().is_none()
            || outer(folder).is_some_and(|it| beside.contains(it)) && names.iter().any(is_new)
    };
    look(context, &index, &known, goes_into, has_name)
}

/// See [`Context::files_in`], and [`named`].
pub(crate) fn files_in(
    context: &Context,
    folder: &str,
) -> Result<Option<Found<Vec<ProjectPath>>>, Refusal> {
    let Some(index) = context.index(&[]) else {
        return Ok(None);
    };
    let tracked = index.inside(folder).collect();
    let is_in = |path: &str| above(path).any(|above| above == folder);
    let goes_into =
        |path: &str| path == folder || is_in(path) || above(folder).any(|it| it == path);
    look(context, &index, &tracked, goes_into, is_in)
}

/// See [`Context::lists`], and [`named`].
pub(crate) fn lists(context: &Context, path: &str) -> Result<Option<bool>, Refusal> {
    let Some(index) = context.index(&[]) else {
        return Ok(None);
    };
    if !context.root().path().join(path).is_file() {
        return Ok(Some(false));
    }
    if index.has(path) {
        // The disk can spell it differently or a link can have taken its place.
        let here = context
            .root()
            .locate(path)
            .is_ok_and(|it| it.as_str() == path);
        return Ok(Some(here));
    }
    let above: HashSet<_> = above(path).collect();
    let goes_into = |folder: &str| above.contains(folder);
    let found = look(context, &index, &HashSet::new(), goes_into, |it| it == path)?;
    Ok(found.map(|found| match found {
        Found::Complete(found) => !found.items().is_empty(),
        Found::Incomplete(found) => !found.items().is_empty(),
    }))
}

/// The files for which `is_it` holds in the folders that `goes_into` takes, together with these that Git tracks. It can track
/// some that a rule ignores.
fn look(
    context: &Context,
    index: &Index,
    tracked: &HashSet<&str>,
    goes_into: impl Fn(&str) -> bool + Sync,
    is_it: impl Fn(&str) -> bool,
) -> Result<Option<Found<Vec<ProjectPath>>>, Refusal> {
    let walk = ShortWalk::new(context);
    let Some((_, top, root)) = walk.repository() else {
        return Ok(None);
    };
    let (found, repositories) = walk.files(|folder| goes_into(&folder[root.len()..]))?;
    let mut inner = Index::default();
    for (begin, repository) in repositories {
        // The one around it knows nothing of this one.
        let is_new = !index.begins.contains(&begin);
        let add = |tracked| inner.add(&tracked, begin, (top, root));
        if is_new && repository.tracked(None).and_then(add).is_none() {
            return Ok(None);
        }
    }
    Ok(Some(found.map(|mut files| {
        files.retain(|path| is_it(path.as_str()));
        let lower = |path: &ProjectPath| path.as_str().to_lowercase();
        let spelled: HashSet<_> = files.iter().map(lower).collect();
        let walked: HashSet<_> = files.iter().cloned().collect();
        let tracked = tracked.iter().copied();
        let tracked = tracked.chain(inner.paths().filter(|path| is_it(path)));
        let tracked: Vec<_> = tracked.map(ProjectPath::of_disk).collect();
        // To ask for one takes about as long as to open it, and there can be thousands.
        let is_there = parallel(&tracked, |_, path| {
            // It can be deleted. And where the system does not care about upper and lower case, the disk can have another
            // spelling than Git: then the walk has come by a new folder, and has found the file under that one.
            let project = context.root();
            let is_other = || {
                project
                    .locate(path.as_str())
                    .is_ok_and(|it| walked.contains(&it))
            };
            !walked.contains(path)
                && project.absolute(path).is_file()
                && !(spelled.contains(&lower(path)) && is_other())
        });
        let tracked = tracked.into_iter().zip(is_there);
        files.extend(tracked.filter_map(|(path, is_there)| is_there.then_some(path)));
        files.sort_unstable();
        files.dedup();
        files
    })))
}

/// The folder around a file or folder, by its path. The top lies in none.
fn outer(path: &str) -> Option<&str> {
    let around = || path.rsplit_once('/').map_or("", |(around, _)| around);
    (!path.is_empty()).then(around)
}

/// All of them, the nearest first.
fn above(path: &str) -> impl Iterator<Item = &str> {
    iter::successors(outer(path), |path| outer(path))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Project, dice, git};
    use crate::{Refusal, Root};

    const NAMES: [&str; 2] = ["p.toml", "setup.py"];

    fn paths(paths: &[&str]) -> Vec<ProjectPath> {
        paths
            .iter()
            .map(|path| ProjectPath::of_disk(path))
            .collect()
    }

    fn shown(found: Result<Found<Vec<ProjectPath>>, Refusal>) -> Vec<String> {
        let Ok(Found::Complete(found)) = found else {
            panic!("everything can be read");
        };
        found.items().iter().map(ToString::to_string).collect()
    }

    /// What is found without the list of all files, for a question about these.
    fn find(context: &Context, near: &[&str]) -> Vec<String> {
        let found = named(context, &NAMES, &paths(near));
        shown(found.map(|found| found.expect("nobody needs the list")))
    }

    /// What the list of all files has.
    fn listed(context: &Context) -> Vec<String> {
        context.listed().unwrap();
        shown(context.named(&NAMES, &[]))
    }

    /// Each folder and each of these files is asked for alone, and the list of all files has to say the same.
    fn check_alone(project: &Project, files: &[&str]) {
        let (alone, all) = (project.context(), project.context());
        all.listed().unwrap();
        let folders: HashSet<_> = files.iter().flat_map(|path| above(path)).collect();
        for folder in folders.into_iter().filter(|folder| !folder.is_empty()) {
            let found = files_in(&alone, folder).map(|found| found.expect("nobody needs the list"));
            let expected = all.files_in(&ProjectPath::of_disk(folder));
            assert_eq!(shown(found), shown(expected), "{folder}");
        }
        for path in files {
            let expected = all.lists(&ProjectPath::of_disk(path)).unwrap();
            assert_eq!(lists(&alone, path).unwrap(), Some(expected), "{path}");
        }
        assert!(!alone.is_listed());
    }

    #[test]
    fn what_somebody_has_added_and_what_nobody_has() {
        let project = Project::new(&[
            (".gitignore", "gen/\n"),
            ("apps/api/p.toml", ""),
            ("apps/api/src/a.py", ""),
            ("apps/gone/c.py", ""),
            ("apps/gone/p.toml", ""),
            ("apps/old/b.py", ""),
            ("gen/tracked/p.toml", ""),
            ("libs/deep/far/d.py", ""),
            ("not/a/top.toml", ""),
            ("not/app.toml", ""),
            ("tools/e.py", ""),
        ]);
        git(&project, "", "init -q");
        git(&project, "", "add .");
        git(&project, "", "add -f gen/tracked");
        let added = ["apps/api/p.toml", "gen/tracked/p.toml"];
        let gone = project.root().path().join("apps/gone/p.toml");
        std::fs::remove_file(gone).unwrap();
        assert_eq!(find(&project.context(), &[]), added);

        for path in [
            // Beside a package that is known, also where something else is tracked.
            "apps/new/p.toml",
            "apps/old/setup.py",
            // In a new folder at the top.
            "new/a/b/setup.py",
            // Above a file of the question, and in a new folder there.
            "libs/deep/p.toml",
            "libs/deep/new/a/p.toml",
            // Far from everything, in a folder in which something is tracked.
            "tools/setup.py",
            // These do not count.
            "gen/new/p.toml",
            "node_modules/a/p.toml",
            "apps/api/node_modules/a/p.toml",
        ] {
            project.write(path, "");
        }
        let context = project.context();
        let mut near = added.to_vec();
        near.extend(["apps/new/p.toml", "apps/old/setup.py", "new/a/b/setup.py"]);
        near.sort_unstable();
        assert_eq!(find(&context, &[]), near);
        near.extend(["libs/deep/new/a/p.toml", "libs/deep/p.toml"]);
        near.sort_unstable();
        assert_eq!(find(&context, &["libs/deep/far/d.py"]), near);
        near.push("tools/setup.py");
        let asked = ["libs/deep/far/d.py", "tools/new.py"];
        assert_eq!(find(&context, &asked), near);
        check_alone(
            &project,
            &[
                "apps/api/node_modules/a/p.toml",
                "apps/api/src/a.py",
                "apps/gone/p.toml",
                "apps/new/p.toml",
                "apps/old/setup.py",
                "gen/new/p.toml",
                "gen/tracked/p.toml",
                "libs/deep/new/a/p.toml",
                "new/a/b/none.py",
                "new/a/b/setup.py",
                "node_modules/a/p.toml",
                "tools/setup.py",
            ],
        );
        assert_eq!(listed(&context), near);
        // Now somebody has listed all files.
        assert_eq!(shown(context.named(&NAMES, &[])), near);
    }

    #[test]
    fn where_a_folder_is_spelled_otherwise_than_git_does() {
        let project = Project::new(&[("Apps/Api/p.toml", ""), ("a.py", "")]);
        git(&project, "", "init -q");
        git(&project, "", "add .");
        let path = |path: &str| project.root().path().join(path);
        std::fs::rename(path("Apps"), path("moved")).unwrap();
        std::fs::rename(path("moved"), path("apps")).unwrap();
        assert_eq!(find(&project.context(), &[]), ["apps/Api/p.toml"]);
        assert_eq!(listed(&project.context()), ["apps/Api/p.toml"]);
        let context = project.context();
        for file in ["apps/Api/p.toml", "Apps/Api/p.toml"] {
            let path = ProjectPath::new(file).unwrap();
            assert_eq!(context.lists(&path).unwrap(), file.starts_with("apps/"));
        }
        assert!(!context.is_listed());
    }

    #[test]
    fn other_repositories_inside() {
        let project = Project::new(&[
            (".gitignore", "*.toml\n"),
            ("a.py", ""),
            ("vendor/own/.gitignore", "gen/\n"),
            ("vendor/own/p.toml", ""),
            ("vendor/own/gen/p.toml", ""),
            ("vendor/own/b/c.py", ""),
            ("unknown/.gitignore", "gen/\n"),
            ("unknown/p.toml", ""),
            ("unknown/gen/p.toml", ""),
            ("unknown/gen/other/p.toml", ""),
            ("unknown/deep/d.py", ""),
        ]);
        let commit = "commit -q -m a --no-verify --no-gpg-sign";
        for folder in ["vendor/own", "unknown", ""] {
            git(&project, folder, "init -q");
        }
        for (folder, add) in [
            ("vendor/own", "add ."),
            ("unknown", "add -f gen/p.toml deep"),
            ("", "add a.py vendor"),
        ] {
            git(&project, folder, add);
            git(&project, folder, commit);
        }
        project.write("unknown/deep/setup.py", "");
        project.write("vendor/own/new/setup.py", "");
        project.write("vendor/own/b/setup.py", "");
        // Another worktree has the same files again.
        git(&project, "vendor/own", "worktree add -q ../../trees/one");
        git(&project, "", "worktree add -q trees/two");
        let expected = [
            "trees/one/p.toml",
            "unknown/deep/setup.py",
            "unknown/gen/p.toml",
            "unknown/p.toml",
            "vendor/own/p.toml",
        ];
        let mut found = find(&project.context(), &["vendor/own/b/c.py"]);
        found.retain(|path| path != "vendor/own/b/setup.py" && path != "vendor/own/new/setup.py");
        assert_eq!(found, expected);
        assert_eq!(listed(&project.context()).len(), expected.len() + 2);
        let mut files = expected.to_vec();
        files.extend([
            "unknown/gen/other/p.toml",
            "unknown/deep/d.py",
            "vendor/own/gen/p.toml",
        ]);
        files.extend([
            "vendor/own/b/setup.py",
            "vendor/own/new/setup.py",
            "trees/two/a.py",
        ]);
        check_alone(&project, &files);
        // The outer one knows nothing of a repository that nobody has added to it.
        let known = |near: &[&str]| project.context().index(&paths(near)).unwrap();
        let added = [
            "a.py",
            "vendor/own/.gitignore",
            "vendor/own/b/c.py",
            "vendor/own/p.toml",
        ];
        assert_eq!(Vec::from_iter(known(&["a.py"]).paths()), added);
        let index = known(&["unknown/deep/d.py"]);
        assert!(index.has("unknown/gen/p.toml") && index.has("vendor/own/b/c.py"));
        assert!(!index.has("unknown/p.toml") && !index.has("unknown/gen"));
        let inside: Vec<_> = index.inside("unknown").collect();
        assert_eq!(inside, ["unknown/deep/d.py", "unknown/gen/p.toml"]);
    }

    #[test]
    fn a_project_that_is_only_a_part_of_its_repository() {
        let project = Project::new(&[
            (".gitignore", "*.out\n/work/\n"),
            ("p.toml", ""),
            ("lib/p.toml", ""),
            ("app/a/p.toml", ""),
            ("app/b/c.py", ""),
            ("work/d/p.toml", ""),
        ]);
        git(&project, "", "init -q");
        git(&project, "", "add .");
        project.write("app/b/p.toml", "");
        project.write("app/new/p.toml", "");
        let context = |folder: &str| {
            let root = Root::open(&project.root().path().join(folder)).unwrap();
            project.context_in(root)
        };
        let expected = ["a/p.toml", "b/p.toml", "new/p.toml"];
        assert_eq!(find(&context("app"), &["b/c.py"]), expected);
        assert_eq!(listed(&context("app")), expected);
        // The rule that ignores it says nothing about what is in it.
        assert_eq!(find(&context("work"), &[]), ["d/p.toml"]);
        let app = context("app");
        let index = app.index(&[]).unwrap();
        assert_eq!(Vec::from_iter(index.paths()), ["a/p.toml", "b/c.py"]);
        let found = |folder: &str| shown(files_in(&app, folder).map(Option::unwrap));
        assert_eq!(found("b"), ["b/c.py", "b/p.toml"]);
        assert_eq!(found("lib"), [""; 0]);
        for (path, is_there) in [("new/p.toml", true), ("a/p.toml", true), ("p.toml", false)] {
            assert_eq!(lists(&app, path).unwrap(), Some(is_there), "{path}");
        }
    }

    #[test]
    fn without_an_index_all_files_are_listed() {
        let files = [("a/p.toml", ""), ("b/c.py", ""), ("b/setup.py", "")];
        let project = Project::new(&files);
        let context = project.context();
        assert_eq!(named(&context, &NAMES, &[]).unwrap(), None);
        assert_eq!(files_in(&context, "b").unwrap(), None);
        assert_eq!(lists(&context, "b/c.py").unwrap(), None);
        assert_eq!(
            shown(context.named(&NAMES, &[])),
            ["a/p.toml", "b/setup.py"]
        );
        let folder = ProjectPath::of_disk("b");
        assert_eq!(shown(context.files_in(&folder)), ["b/c.py", "b/setup.py"]);
        assert!(context.lists(&ProjectPath::of_disk("b/c.py")).unwrap());
        assert!(!context.lists(&ProjectPath::of_disk("b/d.py")).unwrap());
        // A new repository tracks nothing.
        git(&project, "", "init -q");
        assert_eq!(find(&project.context(), &[]), ["a/p.toml", "b/setup.py"]);
        project.write(".git/index", "DIRC");
        let context = project.context();
        assert_eq!(named(&context, &NAMES, &[]).unwrap(), None);
        let Ok(Found::Incomplete(found)) = context.named(&NAMES, &[]) else {
            panic!("nobody knows what is tracked");
        };
        assert_eq!((found.items().len(), found.open().len()), (2, 1));
    }

    /// By chance: what is found is in the list of all files, and what is not found has a reason.
    #[test]
    fn a_worktree_in_which_much_happens() {
        let mut pick = dice(1);
        let mut missing = 0;
        for _ in 0..8 {
            let project = Project::new(&[(".gitignore", "/2/\nsetup.py\n!/1/**/setup.py\n")]);
            let mut files = Vec::new();
            for (one, two, three) in (0..27).map(|at| (at / 9, at / 3 % 3, at % 3)) {
                for folder in [
                    format!("{one}"),
                    format!("{one}/{two}"),
                    format!("{one}/{two}/{three}"),
                ] {
                    let name = ["p.toml", "setup.py", "a.py", "b.py", "c.py"][pick(9).min(4)];
                    files.push(format!("{folder}/{name}"));
                }
            }
            let mut writes = files.iter().filter(|_| pick(3) > 0).collect::<Vec<_>>();
            let later = writes.split_off(writes.len() / 2);
            writes.iter().for_each(|file| project.write(file, ""));
            git(&project, "", "init -q");
            git(&project, "", "add .");
            for file in &writes {
                match pick(9) {
                    0 => drop(std::fs::remove_file(project.root().path().join(file))),
                    1 => drop(git(
                        &project,
                        "",
                        &format!("add -f {}", outer(file).unwrap()),
                    )),
                    _ => {}
                }
            }
            later.iter().for_each(|file| project.write(file, ""));
            let asked = files[pick(files.len())].as_str();
            let context = project.context();
            check_alone(&project, &Vec::from_iter(files.iter().map(String::as_str)));
            let (found, all) = (find(&context, &[asked]), listed(&context));
            let tracked = git(&project, "", "ls-files");
            let tracked: Vec<_> = tracked.lines().collect();
            let packages = tracked
                .iter()
                .filter(|path| NAMES.iter().any(|name| path.ends_with(name)));
            let packages: Vec<_> = packages.filter_map(|path| outer(path)).collect();
            let around = packages
                .iter()
                .flat_map(|folder| above(folder))
                .chain(above(asked));
            let around: Vec<_> = around.collect();
            assert!(
                found.iter().all(|path| all.contains(path)),
                "{found:?} {all:?}"
            );
            for path in all.iter().filter(|path| !found.contains(path)) {
                assert!(!tracked.contains(&path.as_str()), "{path}");
                let far = above(path).find(|folder| {
                    let has = |file: &&&str| file.starts_with(&format!("{folder}/"));
                    !around.contains(folder) && tracked.iter().any(|file| has(&file))
                });
                let far = far.expect("a folder in which nobody looks");
                let is_beside = outer(path) == Some(far)
                    && packages.iter().any(|package| outer(package) == outer(far));
                assert!(!is_beside, "{path}");
                missing += 1;
            }
        }
        assert!(
            missing > 0,
            "each file was found, so nothing was asked about a missing one"
        );
    }
}
