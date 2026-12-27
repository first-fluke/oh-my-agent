//! Several files can say what one import means.
//!
//! Of all patterns like `declare module "*.png"` that an import fits the compiler takes the one with the longest text in
//! front of the star, and of those that are alike the one that it has read first. What several files say about the same
//! pattern it puts together, and for a name that more than one of them has the first one counts, too. So it depends on the
//! order of the files, and each project has its own.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
use std::slice;

use oma_code_core::{ProjectPath, Refusal};

use super::super::{Graph, Sort, fits};

/// The other files that say what an import means about which the file of a declaration says something, too.
#[derive(Debug, PartialEq, Eq)]
pub struct Rivals {
    pub files: BTreeSet<ProjectPath>,
    /// The files with imports in whose own project the declaration does not come before all of these.
    pub behind: BTreeMap<ProjectPath, Behind>,
}

/// Where the imports of a file can mean the declaration although it does not come first in the project of that file.
#[derive(Debug, PartialEq, Eq)]
pub struct Behind {
    /// Does that project have the declaration at all?
    pub is_inside: bool,
    /// The other projects with both, each with other rivals in front. Nothing when it comes first in one of them.
    pub elsewhere: Option<Vec<Rc<str>>>,
}

/// Two files say what imports mean, each with one of these paths in `declare module`. Can there be an import for which the
/// first one counts, at least when the compiler reads it first?
pub fn can_count(one: &str, other: &str) -> bool {
    match (one.split_once('*'), other.split_once('*')) {
        (Some(one), Some(other)) => one.0.len() >= other.0.len() && meet(one, other),
        // A path without a star counts more than any pattern.
        (None, Some(_)) => fits(other, one),
        (_, None) => fits(one, other),
    }
}

/// Can one import path fit both of these patterns? Each is the text in front of the star, and the text behind it.
fn meet((begin, end): (&str, &str), (other_begin, other_end): (&str, &str)) -> bool {
    (begin.starts_with(other_begin) || other_begin.starts_with(begin))
        && (end.ends_with(other_end) || other_end.ends_with(end))
}

