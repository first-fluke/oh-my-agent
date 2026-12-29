//! Which files of a project nobody has changed, for whoever goes from file to file and has no list of them.
//!
//! A folder shows for everything in it when somebody has done something with it, see [`State`](crate::system::State). To ask for
//! that takes about as long as to open one file, so each folder is listed as soon as somebody asks for a file in it.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use crate::ProjectPath;
use crate::attributes::ATTRIBUTES;
use crate::git::{Blob, Id, Tracked};
use crate::system::{self, Kind, There, exact_disk};

#[derive(Debug)]
pub(crate) struct States {
    /// The top of the worktree, where all paths here begin.
    top: PathBuf,
    /// What leads from there to the project.
    prefix: String,
    /// The number of its disk.
    disk: u32,
    tracked: Arc<Tracked>,
    folders: Mutex<HashMap<String, Arc<OnceLock<Inside>>>>,
}

/// What lies in a folder, in the order of the names. Nothing when it is not sure what Git would write there.
pub(crate) type Inside = Option<Vec<(String, There)>>;

impl States {
    /// With the folders in which attributes stand that can count for files of the project. Nothing when only the files
    /// themselves say what they have.
    pub(crate) fn new(
        top: &Path,
        prefix: &str,
        tracked: Arc<Tracked>,
    ) -> Option<(Self, Vec<String>)> {
        let disk = exact_disk(top)?;
        if tracked.blobs.is_empty() {
            return None;
        }
        let mut attributes = tracked.attributes.clone();
        attributes
            .retain(|folder| folder.starts_with(prefix) || prefix.starts_with(folder.as_str()));
        // For one that is not on the disk, Git takes what it has itself.
        let is_there = |folder: &String| top.join(folder).join(ATTRIBUTES).is_file();
        attributes.iter().all(is_there).then_some(())?;
        let states = Self {
            top: top.to_owned(),
            prefix: prefix.to_owned(),
            disk,
            tracked,
            folders: Mutex::default(),
        };
        Some((states, attributes))
    }

    /// The text that Git has for a file, and its size, when the file still has it.
    pub(crate) fn text_of(&self, path: &ProjectPath) -> Option<(Id, u32)> {
        let path = format!("{}{path}", self.prefix);
        let number = self.number(&path)?;
        let blobs = &self.tracked.blobs;
        let known = blobs.binary_search_by_key(&number, |(of, _)| *of as usize);
        let Blob { id, state } = blobs[known.ok()?].1;
        let there = self.there(&path)?;
        let is_same = there.disk == self.disk && there.state == Some(state);
        is_same.then_some((id, state.size))
    }

    fn number(&self, path: &str) -> Option<usize> {
        let files = &self.tracked.files;
        let number = files.find(|file| file < path);
        (files.get(number) == Some(path)).then_some(number)
    }

    /// What lies in a folder, by its path from the top on, when somebody has listed it here.
    pub(crate) fn seen_in(&self, folder: &str) -> Inside {
        let folders = self.folders.lock().unwrap_or_else(PoisonError::into_inner);
        let known = folders.get(folder)?.clone();
        drop(folders);
        known.get()?.clone()
    }

    /// The names in a folder of the project, and which of them are folders. Nothing when a link is among them.
    pub(crate) fn names_in(&self, folder: &ProjectPath) -> Option<Vec<(String, bool)>> {
        let path = format!("{}{}", self.prefix, folder.as_str());
        let path = path.trim_end_matches('/');
        let known = self.folder(path);
        let list = || self.inside(path, system::inside);
        let inside = known.get_or_init(list).as_ref()?.iter();
        let names = inside.map(|(name, there)| match there.kind {
            Kind::Folder => Some((name.clone(), true)),
            Kind::File => Some((name.clone(), false)),
            Kind::Other => None,
        });
        names.collect()
    }

    /// What stands under a path from the top on.
    fn there(&self, path: &str) -> Option<There> {
        let (folder, name) = path.rsplit_once('/').unwrap_or(("", path));
        let known = self.folder(folder);
        let list = || self.inside(folder, system::inside);
        let inside = known.get_or_init(list).as_ref()?;
        let at = inside.binary_search_by(|(known, _)| known.as_str().cmp(name));
        Some(inside[at.ok()?].1)
    }

    fn folder(&self, path: &str) -> Arc<OnceLock<Inside>> {
        let mut folders = self.folders.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(known) = folders.get(path) {
            return known.clone();
        }
        folders.entry(path.to_owned()).or_default().clone()
    }

