//! Files that a build has made.
//!
//! Git ignores them, so the list of files has none of them. But the compiler follows an import to such a file like to
//! every other one, and `src/generated/graph.ts` can pass on what `src/cart.ts` has. So each one to which an import
//! leads is read, with whatever it imports, and nothing else of its folder.

use std::collections::{BTreeSet, HashSet};

use oma_code_core::{Language, ProjectPath, parallel};

use super::{Graph, Seen, Sort, Sought, Written, key, quoted, target};
use crate::disk::{is_installed, join};
use crate::own::without_file_ending;

impl Graph<'_> {
    /// Adds the files that a build has made to the others, and says which ones they are. When the question is over,
    /// it stops, and whoever checks that next says so.
    pub(super) fn add_made(&self, files: &mut Vec<(ProjectPath, Seen)>) -> BTreeSet<ProjectPath> {
        let sought = Sought::new(self.name.as_deref());
        let (mut made, mut asked) = (BTreeSet::new(), HashSet::new());
        let mut begin = 0;
        while begin < files.len() && self.context.check().is_ok() {
            let mut new = BTreeSet::new();
            for (path, seen) in &files[begin..] {
                for at in self.beside(path, seen, &mut asked) {
                    new.extend(self.made_at(&at).filter(|file| !made.contains(file)));
                }
            }
            begin = files.len();
            let new: Vec<_> = new.into_iter().collect();
            let seen = parallel(&new, |_, file| {
                let text = self.context.read(file).ok()?;
                Some(Seen::new(file, text.as_str(), &sought))
            });
            for (file, seen) in new.into_iter().zip(seen) {
                // One that nobody can read is as good as none.
                if let Some(seen) = seen {
                    made.insert(file.clone());
                    files.push((file, seen));
                }
            }
        }
        files.sort_unstable_by(|(one, _), (other, _)| one.cmp(other));
        made
    }

    /// The absolute paths to which the imports of a file lead beside the files of the list.
    fn beside(&self, path: &ProjectPath, seen: &Seen, asked: &mut HashSet<String>) -> Vec<String> {
        let mut out = Vec::new();
        let is_missing = |path: &str| !self.known.contains_key(path) && !self.is_plain(path);
        let leads_nowhere = |path: &String| {
            let inside = self.disk.inside(path);
            inside.is_none_or(|path| is_missing(&key(path.as_str())))
        };
        let imports = seen.paths.iter().filter(|(_, sort, _)| *sort > Sort::Text);
        let mut has_missing = false;
        for (written, ..) in imports {
            match written {
                Written::Relative(path) => has_missing |= is_missing(path),
                Written::Other(spec) if asked.insert(without_file_ending(spec).to_owned()) => {
                    let spec = without_file_ending(spec);
                    let by_config = self.aliases.iter().filter_map(|alias| target(alias, spec));
                    let by_config = by_config.map(|path| join(self.disk.root(), &path));
                    let leads: Vec<_> = by_config.chain(self.own.leads(spec)).collect();
                    if leads.iter().all(leads_nowhere) {
                        out.extend(leads);
                    }
                }
                _ => {}
            }
        }
        if has_missing && let Ok(text) = self.context.read(path) {
            let home = self.disk.full(&path.folder());
            let specs = quoted(text.as_str()).filter(|(_, front)| front.is_import());
            for (spec, _) in specs {
                if matches!(Written::new(spec, path), Written::Relative(path) if is_missing(&path))
                {
                    out.push(join(&home, spec));
                }
            }
        }
        out
    }

    /// The file with source at an absolute path, unless it is one of the list or a part of an installed package.
    fn made_at(&self, path: &str) -> Option<ProjectPath> {
        let file = self.disk.inside(&self.disk.source(path)?)?;
        let is_source = Language::of(&file) == Some(Language::TypeScript);
        let is_ours = !is_installed(file.as_str()) && !self.disk.is_listed(&file);
        (is_source && is_ours).then_some(file)
    }
}
