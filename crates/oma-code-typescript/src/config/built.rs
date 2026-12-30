//! What a build makes, and of what.
//!
//! Tests often import what others get of a package, `../dist/index.js`. In a new worktree nothing is built, and where it
//! is, the file has declarations of its own. But a build makes it of a source, and the config that says where it writes
//! says where it reads, too. So the import leads there. The compiler goes to the source by itself, whether the other file
//! is there or not, when its project refers to one that has the source and builds it.

use std::collections::BTreeMap;
use std::iter;
use std::rc::Rc;

use oma_code_core::ProjectPath;
use serde_json::Value;

use super::Configs;
use crate::disk::{OUTPUTS, bare, folder, is_below, is_installed, join, name, upward};

/// What the folder with the sources is called beside the one into which a build writes, when no config says it. Without a
/// name the sources lie in the package itself.
const SOURCES: [&str; 4] = ["src", "source", "lib", ""];

/// A file that a build makes of a source with the same name.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Built {
    pub source: ProjectPath,
    /// The config that says how the compiler reads the source.
    pub config: Rc<str>,
    /// The folder with the sources, and the one with all that a build makes of them: absolute paths.
    pub from: String,
    pub to: String,
}

impl Configs<'_> {
    /// Of what a build makes the file that an import with this absolute path means. Nothing when somebody has written that
    /// file, when no source has its name, and when several have it: then nobody knows which one it is.
    pub fn behind(&self, path: &str) -> Option<Rc<Built>> {
        if let Some(known) = self.built.borrow().get(path) {
            return known.clone();
        }
        // The folder of a package stands for what its `package.json` names.
        let about = self.disk.is_folder(path).then(|| self.own.about(path));
        let entries = about.iter().flat_map(|about| &about.entries);
        let entries = entries.map(|entry| join(path, entry));
        let mut paths = iter::once(path.to_owned()).chain(entries);
        let built = paths.find_map(|path| self.made_of(&path)).map(Rc::new);
        let mut all = self.built.borrow_mut();
        all.insert(path.to_owned(), built.clone());
        built
    }

    fn made_of(&self, path: &str) -> Option<Built> {
        let inside = self.disk.inside(path)?;
        if is_installed(inside.as_str()) || self.own.is_written(path) {
            return None;
        }
        let outputs = self.outputs().iter();
        let around = |(to, _): &&(String, _)| path == to || is_below(path, to);
        let around: Vec<_> = outputs.filter(around).collect();
        let mut found = BTreeMap::new();
        let mut add = |built: Option<Built>| {
            found.extend(built.map(|built| (built.source.clone(), built)));
        };
        let is_said = around.iter().any(|(_, from)| from.is_some());
        for (to, from) in &around {
            add(from
                .as_ref()
                .and_then(|from| self.with_source(path, to, from, &ALL)));
        }
        if !is_said {
            // The source has the same name, and it lies where people keep them.
            let is_output = |at: &str| {
                OUTPUTS.contains(&name(at)) || around.iter().any(|(to, _)| to.as_str() == at)
            };
            let root = self.disk.root();
            let outputs = upward(path).take_while(|at| is_below(at, root));
            for output in outputs.filter(|at| is_output(at)) {
                let sources = SOURCES.map(|from| join(folder(output).unwrap_or(root), from));
                let folders = upward(path).take_while(|at| *at == output || is_below(at, output));
                for to in folders.filter(|to| *to != path || bare(path) == path) {
                    for from in sources.iter().filter(|from| *from != to) {
                        add(self.with_source(path, to, from, &TYPED));
                    }
                }
            }
        }
        let mut found = found.into_values();
        found.next().filter(|_| found.next().is_none())
    }

    /// The folders into which builds write, each with the one with the sources, where a config says that. One that writes
    /// nothing says it for another reason.
    fn outputs(&self) -> &[(String, Option<String>)] {
        self.outputs.get_or_init(|| {
            let mut outputs = Vec::new();
            for config in self.all().map(|config| self.read(config)) {
                let option = |name| config.options().get(name);
                let writes = option("noEmit") != Some(&Value::Bool(true));
                let from = option("rootDir").filter(|_| writes).and_then(Value::as_str);
                let to = config.outputs();
                outputs.extend(to.map(|to| (to.to_owned(), from.map(str::to_owned))));
            }
            outputs
        })
    }

    /// The source in one folder of which a build makes a file in the other one.
    fn with_source(&self, path: &str, to: &str, from: &str, kinds: &[&str]) -> Option<Built> {
        let rest = path.strip_prefix(to)?.trim_start_matches('/');
        let stem = bare(rest);
        if !self.disk.can_have(&join(from, stem)) {
            return None;
        }
        // `cart.mjs` is made of `cart.mts`.
        let kind = match rest[stem.len()..].trim_start_matches(".d").as_bytes() {
            [b'.', b'm', ..] => "m",
            [b'.', b'c', ..] => "c",
            _ => "",
        };
        let endings = kinds.iter().filter(|ending| match kind {
            "" => !ending.starts_with(['m', 'c']),
            kind => ending.starts_with(kind),
        });
        let itself = (!stem.is_empty()).then(|| stem.to_owned());
        let index = (stem == rest).then(|| join(stem, "index"));
        let mut files = itself.into_iter().chain(index).flat_map(|stem| {
            let endings = endings.clone();
            endings.map(move |ending| join(from, &format!("{stem}.{ending}")))
        });
        let file = files.find(|file| self.disk.is_file(file))?;
        let source = self.disk.inside(&file)?;
        Some(Built {
            config: self.of(&source)?,
            source,
            from: from.to_owned(),
            to: to.to_owned(),
        })
    }
}

