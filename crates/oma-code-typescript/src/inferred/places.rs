//! What a function takes, place by place. Of all values that `(...all: [...Cart[], Order]) => void` gets, the last one is an order,
//! and all others are carts. The compiler compares functions like that, too.

use crate::program::{Checker, Reply, Signature, Size, Type};

use super::{all, is_open};

/// One list of the values that a function takes. `...all: [Cart, Order] | [string]` says two of them.
pub(super) struct List<'f> {
    of: &'f Signature,
    /// So many parameters stand before the one with the dots.
    first: usize,
    /// What stands behind the dots, if there are any.
    rest: Option<Type>,
    /// So many places it has. `...all: Cart[]` has one, for any number of values.
    most: usize,
    /// How many values stand behind the dots. None when nobody knows it.
    size: Option<Size>,
}

/// What stands at the same place in functions that are compared.
pub(super) struct Place {
    pub sides: [Option<Type>; 3],
    /// Is there no other list that can take the same values?
    pub is_certain: bool,
    /// Does an `any` at another place stand for it, too? See [`joined`].
    pub is_hidden: bool,
}

impl List<'_> {
    /// Does it stand before the dots? There all lists of a function have the same.
    pub(super) fn is_before(&self, place: usize) -> bool {
        place < self.first
    }

    /// So many values there are, if it says so.
    fn count(&self) -> Option<usize> {
        let is_said = self.size.is_some_and(|size| !size.is_endless());
        is_said.then_some(self.most)
    }

    /// Can there be so many values?
    fn can_have(&self, count: Option<usize>) -> bool {
        let both = self.size.zip(count);
        both.is_none_or(|(size, count)| size.can_be(count.saturating_sub(self.first)))
    }

    /// Which place is for any number of values? In `...all: [Order, ...Cart[], string]` it is the second one.
    fn widest(&self) -> Option<usize> {
        let rest = self.rest.as_ref();
        let rest = rest.filter(|rest| !rest.is_left_to_calls())?;
        // Of so many values this place has two.
        let many = self.most - self.first + 1;
        let has_two = |at: &usize| rest.place_for(*at, many) == rest.place_for(at + 1, many);
        Some(self.first + (0..many - 1).find(has_two)?)
    }
}

/// From which place on does the compiler join all types that `list` has to one? It does so where a plain `...all: Cart[]` has to take
/// a list with a fixed end, or one of several.
fn joined([asked, taking]: [&[List]; 2], list: &List, other: &List) -> Option<usize> {
    let (from, widest) = (other.widest()?, list.widest());
    let is_plain = from + 1 == other.most && (taking.len() == 1 || from == other.first);
    let has_others = asked.len() > 1 || taking.len() > 1;
    let has_an_end = widest.is_some_and(|widest| widest + 1 < list.most);
    // The compiler begins with the last place that both have, and there it counts any number of values as one.
    let count = match asked.len() {
        1 => widest.map_or(list.most, |widest| widest + 1),
        _ => list.first + 1,
    };
    (is_plain && (has_others || has_an_end) && from < count).then_some(from)
}

/// The lists that can have so many values and take all of them: for `"cart"` and a cart only the first one of `["cart", Cart] |
/// ["order", Order]`. When there is none, somebody is still writing there, and each one counts.
pub(super) fn fitting<'l, 'f>(
    lists: &'l [List<'f>],
    count: Option<usize>,
    takes: impl Fn(&List) -> Reply<bool>,
) -> Reply<Vec<&'l List<'f>>> {
    if lists.len() == 1 {
        return Ok(lists.iter().collect());
    }
    let fits = |list: &'l List<'f>| {
        let can_have = list.can_have(count);
        Ok([can_have, can_have && takes(list)?])
    };
    let fits = all(lists.iter().map(fits))?;
    let best = fits.iter().max();
    let taking = lists
        .iter()
        .zip(&fits)
        .filter(|(_, fits)| Some(*fits) == best);
    Ok(taking.map(|(list, _)| list).collect())
}

/// The list, when there are no others. Nobody knows which one of `[T] | [T, string]` has become which one of a call.
pub(super) fn only<'l, 'f>(lists: &'l [List<'f>]) -> Option<&'l List<'f>> {
    lists.first().filter(|_| lists.len() == 1)
}

