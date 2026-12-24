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
//! Often the compiler chooses by comparing types: it takes the first form of a function that goes with what is
//! given, and of the types in `[cart, order]` it drops one that says nothing new. A member whose type is missing
//! goes with everything. So the walk goes on at each such member that both types have (`compare.rs`). What a
//! conditional type compares can be each type on the way, and these are known only at the end (`branch.rs`).
//!
//! In the same way it picks a part of a union behind `cart.kind === FULL` and behind `cart = load()`, and when it
//! does not know the other side, it names all parts and does not say so (`look/picked.rs`).
//!
//! One thing is beyond the walk: what other files add to a module or to everything shows only in a whole project.

mod branch;
mod compare;
pub mod guards;
mod look;

pub use look::{WITHOUT_DECLARATION, is_const};

use std::collections::{BTreeSet, HashMap, HashSet};

use oma_code_core::Refusal;

use crate::program::{Checker, Handle, Project, Type};
use crate::ways::{Import, Ways};
use compare::{Compared, Shape};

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
    /// Nobody knows the type that should have this property, or somebody has written `any`. This follows from
    /// something else that is missing.
    Property(String),
    /// The type is known and has no such property. The small library has only a part of what lists and texts have.
    /// Or a file that is not loaded adds it.
    Absent(String),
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
    /// Members from two files that the compiler can take for each other. Which one it finds depends on the order in
    /// which it reads all files of a project.
    pub alike: Vec<[Handle; 2]>,
}

impl Behind {
    /// Is it certain what the compiler finds here? Nothing of the repository is missing, and it had no choice
    /// that something missing could change. What it does not find can still be there. When it finds only the
    /// key itself, that is an answer if the key is free, and otherwise the same as nothing.
    pub fn is_certain(&self) -> bool {
        let is_open = |lack: &Lack| matches!(lack, Lack::File(_) | Lack::Tag(_) | Lack::Unknown);
        !self.is_chosen && !self.lacks.iter().any(is_open)
    }

