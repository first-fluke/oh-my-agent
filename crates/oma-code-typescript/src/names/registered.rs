//! Pages that have a component without an import.
//!
//! With `app.component("Box", Box)` in `main.ts` every page of Vue can write `<Box :total="1" />`. And a page like
//! `cart.mdx` gets its components from whoever shows it: `export default { ...MDXComponents, Box }`. What a component takes
//! and gives has its types, so a member of one of these can stand in the page, although no import leads there.

use std::collections::BTreeSet;

use oma_code_core::{Language, ProjectPath, Word, parallel};

use super::supplied::is_exported;
use super::{Finder, Names, text};
use crate::mixed::{ANY, Given, Said, components, flat, sayings};

/// A page, and the names of components in its tags that it does not import.
type Page = (ProjectPath, BTreeSet<String>);

impl Finder<'_> {
    /// Adds these pages for a member. The files in `reach` can have a value with it, and the script that gives such a
    /// component to the pages is one of them.
    pub(super) fn register(&self, names: &mut Names, reach: &BTreeSet<ProjectPath>) {
        let files = self.with_words(names.words()).into_iter();
        let files = files.filter(|file| !names.files.contains(file));
        let is_vue = |file: &ProjectPath| file.extension() == Some("vue");
        let pages = files.filter(|file| is_vue(file) || file.extension() == Some("mdx"));
        let pages = pages.map(|file| {
            let tags = self.strange(&file);
            (file, tags)
        });
        let pages = pages.filter(|(_, tags)| !tags.is_empty());
        let (of_vue, of_mdx): (Vec<Page>, Vec<Page>) = pages.partition(|(file, _)| is_vue(file));
        if of_vue.is_empty() && of_mdx.is_empty() {
            return;
        }
        let (scripts, context): (Vec<_>, _) = (reach.iter().collect(), self.texts.context);
        let wanted: BTreeSet<_> = of_mdx.iter().flat_map(|(_, tags)| tags).collect();
        let read = parallel(&scripts, |_, script| {
            let text = text(context, script);
            let text = text.as_str();
            let has = |name: &str| Word::new(name, Language::TypeScript).is_in(text);
            let said = (!of_vue.is_empty()).then(|| sayings(script, text));
            let given = wanted.iter().filter(|name| has(name.as_str()));
            let given: Vec<_> = given.map(|name| (*name).clone()).collect();
            // `<Content components={{ Box }} />`, `MDXProvider`, `mdx-components.tsx`
            let is_giving = !wanted.is_empty()
                && (has("components") || text.contains("MDX") || text.contains("mdx"));
            (said.unwrap_or_default(), given, is_giving)
        });
        let (mut said, mut given, mut is_giving) = (Said::default(), BTreeSet::new(), false);
        for (script, (near, names, gives)) in scripts.into_iter().zip(read) {
            said.add(script, near);
            given.extend(names);
            is_giving |= gives;
        }
        let of_vue = of_vue.into_iter().filter(|(_, tags)| {
            let mut tags = tags.iter();
            !said.is_empty() && tags.any(|tag| self.can_mean(&said, &flat(tag), reach))
        });
        let of_mdx = of_mdx.into_iter().filter(|(_, tags)| {
            // The name stands in the object with all components, so in the file with it or in one that this imports.
            is_giving && tags.iter().any(|tag| given.contains(tag))
        });
        names
            .files
            .extend(of_vue.chain(of_mdx).map(|(file, _)| file));
    }

    /// The components in the tags of a page that it does not have itself.
    fn strange(&self, page: &ProjectPath) -> BTreeSet<String> {
        let text = self.texts.text(page);
        let imports = &self.texts.statements(page).imports;
        let is_own = |tag: &str| {
            let name = flat(tag);
            imports.iter().any(|one| flat(&one.here) == name) || is_exported(text.as_str(), tag)
        };
        let tags = components(page, text.as_str()).into_iter();
        let tags: BTreeSet<_> = tags.collect();
        let tags = tags.into_iter().filter(|tag| !is_own(tag));
        tags.map(str::to_owned).collect()
    }

    /// Can a tag of Vue with this name mean a component in these files?
    fn can_mean(&self, said: &Said, name: &str, reach: &BTreeSet<ProjectPath>) -> bool {
        let mut given = said.given(name).iter();
        // `<component :is="name">` can mean any of them.
        name == ANY
            || said.is_computed(name)
            || given.any(|(script, given)| self.is_near(script, given, reach))
    }

    /// Can what a script registers be a component in these files?
    fn is_near(&self, script: &ProjectPath, given: &Given, reach: &BTreeSet<ProjectPath>) -> bool {
        let statements = self.texts.statements(script);
        let path = match given {
            Given::Name(name) => {
                let mut imports = statements.imports.iter();
                let import = imports.find(|one| one.here == *name);
                import.and_then(|one| one.from.as_deref())
            }
            Given::Path(path) => Some(path.as_str()),
            Given::Somehow => None,
        };
        let files = path.map(|path| self.graph.targets(path, script));
        // Where nobody knows what it is, it can be one of them.
        files.is_none_or(|files| files.is_empty() || files.iter().any(|file| reach.contains(*file)))
    }
}