/// The endings of sources with types, and of all.
const TYPED: [&str; 4] = ["ts", "tsx", "mts", "cts"];
const ALL: [&str; 8] = ["ts", "tsx", "js", "jsx", "mts", "mjs", "cts", "cjs"];

#[cfg(test)]
mod tests {
    use oma_code_core::testing::Project;

    use super::*;
    use crate::disk::Disk;
    use crate::own::Own;

    #[test]
    fn of_what_a_build_makes_a_file() {
        let project = Project::new(&[
            (".gitignore", "/old/dist\n"),
            // This config says where the compiler reads and writes.
            (
                "said/tsconfig.json",
                r#"{"compilerOptions": {"rootDir": "code", "outDir": "js", "declarationDir": "types"}}"#,
            ),
            ("said/code/cart.ts", ""),
            ("said/code/part/index.tsx", ""),
            ("said/code/one.mts", ""),
            ("said/code/plain.js", ""),
            // This one writes nothing, so somebody else makes `dist`.
            (
                "guessed/tsconfig.json",
                r#"{"compilerOptions": {"rootDir": "test", "outDir": "dist", "noEmit": true}}"#,
            ),
            ("guessed/src/index.ts", ""),
            ("guessed/src/cart.ts", ""),
            ("guessed/src/two.ts", ""),
            ("guessed/two.ts", ""),
            ("guessed/src/plain.js", ""),
            ("guessed/test/shop.ts", ""),
            ("old/tsconfig.json", "{}"),
            ("old/src/cart.ts", ""),
            ("old/dist/cart.js", ""),
            ("kept/tsconfig.json", "{}"),
            ("kept/src/cart.ts", ""),
            ("kept/dist/cart.js", ""),
            ("said/package.json", r#"{"types": "types/part/index.d.ts"}"#),
            (
                "guessed/package.json",
                r#"{"types": "gone.d.ts", "main": "./dist/esm", "exports": "./dist/cart.js"}"#,
            ),
            ("kept/package.json", r#"{"main": "dist/cart.js"}"#),
            ("node_modules/pack/src/cart.ts", ""),
        ]);
        let context = project.context();
        let disk = Disk::new(&context);
        let own = Own::new(&disk);
        let configs = Configs::new(&disk, &own, true);
        for (path, source) in [
            ("said/js/cart.js", Some("said/code/cart.ts")),
            ("said/js/cart", Some("said/code/cart.ts")),
            ("said/types/cart.d.ts", Some("said/code/cart.ts")),
            ("said/js/part", Some("said/code/part/index.tsx")),
            ("said/js/part/index.js", Some("said/code/part/index.tsx")),
            ("said/js/one.mjs", Some("said/code/one.mts")),
            ("said/js/one.js", None),
            ("said/js/cart.mjs", None),
            ("said/js/plain.js", Some("said/code/plain.js")),
            ("said/js/gone.js", None),
            ("said/dist/cart.js", None),
            ("guessed/dist", Some("guessed/src/index.ts")),
            ("guessed/dist/cart.js", Some("guessed/src/cart.ts")),
            ("guessed/dist/esm/cart.js", Some("guessed/src/cart.ts")),
            // Two sources have this name.
            ("guessed/dist/two.js", None),
            // Nobody says that the build takes scripts.
            ("guessed/dist/plain.js", None),
            ("guessed/dist/shop.js", None),
            ("guessed/cart.js", None),
            // What an import of the package's folder means.
            ("said", Some("said/code/part/index.tsx")),
            ("guessed", Some("guessed/src/index.ts")),
            ("kept", None),
            ("old", None),
            ("old/dist/cart.js", Some("old/src/cart.ts")),
            // Git has this one, so somebody has written it.
            ("kept/dist/cart.js", None),
            ("node_modules/pack/dist/cart.js", None),
        ] {
            let built = configs.behind(&join(disk.root(), path));
            let found = built.as_ref().map(|built| built.source.as_str());
            assert_eq!(found, source, "{path}");
        }
    }
}
