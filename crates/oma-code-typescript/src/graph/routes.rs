//! What the files of a route in SvelteKit get without an import.
//!
//! In `src/routes/shop`, `+page.svelte` has as `data` what `load` returns in the `+page.ts` and `+page.server.ts` beside
//! it, and in the `+layout.ts` and `+layout.server.ts` there and in each folder above. The files with a `load` get the
//! same from those above them. The types of it are in `./$types`. The tool makes that file, and of nothing in the
//! repository but these files. So whoever imports it gets what they have, and no more.

use oma_code_core::{Language, ProjectPath, Word};

use crate::disk::is_below;

/// The files of routes that get something, by their numbers in the graph, each with the folder of its route in lower case.
#[derive(Default)]
pub(super) struct Routes(Vec<(usize, String)>);

impl Routes {
    pub fn add(&mut self, number: usize, route: &str) {
        self.0.push((number, route.to_lowercase()));
    }

    /// Those that get what this file returns.
    pub fn of(&self, file: &ProjectPath) -> impl Iterator<Item = usize> {
        let source = part_of(file).filter(|_| file.extension() != Some("svelte"));
        let home = source.map(|_| file.folder().as_str().to_lowercase());
        let gets = move |route: &str| match (source, home.as_deref()) {
            (Some(Source::Page), Some(home)) => route == home,
            (Some(Source::Layout), Some(home)) => {
                home.is_empty() || route == home || is_below(route, home)
            }
            _ => false,
        };
        let found = self.0.iter().filter(move |(_, route)| gets(route));
        found.map(|(number, _)| *number)
    }
}

#[derive(Clone, Copy)]
enum Source {
    Page,
    Layout,
}

/// Which part of a route is this file? `+page@.svelte` is a page with other layouts than the usual ones.
fn part_of(file: &ProjectPath) -> Option<Source> {
    let name = file.name().split(['.', '@']).next()?;
    match name {
        "+page" => Some(Source::Page),
        "+layout" => Some(Source::Layout),
        _ => None,
    }
}

/// Does this file of a route take what the others return? That has a name there: `data`, `form` for what an action
/// returns, and `parent` for the function that a `load` gets.
pub(super) fn takes(file: &ProjectPath, text: &str) -> bool {
    let mut words = ["data", "form", "parent"].into_iter();
    let is_in = |word| Word::new(word, Language::TypeScript).is_in(text);
    part_of(file).is_some() && words.any(is_in)
}

/// The folder of the route whose types stand at this path, which has no ending: `src/routes/shop/$types`.
pub(super) fn types_of(path: &str) -> Option<&str> {
    path.strip_suffix("$types")?.strip_suffix('/')
}

/// The names of files that make a folder a route, without the endings of code.
pub(super) const PARTS: [&str; 7] = [
    "+layout",
    "+layout.server",
    "+layout.svelte",
    "+page",
    "+page.server",
    "+page.svelte",
    "+server",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn who_gets_what_a_file_returns() {
        let files = [
            "routes/+layout.svelte",
            "routes/+page.svelte",
            "routes/shop/+page.svelte",
            "routes/shop/+page.ts",
            "routes/shop/[id]/+page@.svelte",
            "routes/shopping/+page.svelte",
        ];
        let path = |file: &str| ProjectPath::new(file).unwrap();
        let mut routes = Routes::default();
        for (number, file) in files.iter().enumerate() {
            routes.add(number, path(file).folder().as_str());
        }
        for (file, expected) in [
            ("routes/+layout.server.ts", vec![0, 1, 2, 3, 4, 5]),
            ("routes/shop/+layout.js", vec![2, 3, 4]),
            ("routes/shop/+page.server.ts", vec![2, 3]),
            ("routes/shop/[id]/+page.ts", vec![4]),
            // These return nothing to others.
            ("routes/shop/+server.ts", vec![]),
            ("routes/shop/+layout.svelte", vec![]),
            ("routes/shop/page.ts", vec![]),
        ] {
            let found: Vec<_> = routes.of(&path(file)).collect();
            assert_eq!(found, expected, "{file}");
        }
    }

    #[test]
    fn who_takes_something() {
        for (file, text, expected) in [
            ("+page.svelte", "let { data } = $props();", true),
            ("+page.svelte", "let props = $props(); props.form", true),
            ("+layout@.svelte", "export let data;", true),
            (
                "+page.ts",
                "export const load = async ({ parent }) => {}",
                true,
            ),
            ("+page.svelte", "<h1>Shop</h1>", false),
            ("+error.svelte", "export let data;", false),
            ("Cart.svelte", "export let data;", false),
        ] {
            let file = ProjectPath::new(file).unwrap();
            assert_eq!(takes(&file, text), expected, "{file}");
        }
    }

    #[test]
    fn where_the_types_of_a_route_stand() {
        assert_eq!(types_of("routes/shop/$types"), Some("routes/shop"));
        assert_eq!(types_of("routes/shop/types"), None);
        assert_eq!(types_of("routes/shop/my$types"), None);
    }
}
