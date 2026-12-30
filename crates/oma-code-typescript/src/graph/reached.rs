//! Files that can have something.

use std::collections::BTreeSet;
use std::mem;
use std::sync::Arc;

use oma_code_core::ProjectPath;

/// Some files. Often that is most of a large repository, and a question has several such sets. So a file of the graph is
/// only a flag here.
#[derive(Debug, Clone, Default)]
pub struct Reached {
    /// All files of the graph, in their order.
    all: Arc<Vec<ProjectPath>>,
    /// Which of them.
    has: Vec<bool>,
    /// Those that the graph does not have.
    others: BTreeSet<ProjectPath>,
}

impl Reached {
    pub(super) fn new(
        all: &Arc<Vec<ProjectPath>>,
        has: Vec<bool>,
        others: BTreeSet<ProjectPath>,
    ) -> Self {
        Self {
            all: all.clone(),
            has,
            others,
        }
    }

    pub fn contains(&self, file: &ProjectPath) -> bool {
        match self.all.binary_search(file) {
            Ok(number) => self.has[number],
            Err(_) => self.others.contains(file),
        }
    }

    /// The same for a file of the graph, by its number.
    pub(super) fn has(&self, number: usize) -> bool {
        self.has[number]
    }

    /// Adds a file. Is it new?
    pub fn insert(&mut self, file: ProjectPath) -> bool {
        match self.all.binary_search(&file) {
            Ok(number) => !mem::replace(&mut self.has[number], true),
            Err(_) => self.others.insert(file),
        }
    }

    /// Those of the graph come first, in their order.
    pub fn iter(&self) -> impl Iterator<Item = &ProjectPath> {
        let own = self.numbers().map(|number| &self.all[number]);
        own.chain(&self.others)
    }

    /// The numbers of those that the graph has, in their order.
    pub(super) fn numbers(&self) -> impl Iterator<Item = usize> {
        let has = self.has.iter().enumerate();
        has.filter(|(_, has)| **has).map(|(number, _)| number)
    }

    pub fn len(&self) -> usize {
        self.numbers().count() + self.others.len()
    }

    pub fn is_empty(&self) -> bool {
        self.iter().next().is_none()
    }

    /// Has the other one all of these, too? Both are of one graph.
    pub fn is_subset(&self, other: &Self) -> bool {
        let mut has = self.has.iter().zip(&other.has);
        has.all(|(one, other)| one <= other) && self.others.is_subset(&other.others)
    }
}

impl Extend<ProjectPath> for Reached {
    fn extend<T: IntoIterator<Item = ProjectPath>>(&mut self, files: T) {
        for file in files {
            self.insert(file);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_of_a_graph_and_others() {
        let path = |file: &str| ProjectPath::new(file).unwrap();
        let all = Arc::new(["a.ts", "c.ts", "d.ts"].map(path).to_vec());
        let mut some = Reached::new(&all, vec![true, false, false], [path("b.ts")].into());
        let first = some.clone();
        let shown = |files: &Reached| {
            let files = files.iter().map(ProjectPath::as_str);
            files.collect::<Vec<_>>().join(" ")
        };
        assert_eq!(shown(&some), "a.ts b.ts");
        assert!(some.insert(path("d.ts")) && !some.insert(path("d.ts")));
        some.extend(["b.ts", "e.ts"].map(path));
        assert_eq!(shown(&some), "a.ts d.ts b.ts e.ts");
        assert_eq!(some.numbers().collect::<Vec<_>>(), [0, 2]);
        assert_eq!((first.len(), some.len()), (2, 4));
        let has = ["a.ts", "b.ts", "c.ts", "d.ts", "e.ts", "f.ts"];
        let has = has.map(|file| some.contains(&path(file)));
        assert_eq!(has, [true, true, false, true, true, false]);
        assert!(first.is_subset(&some) && !some.is_subset(&first));

        // Without a graph there is nothing at first.
        let mut none = Reached::default();
        assert!(none.is_empty() && !none.contains(&path("a.ts")));
        assert!(none.insert(path("a.ts")) && !none.is_empty());
    }
}
