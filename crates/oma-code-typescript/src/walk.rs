//! What can decide the type of a value, and which of it is not loaded.
//!
//! With only a few files of a project the compiler says `any` where something is missing. That shows. But
//! where it has to take one of several ways, like one form of a function, it then takes a wrong one and does
//! not say so. The walk goes back from a place to everything that can decide what stands there: from a name
//! to its declaration, from there to the names in annotations, values and results, until it meets only what
//! is not loaded. So it knows which files are missing, and which answers are certain without them.
//!
//! It rather takes a name too many than one too few, and it never says what a name means: that is for the
//! compiler. After it has loaded more, the walk goes on where something was missing:
//!
//! ```ignore
//! let mut walk = Walk::new(&ways);
//! loop {
//!     compiler.load(level, vec![project.clone()])?;
//!     walk.go(checker, &places)?;
//!     if !walk.extend(&mut project, with_packages) {
//!         break;
//!     }
//! }
//! let is_certain = walk.behind(&places[0]).is_certain();
//! ```
//!
//! Three things are beyond it. What other files add to a module or to everything shows only in a whole project.
//! Of types that the compiler compares, it looks at the members of the two types, but not deeper. And of
//! two types in a union, as in `[a, b]`, the compiler drops one that says nothing new. It can do so because the
//! type of a member is missing in both.

pub mod guards;
mod look;

pub use look::WITHOUT_DECLARATION;

use std::collections::{BTreeSet, HashMap, HashSet};

use oma_code_core::Refusal;

use crate::program::{Checker, Handle, Project};
use crate::ways::{Import, Ways};

/// So many steps are cheaper than a whole project.
const MOST_STEPS: usize = 9000;

/// Something that is not loaded, or not known.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Lack {
    /// An import that needs a file of the repository.
    File(Import),
    /// An import that leads out of the repository.
    Package(Import),
    /// A name that no loaded file declares, so it is one of the library, of a package or of an ambient file.
    Global(String),
    /// The same for a type of the library that no type of a project can pass through, like `AbortSignal`.
    Plain(String),
    /// The small library knows this name well enough to choose by it, but the real one has more of it.
    StandIn(String),
    /// A tag like `<div>` of which nobody says what it takes, or not all of it.
    Tag(String),
    /// A type has no such property. This follows from something else that is missing.
    Property(String),
    /// Something decides here that the walk does not follow.
    Unknown,
}

impl Lack {
    /// Can it change what the compiler chooses?
    pub fn is_gap(&self) -> bool {
        !matches!(self, Self::StandIn(_) | Self::Property(_))
    }

    /// Is it still missing when everything is loaded? The others say that the walk does not know enough, but
    /// then the compiler does.
    fn is_lost(&self) -> bool {
        match self {
            Self::File(_) | Self::Package(_) | Self::Tag(_) => true,
            Self::Global(name) => name != "ImportMeta",
            _ => false,
        }
    }
}

/// What stands behind a place.
#[derive(Debug, Clone, Default)]
pub struct Behind {
    pub lacks: BTreeSet<Lack>,
    /// The compiler takes one of several ways here, and something that decides which one is missing. So what
    /// it says can be wrong.
    pub is_chosen: bool,
    /// The compiler takes one of several ways by a type like `Register extends { cart: infer C } ? C : any`. When
    /// nothing of it is missing, other files can still add to it.
    pub is_conditional: bool,
    /// The type comes in through a function that is called with it, or through a tag.
    pub is_given: bool,
    /// The place is a key, and nobody says what the object around it should be. So the key declares itself.
    pub is_free: bool,
    /// A class, an interface or another named type of the repository is on the way.
    pub has_own_types: bool,
    /// A class or an interface is on the way. Other files can add to these.
    pub can_grow: bool,
    /// The files on the way, as in a [`Handle`].
    pub files: BTreeSet<String>,
}

impl Behind {
    /// Is it certain what the compiler finds here? Nothing of the repository is missing, and it had no choice
    /// that something missing could change. What it does not find can still be there. When it finds only the
    /// key itself, that is an answer if the key is free, and otherwise the same as nothing.
    pub fn is_certain(&self) -> bool {
        let is_open = |lack: &Lack| matches!(lack, Lack::File(_) | Lack::Tag(_) | Lack::Unknown);
        !self.is_chosen && !self.lacks.iter().any(is_open)
    }

