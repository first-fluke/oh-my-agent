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
//! A key can pick the type of a member without its name, as in `Shelf[K]`. What the key can be is known at the end, too
//! (`look/keyed.rs`).
//!
//! There are ways that it does not follow. But where the compiler does not know a type, something has to be missing. When
//! nothing is missing behind such a step, the walk says [`Lack::Unknown`] itself (`behind.rs`). It also does that when a
//! value has a type of the repository that nothing on the way names: then the compiler has found it in a way that the walk
//! has not seen, and there it can have chosen. So a way that it does not know costs time.
//! Only of what such a type extends the compiler says nothing when it is missing. So the walk also goes on at the
//! declarations of the type of each value whose member it meets.
//!
//! One thing is beyond the walk: what other files add to a module or to everything. It says only the names of what
//! they can add to, see [`Walk::declares`].

mod behind;
mod branch;
mod compare;
pub mod guards;
mod look;

pub use behind::Behind;
pub use look::{
    GROWING, WITHOUT_DECLARATION, called, given, holds_for_everyone, is_const, parameters, plain,
};

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;

use oma_code_core::Refusal;
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

use crate::kin::Kin;
use crate::program::{Checker, Handle, Project, Type};
use crate::ways::{Import, Ways};
use behind::{Numbered, Sums};
use branch::Branches;
use compare::{Compared, Shape};
use guards::By;
use look::Given;

/// So many steps are cheaper than a whole project.
const MOST_STEPS: usize = 9000;

/// Something that is not loaded, or not known.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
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

    /// The import that would help.
    fn import(&self, with_packages: bool) -> Option<&Import> {
        match self {
            Self::File(import) => Some(import),
            Self::Package(import) if with_packages => Some(import),
            _ => None,
        }
    }
}

/// One thing that decides a type.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Step {
    /// The place that was asked about: what says what it means?
    Place(Handle),
    /// A name in an expression or in a type.
    Name(Handle),
    /// The name of a function that is called: only its result counts.
    Called(Handle),
    /// The variable in `{ total }`.
    Shorthand(Handle),
    /// A value of which more matters than the member that is named behind it, like `carts[0]` in `load(carts[0])`:
    /// what do tests say about it?
    Whole(Handle),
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
    /// A test that can say more about a value.
    Test(Handle, By),
    /// A function with a test as its result, like `(node) => node instanceof Text`: what does it find out?
    Found(Handle),
    /// `cart` behind `cart.kind === "full"` or `cart = load()`: which part of a union is it there?
    Picked(Handle),
    /// What a type extends. Without that it lacks members.
    Based(Handle),
    /// `<Cart />` as a value: every tag gives the same type.
    Element(Handle),
    /// `[cart, order]`: the compiler makes one type from several, and drops one that says nothing new.
    Joined(Handle),
    /// `...cart`: with a type that is missing the whole object is `any`, and nothing else shows it.
    Spread(Handle),
    /// `price + tax`, `-price`: what comes out when nobody knows the price?
    Calculated(Handle),
    /// `${SPACE}/add`: the compiler knows which text it is when it finds a constant for each name in it.
    Constant(Handle),
    /// A class, an interface or another name for a type: what is it made from? One of its members can override the one
    /// that is asked about, see `look/kin.rs`.
    Kin(Handle),
    /// `T extends Cart ? A : B`: the compiler takes one of two ways. What it compares can be each type that the
    /// walk goes through, so it looks at this at the end.
    Branch(Handle),
    /// `Shelf[K]`, `shelf[name]`: what the key means depends on what somebody gives on the way, so this comes at the end,
    /// too.
    Keyed(Handle),
    /// The `[Symbol.iterator]()` or the `next()` of something to go through. `for (const cart of carts)` takes the `value` of
    /// what these give, and nobody writes that name.
    Through(Handle),
}

impl Step {
    fn at(&self) -> &Handle {
        match self {
            Self::Place(at)
            | Self::Name(at)
            | Self::Called(at)
            | Self::Shorthand(at)
            | Self::Whole(at)
            | Self::Module(at)
            | Self::Declared(at)
            | Self::Parameters(at)
            | Self::Call(at)
            | Self::Taken(at, _)
            | Self::Expected(at, _)
            | Self::Around(at)
            | Self::Told(at)
            | Self::Inside(at)
            | Self::Test(at, _)
            | Self::Found(at)
            | Self::Picked(at)
            | Self::Based(at)
            | Self::Element(at)
            | Self::Joined(at)
            | Self::Spread(at)
            | Self::Calculated(at)
            | Self::Constant(at)
            | Self::Kin(at)
            | Self::Branch(at)
            | Self::Keyed(at)
            | Self::Through(at) => at,
        }
    }

    /// Does it depend on all that the walk has seen, so that it looks at this at the end?
    fn comes_last(&self) -> bool {
        matches!(self, Self::Branch(_) | Self::Keyed(_))
    }