impl Checker<'_> {
    /// `put`: what a call makes of the type behind the dots.
    pub(super) fn lists<'f>(
        &self,
        of: &'f Signature,
        put: &impl Fn(Type) -> Reply<Type>,
    ) -> Reply<Vec<List<'f>>> {
        let parameters = self.parameters(of)?;
        let last = parameters.last().filter(|_| of.has_rest());
        let Some(rest) = last.map_or(Ok(None), |last| self.type_of(last))? else {
            let most = parameters.len();
            let none = Size {
                begin: 0,
                end: 0,
                most: Some(0),
            };
            return Ok(vec![List {
                of,
                first: most,
                rest: None,
                most,
                size: Some(none),
            }]);
        };
        let first = parameters.len() - 1;
        let list = |rest: &Type| {
            let filled = self.something(&put(rest.clone())?)?;
            let types = all(filled.iter().map(|one| self.arguments(one)))?;
            let most = first + types.iter().map(Vec::len).max().unwrap_or(0);
            let is_known = |one: &Type| one.is_tuple() || !one.is_left_to_calls();
            let is_said = filled.len() == 1 && filled.iter().all(is_known);
            Ok(List {
                of,
                first,
                rest: Some(rest.clone()),
                most,
                size: filled.first().filter(|_| is_said).map(Type::size),
            })
        };
        all(self.something(&rest)?.iter().map(list))
    }

    /// Does a function take something at this place?
    pub(super) fn takes_at(&self, function: &Signature, place: usize) -> Reply<bool> {
        let takes = |list: &List| {
            let most = list.size.and_then(|size| size.most);
            most.is_none_or(|most| place < list.first + most)
        };
        Ok(self.lists(function, &Ok)?.iter().any(takes))
    }

    /// Can a function be called with as many values as another one gets? For the compiler `(one: T, two?: T) => void` gets two.
    pub(super) fn takes_as_many(
        &self,
        one: &Signature,
        like: &Signature,
        put: &impl Fn(Type) -> Reply<Type>,
    ) -> Reply<bool> {
        let (own, asked) = (self.lists(one, put)?, self.lists(like, put)?);
        let needs = self.needs(one)?;
        let gets = |list: &List| Some(list.first + list.size?.most?);
        if only(&asked).and_then(gets).is_some_and(|gets| needs > gets) {
            return Ok(false);
        }
        // All values are compared at once when one of the two has several lists, or something behind any number of values.
        let has_an_end = |list: &List| list.size.is_some_and(|size| size.end > 0);
        let is_whole = |lists: &[List]| lists.len() > 1 || lists.iter().any(has_an_end);
        let is_empty = |lists: &[List]| lists.iter().all(|list| list.most == 0);
        if is_empty(&own) || is_empty(&asked) || !is_whole(&own) && !is_whole(&asked) {
            return Ok(true);
        }
        let least = self.needs(like)?;
        let size = |list: &List, needs: usize| {
            let size = list.size?;
            Some(Size {
                begin: match size.begin {
                    0 => needs,
                    begin => list.first + begin,
                },
                most: size.most.map(|most| list.first + most),
                ..size
            })
        };
        let takes = |own: &List, asked: &List| {
            let both = size(own, needs).zip(size(asked, least));
            both.is_none_or(|(own, asked)| own.takes(&asked))
        };
        let has_room = |asked: &List| own.iter().any(|own| takes(own, asked));
        Ok(asked.iter().all(has_room))
    }

    /// What stands at this place of a list with so many values. When nobody knows how many there are, it can be all that stands behind
    /// the dots. None where the function takes nothing.
    pub(super) fn taken_in(
        &self,
        list: &List,
        place: usize,
        count: Option<usize>,
    ) -> Reply<Option<Type>> {
        let taken = || self.taken_at(list.of, place).map(Some);
        if place < list.first {
            return taken();
        }
        let is_there = count.is_none_or(|count| place < count);
        let Some(rest) = list.rest.as_ref().filter(|_| is_there) else {
            return Ok(None);
        };
        let types = match !rest.is_tuple() && rest.is_left_to_calls() {
            true => Vec::new(),
            false => self.arguments(rest)?,
        };
        match count.or(rest.size().is_endless().then_some(place + 1)) {
            Some(count) if !types.is_empty() => {
                let at = rest.place_for(place - list.first, count - list.first);
                match types.get(at) {
                    Some(one) if rest.is_variadic_at(at) => self.access(one, &self.number(one)?),
                    one => Ok(one.cloned()),
                }
            }
            _ => taken(),
        }
    }

    /// What stands side by side in all that functions take. The one at `asked` says which values there are, and the other one has to
    /// take each list of them. When several of its own lists can do so, nobody knows which one does. `is_exact`: where the compiler
    /// only makes its types from two functions, it does not count the values.
    pub(super) fn places<'f>(
        &self,
        sides: [Option<&'f Signature>; 3],
        asked: usize,
        is_exact: bool,
        put: impl Fn(Type) -> Reply<Type>,
    ) -> Reply<Vec<Place>> {
        let lists = |of: &'f Signature| self.lists(of, &put);
        let lists = all(sides.map(|of| of.map_or(Ok(Vec::new()), lists)))?;
        let mut found = Vec::new();
        for list in &lists[asked] {
            let count = list.count().filter(|_| is_exact);
            let taken = |one: &List, place| self.taken_in(one, place, count);
            // One more, for all that `...carts: Cart[]` can give.
            let more = |other: &List| usize::from(list.rest.is_some() || other.rest.is_some());
            let places = |other: &List| 0..list.most.max(other.most) + more(other);
            let takes = |other: &List| {
                let fits = |place| match (taken(list, place)?, taken(other, place)?) {
                    (Some(one), Some(other)) => self.is_assignable(&put(one)?, &other),
                    _ => Ok(true),
                };
                Ok(!all(places(other).map(fits))?.contains(&false))
            };
            let taking = fitting(&lists[3 - asked], count, takes)?;
            for other in &taking {
                let mut sides = [only(&lists[0]), Some(*other), Some(*other)];
                sides[asked] = Some(list);
                let begin = found.len();
                for place in places(other) {
                    let taken = sides.map(|one| one.map_or(Ok(None), |one| taken(one, place)));
                    let [written, made, given] = taken;
                    found.push(Place {
                        sides: [written?, made?, given?],
                        is_certain: taking.len() == 1 || other.is_before(place),
                        is_hidden: false,
                    });
                }
                let from = joined([&lists[asked], &lists[3 - asked]], list, other);
                let behind = from.and_then(|from| found.get_mut(begin + from..));
                let behind = behind.unwrap_or_default();
                let is_any = |place: &Place| place.sides[asked].as_ref().is_some_and(is_open);
                let is_hidden = behind.iter().any(is_any);
                for place in behind {
                    place.is_hidden = is_hidden;
                }
            }
        }
        Ok(found)
    }
}
