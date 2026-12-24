//! Types that are alike, as `{ total: number }` in one file and in another one.
//!
//! Of these the compiler keeps the one from the file that it has read first, see [`crate::graph::Graph::arrange`].

use std::collections::HashSet;

use super::MOST_TYPES;
use crate::program::{Checker, Handle, Reply, Type};

impl Checker<'_> {
    /// Members of these types that the compiler has taken for each other only because of the order of their files.
    /// Nothing when there are too many types.
    pub fn alike(&self, gone: &[Type], kept: &[Type]) -> Reply<Option<Vec<[Handle; 2]>>> {
        let (mut found, mut seen) = (Vec::new(), HashSet::new());
        let mut layer = vec![[gone.to_vec(), kept.to_vec()]];
        let mut is_first = true;
        while !layer.is_empty() {
            let mut pairs = Vec::new();
            for [ones, others] in &layer {
                for one in ones {
                    let others = others.iter().filter(|other| one != *other);
                    let others = others.map(|other| [one.clone(), other.clone()]);
                    pairs.extend(others.filter(|pair| seen.insert(pair.clone())));
                }
            }
            if seen.len() > MOST_TYPES {
                return Ok(None);
            }
            // All of them are asked at once, here and below.
            let goes = pairs.iter().map(|[one, other]| {
                let there = self.is_assignable(one, other);
                (there, self.is_assignable(other, one))
            });
            let goes: Vec<_> = goes.collect();
            let mut alike = Vec::new();
            for (pair, (there, back)) in pairs.into_iter().zip(goes) {
                if there? && back? {
                    alike.push(pair);
                }
            }
            if std::mem::take(&mut is_first) {
                alike = self.with_one_name(alike)?;
            }
            let shapes = alike
                .iter()
                .map(|[one, other]| (self.shape(one), self.shape(other)));
            let shapes: Vec<_> = shapes.collect();
            let mut inner = Vec::new();
            for (one, other) in shapes {
                let (one, other) = (one?, other?);
                for (name, ones) in &one.members {
                    let others = other.members.get(name).into_iter().flatten();
                    for (one, other) in ones.iter().zip(others) {
                        if one.is_built_in && other.is_built_in {
                            continue;
                        }
                        for there in &one.declared {
                            let others = other.declared.iter();
                            let others = others.filter(|other| other.file() != there.file());
                            found.extend(others.map(|other| [there.clone(), other.clone()]));
                        }
                        inner.push([one.ask(*self), other.ask(*self)]);
                    }
                }
            }
            let mut types = Vec::new();
            for [one, other] in inner {
                let both = [one?, other?].map(|one| Vec::from_iter(one.known()));
                types.push(both.map(|one| self.with_members(&one)));
            }
            layer = Vec::new();
            for [one, other] in types {
                layer.push([one?, other?]);
            }
        }
        Ok(Some(found))
    }

    /// The compiler sorts types by their names. Only when both have the same one, or none, their files count.
    fn with_one_name(&self, pairs: Vec<[Type; 2]>) -> Reply<Vec<[Type; 2]>> {
        let names = pairs
            .iter()
            .map(|pair| pair.each_ref().map(|one| self.name_of(one)));
        let names: Vec<_> = names.collect();
        let mut left = Vec::new();
        for (pair, [one, other]) in pairs.into_iter().zip(names) {
            if one? == other? {
                left.push(pair);
            }
        }
        Ok(left)
    }
}