    /// Can a type be hidden behind something that is missing? Then the compiler makes one up from the way it
    /// is used, as for `({ total }) => total` in a call of an unknown function.
    pub fn is_hidden(&self) -> bool {
        let hides = |lack: &Lack| lack.is_gap() && !matches!(lack, Lack::Plain(_));
        self.lacks.contains(&Lack::Unknown) || self.is_given && self.lacks.iter().any(hides)
    }
}

/// One thing that decides a type.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Step {
    /// The place that was asked about: what says what it means?
    Place(Handle),
    /// A name in an expression or in a type.
    Name(Handle),
    /// The name of a function that is called: only its result counts.
    Called(Handle),
    /// The variable in `{ total }`.
    Shorthand(Handle),
    /// The path in `import("./cart")`.
    Module(Handle),
    Declared(Handle),
    /// What a function takes.
    Parameters(Handle),
    /// A call: often it depends on what is given to it what comes back.
    Call(Handle),
    /// `const { total } = cart`: the property with this name in the type that the pattern takes apart.
    Taken(Handle, String),
    /// The property with this name in the type that is expected of an object.
    Expected(Handle, String),
    /// What stands around an expression can say of which type it should be.
    Around(Handle),
    /// All names in an object that is given away: one of its keys can decide the type of another one.
    Inside(Handle),
    /// `shape instanceof Derived`, `isText(node)`: a test that can say more about a value.
    Test(Handle),
    /// `<Cart />` as a value: every tag gives the same type.
    Element(Handle),
}

impl Step {
    fn at(&self) -> &Handle {
        match self {
            Self::Place(at)
            | Self::Name(at)
            | Self::Called(at)
            | Self::Shorthand(at)
            | Self::Module(at)
            | Self::Declared(at)
            | Self::Parameters(at)
            | Self::Call(at)
            | Self::Taken(at, _)
            | Self::Expected(at, _)
            | Self::Around(at)
            | Self::Inside(at)
            | Self::Test(at)
            | Self::Element(at) => at,
        }
    }
}

/// Does the compiler take one of several ways here?
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
enum Choice {
    #[default]
    No,
    /// Everything that decides it stands behind this step.
    Here,
    /// It can stand anywhere on the way, like the `T` of `T extends Cart ? A : B`.
    Anywhere,
}

/// What a step leads to.
#[derive(Debug, Default)]
struct Seen {
    next: Vec<Step>,
    lacks: Vec<Lack>,
    choice: Choice,
    is_given: bool,
    is_free: bool,
    is_own_type: bool,
    can_grow: bool,
    /// The compiler had to find out a type for it. So it depends on everything that stands behind the step
    /// from which the walk came here.
    is_typed: bool,
    /// The import that says what tags are, when that is missing. Nobody writes it.
    tags: Option<Import>,
}

pub struct Walk<'q> {
    ways: &'q Ways<'q>,
    seen: HashMap<Step, Seen>,
    /// The steps with a gap behind them.
    unsure: HashSet<Step>,
    is_whole: bool,
}

impl<'q> Walk<'q> {
    /// It is for one program, and for all that are loaded in its place with more files. With another library
    /// everything has to be looked at again.
    pub fn new(ways: &'q Ways<'q>) -> Self {
        Self {
            ways,
            seen: HashMap::new(),
            unsure: HashSet::new(),
            is_whole: true,
        }
    }

    /// Goes on from the names at these places until it meets only what this program does not have.
    ///
    /// # Errors
    /// The question is over.
    pub fn go(&mut self, checker: Checker, places: &[Handle]) -> Result<(), Refusal> {
        // Only behind these can there be more than before.
        let mut open = self.before(|_| true);
        let next = open.iter().filter_map(|step| self.seen.get(step));
        let next = next.flat_map(|seen| &seen.next);
        let typed = next.filter(|step| self.seen.get(step).is_some_and(|seen| seen.is_typed));
        let typed: Vec<_> = typed.cloned().collect();
        open.extend(typed);
        self.seen.retain(|step, _| !open.contains(step));
        let mut layer = Vec::new();
        self.add(&mut layer, places.iter().cloned().map(Step::Place));
        while !layer.is_empty() && self.seen.len() < MOST_STEPS {
            let found = checker.decide(&layer, |step| look::look(self, checker, step))?;
            let mut next = Vec::new();
            for (step, found) in layer.into_iter().zip(found) {
                let mut seen = found.unwrap_or_else(|_| Seen {
                    lacks: vec![Lack::Unknown],
                    ..Seen::default()
                });
                if checker.has_everything() {
                    seen.lacks.retain(Lack::is_lost);
                }
                next.extend(seen.next.iter().cloned());
                self.seen.insert(step, seen);
            }
            layer = Vec::new();
            self.add(&mut layer, next.into_iter());
        }
        self.is_whole = layer.is_empty();
        self.unsure = self.before(Lack::is_gap);
        Ok(())
    }

