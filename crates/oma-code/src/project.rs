//! Which folder a question is about.

use std::path::Path;

use oma_code_core::{Reason, Refusal, Root};

/// The folder with this name; without one, the repository around the current folder, or the current folder
/// itself when there is none.
///
/// # Errors
/// There is no such folder, or it is no project.
pub fn root(named: Option<&Path>) -> Result<Root, Refusal> {
    let home = std::env::home_dir();
    let home = home.and_then(|home| Root::open(&home).ok());
    match named {
        Some(folder) => project(Root::open(folder)?, home.as_ref()),
        None => around(Root::open(Path::new("."))?, home.as_ref()),
    }
}

fn around(folder: Root, home: Option<&Root>) -> Result<Root, Refusal> {
    let repository = folder.path().ancestors().find(|above| {
        // A folder in the main copy, a file in a worktree and in a submodule.
        above.join(".git").exists()
    });
    // Who keeps the home folder in Git means the settings in it, not every folder below.
    let repository = repository.and_then(|above| project(Root::open(above).ok()?, home).ok());
    repository.map_or_else(|| project(folder, home), Ok)
}

/// The whole disk or everything that somebody has is no project, and to list it takes very long.
fn project(folder: Root, home: Option<&Root>) -> Result<Root, Refusal> {
    if folder.path().parent().is_some() && Some(&folder) != home {
        return Ok(folder);
    }
    let message = format!(
        "{} is no project: go to the folder of one, or name it with `--project`",
        folder.path().display()
    );
    Err(Refusal::new(Reason::InvalidQuestion, message))
}

#[cfg(test)]
mod tests {
    use super::*;
    use oma_code_core::testing::Project;

    #[test]
    fn the_repository_around_a_folder() {
        let files = [
            ("home/.git/HEAD", ""),
            ("home/work/shop/.git/HEAD", ""),
            ("home/work/shop/src/a.ts", ""),
            ("home/work/tree/.git", "gitdir: ../shop/.git"),
            ("home/work/tree/lib/b.ts", ""),
            ("home/notes/c.ts", ""),
        ];
        let disk = Project::new(&files);
        let folder = |path: &str| Root::open(&disk.root().path().join(path)).unwrap();
        let home = folder("home");
        let around = |path: &str| around(folder(path), Some(&home));
        assert_eq!(around("home/work/shop/src"), Ok(folder("home/work/shop")));
        assert_eq!(around("home/work/tree/lib"), Ok(folder("home/work/tree")));
        assert_eq!(around("home/notes"), Ok(folder("home/notes")));
        assert_eq!(around("home").unwrap_err().reason, Reason::InvalidQuestion);
    }

    #[test]
    fn a_whole_disk_is_no_project() {
        let disk = Project::new(&[]);
        let top = disk.root().path().ancestors().last().unwrap();
        let refusal = root(Some(top)).unwrap_err();
        assert_eq!(refusal.reason, Reason::InvalidQuestion);
        assert_eq!(root(Some(disk.root().path())), Ok(disk.root().clone()));
        let nowhere = root(Some(&disk.root().path().join("nowhere"))).unwrap_err();
        assert_eq!(nowhere.reason, Reason::NoSuchFile);
    }
}
