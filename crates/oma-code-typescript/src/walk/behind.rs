//! What stands behind the steps of a walk.
//!
//! Most places lead to the same types in the end, and these lead to each other. So everything is added up once for
//! all steps, and not for each place. Steps that lead to each other have the same behind them: they are a ring.

use std::hash::Hash;
use std::rc::Rc;

use rustc_hash::FxHashMap as HashMap;

use super::look::TYPES;
use super::{Choice, Kept, Lack, Ordered, Step};
use crate::program::{Checker, Handle};
use crate::ways::Import;

/// Things that have a number each, in the order in which they came.
#[derive(Debug)]
pub struct Numbered<T: ?Sized> {
    all: Vec<Rc<T>>,
    numbers: HashMap<Rc<T>, usize>,
}

impl<T: ?Sized> Default for Numbered<T> {
    fn default() -> Self {
        Self {
            all: Vec::new(),
            numbers: HashMap::default(),
        }
    }
}

impl<T: ?Sized + Eq + Hash + ToOwned> Numbered<T>
where
    Rc<T>: From<T::Owned>,
{
    /// The number of this one. It gets a new one when it has none.
    pub fn number(&mut self, one: &T) -> usize {
        if let Some(number) = self.get(one) {
            return number;
        }
        let number = self.all.len();
        let one: Rc<T> = one.to_owned().into();
        self.all.push(one.clone());
        self.numbers.insert(one, number);
        number
    }

    pub fn get(&self, one: &T) -> Option<usize> {
        self.numbers.get(one).copied()
    }

    pub fn all(&self) -> &[Rc<T>] {
        &self.all
    }

    fn those<'n>(&'n self, numbers: &'n Numbers) -> impl Iterator<Item = &'n T> {
        numbers.iter().map(|number| &*self.all[number])
    }
}

/// A set of numbers.
#[derive(Debug, Clone, Default)]
struct Numbers(Vec<u64>);

const BITS: usize = u64::BITS as usize;

impl Numbers {
    fn insert(&mut self, number: usize) {
        let at = number / BITS;
        if at >= self.0.len() {
            self.0.resize(at + 1, 0);
        }
        self.0[at] |= 1 << (number % BITS);
    }

    fn join(&mut self, other: &Self) {
        if self.0.len() < other.0.len() {
            self.0.resize(other.0.len(), 0);
        }
        for (one, other) in self.0.iter_mut().zip(&other.0) {
            *one |= other;
        }
    }

    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Has the other one all of these?
    fn are_in(&self, other: &Self) -> bool {
        let others = other.0.iter().copied().chain(std::iter::repeat(0));
        self.0
            .iter()
            .zip(others)
            .all(|(one, other)| one & !other == 0)
    }

    fn iter(&self) -> impl Iterator<Item = usize> {
        self.0.iter().enumerate().flat_map(|(at, word)| {
            let bits = (0..BITS).filter(move |bit| (word >> bit) & 1 == 1);
            bits.map(move |bit| at * BITS + bit)
        })
    }
}

/// Everything behind a step, with the step itself.
#[derive(Debug, Clone, Default)]
struct Sum {
    lacks: Numbers,
    files: Numbers,
    tags: Numbers,
    ordered: Numbers,
    /// The types of the repository that values have here, and those that somebody names.
    found: Numbers,
    named: Numbers,
    has_gap: bool,
    /// There is a gap that is more than a plain type of the library.
    is_vague: bool,
    is_chosen: bool,
    chooses_anywhere: bool,
    is_given: bool,
    has_own_types: bool,
    can_grow: bool,
}

impl Sum {
    fn lack(&mut self, lack: &Lack, number: usize) {
        self.lacks.insert(number);
        self.has_gap |= lack.is_gap();
        self.is_vague |= lack.is_gap() && !matches!(lack, Lack::Plain(_));
    }

    fn join(&mut self, other: &Self) {
        self.lacks.join(&other.lacks);
        self.files.join(&other.files);
        self.tags.join(&other.tags);
        self.ordered.join(&other.ordered);
        self.found.join(&other.found);
        self.named.join(&other.named);
        self.has_gap |= other.has_gap;
        self.is_vague |= other.is_vague;
        self.is_chosen |= other.is_chosen;
        self.chooses_anywhere |= other.chooses_anywhere;
        self.is_given |= other.is_given;
        self.has_own_types |= other.has_own_types;
        self.can_grow |= other.can_grow;
    }
}

