//! Which files does each project have?
//!
//! For a few projects it costs least to go through one after the other, see [`Order`](super::Order). But a large
//! repository can have more than a thousand of them, and each has a good part of all files. So here they go through the
//! repository together: a file hands the projects that have it on to whatever it imports, until nothing changes any more.

use std::collections::BTreeMap;
use std::rc::Rc;

use oma_code_core::Refusal;
use rustc_hash::FxHashMap as HashMap;

use super::super::{Graph, is_mixed};
use super::Follower;
use super::resolver::{Import, Naming, Resolver};

/// So many projects are looked at one after the other.
pub const FEW: usize = 8;

/// The projects that have each file.
pub struct Census {
    /// Their configs, in this order. The number of a project is its place here.
    configs: Vec<Rc<str>>,
    /// Those that certainly have a file.
    sure: Sets,
    /// Those that can have it, too, because nobody can say what some import means. Nothing when there are no such imports.
    possible: Option<Sets>,
}

impl Census {
    /// # Errors
    /// The question is over.
    pub fn new(graph: &Graph) -> Result<Self, Refusal> {
        let configs = graph.configs.projects().into_iter();
        let configs: Vec<_> = configs.map(Rc::<str>::from).collect();
        let mut pass = Pass::new(graph, &configs)?;
        pass.go()?;
        let mut sure = None;
        if pass.doubt() {
            sure = Some(pass.sets.clone());
            pass.go()?;
        }
        let mut all = pass.sets;
        all.bits.truncate(graph.files.len() * all.width);
        let (sure, possible) = match sure {
            Some(sure) => (sure, Some(all)),
            None => (all, None),
        };
        Ok(Self {
            configs,
            sure,
            possible,
        })
    }

    /// The number of the project with this config.
    pub fn number(&self, config: &str) -> Option<usize> {
        self.configs
            .binary_search_by(|one| (**one).cmp(config))
            .ok()
    }

    /// Does a project have a file? `is_sure`: it does not count that it only can have it.
    pub fn has(&self, project: usize, file: usize, is_sure: bool) -> bool {
        self.sets(is_sure).has(file, project)
    }

    /// The configs of the projects that have a file, in their order.
    pub fn having(&self, file: usize, is_sure: bool) -> impl Iterator<Item = &Rc<str>> {
        let projects = numbers(self.sets(is_sure).of(file));
        projects.map(|project| &self.configs[project])
    }

    /// The same for those that have one of several files.
    pub fn having_one(&self, files: &[usize], is_sure: bool) -> impl Iterator<Item = &Rc<str>> {
        let sets = self.sets(is_sure);
        let mut all = vec![0; sets.width];
        for file in files {
            add(&mut all, sets.of(*file));
        }
        let projects = numbers(&all).collect::<Vec<_>>().into_iter();
        projects.map(|project| &self.configs[project])
    }

    fn sets(&self, is_sure: bool) -> &Sets {
        let possible = self.possible.as_ref().filter(|_| !is_sure);
        possible.unwrap_or(&self.sure)
    }
}

/// A set of projects for each file, with one bit for each of them.
#[derive(Clone)]
struct Sets {
    /// So many numbers make one set.
    width: usize,
    bits: Vec<u64>,
}

impl Sets {
    fn new(files: usize, width: usize) -> Self {
        Self {
            width,
            bits: vec![0; files * width],
        }
    }

    fn of(&self, file: usize) -> &[u64] {
        &self.bits[file * self.width..][..self.width]
    }

    fn has(&self, file: usize, project: usize) -> bool {
        self.of(file)[project / 64] & (1 << (project % 64)) != 0
    }

    fn has_all(&self, file: usize, projects: &[u64]) -> bool {
        let mut both = self.of(file).iter().zip(projects);
        both.all(|(all, some)| some & !all == 0)
    }