    /// Is it in a file of a package?
    fn is_outside(&self) -> bool {
        self.at().file().contains("/node_modules/")
    }
}

/// Does the compiler take one of several ways here?
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
enum Choice {
    #[default]
    No,
    /// There is only one, and the compiler finds out what stands for its type parameters. Everything that
    /// decides it stands behind this step, and a plain type of the library decides nothing.
    One,
    /// Everything that decides it stands behind this step.
    Here,
    /// It can stand anywhere on the way, like the `T` of `T extends Cart ? A : B`.
    Anywhere,
}

/// Declarations in two files. What the compiler finds depends on which of these it reads first.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Ordered {
    pub both: [Handle; 2],
    /// They are types that are alike, or parts of such types, and these are the members that both have. Only for these
    /// it counts which type stays. When there is nothing, it counts for everything behind them.
    pub members: Option<Rc<[Shared]>>,
}

/// A member that two types have, each its own.
#[derive(Debug, PartialEq, Eq, Hash)]
pub struct Shared {
    pub name: String,
    pub both: [Handle; 2],
}

impl Ordered {
    /// None when it counts for everything.
    pub fn members(&self) -> impl Iterator<Item = &Shared> {
        self.members.iter().flat_map(|members| members.iter())
    }

    /// Does it count for something that can be one of these members?
    pub fn counts(&self, can_be: impl Fn(&Shared) -> bool) -> bool {
        self.members.is_none() || self.members().any(can_be)
    }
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
    /// The names of what is declared here, or comes in here from another module. Other files can add to that.
    declares: Vec<String>,
    /// This itself only adds something to a type of the library: `interface Window { cart: Cart }`.
    is_of_library: bool,
    /// `keyof Cart` is here: that takes everything that the cart has.
    takes_all: bool,
    /// The compiler had to find out a type for it. So it depends on everything that stands behind the step
    /// from which the walk came here.
    is_typed: bool,
    /// The compiler does not know a type here that matters. When nothing is missing behind this step, the walk has
    /// overlooked it, or somebody has written `any`.
    is_blind: bool,
    /// This is the name of a type where it is declared. The walk came here from a value that has this type, and not from
    /// somebody who names it.
    is_by_value: bool,
    /// The calls and the tags whose functions count here. What stands for the type parameters of these they say.
    calls: Vec<Handle>,
    /// The import that says what tags are, when that is missing. Nobody writes it.
    tags: Option<Import>,
    compared: Compared,
    ordered: Vec<Ordered>,
}

impl Seen {
    /// The compiler has failed here.
    fn unknown() -> Self {
        Self {
            lacks: vec![Lack::Unknown],
            ..Self::default()
        }
    }

    /// The compiler chooses by something of which it does not know the type.
    fn guess(&mut self) {
        self.choice = self.choice.max(Choice::Here);
        self.is_blind = true;
    }
}

/// Where the walk goes on at the type of a value.
#[derive(Debug, Default)]
struct Typed {
    /// To the declarations of the type.
    steps: Vec<Step>,
    /// See [`Seen::is_blind`]. It can also be a part of the type: `Pick<Cart, "total">` has a `total` in any case.
    is_blind: bool,
}

/// A step at which the walk has looked.
#[derive(Debug)]
struct Kept {
    /// The numbers of the steps to which it leads.
    next: Vec<usize>,
    /// All the rest.
    seen: Seen,
}

pub struct Walk<'q> {
    ways: &'q Ways<'q>,
    steps: Numbered<Step>,
    /// What was seen at each step. Nothing where nobody has looked, or where there can be more by now.
    kept: Vec<Option<Kept>>,
    sums: Sums,
    /// The conditional types on the way.
    branches: BTreeSet<Handle>,
    types: Branches,
    /// The places where a key says which member it is.
    keyed: BTreeSet<Handle>,
    given: Given,
    /// What the types have that the compiler compares. Their numbers hold only for one program.
    shapes: HashMap<Type, Shape>,
    /// The types with members that a type is made of, for the same program.
    parts: HashMap<Type, Rc<[Type]>>,
    /// What leads on from a type, for the same program.
    typed: RefCell<HashMap<Type, Rc<Typed>>>,
    /// So many steps are cheaper than what else can be done.
    most: usize,
    /// The same for steps inside of packages.
    most_outside: usize,
    /// So many steps inside of packages it has gone.
    outside: usize,
    is_whole: bool,
    /// The question is about this member, and others can override it.
    kin: Option<Rc<Kin>>,
}

