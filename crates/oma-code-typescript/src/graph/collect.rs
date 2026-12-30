//! What all files say about import paths, collected by several threads.
//!
//! Each thread takes files that stand together, and most files with the same path do. So little is left to compare when the
//! parts are put together. That happens in the order of the files, and nobody can see from the result where a part began.

use std::mem;

use oma_code_core::{ProjectPath, in_parts};
use rustc_hash::FxHashMap as HashMap;

use super::loaders::patterns_of;
use super::paths::{Hashed, Importers, Paths, add};
use super::{File, Graph, Relative, Seen, Sort, Written, can_have_tags, key};

/// What some files say that stand together.
#[derive(Default)]
pub(super) struct Part {
    /// What the compiler can find with the imports of each file, see [`Graph::imports`].
    pub imports: Vec<Vec<(usize, Sort)>>,
    /// Who has a path, in the order of the numbers of the paths.
    pub files: Vec<(usize, Importers)>,
    /// The imports that can bring in more than there is, see [`Graph::lost`]: by the number of the file and of the path.
    pub lost: Vec<(usize, usize, Sort)>,
    /// What else looks like an import path, each text once.
    pub texts: Vec<Text>,
}

/// A text that looks like an import path. Some tool can take it for one, but not the compiler.
pub(super) struct Text {
    pub path: Hashed,
    /// What a loader can collect with it, see [`patterns_of`].
    pub patterns: Vec<String>,
    pub files: Importers,
}

impl File {
    /// All files that were read, and the paths that they import.
    pub(super) fn all(mut files: Vec<(ProjectPath, Seen)>) -> (Vec<Self>, Paths) {
        let parts = in_parts(&mut files, |_, files| {
            let mut paths = Paths::default();
            let files = files.iter_mut();
            let imports: Vec<_> = files.map(|(_, seen)| numbered(seen, &mut paths)).collect();
            (imports, paths.into_all())
        });
        let mut paths = Paths::with_room(parts.iter().map(|(_, paths)| paths.len()).sum());
        let (mut all, mut files) = (Vec::with_capacity(files.len()), files.into_iter());
        for (imports, others) in parts {
            let numbers = others.into_iter().map(|path| paths.number_of(path));
            let numbers: Vec<_> = numbers.collect();
            for (mut imports, (path, seen)) in imports.into_iter().zip(files.by_ref()) {
                for (at, ..) in &mut imports {
                    *at = numbers[*at];
                }
                all.push(Self {
                    path,
                    seen,
                    imports,
                });
            }
        }
        (all, paths)
    }

    pub(super) fn new(path: ProjectPath, mut seen: Seen, paths: &mut Paths) -> Self {
        let imports = numbered(&mut seen, paths);
        Self {
            path,
            seen,
            imports,
        }
    }
}

/// What a file imports, by the numbers of the paths.
fn numbered(seen: &mut Seen, paths: &mut Paths) -> Vec<(usize, Sort, bool)> {
    let imports = mem::take(&mut seen.imports).into_iter();
    let imports =
        imports.map(|(written, sort, has_names)| (paths.number(written), sort, has_names));
    imports.collect()
}