    /// Adds these projects to those of a file. Is one of them new there?
    fn join(&mut self, file: usize, projects: &[u64]) -> bool {
        let set = &mut self.bits[file * self.width..][..self.width];
        add(set, projects)
    }
}

/// Adds the second set to the first one. Does that change something?
fn add(set: &mut [u64], others: &[u64]) -> bool {
    let mut new = 0;
    for (all, more) in set.iter_mut().zip(others) {
        new |= more & !*all;
        *all |= more;
    }
    new != 0
}

/// Takes those out of the first set that are in the second one, too.
fn take(set: &mut [u64], others: &[u64]) -> Vec<u64> {
    let both = set.iter_mut().zip(others).map(|(all, some)| {
        let both = *all & some;
        *all &= !some;
        both
    });
    both.collect()
}

/// The set with these projects.
fn set(projects: impl Iterator<Item = usize>, width: usize) -> Vec<u64> {
    let mut set = vec![0; width];
    projects.for_each(|project| set[project / 64] |= 1 << (project % 64));
    set
}

/// The set with this one alone.
fn only(project: usize, width: usize) -> Vec<u64> {
    set(std::iter::once(project), width)
}

/// The first project in a set.
fn first(set: &[u64]) -> Option<usize> {
    numbers(set).next()
}

/// The projects in a set, by their numbers.
fn numbers(set: &[u64]) -> impl Iterator<Item = usize> {
    let words = set.iter().enumerate();
    words.flat_map(|(at, word)| {
        let rest = std::iter::successors(Some(*word), |word| Some(word & word.wrapping_sub(1)));
        let rest = rest.take_while(|word| *word != 0);
        rest.map(move |word| at * 64 + word.trailing_zeros() as usize)
    })
}

/// The projects in which the imports of a file lead where its own config says, see
/// [`Configs::deciding`](crate::config::Configs::deciding), and not where theirs does.
struct Guest {
    projects: Vec<u64>,
    /// How imports lead by its own config.
    kind: usize,
}

/// Projects in which every import leads to the same file.
struct Kind<'f, 'q> {
    resolver: Resolver<'f, 'q>,
    projects: Vec<u64>,
}

/// On the way through the repository.
struct Pass<'f, 'q> {
    graph: &'f Graph<'q>,
    /// The projects that have each file, as far as somebody has come. Behind the files come the [`keys`](Self::keys).
    sets: Sets,
    /// Is one of them new since somebody has gone on from there? And so many times it is that way.
    waits: Vec<bool>,
    left: usize,
    kinds: Vec<Kind<'f, 'q>>,
    by_naming: HashMap<Rc<Naming>, usize>,
    /// The number of the kind of each project.
    kind_of: Vec<usize>,
    guests: HashMap<usize, Guest>,
    /// All numbers in `sets`, in the order in which somebody goes through them.
    order: Vec<usize>,
    /// The imports of these files can mean what the keys with these numbers stand for, because nobody can read what their
    /// config says.
    unsure: HashMap<usize, Vec<usize>>,
    keys: Vec<&'f String>,
}

impl<'f, 'q> Pass<'f, 'q> {
    /// Begins with the files that each config names.
    fn new(graph: &'f Graph<'q>, configs: &[Rc<str>]) -> Result<Self, Refusal> {
        let (files, width) = (graph.files.len(), configs.len().div_ceil(64));
        let mut pass = Self {
            graph,
            sets: Sets::new(files, width),
            waits: vec![false; files],
            left: 0,
            kinds: Vec::new(),
            by_naming: HashMap::default(),
            kind_of: Vec::with_capacity(configs.len()),
            guests: HashMap::default(),
            order: Vec::new(),
            unsure: HashMap::default(),
            keys: Vec::new(),
        };
        // The projects that list the same files, with one of their configs.
        let mut listings = BTreeMap::new();
        let mut types = Vec::new();
        for (project, path) in configs.iter().enumerate() {
            graph.check()?;
            let own = only(project, width);
            let same = listings.entry(graph.configs.read(path).choice());
            let (_, projects) = same.or_insert_with(|| (path, vec![0; width]));
            add(projects, &own);
            let follower = Follower::new(graph, Some(&**path), true);
            types.extend(follower.types().into_iter().map(|file| (file, project)));
            let kind = pass.kind(follower.resolver);
            add(&mut pass.kinds[kind].projects, &own);
            pass.kind_of.push(kind);
        }
        for (path, projects) in listings.into_values() {
            graph.check()?;
            for file in graph.listing(path).files() {
                pass.join(*file, &projects);
            }
        }
        pass.guests = pass.guests(configs)?;
        for (file, project) in types {
            pass.join(file, &only(project, width));
        }
        pass.order = pass.order()?;
        Ok(pass)
    }