impl<'q> Walk<'q> {
    /// It is for one program, and for all that are loaded in its place with more files. With another library
    /// everything has to be looked at again.
    pub fn new(ways: &'q Ways<'q>) -> Self {
        Self {
            ways,
            steps: Numbered::default(),
            kept: Vec::new(),
            sums: Sums::default(),
            branches: BTreeSet::new(),
            types: Branches::default(),
            keyed: BTreeSet::new(),
            given: Given::default(),
            shapes: HashMap::default(),
            parts: HashMap::default(),
            typed: RefCell::default(),
            most: MOST_STEPS,
            most_outside: MOST_STEPS,
            outside: 0,
            is_whole: true,
            kin: None,
        }
    }

    /// The same for places that can also mean what overrides a member.
    pub fn with_kin(self, kin: Option<Rc<Kin>>) -> Self {
        Self { kin, ..self }
    }

    /// The same, but it stops sooner. Behind so many steps inside of packages it goes on elsewhere, and says
    /// [`Lack::Unknown`] for what else is there.
    pub fn at_most(self, steps: usize, outside: usize) -> Self {
        Self {
            most: steps,
            most_outside: outside,
            ..self
        }
    }

    /// Goes on from the names at these places until it meets only what this program does not have.
    ///
    /// # Errors
    /// The question is over.
    pub fn go(&mut self, checker: Checker, places: &[Handle]) -> Result<(), Refusal> {
        self.forget();
        self.given = Given::new(places);
        let places = places.iter().cloned().map(Step::Place);
        let places = places.map(|place| self.steps.number(&place)).collect();
        self.follow(checker, places)?;
        // These come last, and once more when the way got longer.
        let mut known = 0;
        while self.is_whole && !(self.branches.is_empty() && self.keyed.is_empty()) {
            let steps = self.looked().filter(|(step, _)| !step.comes_last());
            let count = steps.count();
            if count == known {
                break;
            }
            known = count;
            let mut next = self.keys(checker)?;
            next.extend(self.branch(checker)?);
            self.follow(checker, next)?;
        }
        self.sums.add_up(self.steps.all(), &self.kept);
        Ok(())
    }

    /// Only behind something that was missing there can be more than before.
    fn forget(&mut self) {
        let is_typed = |step: &usize| {
            let kept = self.kept[*step].as_ref();
            kept.is_some_and(|kept| kept.seen.is_typed)
        };
        let mut gone = Vec::new();
        for (step, kept) in self.kept.iter().enumerate() {
            if self.sums.is_open(step) {
                gone.push(step);
                let next = kept.iter().flat_map(|kept| &kept.next);
                gone.extend(next.copied().filter(is_typed));
            } else if self.steps.all()[step].comes_last() {
                gone.push(step);
            }
        }
        for step in gone {
            self.kept[step] = None;
        }
        let outside = self.looked().filter(|(step, _)| step.is_outside());
        self.outside = outside.count();
        self.types = Branches::default();
        self.shapes.clear();
        self.parts.clear();
        self.typed.take();
    }

    /// The steps at which it has looked.
    fn looked(&self) -> impl Iterator<Item = (&Step, &Seen)> {
        let all = self.steps.all().iter().zip(&self.kept);
        all.filter_map(|(step, kept)| Some((&**step, &kept.as_ref()?.seen)))
    }

    /// Looks at these steps, and at what they lead to.
    fn follow(&mut self, checker: Checker, steps: Vec<usize>) -> Result<(), Refusal> {
        let mut layer = self.unseen(steps);
        while !layer.is_empty() && self.length() < self.most {
            let steps = self.steps.all();
            let found = checker.decide(&layer, |step| look::look(self, checker, &steps[*step]))?;
            let found = found.into_iter();
            let found = found.map(|found| found.unwrap_or_else(|_| Seen::unknown()));
            let mut found: Vec<_> = found.collect();
            self.compare(checker, &mut found)?;
            let mut next = Vec::new();
            for (step, seen) in layer.into_iter().zip(found) {
                next.extend(self.keep(checker, step, seen));
            }
            layer = self.unseen(next);
        }
        self.is_whole = layer.is_empty();
        Ok(())
    }

    /// Remembers what was seen at a step, and says to which others it leads.
    fn keep(&mut self, checker: Checker, step: usize, mut seen: Seen) -> Vec<usize> {
        if checker.has_everything() {
            seen.lacks.retain(Lack::is_lost);
            seen.is_blind = false;
            seen.is_by_value = false;
        }
        let next = std::mem::take(&mut seen.next);
        let next = next.iter().map(|step| self.steps.number(step));
        let next: Vec<_> = next.collect();
        self.kept.resize_with(self.steps.all().len(), || None);
        self.kept[step] = Some(Kept {
            next: next.clone(),
            seen,
        });
        next
    }

