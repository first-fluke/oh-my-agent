//! What a function finds out about what it is given.
//!
//! `(node) => node instanceof Text` says of which type a node is, although nobody has written that: the compiler reads
//! it from the only result. For that it compares types, too. When something of them is missing, it can take both for
//! the same. Then the function says nothing, and the compiler does not say why.

use std::slice;

use super::forms::returned;
use super::{Look, is_known};
use crate::pinned::{Kind, Part, types};
use crate::program::{Checker, File, Reply};
use crate::tree::Node;
use crate::walk::guards::Finds;
use crate::walk::{Choice, Step};

/// The only result of a function.
fn result(function: Node) -> Option<Node> {
    let body = function.child(Part::Body);
    let results = match body.kind() {
        Kind::BLOCK => returned(body),
        _ => vec![body],
    };
    match results[..] {
        [result] => Some(result),
        _ => None,
    }
}

/// What a function can find out, as far as its text says that.
pub fn can_find<'f>(file: &'f File, function: Node) -> &'f [Finds] {
    let finds = file.guards().finds(function);
    match finds.is_empty() || result(function).is_none() {
        true => &[],
        false => finds,
    }
}

/// The same without what its types rule out: it has to return `true` or `false`, and only a union has parts.
pub fn finds<'f>(checker: Checker, file: &'f File, function: Node) -> Reply<Vec<&'f Finds>> {
    let finds = can_find(file, function);
    let Some(result) = result(function).filter(|_| !finds.is_empty()) else {
        return Ok(Vec::new());
    };
    // All of them are asked at once.
    let result = checker.type_at(file, result);
    let parts = finds.iter().map(|one| {
        if !one.is_pick || file.guards().is_told(&file.tree, &one.test, &one.test.way) {
            return Ok(true);
        }
        let type_ = checker.type_at(file, file.tree.node(one.parameter))?;
        let Some(type_) = type_.filter(|type_| !type_.flags.has(types::ANY)) else {
            // As soon as somebody knows it, it can have several.
            return Ok(true);
        };
        Ok(checker.with_members(slice::from_ref(&type_))?.len() > 1)
    });
    let parts: Vec<_> = parts.collect();
    let result = result?;
    if is_known(result.as_ref()) && !result.is_some_and(|type_| type_.flags.has(types::BOOLEAN)) {
        return Ok(Vec::new());
    }
    let mut found = Vec::new();
    for (one, can_count) in finds.iter().zip(parts) {
        if can_count? {
            found.push(one);
        }
    }
    Ok(found)
}

impl<'l> Look<'l, '_> {
    /// Goes on at what decides what a function finds out.
    pub fn found(&mut self, function: Node<'l>) -> Reply<()> {
        self.seen.is_typed = true;
        let finds = finds(self.checker, self.file, function)?;
        if !finds.is_empty() {
            self.choose(Choice::Here);
        }
        // All of them are asked at once.
        let looks = finds.into_iter().map(|one| self.finds(one));
        let looks: Vec<_> = looks.collect();
        looks.into_iter().collect()
    }

    fn finds(&mut self, one: &Finds) -> Reply<()> {
        let parameter = self.file.tree.node(one.parameter);
        self.go(Step::Declared, parameter);
        // `isWide(cart) && isSlim(cart)`: what stands in front of the test says something, too.
        let (test, way) = (&one.test, &one.test.way);
        let tested = test.value(&self.file.tree, way);
        self.with_tests(tested);
        let type_ = self.checker.type_at(self.file, tested);
        if one.is_pick {
            self.picked_by(test, way, tested, type_?.as_ref())?;
            return Ok(());
        }
        if self.saying(vec![test])?.is_empty() {
            return Ok(());
        }
        let by = self.file.tree.node(test.node);
        self.by(by, test.by);
        let says = self.says(by);
        let sides = [type_?, says?].map(Vec::from_iter);
        self.compare(vec![sides], &[parameter]);
        Ok(())
    }
}