    /// The number of the kind of project in which imports lead where this one says.
    fn kind(&mut self, resolver: Resolver<'f, 'q>) -> usize {
        let new = self.kinds.len();
        let kind = self.by_naming.entry(resolver.naming().clone());
        let kind = *kind.or_insert(new);
        if kind == new {
            let projects = vec![0; self.sets.width];
            self.kinds.push(Kind { resolver, projects });
        }
        kind
    }

    /// Whose own config decides about the imports of a file, in which projects? So far each file has only those that list
    /// it.
    fn guests(&mut self, configs: &[Rc<str>]) -> Result<HashMap<usize, Guest>, Refusal> {
        let (graph, width) = (self.graph, self.sets.width);
        let (mut guests, mut referring) = (HashMap::default(), HashMap::<String, _>::default());
        for (project, path) in configs.iter().enumerate() {
            for other in graph.configs.referred(path).iter() {
                let projects = referring.entry(other.clone());
                let projects = projects.or_insert_with(|| vec![0; width]);
                add(projects, &only(project, width));
            }
        }
        // The projects that get only what a build makes of a package, by the folder of that.
        let mut without_source = HashMap::default();
        for (file, path) in graph.files.iter().enumerate() {
            let home = graph.own.around(&graph.disk.full(&path.folder()));
            let home = home.filter(|home| graph.own.is_built(home));
            if home.is_none() && referring.is_empty() {
                continue;
            }
            graph.check()?;
            let Some(own) = graph.configs.of(path) else {
                continue;
            };
            let mut projects = vec![0; width];
            if let Some(home) = home {
                let without = without_source.entry(home.clone()).or_insert_with(|| {
                    let has = |path: &Rc<str>| graph.configs.has_source(Some(&**path), &home);
                    let all = configs.iter().enumerate();
                    let without = all.filter(|(_, path)| !has(path));
                    set(without.map(|(project, _)| project), width)
                });
                add(&mut projects, without);
                take(&mut projects, self.sets.of(file));
            }
            if let Some(referring) = referring.get(&*own) {
                add(&mut projects, referring);
            }
            let config = graph.configs.read(&own);
            let kind = self.kind(Resolver::new(graph, Some(config)));
            // Most configs of a repository say the same, and its own one in any case.
            take(&mut projects, &self.kinds[kind].projects);
            if projects.iter().any(|word| *word != 0) {
                guests.insert(file, Guest { projects, kind });
            }
        }
        Ok(guests)
    }

    /// All files, so that most of them come before what they import: then hardly one has to be looked at again.
    fn order(&self) -> Result<Vec<usize>, Refusal> {
        let files = self.graph.files.len();
        let (mut seen, mut order) = (vec![false; files], Vec::with_capacity(files));
        let kind = |file| first(self.sets.of(file)).map(|project| self.kind_of[project]);
        let next = |file, kind: usize| {
            let imports = self.imports(file, kind).into_iter();
            imports.map(|import| import.to)
        };
        for start in 0..files {
            let Some(own) = kind(start).filter(|_| !seen[start]) else {
                continue;
            };
            seen[start] = true;
            let mut way = vec![(start, own, next(start, own))];
            while let Some((file, own, imports)) = way.last_mut() {
                let Some(to) = imports.next() else {
                    order.push(*file);
                    way.pop();
                    continue;
                };
                if !std::mem::replace(&mut seen[to], true) {
                    self.graph.check()?;
                    let own = kind(to).unwrap_or(*own);
                    way.push((to, own, next(to, own)));
                }
            }
        }
        order.reverse();
        order.extend((0..files).filter(|file| !seen[*file]));
        Ok(order)
    }