    /// The compiler finds nothing that declares the name. Is there nothing? When `Flow` is not loaded, it does not
    /// say so in `function* (): Flow<Cart> { yield { total: 1 } }`, nor for `open.total` with
    /// `interface Open extends Flow<Cart> { [name: string]: unknown }`.
    pub fn is_undeclared(&self) -> bool {
        let follows = |lack: &Lack| matches!(lack, Lack::Property(_));
        self.is_free || self.lacks.iter().all(follows)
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
    /// The same for an object or a function where that counts more than what it says itself: `this` in the
    /// object, and `total` in `(total = 1) => total`.
    Told(Handle),
    /// All names in an object that is given away: one of its keys can decide the type of another one.
    Inside(Handle),
    /// `shape instanceof Derived`, `isText(node)`: a test that can say more about a value.
    Test(Handle),
    /// `cart` behind `cart.kind === "full"` or `cart = load()`: which part of a union is it there?
    Picked(Handle),
    /// What a type extends. Without that it lacks members.
    Based(Handle),
    /// `<Cart />` as a value: every tag gives the same type.
    Element(Handle),
    /// `[cart, order]`: the compiler makes one type from several, and drops one that says nothing new.
    Joined(Handle),
    /// `price + tax`, `-price`: what comes out when nobody knows the price?
    Calculated(Handle),
    /// `${SPACE}/add`: the compiler knows which text it is when it finds a constant for each name in it.
    Constant(Handle),
    /// `T extends Cart ? A : B`: the compiler takes one of two ways. What it compares can be each type that the
    /// walk goes through, so it looks at this at the end.
    Branch(Handle),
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
            | Self::Told(at)
            | Self::Inside(at)
            | Self::Test(at)
            | Self::Picked(at)
            | Self::Based(at)
            | Self::Element(at)
            | Self::Joined(at)
            | Self::Calculated(at)
            | Self::Constant(at)
            | Self::Branch(at) => at,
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
    compared: Compared,
    /// See [`Behind::alike`].
    alike: Vec<[Handle; 2]>,
}

pub struct Walk<'q> {
    ways: &'q Ways<'q>,
    seen: HashMap<Step, Seen>,
    /// The conditional types on the way.
    branches: BTreeSet<Handle>,
    /// What the types have that the compiler compares. Their numbers hold only for one program.
    shapes: HashMap<Type, Shape>,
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
            branches: BTreeSet::new(),
            shapes: HashMap::new(),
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
        self.seen
            .retain(|step, _| !open.contains(step) && !matches!(step, Step::Branch(_)));
        self.shapes.clear();
        self.follow(checker, places.iter().cloned().map(Step::Place))?;
        // The conditional types come last, and once more when the way got longer.
        let mut known = 0;
        while self.is_whole && !self.branches.is_empty() {
            let steps = self.seen.keys();
            let steps = steps.filter(|step| !matches!(step, Step::Branch(_)));
            let count = steps.count();
            if count == known {
                break;
            }
            known = count;
            let next = self.branch(checker)?;
            self.follow(checker, next.into_iter())?;
        }
        self.unsure = self.before(Lack::is_gap);
        Ok(())
    }

    /// Looks at these steps, and at what they lead to.
    fn follow(
        &mut self,
        checker: Checker,
        steps: impl Iterator<Item = Step>,
    ) -> Result<(), Refusal> {
        let mut layer = self.unseen(steps);
        while !layer.is_empty() && self.seen.len() < MOST_STEPS {
            let found = checker.decide(&layer, |step| look::look(self, checker, step))?;
            let found = found.into_iter().map(|found| {
                found.unwrap_or_else(|_| Seen {
                    lacks: vec![Lack::Unknown],
                    ..Seen::default()
                })
            });
            let mut found: Vec<_> = found.collect();
            self.compare(checker, &mut found)?;
            let next = found.iter().flat_map(|seen| seen.next.iter().cloned());
            let next: Vec<_> = next.collect();
            for (step, seen) in layer.into_iter().zip(found) {
                self.keep(checker, step, seen);
            }
            layer = self.unseen(next.into_iter());
        }
        self.is_whole = layer.is_empty();
        Ok(())
    }

    fn keep(&mut self, checker: Checker, step: Step, mut seen: Seen) {
        if checker.has_everything() {
            seen.lacks.retain(Lack::is_lost);
        }
        self.seen.insert(step, seen);
    }

    /// The steps that nobody has looked at, each once. Branches are put aside.
    fn unseen(&mut self, steps: impl Iterator<Item = Step>) -> Vec<Step> {
        let mut added = HashSet::new();
        let mut layer = Vec::new();
        for step in steps {
            if let Step::Branch(at) = step {
                self.branches.insert(at);
            } else if !self.seen.contains_key(&step) && added.insert(step.clone()) {
                layer.push(step);
            }
        }
        layer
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

    /// All steps behind this one, and those that are near to it come first.
    fn steps<'w>(&'w self, start: &'w Step) -> Vec<&'w Step> {
        let mut steps = vec![start];
        let mut found = HashSet::from([start]);
        let mut done = 0;
        while let Some(step) = steps.get(done) {
            let next = self.seen.get(*step).into_iter();
            let next = next.flat_map(|seen| &seen.next);
            steps.extend(next.filter(|step| found.insert(step)));
            done += 1;
        }
        steps
    }

    /// The names through which the walk went from this place, and those that are near to it come first.
    pub fn names(&self, place: &Handle) -> Vec<&Handle> {
        let Some((start, _)) = self.seen.get_key_value(&Step::Place(place.clone())) else {
            return Vec::new();
        };
        let names = self.steps(start).into_iter().filter_map(|step| match step {
            Step::Name(name) => Some(name),
            _ => None,
        });
        names.collect()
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
        for step in self.steps(&start) {
            out.files.insert(step.at().file().to_owned());
            let Some(seen) = self.seen.get(step) else {
                // The walk stopped before it.
                out.lacks.insert(Lack::Unknown);
                continue;
            };
            out.lacks.extend(seen.lacks.iter().cloned());
            out.alike.extend(seen.alike.iter().cloned());
            out.is_given |= seen.is_given;
            out.has_own_types |= seen.is_own_type;
            out.can_grow |= seen.can_grow;
            out.is_chosen |= seen.choice == Choice::Here && self.unsure.contains(step);
            chooses_anywhere |= seen.choice == Choice::Anywhere;
        }
        out.is_chosen |= chooses_anywhere && out.lacks.iter().any(Lack::is_gap);
        out.is_conditional = chooses_anywhere;
        out
    }
}

#[cfg(test)]
mod tests;