    /// Adds the steps that nobody has looked at, each once.
    fn add(&self, layer: &mut Vec<Step>, steps: impl Iterator<Item = Step>) {
        let mut added = HashSet::new();
        let steps = steps.filter(|step| !self.seen.contains_key(step));
        layer.extend(steps.filter(|step| added.insert(step.clone())));
    }

    /// All steps that lead to something that lacks such a thing.
    fn before(&self, is_wanted: impl Fn(&Lack) -> bool) -> HashSet<Step> {
        let mut origins: HashMap<&Step, Vec<&Step>> = HashMap::new();
        let mut queue = Vec::new();
        for (step, seen) in &self.seen {
            for next in &seen.next {
                origins.entry(next).or_default().push(step);
            }
            if seen.lacks.iter().any(&is_wanted) {
                queue.push(step);
            }
        }
        let mut found: HashSet<&Step> = queue.iter().copied().collect();
        while let Some(step) = queue.pop() {
            let new = origins.get(step).into_iter().flatten();
            queue.extend(new.filter(|step| found.insert(step)));
        }
        found.into_iter().cloned().collect()
    }

    /// Has it come to its end? Otherwise so much decides that only the whole project can help.
    pub fn is_whole(&self) -> bool {
        self.is_whole
    }

    /// Adds what would help to the project that the walk went through. Is there anything new?
    pub fn extend(&self, project: &mut Project, with_packages: bool) -> bool {
        let old = (project.others.len(), project.outside.len());
        for file in self.wanted(with_packages) {
            match self.ways.inside(&file) {
                Some(file) if project.files.contains(&file) => {}
                Some(file) => drop(project.others.insert(file)),
                None => drop(project.outside.insert(file)),
            }
        }
        // They can lie in a package of the repository that the compiler does not find by itself.
        let options = self.ways.options(project.config.as_deref());
        let is_new = options != project.options;
        project.options = options;
        is_new || old != (project.others.len(), project.outside.len())
    }

    /// The files that would help, by their absolute paths, also those that are loaded already.
    fn wanted(&self, with_packages: bool) -> BTreeSet<String> {
        let imports = self.seen.values().flat_map(|seen| {
            let lacks = seen.lacks.iter().filter_map(|lack| match lack {
                Lack::File(import) => Some(import),
                Lack::Package(import) if with_packages => Some(import),
                _ => None,
            });
            lacks.chain(seen.tags.as_ref().filter(|_| with_packages))
        });
        let ways = imports.map(|import| self.ways.follow(import));
        ways.flat_map(|way| way.files.clone()).collect()
    }

    /// What stands behind a place from which the walk went.
    pub fn behind(&self, place: &Handle) -> Behind {
        let mut out = Behind::default();
        let mut chooses_anywhere = false;
        let start = Step::Place(place.clone());
        let around = self.seen.get(&start).into_iter();
        let mut around = around.flat_map(|seen| &seen.next);
        out.is_free = around.any(|step| {
            matches!(step, Step::Around(_)) && self.seen.get(step).is_some_and(|seen| seen.is_free)
        });
        let mut found = HashSet::from([&start]);
        let mut queue = vec![&start];
        while let Some(step) = queue.pop() {
            out.files.insert(step.at().file().to_owned());
            let Some(seen) = self.seen.get(step) else {
                // The walk stopped before it.
                out.lacks.insert(Lack::Unknown);
                continue;
            };
            out.lacks.extend(seen.lacks.iter().cloned());
            out.is_given |= seen.is_given;
            out.has_own_types |= seen.is_own_type;
            out.can_grow |= seen.can_grow;
            out.is_chosen |= seen.choice == Choice::Here && self.unsure.contains(step);
            chooses_anywhere |= seen.choice == Choice::Anywhere;
            queue.extend(seen.next.iter().filter(|step| found.insert(step)));
        }
        out.is_chosen |= chooses_anywhere && out.lacks.iter().any(Lack::is_gap);
        out.is_conditional = chooses_anywhere;
        out
    }
}

#[cfg(test)]
mod tests;