/// What stands behind each step, for all of them at once.
#[derive(Debug, Default)]
pub struct Sums {
    lacks: Numbered<Lack>,
    files: Numbered<str>,
    tags: Numbered<Import>,
    ordered: Numbered<Ordered>,
    types: Numbered<Handle>,
    /// The ring of each step.
    rings: Vec<usize>,
    /// By the numbers of the rings.
    all: Vec<Sum>,
}

impl Sums {
    /// Adds it up anew. `kept` is what the walk knows about each step, and nothing where it stopped before one.
    pub fn add_up(&mut self, steps: &[Rc<Step>], kept: &[Option<Kept>]) {
        // Behind the last ones that it knows there can be more steps.
        let kept = |step: usize| kept.get(step).and_then(Option::as_ref);
        let next = |step: usize| kept(step).map_or(&[][..], |kept| &kept.next);
        self.rings = vec![usize::MAX; steps.len()];
        self.all.clear();
        for ring in rings(steps.len(), next) {
            let mut sum = Sum::default();
            let mut is_blind = false;
            for step in &ring {
                self.rings[*step] = self.all.len();
                sum.files
                    .insert(self.files.number(steps[*step].at().file()));
                let Some(kept) = kept(*step) else {
                    sum.lack(&Lack::Unknown, self.lacks.number(&Lack::Unknown));
                    continue;
                };
                for lack in &kept.seen.lacks {
                    sum.lack(lack, self.lacks.number(lack));
                }
                if let Some(tags) = &kept.seen.tags {
                    sum.tags.insert(self.tags.number(tags));
                }
                for pair in &kept.seen.ordered {
                    sum.ordered.insert(self.ordered.number(pair));
                }
                for next in &kept.next {
                    let Step::Declared(at) = &*steps[*next] else {
                        continue;
                    };
                    if TYPES.contains(&at.kind()) {
                        let types = match kept.seen.is_by_value {
                            true => &mut sum.found,
                            false => &mut sum.named,
                        };
                        types.insert(self.types.number(at));
                    }
                }
                sum.is_given |= kept.seen.is_given;
                sum.has_own_types |= kept.seen.is_own_type;
                sum.can_grow |= kept.seen.can_grow;
                is_blind |= kept.seen.is_blind;
            }
            // The rings to which this one leads are known already.
            let next = ring.iter().flat_map(|step| next(*step));
            let next = next.filter_map(|step| self.all.get(self.rings[*step]));
            let mut last = None;
            for other in next {
                // Often several steps lead to the same one.
                if last.is_none_or(|last| !std::ptr::eq(last, other)) {
                    sum.join(other);
                }
                last = Some(other);
            }
            if is_blind && !sum.has_gap {
                sum.lack(&Lack::Unknown, self.lacks.number(&Lack::Unknown));
            }
            for kept in ring.iter().filter_map(|step| kept(*step)) {
                match kept.seen.choice {
                    Choice::No => {}
                    Choice::One => sum.is_chosen |= sum.is_vague,
                    Choice::Here => sum.is_chosen |= sum.has_gap,
                    Choice::Anywhere => sum.chooses_anywhere = true,
                }
            }
            self.all.push(sum);
        }
    }

    /// Is something missing behind this step?
    pub fn is_open(&self, step: usize) -> bool {
        let sum = self.rings.get(step).and_then(|ring| self.all.get(*ring));
        sum.is_some_and(|sum| !sum.lacks.is_empty())
    }

    /// What stands behind some of the steps, together. It is not known when the walk has never been at one of them.
    pub fn behind(&self, steps: impl Iterator<Item = Option<usize>>) -> Behind<'_> {
        let mut sum = Sum::default();
        let mut is_lost = false;
        for step in steps {
            let ring = step.and_then(|step| self.rings.get(step));
            match ring.and_then(|ring| self.all.get(*ring)) {
                Some(one) => {
                    is_lost |= !one.found.are_in(&one.named);
                    sum.join(one);
                }
                None => is_lost = true,
            }
        }
        Behind {
            is_chosen: sum.is_chosen || sum.chooses_anywhere && sum.has_gap,
            is_conditional: sum.chooses_anywhere,
            is_given: sum.is_given,
            is_free: false,
            has_own_types: sum.has_own_types,
            can_grow: sum.can_grow,
            is_lost,
            sums: self,
            sum,
        }
    }
}

