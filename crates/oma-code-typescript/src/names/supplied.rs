//! Files into which a tool like Nuxt brings a name without an import.
//!
//! The tool takes what the files in folders like `composables` export, and writes down for the compiler what each name
//! means. Git ignores that file, so a new worktree lacks it. Then nothing says where such a name comes from. So whoever
//! has it in an app with such a tool can use the symbol, and the place is open as long as nothing declares it there.

use std::collections::{BTreeMap, BTreeSet};

use oma_code_core::{Language, ProjectPath, Word};

use super::{Finder, Names};
use crate::disk::{bare, name};
use crate::graph::{Modules, is_mixed};
use crate::mixed::other_name;
use crate::statements::DEFAULT;

impl Finder<'_> {
    /// Adds the files into which a tool can bring a symbol that modules pass on. Some of them have it as their default
    /// export, and there the tool calls it like the file.
    pub(super) fn supply(&self, names: &mut Names, defaults: &Modules) {
        let apps = self.apps();
        if apps.is_empty() {
            return;
        }
        let homes = self.homes(names.through.files());
        let public = names.public.iter().filter(|name| *name != DEFAULT);
        let by_file = defaults.files().iter().flat_map(called);
        let all: BTreeSet<_> = public.cloned().chain(by_file).collect();
        for (app, files) in &apps {
            let is_near = self.is_near(app, files, &homes);
            // What an app has itself counts more than the same name from an app that it does not know.
            for name in all.iter().filter(|name| is_near || !self.has(files, name)) {
                self.bring(names, files, name);
            }
        }
        // `import * as all from "#imports"`: behind such a path the tool has everything that it brings in.
        let has_all = |file: &&ProjectPath| {
            let statements = self.texts.statements(file);
            statements.paths().any(|path| path.starts_with('#'))
        };
        let having = names.supplied.iter().filter(has_all).cloned();
        names.behind_lost.extend(having);
        // A file that imports one of the modules can use it for more than for this name.
        let modules = names.through.files().iter();
        let importers = modules.flat_map(|module| self.graph.importers(module));
        let importers: BTreeSet<_> = importers.collect();
        let is_alone = |file: &&ProjectPath| is_mixed(file) && !importers.contains(file);
        names.unimported = names.supplied.iter().filter(is_alone).cloned().collect();
    }

    /// The same for a member. A tool can bring everything that one of the files in `reach` exports into every file of
    /// its app, and into others that name this one in their settings, and so a value that has the member.
    pub(super) fn supply_values(&self, names: &mut Names, reach: &BTreeSet<ProjectPath>) {
        let apps = self.apps();
        if apps.is_empty() {
            return;
        }
        let homes = self.homes(reach);
        let public = names.public.clone();
        for (app, files) in &apps {
            if self.is_near(app, files, &homes) {
                for name in &public {
                    self.bring(names, files, name);
                }
            }
        }
    }

    /// The folders of the apps to which these files belong.
    fn homes(&self, files: &BTreeSet<ProjectPath>) -> BTreeSet<ProjectPath> {
        let own = self.graph.own();
        files.iter().map(|file| own.app(file)).collect()
    }

    /// The files into which a tool can bring names, by the folders of their apps.
    fn apps(&self) -> BTreeMap<ProjectPath, Vec<&ProjectPath>> {
        let own = self.graph.own();
        let files = self.graph.files().iter();
        let files =
            files.filter(|file| own.is_supplied(file) && !self.texts.context.is_ignored(file));
        let mut apps: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for file in files {
            apps.entry(own.app(file)).or_default().push(file);
        }
        apps
    }

    fn bring(&self, names: &mut Names, files: &[&ProjectPath], name: &str) {
        let word = Word::new(name, Language::TypeScript);
        for file in files {
            let text = self.texts.text(file);
            let other = other_name(file, name);
            if !word.is_in(text.as_str())
                && !other.is_some_and(|other| text.as_str().contains(&other))
            {
                continue;
            }
            let file = *file;
            if !names.public.contains(name) {
                let local = names.local.entry(file.clone()).or_default();
                local.insert(name.to_owned());
            }
            names.files.insert(file.clone());
            names.supplied.insert(file.clone());
        }
    }

    /// Does one of these files export something by this name, or is it what a tool calls its default export?
    fn has(&self, files: &[&ProjectPath], name: &str) -> bool {
        files.iter().any(|file| {
            let statements = self.texts.statements(file);
            let mut exports = statements.exports.iter();
            let is_nameless = is_mixed(file) || statements.has_default;
            exports.any(|passed| passed.here == name)
                || is_nameless && called(file).iter().any(|own| own == name)
                || is_exported(self.texts.text(file).as_str(), name)
        })
    }

    /// Is an app one of `homes`, or does it name one in its settings? `extends: ["../base"]` does so in those of Nuxt.
    fn is_near(
        &self,
        app: &ProjectPath,
        files: &[&ProjectPath],
        homes: &BTreeSet<ProjectPath>,
    ) -> bool {
        let own = self.graph.own();
        let words = homes.iter().flat_map(|home| {
            let folder = Some(home.name().to_owned()).filter(|name| !name.is_empty());
            folder.into_iter().chain(own.called(home))
        });
        let words: Vec<_> = words.collect();
        let words = words
            .iter()
            .map(|word| Word::new(word, Language::TypeScript));
        let words: Vec<_> = words.collect();
        let package = app.join("package.json").ok();
        let beside = files.iter().filter(|file| file.folder() == *app);
        let mut beside = beside.copied().chain(&package);
        homes.contains(app)
            || beside.any(|file| {
                let text = self.texts.text(file);
                words.iter().any(|word| word.is_in(text.as_str()))
            })
    }
}

