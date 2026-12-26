//! What a tool is told in its settings, as far as that is written out in their file.
//!
//! `export default { kit: { files: { lib: "src/shared" } } }` says it. But nothing here runs the code of a project. So
//! nobody can tell what stands in `...base`, in a name that comes from another file, or in what a function makes of its
//! argument.

use std::borrow::Cow;

use crate::disk::{Disk, join};
use crate::engine::{Parsed, tried};
use crate::pinned::{Kind, Part};
use crate::tree::{Node, Tree};

/// Nobody can tell what the settings say about the question.
#[derive(Debug, PartialEq, Eq)]
pub struct Unclear;

/// The endings that a file with settings can have. In the last ones no tool here has anything that could be read.
const ENDINGS: [&str; 12] = [
    "js", "ts", "mjs", "cjs", "mts", "cts", "json", "jsonc", "json5", "yaml", "yml", "toml",
];

/// A file with settings.
pub struct Settings {
    tree: Tree,
}

/// An object that is written out, or that is not there and so says nothing.
#[derive(Clone, Copy)]
pub struct Object<'t> {
    settings: &'t Settings,
    node: Node<'t>,
}

/// The files in a folder that have one of these names and any ending.
pub fn files(disk: &Disk, folder: &str, names: &[&str]) -> impl Iterator<Item = String> {
    let files = names.iter().flat_map(|name| {
        let file = |ending| join(folder, &format!("{name}.{ending}"));
        ENDINGS.map(file)
    });
    files.filter(|file| disk.is_file(file))
}

impl Settings {
    /// The file with one of these names. Nothing when there is none. Which one counts when there are more, only the tool
    /// knows.
    pub fn find(disk: &Disk, folder: &str, names: &[&str]) -> Result<Option<Self>, Unclear> {
        let mut files = files(disk, folder, names);
        let Some(file) = files.next() else {
            return Ok(None);
        };
        if files.next().is_some() {
            return Err(Unclear);
        }
        let text = disk.text(&file).map_err(|_| Unclear)?;
        let parsed = tried("parse", || Parsed::of(&file, text.as_str()));
        let tree = Tree::new(parsed.map_err(|_| Unclear)?);
        match tree.root().has_mistake() {
            true => Err(Unclear),
            false => Ok(Some(Self { tree })),
        }
    }

    /// The object that the file exports: `export default {…}`, or that in `export default defineConfig({…})` when this
    /// function comes from the package of the tool.
    pub fn exported(&self, package: &str) -> Result<Object<'_>, Unclear> {
        let statements = self.tree.root().children();
        let is_export = |one: &Node| one.kind() == Kind::EXPORT_ASSIGNMENT;
        let mut exports = statements.filter(is_export);
        let export = exports.next().filter(|one| !one.is_export_equals());
        self.object(export.ok_or(Unclear)?.child(Part::Expression), package)
    }

    /// What a function of a package gets in this file: the object in `sveltekit({…})`. It has to be called once.
    pub fn given_to(&self, function: &str, package: &str) -> Result<Object<'_>, Unclear> {
        let (imports, others): (Vec<_>, Vec<_>) = self
            .words(function)
            .partition(|word| self.is_imported(*word, package));
        let [call] = others[..] else {
            return Err(Unclear);
        };
        let is_called = call.parent().kind() == Kind::CALL_EXPRESSION
            && call.parent().child(Part::Expression) == call;
        if imports.len() != 1 || !is_called {
            return Err(Unclear);
        }
        let given = call.parent().child(Part::Arguments).children();
        match given.collect::<Vec<_>>()[..] {
            [] => Ok(self.nothing()),
            [one] => self.object(one, package),
            _ => Err(Unclear),
        }
    }

    /// The object that somebody has written here, or behind the name that stands here.
    fn object<'t>(&'t self, value: Node<'t>, package: &str) -> Result<Object<'t>, Unclear> {
        let about_types = [
            Kind::AS_EXPRESSION,
            Kind::PARENTHESIZED_EXPRESSION,
            Kind::SATISFIES_EXPRESSION,
        ];
        let mut node = value;
        while about_types.contains(&node.kind()) {
            node = node.child(Part::Expression);
        }
        match node.kind() {
            Kind::OBJECT_LITERAL_EXPRESSION => Ok(Object {
                settings: self,
                node,
            }),
            Kind::CALL_EXPRESSION if self.gives_back(node.child(Part::Expression), package) => {
                let given = node.child(Part::Arguments).children();
                match given.collect::<Vec<_>>()[..] {
                    [one] => self.object(one, package),
                    _ => Err(Unclear),
                }
            }
            // `const config = {…}`. Where the name stands a third time, somebody can change what is in it.
            Kind::IDENTIFIER => {
                let name = node.text();
                let others = self.words(&name).filter(|word| *word != node);
                let [declared] = others.collect::<Vec<_>>()[..] else {
                    return Err(Unclear);
                };
                let variable = declared.parent();
                let is_variable = variable.kind() == Kind::VARIABLE_DECLARATION
                    && variable.child(Part::Name) == declared;
                match is_variable {
                    true => self.object(variable.child(Part::Initializer), package),
                    false => Err(Unclear),
                }
            }
            _ => Err(Unclear),
        }
    }

    fn nothing(&self) -> Object<'_> {
        Object {
            settings: self,
            node: self.tree.root().missing(),
        }
    }

    /// Does this function give back what it gets, as `defineConfig` of a tool does? The one of Nuxt needs no import.
    fn gives_back(&self, function: Node, package: &str) -> bool {
        let name = function.text();
        let mut others = self.words(&name).filter(|word| *word != function);
        function.is_word()
            && name.starts_with("define")
            && name.ends_with("Config")
            && others.all(|word| self.is_imported(word, package))
    }

    /// Does this name stand in an import from a package, as in `import { defineConfig } from "wxt"`?
    fn is_imported(&self, word: Node, package: &str) -> bool {
        let mut above = word.above();
        let import = above.find(|above| above.kind() == Kind::IMPORT_DECLARATION);
        let from = import.map(|import| import.child(Part::ModuleSpecifier).text());
        word.parent().kind() == Kind::IMPORT_SPECIFIER
            && from.is_some_and(|from| {
                let rest = from.strip_prefix(package);
                rest.is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
            })
    }

    /// Wherever this name stands in the file.
    fn words(&self, name: &str) -> impl Iterator<Item = Node<'_>> {
        let words = self.tree.root().below();
        words.filter(move |word| word.is_word() && word.text() == name)
    }
}