/// Puts the steps together that lead to each other. Each ring comes after all others to which it leads. This is the
/// algorithm of Tarjan, without calls that go as deep as the steps.
fn rings<'n>(count: usize, next: impl Fn(usize) -> &'n [usize]) -> Vec<Vec<usize>> {
    // When each step was met, and the first one to which it leads back.
    let (mut met, mut first) = (vec![None; count], vec![0; count]);
    let (mut open, mut is_open) = (Vec::new(), vec![false; count]);
    let mut rings = Vec::new();
    let mut number = 0;
    for start in 0..count {
        // The steps from the start to here, each with the number of those behind it that are done.
        let mut way = Vec::new();
        let mut new = Some(start).filter(|start| met[*start].is_none());
        loop {
            if let Some(step) = new.take() {
                met[step] = Some(number);
                first[step] = number;
                number += 1;
                open.push(step);
                is_open[step] = true;
                way.push((step, 0));
            }
            let Some((step, done)) = way.last_mut() else {
                break;
            };
            let step = *step;
            if let Some(other) = next(step).get(*done).copied() {
                *done += 1;
                match met[other] {
                    None => new = Some(other),
                    Some(met) if is_open[other] => first[step] = first[step].min(met),
                    Some(_) => {}
                }
                continue;
            }
            way.pop();
            if let Some((before, _)) = way.last() {
                first[*before] = first[*before].min(first[step]);
            }
            if met[step] == Some(first[step]) {
                let from = open.iter().rposition(|one| *one == step);
                let ring = open.split_off(from.unwrap_or(0));
                ring.iter().for_each(|one| is_open[*one] = false);
                rings.push(ring);
            }
        }
    }
    rings
}

/// What stands behind a place.
#[derive(Debug, Clone)]
pub struct Behind<'w> {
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
    /// The walk did not go from here. Or a value has a type that nothing on the way names, so the compiler has found it in a
    /// way that the walk has not seen.
    is_lost: bool,
    sums: &'w Sums,
    sum: Sum,
}

impl<'w> Behind<'w> {
    /// What is missing.
    pub fn lacks(&self) -> impl Iterator<Item = &Lack> {
        let unknown = self.is_lost.then_some(&Lack::Unknown);
        self.sums.lacks.those(&self.sum.lacks).chain(unknown)
    }

    /// The files on the way, as in a [`crate::program::Handle`].
    pub fn files(&self) -> impl Iterator<Item = &str> {
        self.sums.files.those(&self.sum.files)
    }

    /// Where the order counts in which the compiler reads the files.
    pub fn ordered(&self) -> impl Iterator<Item = &Ordered> {
        self.sums.ordered.those(&self.sum.ordered)
    }

    /// Is it certain what the compiler finds here? Nothing of the repository is missing, and it had no choice
    /// that something missing could change. What it does not find can still be there. When it finds only the
    /// key itself, that is an answer if the key is free, and otherwise the same as nothing.
    pub fn is_certain(&self) -> bool {
        let is_open = |lack: &Lack| matches!(lack, Lack::File(_) | Lack::Tag(_) | Lack::Unknown);
        !self.is_chosen && !self.lacks().any(is_open)
    }

    /// Something that is still missing when everything is loaded.
    pub fn missing(&self) -> Option<&str> {
        let all = self.lacks().filter_map(|lack| {
            let name = match lack {
                Lack::File(import) | Lack::Package(import) => &import.path,
                Lack::Global(name) | Lack::Tag(name) => name,
                _ => return None,
            };
            Some((lack, name.as_str()))
        });
        all.min().map(|(_, name)| name)
    }

    /// Is something missing that can say more about a type? With everything loaded only what nobody finds is.
    pub fn has_more(&self, checker: Checker, is_complete: bool) -> bool {
        if is_complete {
            return self.missing().is_some();
        }
        let mut lacks = self.lacks();
        !self.has_library(checker) || lacks.any(|lack| !matches!(lack, Lack::Property(_)))
    }

    /// Is all of the library there that matters? Where the small one knows no type, the compiler says `any`, and its
    /// `Window` has nothing.
    pub fn has_library(&self, checker: Checker) -> bool {
        let mut files = self.files();
        checker.has_library() && !files.any(|file| checker.is_small_library(file))
    }

    /// Does something decide here that the walk does not follow? Then only the whole project can help.
    pub fn is_beyond(&self) -> bool {
        self.lacks().any(|lack| *lack == Lack::Unknown)
    }

    /// The imports that would help, also those of packages.
    pub fn imports(&self) -> impl Iterator<Item = &Import> {
        // Nobody writes those that say what tags are.
        let tags = self.sums.tags.those(&self.sum.tags);
        self.lacks()
            .filter_map(|lack| lack.import(true))
            .chain(tags)
    }

