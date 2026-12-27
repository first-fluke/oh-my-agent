//! Files with certain names, for a question that does not need all files.
//!
//! Each package of a project has a file with its settings, like `pyproject.toml`, and a question about one file has to know
//! where all of them lie. To look into every folder for that costs more than the rest of such a question. But what somebody
//! has added to Git stands in its index. What nobody has added yet is looked for where it can matter: above the files of the
//! question, above and beside the packages that are known, and in every folder there that is new.

use std::collections::HashSet;
use std::iter;
use std::path::Path;

use crate::files::ShortWalk;
use crate::git::{self, Paths, Repository};
use crate::{Context, Found, ProjectPath, Refusal};

/// The files that Git tracks in a repository.
struct Tracked {
    /// What leads to it from the top of the outermost one: nothing, or like `vendor/own/`.
    begin: String,
    /// In the order of their paths, which begin in this repository.
    files: Paths,
}

impl Tracked {
    /// Reads the index of a repository, and those of the submodules in it that lie below the `root` of the project. Nothing
    /// when nobody can read one of them.
    fn read(
        repository: &Repository,
        begin: String,
        (top, root): (&Path, &str),
    ) -> Option<Vec<Self>> {
        let git::Tracked {
            files, submodules, ..
        } = repository.tracked(None)?;
        let submodules = submodules.iter().map(|path| format!("{begin}{path}/"));
        let submodules: Vec<_> = submodules.filter(|it| it.starts_with(root)).collect();
        let mut all = vec![Self { begin, files }];
        for begin in submodules {
            // One that nobody has checked out is an empty folder.
            if let Some(inner) = Repository::at(&top.join(&begin)) {
                all.extend(Self::read(&inner, begin, (top, root))?);
            }
        }
        Some(all)
    }

    /// Does it track something in this folder? The path begins at the top of the outermost repository and ends with a slash.
    fn has_in(&self, folder: &str) -> bool {
        let Some(folder) = folder.strip_prefix(&*self.begin) else {
            // The repository itself can lie in there.
            return self.begin.starts_with(folder);
        };
        let first = self.files.find(|path| path < folder);
        let first = self.files.get(first);
        first.is_some_and(|path| path.starts_with(folder))
    }
}

/// See [`Context::named`]. Nothing when only the list of all files can tell it: the project belongs to no repository, or
/// nobody can read what Git tracks.
pub(crate) fn named(
    context: &Context,
    names: &[&str],
    near: &[ProjectPath],
) -> Result<Option<Found<Vec<ProjectPath>>>, Refusal> {
    let walk = ShortWalk::new(context);
    let Some((repository, top, root)) = walk.repository() else {
        return Ok(None);
    };
    let Some(tracked) = Tracked::read(repository, String::new(), (top, root)) else {
        return Ok(None);
    };
    let has_name = |path: &&str| {
        let folders = names.iter().filter_map(|name| path.strip_suffix(name));
        let mut folders = folders.map(|folder| folder.is_empty() || folder.ends_with('/'));
        folders.any(|is_whole| is_whole)
    };
    let with_name = |tracked: &Tracked| {
        let paths = tracked.files.iter().filter(has_name);
        let paths = paths.map(|path| format!("{}{path}", tracked.begin));
        paths.collect::<Vec<_>>()
    };
    let mut known: HashSet<_> = tracked.iter().flat_map(with_name).collect();
    known.retain(|path| path.starts_with(root));

    let near = near.iter().map(|path| format!("{root}{}", path.as_str()));
    let near: Vec<_> = near.collect();
    let packages = known.iter().filter_map(|path| outer(path));
    let packages: HashSet<_> = packages.collect();
    let around = near.iter().flat_map(|path| above(path));
    let around = around.chain(packages.iter().flat_map(|folder| above(folder)));
    let around: HashSet<_> = around.collect();
    let beside: HashSet<_> = packages.iter().filter_map(|it| outer(it)).collect();
    let goes_into = |folder: &str| {
        let inside = format!("{folder}/");
        let is_new = |name: &&str| {
            let file = format!("{inside}{name}");
            !known.contains(&file) && top.join(&file).is_file()
        };
        around.contains(folder)
            || !tracked.iter().any(|tracked| tracked.has_in(&inside))
            || outer(folder).is_some_and(|it| beside.contains(it)) && names.iter().any(is_new)
    };
    let (found, repositories) = walk.files(goes_into)?;
    for (begin, repository) in repositories {
        if tracked.iter().all(|tracked| tracked.begin != begin) {
            // The one around it does not know this one, and it can track what a rule ignores.
            let Some(inner) = Tracked::read(&repository, begin, (top, root)) else {
                return Ok(None);
            };
            known.extend(inner.iter().flat_map(with_name));
        }
    }
    Ok(Some(found.map(|mut files| {
        files.retain(|path| names.contains(&path.name()));
        let lower = |path: &ProjectPath| path.as_str().to_lowercase();
        let spelled: HashSet<_> = files.iter().map(lower).collect();
        let walked: HashSet<_> = files.iter().cloned().collect();
        let tracked = known.iter().map(|path| &path[root.len()..]);
        let tracked = tracked.map(ProjectPath::of_disk).filter(|path| {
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
        files.extend(tracked);
        files.sort_unstable();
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
    }

    #[test]
    fn without_an_index_all_files_are_listed() {
        let files = [("a/p.toml", ""), ("b/c.py", ""), ("b/setup.py", "")];
        let project = Project::new(&files);
        let context = project.context();
        assert_eq!(named(&context, &NAMES, &[]).unwrap(), None);
        assert_eq!(
            shown(context.named(&NAMES, &[])),
            ["a/p.toml", "b/setup.py"]
        );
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
