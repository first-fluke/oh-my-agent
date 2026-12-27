//! What `ty` says about `self.total` at another place, when it thinks that the program never comes to the one of the question.

use std::collections::BTreeSet;

use oma_code_core::ProjectPath;

use super::text::{Led, binds, declared, shown};
use crate::files::Files;
use crate::tokens::Role;
use crate::ty::{Spot, Target};

/// Where the same attribute of the same object leads at another place.
pub fn elsewhere(files: &Files, path: &ProjectPath, token: usize) -> Option<Led> {
    at_begin(files, path, token).or_else(|| beside(files, path, token))
}

/// An attribute of a parameter at the begin of the function. A class that has `total` never comes behind
/// `if not hasattr(self, "total")`, so there `ty` knows nothing about `self.total`.
fn at_begin(files: &Files, path: &ProjectPath, token: usize) -> Option<Led> {
    let tokens = files.tokens(path).ok()?;
    let [object] = tokens.chain(token.checked_sub(1)?)[..] else {
        return None;
    };
    let (object, name) = (tokens.text(object), tokens.text(token));
    let function = tokens.enclosing_def(token)?;
    let head = tokens.end_of_part(function, &[":"])?;
    // In the whole function it is this parameter and nothing else.
    let inside = tokens.inside(function);
    let mut made = inside.filter(|at| tokens.is(*at, object) && binds(&tokens, *at));
    let is_own = |at: usize| tokens.role_of(at) == Role::Parameter && at < head;
    if !made.next().is_some_and(is_own) || made.next().is_some() {
        return None;
    }
    // The statement behind the end of the head
    let source = tokens.source().as_str();
    let first = tokens.range(head + 2).start;
    let line = source[..first].rfind('\n').map_or(0, |end| end + 1);
    let asked = format!("{object}.{name}");
    let ends = format!("\n{}", &source[line..first]);
    let text = [&source[..first], &asked, &ends, &source[first..]].concat();
    let spot = Spot::new(path, first + asked.len() - name.len());
    let mut places = declared(files, path, text, &[spot])?.pop()?;
    for place in &mut places {
        if let Target::Inside(spot) = place
            && spot.path == *path
            && spot.offset > first
        {
            spot.offset -= asked.len() + ends.len();
        }
    }
    let said = format!(
        "at the begin of {}, {asked} leads to {}",
        tokens.text(function + 1 + usize::from(tokens.is(function, "async"))),
        shown(files, &places)
    );
    (!places.is_empty()).then_some(Led { places, said })
}

/// The other places of the statement: in `list(cart.all) if isinstance(cart.all, tuple) else cart.all for cart in carts` the
/// last one is nothing for `ty` when each cart has a tuple.
fn beside(files: &Files, path: &ProjectPath, token: usize) -> Option<Led> {
    let tokens = files.tokens(path).ok()?;
    let object = |at: usize| match tokens.chain(at.checked_sub(1)?)[..] {
        [object] => Some(tokens.text(object)),
        _ => None,
    };
    let (own, name) = (object(token)?, tokens.text(token));
    let all = tokens.around(token);
    let is_bound = |at: &usize| {
        tokens.is(*at, own)
            && (tokens.before(*at) == "for" || tokens.is(at + 1, "in") || binds(&tokens, *at))
    };
    if all.clone().filter(is_bound).count() > 1 {
        return None;
    }
    let is_same =
        |at: &usize| tokens.is(*at, name) && tokens.before(*at) == "." && object(*at) == Some(own);
    let others = all.filter(|at| *at != token && is_same(at));
    let others: Vec<_> = others
        .map(|at| Spot::new(path, tokens.range(at).start))
        .collect();
    let text = tokens.source().as_str().to_owned();
    let places = declared(files, path, text, &others)?.into_iter().flatten();
    let places: BTreeSet<_> = places.collect();
    let places = Vec::from_iter(places);
    let said = format!("beside, {own}.{name} leads to {}", shown(files, &places));
    (!places.is_empty()).then_some(Led { places, said })
}
