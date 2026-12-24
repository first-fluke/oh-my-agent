//! Types that are alike, as `{ total: number }` in one file and in another one.
//!
//! Of these the compiler keeps the one from the file that it has read first. In which order it reads them depends on
//! all files of a project and on what they import, so with only a few files it can keep the other one.

use std::collections::HashSet;

use super::MOST_TYPES;
use crate::program::{Checker, Handle, Reply, Type};

impl Checker<'_> {
    /// Members of these types that the compiler can have taken for each other, each with one from another file.
    /// Nothing when there are too many types.
    pub fn alike(&self, gone: &[Type], kept: &[Type]) -> Reply<Option<Vec<[Handle; 2]>>> {
        let (mut found, mut seen) = (Vec::new(), HashSet::new());
        let mut layer = vec![[gone.to_vec(), kept.to_vec()]];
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
            let mut shapes = Vec::new();
            for ([one, other], (there, back)) in pairs.iter().zip(goes) {
                if there? && back? {
                    shapes.push((self.shape(one), self.shape(other)));
                }
            }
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
}