    /// The compiler finds nothing that declares the name. Is there nothing? When `Flow` is not loaded, it does not
    /// say so in `function* (): Flow<Cart> { yield { total: 1 } }`, nor for `open.total` with
    /// `interface Open extends Flow<Cart> { [name: string]: unknown }`.
    pub fn is_undeclared(&self) -> bool {
        let follows = |lack: &Lack| matches!(lack, Lack::Property(_));
        self.is_free || self.lacks().all(follows)
    }

    /// Can a type be hidden behind something that is missing? Then the compiler makes one up from the way it
    /// is used, as for `({ total }) => total` in a call of an unknown function.
    pub fn is_hidden(&self) -> bool {
        let hides = |lack: &Lack| lack.is_gap() && !matches!(lack, Lack::Plain(_));
        let mut lacks = self.lacks();
        lacks.any(|lack| *lack == Lack::Unknown || self.is_given && hides(lack))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::program::Handle;
    use crate::testing;
    use crate::walk::Seen;

    /// The name with this number in a file with many.
    fn handle(number: usize, file: &str) -> Handle {
        let file = testing::file(file, &"a;".repeat(number + 1));
        let end = u32::try_from(2 * number + 1).unwrap();
        Handle::new(&file, file.tree.name_at(end))
    }

    /// Adds up what stands behind some steps, and says it for each of them. Of each step it is given what was seen
    /// there, and to which others it leads.
    fn sums(all: Vec<(Seen, &[usize])>) -> Sums {
        let steps = (0..all.len()).map(|number| Rc::new(Step::Name(handle(number, "a.ts"))));
        let kept = all.into_iter().map(|(seen, next)| {
            let next = next.to_vec();
            Some(Kept { next, seen })
        });
        let mut sums = Sums::default();
        sums.add_up(&steps.collect::<Vec<_>>(), &kept.collect::<Vec<_>>());
        sums
    }

    fn lacking(lack: Lack) -> Seen {
        Seen {
            lacks: vec![lack],
            ..Seen::default()
        }
    }

    fn choosing(choice: Choice) -> Seen {
        Seen {
            choice,
            ..Seen::default()
        }
    }

    fn missing() -> Lack {
        Lack::File(Import {
            file: "a.ts".to_owned(),
            path: "./b".to_owned(),
            name: "Cart".to_owned(),
        })
    }

    /// Where the compiler does not know a type, something has to be missing. When the walk has not found it, it says
    /// so. A name of the small library, and a property that follows from something else, explain nothing.
    #[test]
    fn a_type_that_nobody_knows() {
        let guess = || {
            let mut seen = Seen::default();
            seen.guess();
            seen
        };
        let more = || Lack::StandIn("Array".to_owned());
        let sums = sums(vec![
            (guess(), &[]),
            (guess(), &[3]),
            (guess(), &[4]),
            (lacking(missing()), &[]),
            (lacking(more()), &[]),
            // What is missing in front of it explains nothing either.
            (lacking(missing()), &[0]),
            (Seen::default(), &[1]),
        ]);
        let behind = |step| sums.behind([Some(step)].into_iter());
        let is_beyond = (0..7).map(|step| behind(step).is_beyond());
        let wanted = [true, false, true, false, false, true, false];
        assert_eq!(is_beyond.collect::<Vec<_>>(), wanted);
        assert!((0..7).all(|step| behind(step).is_certain() == (step == 4)));
        // Only the file is missing there, but the compiler has chosen without it.
        assert!(behind(1).is_chosen && behind(6).is_chosen && !behind(3).is_chosen);
    }

    /// A value has a type. When nothing else on the way names this type, the walk has not seen how the value gets it, and
    /// there something can be missing.
    #[test]
    fn a_type_that_nothing_on_the_way_names() {
        let file = testing::file("b.ts", "interface Cart {} interface Shop {}");
        let types = file.tree.root().children().take(2);
        let types = types.map(|type_| Step::Declared(Handle::new(&file, type_)));
        let names = (0..6).map(|number| Step::Name(handle(number, "a.ts")));
        let steps: Vec<_> = types.chain(names).map(Rc::new).collect();
        // The first two are the types themselves. Each of the others is a value with a type, or names one.
        let all = [
            (false, &[][..]),
            (false, &[]),
            (true, &[0]),
            (false, &[0]),
            (false, &[1]),
            (false, &[2, 3]),
            (false, &[2, 4]),
            (false, &[1, 2, 3]),
        ];
        let kept = all.into_iter().map(|(is_by_value, next)| {
            let seen = Seen {
                is_by_value,
                ..Seen::default()
            };
            let next = next.to_vec();
            Some(Kept { next, seen })
        });
        let mut sums = Sums::default();
        sums.add_up(&steps, &kept.collect::<Vec<_>>());
        let is_beyond = |steps: &[usize]| {
            let steps = steps.iter().copied().map(Some);
            sums.behind(steps).is_beyond()
        };
        let each = (0..steps.len()).map(|step| is_beyond(&[step]));
        let wanted = [false, false, true, false, false, false, true, false];
        assert_eq!(each.collect::<Vec<_>>(), wanted);
        // What another place names is no way to the value of this one.
        assert!(is_beyond(&[2, 3]) && !is_beyond(&[3, 5]));
    }

    /// The compiler takes one of several ways. That is wrong at most when something is missing that decides it.
    #[test]
    fn a_choice_without_everything() {
        let plain = || lacking(Lack::Plain("Date".to_owned()));
        let choices = [Choice::No, Choice::One, Choice::Here, Choice::Anywhere];
        for (choice, wanted) in choices.into_iter().zip([
            [false, false, false],
            [false, false, true],
            [false, true, true],
            [false, true, true],
        ]) {
            let sums = sums(vec![
                (choosing(choice), &[3]),
                (choosing(choice), &[4]),
                (choosing(choice), &[5]),
                (Seen::default(), &[]),
                (plain(), &[]),
                (lacking(missing()), &[]),
            ]);
            let is_chosen = |step| sums.behind([Some(step)].into_iter()).is_chosen;
            assert_eq!([0, 1, 2].map(is_chosen), wanted, "{choice:?}");
        }
        // What is missing elsewhere decides only something that can stand anywhere.
        let all = [Choice::Here, Choice::Anywhere].map(|choice| {
            let all = vec![
                (Seen::default(), &[1, 2][..]),
                (choosing(choice), &[]),
                (lacking(missing()), &[]),
            ];
            sums(all).behind([Some(0)].into_iter()).is_chosen
        });
        assert_eq!(all, [false, true]);
    }

    /// Several places together have everything that stands behind one of them.
    #[test]
    fn what_stands_behind_several_places() {
        let both = [0, 1].map(|number| handle(number, "b.ts"));
        let one = Ordered {
            both,
            members: None,
        };
        let ordered = Seen {
            ordered: vec![one.clone()],
            ..Seen::default()
        };
        let sums = sums(vec![
            (ordered, &[2]),
            (lacking(missing()), &[2]),
            (Seen::default(), &[]),
        ]);
        let both = sums.behind([Some(0), Some(1)].into_iter());
        assert_eq!(both.ordered().collect::<Vec<_>>(), [&one]);
        assert_eq!(both.lacks().collect::<Vec<_>>(), [&missing()]);
        assert_eq!(both.imports().count(), 1);
        let one = sums.behind([Some(2)].into_iter());
        assert!(one.is_certain() && one.ordered().next().is_none() && one.lacks().next().is_none());
        // Nobody has looked at a step that has no number.
        assert!(sums.behind([Some(2), None].into_iter()).is_beyond());
    }

    #[test]
    fn steps_that_lead_to_each_other() {
        // 0 leads to the ring of 1, 2 and 3, and this one to the ring of 4 and 5. 6 stands alone.
        let next = [
            vec![1, 6],
            vec![2],
            vec![3, 4],
            vec![1],
            vec![5, 5],
            vec![4],
            vec![],
        ];
        let mut found = rings(next.len(), |step| &next[step]);
        let place = |step: usize| found.iter().position(|ring| ring.contains(&step)).unwrap();
        assert!(place(4) < place(1) && place(1) < place(0) && place(6) < place(0));
        found.iter_mut().for_each(|ring| ring.sort_unstable());
        found.sort_unstable();
        assert_eq!(found, [vec![0], vec![1, 2, 3], vec![4, 5], vec![6]]);
        // Deeper than any stack.
        let deep: Vec<_> = (0..300_000)
            .map(|step| vec![(step + 1) % 300_000])
            .collect();
        assert_eq!(rings(deep.len(), |step| &deep[step]).len(), 1);
    }

    #[test]
    fn numbers_as_a_set() {
        let mut one = Numbers::default();
        assert!(one.is_empty());
        for number in [200, 0, 63, 64, 0] {
            one.insert(number);
        }
        let mut other = Numbers::default();
        other.insert(5);
        other.join(&one);
        one.join(&other);
        let mut few = Numbers::default();
        few.insert(5);
        assert!(few.are_in(&one) && !one.are_in(&few) && Numbers::default().are_in(&few));
        for set in [one, other] {
            assert_eq!(set.iter().collect::<Vec<_>>(), [0, 5, 63, 64, 200]);
        }
    }
}