    /// The imports of a file that bring another one into the projects of a kind.
    fn imports(&self, file: usize, kind: usize) -> Vec<Import<'f>> {
        let mut imports = self.kinds[kind].resolver.imports(file);
        // A page like `cart.vue` is part of the project, although the compiler does not load it.
        let is_part = |import: &Import| import.is_loaded || is_mixed(&self.graph.files[import.to]);
        imports.retain(is_part);
        imports
    }

    fn join(&mut self, at: usize, projects: &[u64]) {
        if self.sets.join(at, projects) && !std::mem::replace(&mut self.waits[at], true) {
            self.left += 1;
        }
    }

    /// Goes on until nothing changes.
    fn go(&mut self) -> Result<(), Refusal> {
        while self.left > 0 {
            for at in 0..self.order.len() {
                let at = self.order[at];
                if std::mem::take(&mut self.waits[at]) {
                    self.left -= 1;
                    self.graph.check()?;
                    self.hand_on(at);
                }
            }
        }
        Ok(())
    }

    /// Hands the projects of a file on to what it imports, or those of a key to the files for which that stands.
    fn hand_on(&mut self, at: usize) {
        let mut projects = self.sets.of(at).to_vec();
        if let Some(key) = at.checked_sub(self.graph.files.len()) {
            let files = self.graph.meant_by(std::slice::from_ref(self.keys[key]));
            files
                .into_iter()
                .for_each(|file| self.join(file, &projects));
            return;
        }
        let keys = self.unsure.get(&at).cloned().unwrap_or_default();
        keys.into_iter().for_each(|key| self.join(key, &projects));
        if let Some(guest) = self.guests.get(&at) {
            let kind = guest.kind;
            let projects = take(&mut projects, &guest.projects);
            self.follow(at, kind, &projects);
        }
        while let Some(project) = first(&projects) {
            let kind = self.kind_of[project];
            let same = take(&mut projects, &self.kinds[kind].projects);
            self.follow(at, kind, &same);
        }
    }

    /// Hands these projects on to what the file imports in them.
    fn follow(&mut self, file: usize, kind: usize, projects: &[u64]) {
        let graph = self.graph;
        for import in self.imports(file, kind) {
            if self.sets.has_all(import.to, projects) {
                continue;
            }
            // Now somebody has to look what stands there.
            let mut unsure = import.unsure.into_iter();
            if unsure.all(|written| graph.read(file).contains(written)) {
                self.join(import.to, projects);
            }
        }
    }

    /// From now on it counts, too, what an import can mean of which nobody knows where it leads. Has a project such a file?
    fn doubt(&mut self) -> bool {
        let (graph, files) = (self.graph, self.graph.files.len());
        let mut known = HashMap::default();
        for (path, keys) in &graph.unsure {
            let Ok(file) = graph.files.binary_search(path) else {
                continue;
            };
            let keys = keys.iter().map(|key| {
                let new = files + known.len();
                *known.entry(key).or_insert_with(|| {
                    self.keys.push(key);
                    new
                })
            });
            self.unsure.insert(file, keys.collect());
        }
        for file in self.unsure.keys() {
            if self.sets.of(*file).iter().any(|word| *word != 0) {
                self.waits[*file] = true;
                self.left += 1;
            }
        }
        let all = files + self.keys.len();
        self.sets.bits.resize(all * self.sets.width, 0);
        self.waits.resize(all, false);
        self.order.extend(files..all);
        self.left > 0
    }
}