impl<'t> Object<'t> {
    /// Everything in it, by its name.
    pub fn entries(self) -> Result<Vec<(Cow<'t, str>, Node<'t>)>, Unclear> {
        let entries = self.node.children().map(|one| {
            let name = one.child(Part::Name);
            let value = match one.kind() {
                Kind::PROPERTY_ASSIGNMENT => one.child(Part::Initializer),
                Kind::SHORTHAND_PROPERTY_ASSIGNMENT => name,
                // `config() {}`
                _ => one,
            };
            // `...base`, and `[name]: "./src"`
            let is_written = name.is_word() || name.is_quoted();
            is_written.then(|| (name.text(), value)).ok_or(Unclear)
        });
        entries.collect()
    }

    /// Has it something with a name like this?
    pub fn has(self, is_meant: impl Fn(&str) -> bool) -> Result<bool, Unclear> {
        let entries = self.entries()?;
        Ok(entries.iter().any(|(name, _)| is_meant(name)))
    }

    /// The text that it has under this name.
    pub fn text(self, name: &str) -> Result<Option<Cow<'t, str>>, Unclear> {
        match self.value(name)? {
            Some(value) if value.is_quoted() => Ok(Some(value.text())),
            Some(_) => Err(Unclear),
            None => Ok(None),
        }
    }

    /// The object that it has under this name.
    pub fn inner(self, name: &str) -> Result<Self, Unclear> {
        match self.value(name)? {
            Some(value) => self.settings.object(value, ""),
            None => Ok(self.settings.nothing()),
        }
    }

    fn value(self, name: &str) -> Result<Option<Node<'t>>, Unclear> {
        // The last one counts.
        let entries = self.entries()?.into_iter().rev();
        let mut named = entries.filter(|(own, _)| own == name);
        Ok(named.next().map(|(_, value)| value))
    }
}

#[cfg(test)]
mod tests {
    use oma_code_core::testing::Project;

    use super::*;

    /// What `shop.config.ts` says with this text: the names in it, or why nobody knows them.
    fn said<T>(text: &str, look: impl Fn(&Settings) -> Result<T, Unclear>) -> Result<T, Unclear> {
        let project = Project::new(&[("shop.config.ts", text)]);
        let context = project.context();
        let disk = Disk::new(&context);
        look(&Settings::find(&disk, disk.root(), &["shop.config"])?.unwrap())
    }

    fn names(object: Object) -> Result<String, Unclear> {
        let entries = object.entries()?;
        let names: Vec<_> = entries.iter().map(|(name, _)| &**name).collect();
        Ok(names.join(" "))
    }

    #[test]
    fn what_a_file_exports() {
        let exported = |text: &str| said(text, |settings| names(settings.exported("shop")?));
        for text in [
            "export default { a: 1, 'b': two, c, d() {} };",
            "export default ({ a: 1, b: 2, c: 3, d: 4 } as Config);",
            "export default { a, b, c, d } satisfies Config;",
            "export default defineShopConfig({ a, b, c, d });",
            "import { defineConfig } from 'shop'; export default defineConfig({ a, b, c, d });",
            "import { defineConfig } from 'shop/config'; export default defineConfig({ a, b, c, d });",
            "const config: Config = { a, b, c, d };\nexport default config;",
            "/** @type {import('shop').Config} */\nconst own = { a, b, c, d }; export default own;",
            "const own = { a, b, c, d }; export default defineConfig(own);",
        ] {
            assert_eq!(exported(text), Ok("a b c d".to_owned()), "{text}");
        }
        for text in [
            "",
            "export const config = {};",
            "module.exports = {};",
            "export = {};",
            "export { default } from './base';",
            "import base from './base'; export default base;",
            "export default { ...base, a: 1 };",
            "export default { [name]: 1 };",
            "export default merge({ a: 1 });",
            "export default merge(defineConfig({ a: 1 }));",
            "export default defineConfig({ a: 1 }, other);",
            "export default defineConfig(() => ({ a: 1 }));",
            "export default shop.defineConfig({ a: 1 });",
            "import { defineConfig } from './shop'; export default defineConfig({ a: 1 });",
            "const defineConfig = (own) => ({ ...own, b: 2 }); export default defineConfig({ a: 1 });",
            "let own = { a: 1 }; own.b = 2; export default own;",
            "let own = { a: 1 }; own = {}; export default own;",
            "const { own } = shop; export default own;",
            // Nobody can read all of it.
            "export default { a: 1, b: };",
        ] {
            assert_eq!(exported(text), Err(Unclear), "{text}");
        }
    }