    fn inside(&self, folder: &str, list: impl FnOnce(&Path) -> Inside) -> Inside {
        // Behind a link another disk can begin.
        let is_folder = folder.is_empty() || self.there(folder)?.kind == Kind::Folder;
        let mut all = is_folder.then(|| list(&self.top.join(folder)))??;
        let mut names = all.iter().map(|(name, _)| name);
        if names.any(|name| name.eq_ignore_ascii_case(ATTRIBUTES)) {
            // Git reads one that it does not track all the same. Then files are opened here and in all folders below.
            let file = match folder {
                "" => ATTRIBUTES.to_owned(),
                _ => format!("{folder}/{ATTRIBUTES}"),
            };
            self.number(&file)?;
        }
        all.sort_unstable_by(|(one, _), (other, _)| one.cmp(other));
        Some(all)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::system::State;

    const STATE: State = State {
        changed: [1, 2],
        written: [3, 4],
        number: 5,
        size: 6,
    };

    /// All that Git knows has this state, and the project is the folder `app`.
    fn known(files: &[&str]) -> States {
        let blob = |number| Blob {
            id: [number; 20],
            state: STATE,
        };
        let tracked = Tracked {
            files: Arc::new(files.iter().copied().collect()),
            blobs: (0..).zip((0..).map(blob)).take(files.len()).collect(),
            ..Tracked::default()
        };
        States {
            top: PathBuf::new(),
            prefix: "app/".to_owned(),
            disk: 7,
            tracked: Arc::new(tracked),
            folders: Mutex::default(),
        }
    }

    fn there(kind: Kind, state: Option<State>) -> There {
        There {
            kind,
            entries: 0,
            disk: 7,
            state,
        }
    }

    /// This lies in the folders, each after the one around it. None of them is on a disk.
    fn show(states: &States, folders: &[(&str, &[(&str, There)])]) {
        for (folder, names) in folders {
            let names = names
                .iter()
                .map(|(name, there)| ((*name).to_owned(), *there));
            let inside = states.inside(folder, |_| Some(names.collect()));
            states.folder(folder).set(inside).unwrap();
        }
    }

    /// The numbers of the files whose texts come out of Git, when the folders show this.
    fn same(states: &States, folders: &[(&str, &[(&str, There)])], files: &[&str]) -> Vec<u8> {
        show(states, folders);
        let texts = files.iter().filter_map(|file| {
            let text = states.text_of(&ProjectPath::new(file).unwrap());
            text.map(|(id, size)| {
                assert_eq!(size, STATE.size);
                id[0]
            })
        });
        texts.collect()
    }

    #[test]
    fn files_that_nobody_has_changed() {
        let states = known(&[
            "app/a.ts", "app/b.ts", "app/c.ts", "app/d.ts", "app/e.ts", "b.ts",
        ]);
        let file = there(Kind::File, Some(STATE));
        let other = State { size: 7, ..STATE };
        let app = [
            ("b.ts", there(Kind::File, Some(other))),
            ("a.ts", file),
            ("c.ts", there(Kind::File, None)),
            ("d.ts", There { disk: 8, ..file }),
            // Git does not know this one, and `e.ts` is not there any more.
            ("f.ts", file),
        ];
        let folders: [(_, &[_]); 2] = [("", &[("app", there(Kind::Folder, None))]), ("app", &app)];
        let files = ["a.ts", "b.ts", "c.ts", "d.ts", "e.ts", "f.ts"];
        assert_eq!(same(&states, &folders, &files), [0]);
    }

    #[test]
    fn names_that_somebody_has_seen_on_the_way() {
        let states = known(&["app/a.ts"]);
        let (folder, file) = (there(Kind::Folder, None), there(Kind::File, None));
        let link = there(Kind::Other, None);
        let app = [
            ("b", folder),
            ("new.ts", file),
            ("c", folder),
            ("a.ts", file),
        ];
        show(
            &states,
            &[
                ("", &[("app", folder)]),
                ("app", &app),
                ("app/b", &[("d", link), ("e.ts", file)]),
                // Whoever wants to know what lies here has to ask the disk.
                ("app/c", &[(ATTRIBUTES, file)]),
            ],
        );
        let names = |folder: &str| {
            let names = states.names_in(&ProjectPath::new(folder).unwrap())?;
            let shown = names.into_iter().map(|(name, is_folder)| match is_folder {
                true => name + "/",
                false => name,
            });
            Some(shown.collect::<Vec<_>>().join(" "))
        };
        assert_eq!(names("").as_deref(), Some("a.ts b/ c/ new.ts"));
        for folder in ["b", "c", "gone"] {
            assert_eq!(names(folder), None, "{folder}");
        }
        let count = |folder| states.seen_in(folder).map(|inside| inside.len());
        let counts = ["app", "app/b", "app/c", "app/gone", "nobody/was/here"].map(count);
        assert_eq!(counts, [Some(4), Some(2), None, None, None]);
    }

    #[test]
    fn folders_in_which_git_can_write_something_else() {
        let files = [
            "app/a/.gitattributes",
            "app/a/x.ts",
            "app/b/deep/x.ts",
            "app/c/x.ts",
            "app/x.ts",
        ];
        let states = known(&files);
        let (folder, file) = (there(Kind::Folder, None), there(Kind::File, Some(STATE)));
        let link = there(Kind::Other, None);
        let folders: [(_, &[_]); 6] = [
            ("", &[("app", folder)]),
            (
                "app",
                &[("a", folder), ("b", folder), ("c", link), ("x.ts", file)],
            ),
            ("app/a", &[(ATTRIBUTES, file), ("x.ts", file)]),
            // Git does not track this one, and reads it all the same.
            ("app/b", &[(".GitAttributes", file), ("deep", folder)]),
            ("app/b/deep", &[("x.ts", file)]),
            ("app/c", &[("x.ts", file)]),
        ];
        let files = ["a/x.ts", "b/deep/x.ts", "c/x.ts", "x.ts"];
        assert_eq!(same(&states, &folders, &files), [1, 4]);
    }
}