impl Graph<'_> {
    /// Who else says what imports mean that fit `pattern`? `own` is the file with the declaration, which stands in
    /// `declare module` with this path, and `files` are those that can use it. Nothing when there is nobody else.
    ///
    /// # Errors
    /// The question is over.
    pub fn rivals<'f>(
        &self,
        own: &ProjectPath,
        pattern: &str,
        files: impl Iterator<Item = &'f ProjectPath>,
    ) -> Result<Option<Rivals>, Refusal> {
        let rivals = self.describing(own, pattern);
        if rivals.is_empty() {
            return Ok(None);
        }
        let leading = self.loading([own.clone()])?;
        let projects = self.projects(slice::from_ref(own), &leading, false)?;
        let mut behind = BTreeMap::new();
        for file in files {
            let nearest = self.configs.of(file);
            // Those that come before the declaration in a project. Nothing when that does not have the declaration.
            let first = |elsewhere: Option<&Rc<str>>| -> Result<_, Refusal> {
                let config = elsewhere.or(nearest.as_ref()).map(|config| &**config);
                let there = self.around_in(config, file)?;
                if !there.speaking.contains(own) {
                    return Ok(None);
                }
                let mut first = Vec::new();
                let is_there = |rival: &&ProjectPath| there.speaking.contains(*rival);
                for rival in rivals.iter().filter(is_there) {
                    if !self.is_in_order(elsewhere, file, &[own, rival])? {
                        first.push(rival);
                    }
                }
                Ok(Some(first))
            };
            let here = first(None)?;
            if here.as_ref().is_some_and(Vec::is_empty) {
                continue;
            }
            let is_inside = here.is_some();
            // Where the same ones come first, one project says as much as all.
            let mut seen = BTreeSet::from_iter(here);
            let mut elsewhere = Some(Vec::new());
            for config in &projects {
                if nearest.as_ref() == Some(config) || !self.has(Some(config), true, file)? {
                    continue;
                }
                let Some(first) = first(Some(config))? else {
                    continue;
                };
                if first.is_empty() {
                    elsewhere = None;
                    break;
                }
                if seen.insert(first) {
                    elsewhere.get_or_insert_default().push(config.clone());
                }
            }
            behind.insert(
                file.clone(),
                Behind {
                    is_inside,
                    elsewhere,
                },
            );
        }
        Ok(Some(Rivals {
            files: rivals,
            behind,
        }))
    }

    /// The other files with a pattern that one import can fit together with this one, when some file has imports for both.
    fn describing(&self, own: &ProjectPath, pattern: &str) -> BTreeSet<ProjectPath> {
        let Some((begin, end)) = pattern.split_once('*') else {
            return BTreeSet::new();
        };
        let end = end.to_lowercase();
        let users = |begin: &str, end: &str| {
            let list = self.importers.number(&format!("{begin}*{end}"));
            let users = list.into_iter().flat_map(|list| self.importers.at(list));
            let users = users.filter(|(_, sort)| *sort > Sort::Text);
            users.map(|(file, _)| *file).collect::<BTreeSet<_>>()
        };
        let ours = users(begin, &end);
        let others = self.patterns.iter().filter(|(other_begin, other_end)| {
            meet((begin, &end), (other_begin, other_end))
                && !users(other_begin, other_end).is_disjoint(&ours)
        });
        let others: BTreeSet<_> = others
            .map(|(begin, end)| format!("{begin}*{end}"))
            .collect();
        let describing = self
            .described
            .iter()
            .filter(|(file, keys)| *file != own && keys.iter().any(|key| others.contains(key)));
        describing.map(|(file, _)| file.clone()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::with_graph;
    use super::*;

    #[test]
    fn patterns_that_one_import_can_fit() {
        for (one, other, expected) in [
            ("*.png", "*.png", true),
            ("*.png", "*", true),
            ("*.module.css", "*.css", true),
            ("icons/*", "*.png", true),
            ("icons/*", "icons/small/*.png", true),
            ("icons/*", "images/*", false),
            ("icons/*.svg", "*.png", false),
        ] {
            let parts = [one, other].map(|pattern| pattern.split_once('*').unwrap());
            assert_eq!(meet(parts[0], parts[1]), expected, "{one} {other}");
            assert_eq!(meet(parts[1], parts[0]), expected, "{other} {one}");
        }
    }

    #[test]
    fn whose_path_can_count() {
        for (one, other, expected) in [
            ("*.png", "*.png", true),
            // The longer text in front of the star counts, and nothing else.
            ("*.png", "icons/*", false),
            ("icons/*", "*.png", true),
            ("*.svg", "*.png", false),
            ("cart", "cart", true),
            ("cart", "*", true),
            ("cart", "shop", false),
            ("cart.png", "*.png", true),
            ("cart.svg", "*.png", false),
            // Nobody has found `cart` yet.
            ("*", "cart", true),
        ] {
            assert_eq!(can_count(one, other), expected, "{one} {other}");
        }
    }

    /// Two projects have the same two files in opposite orders, and a third one has none of them.
    #[test]
    fn where_to_ask_about_an_import() {
        let text = r#"
=== a/images.d.ts
declare module "*.png" { const src: string; export default src; }
=== b/images.d.ts
declare module "*.png" { const src: string; export default src; }
=== c/images.d.ts
declare module "*.svg" { const src: string; export default src; }
declare module "icons/*" { const src: string; export default src; }
=== z/tsconfig.json
{ "include": ["../b", "../a", "../c", "."] }
=== z/own.ts
import own from "./own.png"; import path from "./path.svg";
=== z/icon.ts
import icon from "icons/cart";
=== z/shared.ts
import shared from "./shared.png"; export default shared;
=== y/tsconfig.json
{ "include": ["../a", "../b", "."] }
=== y/main.ts
import shared from "../z/shared"; import part from "../x/part";
=== x/tsconfig.json
{ "include": ["."] }
=== x/part.ts
import part from "./part.png"; export default part;
"#;
        with_graph(text, |disk, graph| {
            let path = |path: &str| ProjectPath::new(path).unwrap();
            let users = ["x/part.ts", "z/own.ts", "z/shared.ts"].map(path);
            let rivals = |own: &str, pattern: &str| {
                let found = graph.rivals(&path(own), pattern, users.iter());
                found.unwrap()
            };
            let behind = |file: &str, is_inside, elsewhere| {
                let behind = Behind {
                    is_inside,
                    elsewhere,
                };
                (path(file), behind)
            };
            let expected = Rivals {
                files: BTreeSet::from([path("b/images.d.ts")]),
                behind: BTreeMap::from([
                    behind("x/part.ts", false, None),
                    behind("z/own.ts", true, Some(Vec::new())),
                    behind("z/shared.ts", true, None),
                ]),
            };
            assert_eq!(rivals("a/images.d.ts", "*.png"), Some(expected));
            let elsewhere = disk.full(&path("y/tsconfig.json"));
            let expected = Rivals {
                files: BTreeSet::from([path("a/images.d.ts")]),
                behind: BTreeMap::from([behind("x/part.ts", false, Some(vec![elsewhere.into()]))]),
            };
            assert_eq!(rivals("b/images.d.ts", "*.png"), Some(expected));
            // No import fits one of these and `*.png`.
            for pattern in ["*.svg", "icons/*"] {
                assert_eq!(rivals("c/images.d.ts", pattern), None, "{pattern}");
            }
        });
    }
}