    #[test]
    fn what_a_function_gets() {
        let import = "import { shop } from 'kit/shop'; import { defineConfig } from 'vite';";
        let given = |text: &str| {
            let text = format!("{import}\n{text}");
            said(&text, |settings| names(settings.given_to("shop", "kit")?))
        };
        for (text, expected) in [
            ("export default { plugins: [shop()] };", ""),
            ("export default { plugins: [shop({ a, b: 1 })] };", "a b"),
            (
                "export default defineConfig(async ({ mode }) => ({ plugins: [await shop({ a })] }));",
                "a",
            ),
            (
                "const own = { a }; export default { plugins: [shop(own)] };",
                "a",
            ),
        ] {
            assert_eq!(given(text), Ok(expected.to_owned()), "{text}");
        }
        for text in [
            "export default { plugins };",
            "export default { plugins: [shop(own)] };",
            "export default { plugins: [shop({ ...own })] };",
            "export default { plugins: [mode ? shop() : shop({ a })] };",
            "export default { plugins: with(shop) };",
            "export default { plugins: [shop({ a }, { b })] };",
        ] {
            assert_eq!(given(text), Err(Unclear), "{text}");
        }
        let other = "import { shop } from './shop'; export default { plugins: [shop({ a })] };";
        let given = said(other, |settings| names(settings.given_to("shop", "kit")?));
        assert_eq!(given, Err(Unclear));
    }

    #[test]
    fn what_stands_in_an_object() {
        let own = "const inside = { c: 'src' };
            export default { a: { b: inside, 'd/e': `x`, f: `${x}` }, g, h: 'y', h: 'z' };";
        type Look = fn(Object) -> Result<String, Unclear>;
        let look = |look: Look| said(own, |settings| look(settings.exported("shop")?));
        let all: [(Look, Result<&str, Unclear>); 9] = [
            (|own| names(own.inner("a")?), Ok("b d/e f")),
            (|own| names(own.inner("a")?.inner("b")?), Ok("c")),
            // What is not there says nothing.
            (|own| names(own.inner("x")?.inner("y")?), Ok("")),
            (|own| names(own.inner("g")?), Err(Unclear)),
            (|own| written(own.inner("a")?.text("d/e")?), Ok("x")),
            (|own| written(own.inner("a")?.text("f")?), Err(Unclear)),
            (|own| written(own.text("g")?), Err(Unclear)),
            (|own| written(own.text("h")?), Ok("z")),
            (|own| written(own.text("i")?), Ok("nothing")),
        ];
        for (number, (one, expected)) in all.into_iter().enumerate() {
            assert_eq!(look(one), expected.map(str::to_owned), "{number}");
        }
    }

    fn written(text: Option<Cow<str>>) -> Result<String, Unclear> {
        Ok(text.map_or("nothing".to_owned(), Cow::into_owned))
    }

    #[test]
    fn which_file_it_is() {
        let find = |files: &[&str]| {
            let text = |path: &str| match path.ends_with("yaml") {
                true => "a: 1",
                false => "export default { a }",
            };
            let files: Vec<_> = files.iter().map(|path| (*path, text(path))).collect();
            let project = Project::new(&files);
            let context = project.context();
            let disk = Disk::new(&context);
            let names = ["shop.config", ".config/shop"];
            let settings = Settings::find(&disk, disk.root(), &names)?;
            settings.map(|settings| names_of(&settings)).transpose()
        };
        fn names_of(settings: &Settings) -> Result<String, Unclear> {
            names(settings.exported("shop")?)
        }
        assert_eq!(find(&["shop.ts"]), Ok(None));
        assert_eq!(find(&["shop.config.mjs"]), Ok(Some("a".to_owned())));
        assert_eq!(find(&[".config/shop.ts"]), Ok(Some("a".to_owned())));
        assert_eq!(find(&["shop.config.js", "shop.config.ts"]), Err(Unclear));
        assert_eq!(find(&["shop.config.js", ".config/shop.js"]), Err(Unclear));
        // Nothing here reads the settings in there.
        assert_eq!(find(&["shop.config.yaml"]), Err(Unclear));
    }
}
