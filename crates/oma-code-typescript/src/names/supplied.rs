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
use crate::statements::{DEFAULT, Reader, Token, in_name};

impl Finder<'_> {
    /// Adds the files into which a tool can bring a symbol that modules pass on. Some of them have it as their default
    /// export, and there the tool calls it like the file.
    pub(super) fn supply(&self, names: &mut Names, defaults: &Modules) {
        let apps = self.apps();
        if apps.is_empty() {
            return;
        }
        let homes = self.homes(names.through.files());
        let near = self.near(&apps, &homes);
        let public = names.public.iter().filter(|name| *name != DEFAULT);
        let by_file = defaults.files().iter().flat_map(called);
        let all: BTreeSet<_> = public.cloned().chain(by_file).collect();
        for (app, files) in &apps {
            let is_near = near.contains(app);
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
        let near = self.near(&apps, &homes);
        let public = names.public.clone();
        for (app, files) in &apps {
            if near.contains(app) {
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

    /// All apps in `apps` that are in `homes`, are Nuxt auto `layers/*` children/parents of one, or name one in
    /// their settings, computed transitively (`app -> layerA -> layerB`).
    fn near(
        &self,
        apps: &BTreeMap<ProjectPath, Vec<&ProjectPath>>,
        homes: &BTreeSet<ProjectPath>,
    ) -> BTreeSet<ProjectPath> {
        let own = self.graph.own();
        let mut near = homes.clone();
        let mut frontier: Vec<ProjectPath> = homes.iter().cloned().collect();
        while !frontier.is_empty() {
            let names: Vec<String> = frontier
                .iter()
                .flat_map(|home| {
                    let folder = Some(home.name().to_owned()).filter(|name| !name.is_empty());
                    folder.into_iter().chain(own.called(home))
                })
                .collect();
            let words: Vec<_> = names
                .iter()
                .map(|word| Word::new(word, Language::TypeScript))
                .collect();
            let mut next = Vec::new();
            for (app, files) in apps {
                if near.contains(app) {
                    continue;
                }
                let is_layer = frontier
                    .iter()
                    .any(|home| is_auto_layer(app, home) || is_auto_layer(home, app));
                if is_layer || self.mentions(app, files, &words) {
                    near.insert(app.clone());
                    next.push(app.clone());
                }
            }
            frontier = next;
        }
        near
    }

    /// Does `app`'s top-level config or `package.json` mention any of `words`?
    fn mentions(&self, app: &ProjectPath, files: &[&ProjectPath], words: &[Word<'_>]) -> bool {
        if words.is_empty() {
            return false;
        }
        let package = app.join("package.json").ok();
        let beside = files.iter().filter(|file| file.folder() == *app);
        let mut beside = beside.copied().chain(&package);
        beside.any(|file| {
            let text = self.texts.text(file);
            words.iter().any(|word| word.is_in(text.as_str()))
        })
    }
}

/// Is `child` a direct Nuxt auto-loaded layer under `parent/layers/*`?
fn is_auto_layer(parent: &ProjectPath, child: &ProjectPath) -> bool {
    let rest = match parent.as_str() {
        "" => child.as_str().strip_prefix("layers/"),
        parent => child
            .as_str()
            .strip_prefix(parent)
            .and_then(|rest| rest.strip_prefix("/layers/")),
    };
    rest.is_some_and(|name| !name.is_empty() && !name.contains('/'))
}

/// Is `name` a valid JavaScript/TypeScript identifier?
fn is_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|first| in_name(first) && !first.is_ascii_digit())
        && chars.all(in_name)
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
    let raw = name(path);
    let mut whole = joined(raw, true);
    let mut all = Vec::new();
    let mut push = |candidate: String| {
        if is_identifier(&candidate) && !all.contains(&candidate) {
            all.push(candidate);
        }
    };
    push(raw.to_owned());
    push(joined(raw, false));
    push(whole.clone());
    if path.split('/').any(|folder| folder == "components") {
        let folders = path.rsplit('/').skip(1);
        for folder in folders.take_while(|folder| *folder != "components") {
            whole.insert_str(0, &joined(folder, true));
            push(whole.clone());
        }
        // `<LazyCartItem>` loads it when it is needed.
        let lazy: Vec<_> = all
            .iter()
            .filter(|name| {
                name.chars().next().is_some_and(char::is_uppercase) && is_identifier(name)
            })
            .map(|name| format!("Lazy{name}"))
            .collect();
        for name in lazy {
            if !all.contains(&name) {
                all.push(name);
            }
        }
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
    if !Word::new(name, Language::TypeScript).is_in(text) {
        return false;
    }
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
    ];
    let mut read = Reader { text, at: 0 };
    let mut prev = Token::End;
    loop {
        let token = read.token();
        match token {
            Token::End => return false,
            Token::Word("export") if prev != Token::Sign('.') => {
                let mut ahead = read.clone();
                let mut has_keyword = false;
                loop {
                    match ahead.token() {
                        Token::Word(found) if has_keyword && found == name => {
                            let next = ahead.clone().token();
                            if !words.contains(&found)
                                || !matches!(next, Token::Word(_) | Token::Sign('*'))
                            {
                                return true;
                            }
                        }
                        Token::Word(word) if words.contains(&word) => has_keyword = true,
                        Token::Sign('*') if has_keyword => {}
                        _ => break,
                    }
                }
            }
            _ => {}
        }
        prev = token;
    }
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
        // Hyphenated and non-identifier names are not emitted directly, and `Lazy` only prefixes PascalCase identifiers.
        let hyphenated = called(&ProjectPath::new("composables/use-cart.ts").unwrap());
        assert!(
            !hyphenated.iter().any(|one| one == "use-cart"),
            "{hyphenated:?}"
        );
        let comp = called(&ProjectPath::new("components/cart/item-row.vue").unwrap());
        assert!(comp.iter().any(|one| one == "LazyItemRow"), "{comp:?}");
        assert!(comp.iter().any(|one| one == "LazyCartItemRow"), "{comp:?}");
        assert!(
            !comp
                .iter()
                .any(|one| one == "item-row" || one == "Lazyitem-row" || one == "LazyitemRow"),
            "{comp:?}"
        );
        let dynamic = called(&ProjectPath::new("components/[id]/Card.vue").unwrap());
        assert!(dynamic.iter().any(|one| one == "LazyCard"), "{dynamic:?}");
        assert!(!dynamic.iter().any(|one| one.contains('[')), "{dynamic:?}");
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
            ("export const /* comment */ total = 1", true),
            ("const total = 1", false),
            ("export const sum = total", false),
            ("export default total", false),
            ("export default function total() {}", false),
            ("// export const total = 1", false),
            ("/* export const total = 1 */", false),
            ("const s = \"export const total = 1\"", false),
            ("my_export const total = 1", false),
            ("export my_const total = 1", false),
            ("obj.export\nconst total = 1", false),
        ] {
            assert_eq!(is_exported(text, "total"), wanted, "{text}");
        }
        assert!(is_exported("export const type = 1", "type"));
        assert!(!is_exported("export declare type Foo = 1", "type"));
    }

    #[test]
    fn auto_layers() {
        let p = |s| ProjectPath::new(s).unwrap();
        assert!(is_auto_layer(&ProjectPath::root(), &p("layers/base")));
        assert!(!is_auto_layer(&ProjectPath::root(), &p("layers/base/sub")));
        assert!(is_auto_layer(&p("apps/shop"), &p("apps/shop/layers/base")));
        assert!(!is_auto_layer(
            &p("apps/shop"),
            &p("apps/shop-2/layers/base")
        ));
    }
}