/// What a tool calls the default export of a file: `useCart` for `use-cart.ts` and `useCart/index.ts`. A component can
/// have the names of the folders around it in front: `CartItem` for `components/cart/Item.tsx`.
fn called(file: &ProjectPath) -> Vec<String> {
    let path = match is_mixed(file) {
        true => file.as_str().rsplit_once('.').unwrap_or_default().0,
        false => bare(file.as_str()),
    };
    // `Item.client.tsx` is a component only for the browser.
    let kinds = [".client", ".server", ".global", ".island"];
    let path = kinds
        .iter()
        .find_map(|kind| path.strip_suffix(kind))
        .unwrap_or(path);
    let path = path.strip_suffix("/index").unwrap_or(path);
    let mut whole = joined(name(path), true);
    let mut all = vec![
        name(path).to_owned(),
        joined(name(path), false),
        whole.clone(),
    ];
    if path.split('/').any(|folder| folder == "components") {
        let folders = path.rsplit('/').skip(1);
        for folder in folders.take_while(|folder| *folder != "components") {
            whole.insert_str(0, &joined(folder, true));
            all.push(whole.clone());
        }
        // `<LazyCartItem>` loads it when it is needed.
        let lazy = all.iter().map(|name| format!("Lazy{name}"));
        all.extend(lazy.collect::<Vec<_>>());
    }
    all
}

/// `use-cart` as one word: `useCart`, or `UseCart` when that begins with a large letter, too.
fn joined(text: &str, begins_large: bool) -> String {
    let mut out = String::new();
    for part in text.split(['-', '_', '.']) {
        let first = part.chars().next().map_or(0, char::len_utf8);
        match begins_large || !out.is_empty() {
            true => out.push_str(&part[..first].to_uppercase()),
            false => out.push_str(&part[..first]),
        }
        out.push_str(&part[first..]);
    }
    out
}

/// Does a text have `export const total`, `export async function total` or something like it?
fn is_exported(text: &str, name: &str) -> bool {
    let words = [
        "abstract",
        "async",
        "class",
        "const",
        "declare",
        "enum",
        "function",
        "interface",
        "let",
        "namespace",
        "type",
        "var",
        "*",
    ];
    let word = Word::new(name, Language::TypeScript);
    word.places(text).any(|at| {
        let mut front = text[..at].trim_end();
        let end = front.len();
        while let Some(rest) = words.iter().find_map(|word| front.strip_suffix(word)) {
            front = rest.trim_end();
        }
        front.len() < end && front.ends_with("export")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_default_export_is_called() {
        for (path, wanted) in [
            ("composables/useCart.ts", &["useCart", "UseCart"][..]),
            ("composables/use-cart.ts", &["useCart"]),
            ("composables/use_cart/index.ts", &["useCart"]),
            ("components/CartItem.tsx", &["CartItem"]),
            ("app/components/cart/Item.tsx", &["Item", "CartItem"]),
            (
                "components/shop/cart/Item.vue",
                &["CartItem", "ShopCartItem"],
            ),
            (
                "components/cart/Item.client.tsx",
                &["CartItem", "LazyCartItem"],
            ),
            ("index.ts", &["index"]),
        ] {
            let called = called(&ProjectPath::new(path).unwrap());
            for name in wanted {
                assert!(called.iter().any(|one| one == name), "{path}: {called:?}");
            }
            assert!(
                !called.iter().any(|one| one.contains("omponents")),
                "{path}"
            );
        }
    }

    #[test]
    fn what_a_text_exports() {
        for (text, wanted) in [
            ("export const total = 1", true),
            ("export async function total() {}", true),
            ("export function* total() {}", true),
            ("export abstract class total {}", true),
            ("export declare const total: 1", true),
            ("export type total = 1", true),
            ("const total = 1", false),
            ("export const sum = total", false),
            ("export default total", false),
            ("export default function total() {}", false),
        ] {
            assert_eq!(is_exported(text, "total"), wanted, "{text}");
        }
    }
}