impl Graph<'_> {
    /// What all files say, in several parts, which come in the order of the files. `relative`: see
    /// [`look_up`](Self::look_up). `runtimes`: what a config adds to files with tags, by the number of the path, and that of
    /// what stands for it in these files.
    pub(super) fn collect(
        &self,
        files: &mut [File],
        paths: &Paths,
        relative: &[Option<Relative>],
        runtimes: &[(usize, usize)],
    ) -> Vec<Part> {
        let (more, rules) = (&self.built.more, &self.aliases.patterns);
        // Else nothing is quoted.
        let folders = self.tools.then(|| self.folders());
        in_parts(files, |first, files| {
            let mut part = Part::default();
            let mut with_path: HashMap<_, Importers> = HashMap::default();
            let mut texts: HashMap<_, (usize, Importers)> = HashMap::default();
            for (number, file) in (first..).zip(files) {
                let imports = mem::take(&mut file.imports);
                let mut found = Vec::with_capacity(imports.len());
                if can_have_tags(&file.path) && file.seen.tags_from.is_none() {
                    for (spec, added) in runtimes {
                        // Not every config adds it.
                        let files = with_path.entry(*spec).or_default();
                        add(files, number, Sort::Likely);
                        found.push((*added, Sort::Import));
                    }
                }
                for (at, sort, has_names) in imports {
                    add(with_path.entry(at).or_default(), number, sort);
                    if let Some(place) = relative[at] {
                        if has_names && (!place.is_there || more.has(&file.path, paths.at(at))) {
                            part.lost.push((number, at, sort));
                        }
                        if !place.is_known {
                            continue;
                        }
                    }
                    found.push((at, sort));
                }
                part.imports.push(found);
                for (written, sort) in mem::take(&mut file.seen.texts) {
                    let new = texts.len();
                    let known = texts.entry((written, sort == Sort::Quoted));
                    let (_, files) = known.or_insert_with(|| (new, Importers::new()));
                    add(files, number, sort);
                }
            }
            part.files.extend(with_path);
            part.files.sort_unstable_by_key(|(at, _)| *at);
            let mut texts: Vec<_> = texts.into_iter().collect();
            texts.sort_unstable_by_key(|(_, (at, _))| *at);
            let texts = texts.into_iter().map(|((written, is_quoted), (_, files))| {
                let folders = folders.filter(|_| is_quoted);
                let patterns = folders.map(|folders| patterns_of(folders, rules, &written));
                let written = match written {
                    // It is written like a glob still, with its ending.
                    Written::Relative(path) if is_quoted => Written::Relative(key(&path)),
                    written => written,
                };
                Text {
                    path: Hashed::new(written),
                    patterns: patterns.unwrap_or_default(),
                    files,
                }
            });
            part.texts = texts.collect();
            part
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::Sought;
    use super::*;

    #[test]
    fn parts_give_the_same_numbers_as_one_file_after_the_other() {
        // More files than one part has, and each path is in several of them.
        let read = |number: usize| {
            let path = ProjectPath::new(&format!("src/{}/{number}.ts", number / 7)).unwrap();
            let (near, far) = (number % 5, number % 300);
            let text = format!("import './{near}'; import '../{far}/0'; import 'shop/{far}.js'");
            let seen = Seen::new(&path, &text, &Sought::new(None));
            (path, seen)
        };
        let mut paths = Paths::default();
        let alone = (0..2000).map(read);
        let alone = alone.map(|(path, seen)| File::new(path, seen, &mut paths));
        let alone: Vec<_> = alone.collect();
        let (all, all_paths) = File::all((0..2000).map(read).collect());
        let written = |paths: &Paths| -> Vec<_> {
            let written = paths.all().map(|(written, _)| written.clone());
            written.collect()
        };
        assert_eq!(written(&all_paths), written(&paths));
        assert!(written(&paths).len() > 1000);
        for (one, other) in all.iter().zip(&alone) {
            assert_eq!((&one.path, &one.imports), (&other.path, &other.imports));
            assert_eq!(one.imports.len(), 3);
        }
        assert_eq!(all.len(), alone.len());
    }

    #[test]
    fn files_of_a_path_keep_their_order() {
        let mut paths = Paths::default();
        let at = paths.number(Written::Other("shop".into()));
        for files in [
            vec![(3, Sort::Import), (5, Sort::Literal)],
            vec![(7, Sort::Import), (9, Sort::Literal)],
            // The same files have it as a text, too, and the more certain way counts.
            vec![(5, Sort::Text), (6, Sort::Text), (7, Sort::Text)],
            Vec::new(),
            vec![(9, Sort::Likely)],
        ] {
            paths.extend(at, files);
        }
        let expected = [
            (3, Sort::Import),
            (5, Sort::Text),
            (6, Sort::Text),
            (7, Sort::Import),
            (9, Sort::Likely),
        ];
        assert_eq!(*paths.all().next().unwrap().1, expected);
    }
}
