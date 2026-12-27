//! Where are the files of a folder in a list that has the order of the paths?

use std::cmp::Reverse;
use std::ops::Range;

use oma_code_core::ProjectPath;
use rustc_hash::FxHashMap as HashMap;

use crate::disk::{folder, is_below};

/// All files below a folder stand one after the other. The folders are in lower case, because some disks do not care about
/// it, and so one of them can have several runs.
#[derive(Default)]
pub struct Runs(HashMap<String, Vec<Range<usize>>>);

impl Runs {
    pub fn new(files: &[ProjectPath]) -> Self {
        let mut runs = Self::default();
        // The folder of the last file and those above it, each with the number of its first file.
        let mut open = vec![("", 0)];
        for (number, file) in files.iter().enumerate() {
            let at = folder(file.as_str()).unwrap_or_default();
            while let Some((last, begin)) = open.pop() {
                if last.is_empty() || last == at || is_below(at, last) {
                    open.push((last, begin));
                    break;
                }
                runs.add(last, begin..number);
            }
            while let Some((last, _)) = open.last().filter(|(last, _)| last.len() < at.len()) {
                let begin = if last.is_empty() { 0 } else { last.len() + 1 };
                let end = at[begin..].find('/').map_or(at.len(), |end| begin + end);
                open.push((&at[..end], number));
            }
        }
        for (last, begin) in open {
            runs.add(last, begin..files.len());
        }
        runs
    }

    fn add(&mut self, folder: &str, run: Range<usize>) {
        self.0.entry(folder.to_lowercase()).or_default().push(run);
    }

    /// The files below a folder.
    pub fn of(&self, folder: &str) -> &[Range<usize>] {
        self.0.get(folder).map_or(&[], Vec::as_slice)
    }
}

/// The same numbers in their order, each of them once.
pub fn joined(mut runs: Vec<Range<usize>>) -> Vec<Range<usize>> {
    runs.sort_unstable_by_key(|run| (run.start, Reverse(run.end)));
    let mut end = 0;
    runs.retain_mut(|run| {
        run.start = run.start.max(end);
        end = end.max(run.end);
        run.start < run.end
    });
    runs
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::random::Random;

    #[test]
    fn the_files_of_a_folder() {
        let mut random = Random(3);
        for _ in 0..40 {
            let names = ["a", "A", "a-b", "a.b", "b", "ab"];
            let files = (0..random.below(30)).map(|_| {
                let folders = (0..random.below(4)).map(|_| names[random.below(names.len())]);
                let folders: Vec<_> = folders.collect();
                let file = format!("{}/f{}.ts", folders.join("/"), random.below(3));
                ProjectPath::new(file.trim_start_matches('/')).unwrap()
            });
            let mut files: Vec<_> = files.collect();
            files.sort();
            files.dedup();
            let runs = Runs::new(&files);
            let of = |at: &str| {
                let runs = runs.of(at).iter().cloned();
                runs.flatten().collect::<Vec<_>>()
            };
            for at in ["", "a", "a-b", "a.b", "a/a", "a/b", "b/a/ab", "c"] {
                let is_in = |number: &usize| {
                    let file = files[*number].as_str().to_lowercase();
                    at.is_empty() || is_below(&file, at)
                };
                let expected: Vec<_> = (0..files.len()).filter(is_in).collect();
                assert_eq!(of(at), expected, "{at} in {files:?}");
            }
        }
    }

    #[test]
    fn numbers_come_once() {
        for (runs, expected) in [
            (vec![], vec![]),
            (vec![3..5, 0..2], vec![0, 1, 3, 4]),
            (vec![0..5, 2..3, 0..4], vec![0, 1, 2, 3, 4]),
            (vec![2..6, 0..3, 7..7], vec![0, 1, 2, 3, 4, 5]),
        ] {
            let numbers: Vec<usize> = joined(runs).into_iter().flatten().collect();
            assert_eq!(numbers, expected);
        }
    }
}