    /// Those of these steps at which nobody has looked, each once. What comes last is put aside.
    fn unseen(&mut self, steps: Vec<usize>) -> Vec<usize> {
        let mut added = HashSet::default();
        let mut layer = Vec::new();
        for step in steps {
            let one = &*self.steps.all()[step];
            if let Step::Branch(at) = one {
                self.branches.insert(at.clone());
            } else if let Step::Keyed(at) = one {
                self.keyed.insert(at.clone());
            } else if self.kept.get(step).is_none_or(Option::is_none) && added.insert(step) {
                let is_outside = one.is_outside();
                if !is_outside || self.outside < self.most_outside {
                    self.outside += usize::from(is_outside);
                    layer.push(step);
                }
            }
        }
        layer
    }

    /// So many steps it has gone. A key counts by the steps to which it leads.
    pub fn length(&self) -> usize {
        let steps = self.looked().map(|(step, _)| step);
        steps.filter(|step| !matches!(step, Step::Keyed(_))).count()
    }

    /// Has it come to its end? Otherwise so much decides that only the whole project can help.
    pub fn is_whole(&self) -> bool {
        self.is_whole
    }

    /// Adds what would help to the project that the walk went through. Is there anything new?
    pub fn extend(&self, project: &mut Project, with_packages: bool) -> bool {
        let imports = self.looked().flat_map(|(_, seen)| {
            let imports = seen.lacks.iter();
            let imports = imports.filter_map(|lack| lack.import(with_packages));
            imports.chain(seen.tags.iter().filter(|_| with_packages))
        });
        self.ways.extend(project, imports)
    }

    /// The places through which it went, also those in packages.
    pub fn places(&self) -> impl Iterator<Item = &Handle> {
        self.looked().map(|(step, _)| step.at())
    }

    /// The names of what is on the way. Another file can add to it, although nothing imports that file:
    /// `declare module "./cart" { interface Cart { total: number } }`.
    pub fn declares(&self) -> impl Iterator<Item = &str> {
        let declares = self.looked().flat_map(|(_, seen)| &seen.declares);
        declares.map(String::as_str)
    }

    /// The same without types of the library, like `Window`. Most of what files add to these is only for themselves.
    pub fn declares_itself(&self) -> impl Iterator<Item = &str> {
        let own = self.looked().filter(|(_, seen)| !seen.is_of_library);
        own.flat_map(|(_, seen)| &seen.declares).map(String::as_str)
    }

    /// Does something on the way depend on all that a type has? With `Cart extends { total: number } ? Full : Empty` and
    /// `Omit<Shop, keyof Cart>` each file that adds to the cart can change what is found, although nothing is missing.
    pub fn takes_all(&self) -> bool {
        !self.branches.is_empty() || self.looked().any(|(_, seen)| seen.takes_all)
    }

    /// Global names that packages on the way use, and that nobody here declares.
    pub fn asked_by_packages(&self) -> impl Iterator<Item = &str> {
        let steps = self.looked();
        let steps = steps.filter(|(step, _)| step.is_outside());
        let lacks = steps.flat_map(|(_, seen)| &seen.lacks);
        lacks.filter_map(|lack| match lack {
            Lack::Global(name) => Some(name.as_str()),
            _ => None,
        })
    }

    /// The names through which the walk went from this place, and those that are near to it come first.
    pub fn names(&self, place: &Handle) -> Vec<&Handle> {
        let start = self.steps.get(&Step::Place(place.clone()));
        let mut steps = Vec::from_iter(start);
        let mut found = HashSet::<_>::from_iter(start);
        let mut done = 0;
        while let Some(step) = steps.get(done).copied() {
            let kept = self.kept.get(step).into_iter().flatten();
            let next = kept.flat_map(|kept| kept.next.iter().copied());
            steps.extend(next.filter(|step| found.insert(*step)));
            done += 1;
        }
        let steps = steps.into_iter().map(|step| &*self.steps.all()[step]);
        let names = steps.filter_map(|step| match step {
            Step::Name(name) => Some(name),
            _ => None,
        });
        names.collect()
    }

    /// What stands behind a place from which the walk went.
    pub fn behind(&self, place: &Handle) -> Behind<'_> {
        self.behind_all([place])
    }

    /// The same for several places together.
    pub fn behind_all<'p>(&self, places: impl IntoIterator<Item = &'p Handle>) -> Behind<'_> {
        let places = places.into_iter().cloned().map(Step::Place);
        let places: Vec<_> = places.map(|place| self.steps.get(&place)).collect();
        let mut behind = self.sums.behind(places.iter().copied());
        behind.is_free = places.into_iter().flatten().any(|place| {
            let around = self.kept.get(place).into_iter().flatten();
            let around = around.flat_map(|kept| &kept.next);
            let mut around = around.map(|step| (&*self.steps.all()[*step], &self.kept[*step]));
            around.any(|(step, kept)| {
                let is_free = kept.as_ref().is_some_and(|kept| kept.seen.is_free);
                is_free && matches!(step, Step::Around(_))
            })
        });
        behind
    }
}

#[cfg(test)]
mod tests;
