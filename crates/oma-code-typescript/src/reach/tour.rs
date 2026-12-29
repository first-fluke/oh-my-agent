//! With which file of the repository does a package come into a project?
//!
//! The compiler reads a file of a package as soon as it comes to an import that leads there, also by way of other
//! packages. For hardly any question it matters whose import that is. But with `declare module "*.png"` a package can say
//! the same as a file of the repository, and then the one that is read first counts.

use std::mem::{replace, take};
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use oma_code_core::{Context, ProjectPath, Refusal, parallel_while};
use rustc_hash::FxHashMap as HashMap;

use super::Finder;
use crate::config::Config;
use crate::disk::{Disk, folder};
use crate::graph::{Foreign, Graph, Part};
use crate::own::package;
use crate::ways::Ways;

/// Is a file of a package already known, so that nobody has to go there?
type Known<'k> = &'k dyn Fn(&String) -> bool;

/// Goes through the packages of a project to their ends.
pub struct Tour<'q> {
    context: &'q Context,
    disk: &'q Disk<'q>,
    ways: &'q Ways<'q>,
    finder: Finder<'q>,
    /// The files of packages to which it has come, each with its number.
    files: HashMap<String, usize>,
    /// Those of them that nobody has read yet.
    new: Vec<String>,
    /// Where import paths lead from a [place](Finder::place), first those of imports, and then those with which somebody
    /// only asks for types.
    leads: [Leads; 2],
}

/// By places and import paths.
type Leads = HashMap<Rc<str>, HashMap<String, Option<usize>>>;

impl<'q> Tour<'q> {
    pub fn new(
        context: &'q Context,
        disk: &'q Disk<'q>,
        ways: &'q Ways<'q>,
        config: Option<Rc<Config>>,
    ) -> Self {
        Self {
            context,
            disk,
            ways,
            finder: Finder::new(disk, ways, config),
            files: HashMap::default(),
            new: Vec::new(),
            leads: Default::default(),
        }
    }

    /// The files of packages to which these imports lead and that are wanted, each with the first file of the repository
    /// that leads there. `is_wanted` gets the path of each and its text, too. `is_known`: neither this file nor one to
    /// which only it leads is wanted.
    ///
    /// # Errors
    /// The question is over.
    pub fn first<'g>(
        mut self,
        graph: &Graph,
        imports: &[Foreign<'g>],
        is_known: impl Fn(&str) -> bool,
        is_wanted: impl Fn(&Part, &str, &str) -> bool + Send + Sync,
    ) -> Result<Vec<(String, &'g ProjectPath)>, Refusal> {
        let is_known = |file: &String| is_known(file);
        let starts = self.starts(imports, &is_known);
        // By the numbers of the files.
        let (mut wanted, mut next) = (Vec::new(), Vec::new());
        while !self.new.is_empty() {
            let context = self.context;
            let mut parts = self.ways.parts().borrow_mut();
            // Every project of a question can have the same packages.
            let known: &HashMap<String, Arc<Part>> = &parts;
            let read = |file: &String| {
                context.check()?;
                // Whoever needs a file that nobody can read says so.
                let text = context.read_outside(Path::new(file)).ok();
                let read = text.map(|text| {
                    let part = known.get(file).cloned();
                    let part = part.unwrap_or_else(|| Arc::new(Part::new(file, text.as_str())));
                    (is_wanted(&part, file, text.as_str()), part)
                });
                Ok::<_, Refusal>(read.unwrap_or_default())
            };
            let mut over = Ok(());
            let mut new = Vec::new();
            parallel_while(&take(&mut self.new), read, |file, part| match part {
                Ok((is_wanted, part)) => {
                    wanted.push(is_wanted);
                    next.push(self.follow(file, &part, &is_known));
                    new.push((file.clone(), part));
                }
                Err(refusal) => over = Err(refusal),
            });
            over?;
            parts.extend(new);
        }
        if !wanted.contains(&true) {
            return Ok(Vec::new());
        }
        let mut found = HashMap::default();
        let mut is_seen = vec![false; next.len()];
        for (import, start) in imports.iter().zip(starts) {
            let is_new = |start: &usize| !is_seen[*start] && graph.is_import(import);
            let mut queue = Vec::from_iter(start.filter(is_new));
            while let Some(file) = queue.pop() {
                if replace(&mut is_seen[file], true) {
                    continue;
                }
                if wanted[file] {
                    found.insert(file, import.file);
                }
                queue.extend(&next[file]);
            }
        }
        let files = self.files.into_iter();
        let mut found: Vec<_> = files
            .filter_map(|(file, number)| Some((file, *found.get(&number)?)))
            .collect();
        found.sort();
        Ok(found)
    }

    /// The files of packages to which these imports of the repository lead. Most files of a repository import the same few
    /// packages.
    fn starts(&mut self, imports: &[Foreign], is_known: Known) -> Vec<Option<usize>> {
        let (mut places, mut known) = (HashMap::default(), HashMap::default());
        let starts = imports.iter().map(|import| {
            let home = folder(import.file.as_str()).unwrap_or_default();
            let place = places.entry(home).or_insert_with(|| {
                let home = self.disk.full(&import.file.folder());
                self.finder.place(&home)
            });
            let from = (place.clone(), import.path, import.is_types);
            let start = known.entry(from);
            *start.or_insert_with(|| self.start(import, is_known))
        });
        starts.collect()
    }

    fn start(&mut self, import: &Foreign, is_known: Known) -> Option<usize> {
        let Foreign { path, is_types, .. } = *import;
        let file = self.disk.full(import.file);
        let home = folder(&file)?;
        let found = self.lead(home, path, is_types, is_known);
        if found.is_some() || package(path) == path {
            return found;
        }
        // A package can have an entry for `kit/client.js`, and none for the same without the ending.
        let endings = [".js", ".mjs", ".cjs"].iter();
        let mut paths = endings.map(|ending| format!("{path}{ending}"));
        paths.find_map(|path| self.lead(home, &path, is_types, is_known))
    }

    /// Those to which a file of a package leads.
    fn follow(&mut self, file: &str, part: &Part, is_known: Known) -> Vec<usize> {
        let home = folder(file).unwrap_or_default();
        let paths = part.leads.iter().map(|path| (path, false));
        let paths = paths.chain(part.types.iter().map(|name| (name, true)));
        let found = paths.filter_map(|(path, is_types)| self.lead(home, path, is_types, is_known));
        found.collect()
    }

    /// The file of a package that an import path means in a folder.
    fn lead(&mut self, home: &str, path: &str, is_types: bool, is_known: Known) -> Option<usize> {
        if path.starts_with(['.', '/']) {
            let file = self.finder.means(home, path);
            return self.number(file, is_known);
        }
        let place = self.finder.place(home);
        let kind = usize::from(is_types);
        if let Some(known) = self.leads[kind]
            .get(&place)
            .and_then(|leads| leads.get(path))
        {
            return *known;
        }
        let file = match is_types {
            true => self.finder.types(home, path),
            false => self.finder.means(home, path),
        };
        let number = self.number(file, is_known);
        let leads = self.leads[kind].entry(place).or_default();
        leads.insert(path.to_owned(), number);
        number
    }

    fn number(&mut self, file: Option<String>, is_known: Known) -> Option<usize> {
        let file = file.filter(|file| !self.ways.is_own(file) && !is_known(file))?;
        let next = self.files.len();
        let number = self.files.entry(file).or_insert_with_key(|file| {
            self.new.push(file.clone());
            next
        });
        Some(*number)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::config::Configs;
    use crate::graph::scan;
    use crate::names::Texts;
    use crate::own::Own;
    use crate::traps::write;

    /// The files with which packages come into the project of `src/main.ts` that describe `cart`.
    fn first(text: &str) -> Vec<String> {
        let (project, _) = write(text);
        let context = project.context();
        let disk = Disk::new(&context);
        let own = Own::new(&disk);
        let configs = Configs::new(&disk, &own, true);
        let texts = Texts::new(&context);
        let ways = Ways::new(&disk, &own, &configs, &texts);
        let scanned = scan(&context, None).unwrap();
        let graph = Graph::new(&context, &disk, &own, &configs, scanned);
        let main = ProjectPath::new("src/main.ts").unwrap();
        let config = configs.of(&main).map(|config| configs.read(&config));
        let is_wanted =
            |part: &Part, _: &str, _: &str| part.describes.iter().any(|path| path == "cart");
        let tour = Tour::new(&context, &disk, &ways, config);
        let imports = graph.foreign_in(&BTreeSet::from([main])).unwrap();
        let found = tour.first(&graph, &imports, |_| false, is_wanted);
        let found = found.unwrap().into_iter();
        let by: BTreeSet<_> = found.map(|(_, by)| by.to_string()).collect();
        by.into_iter().collect()
    }

    /// `src/main.ts` imports `src/b.ts` before `src/a.ts`, and with the second one the package comes in any case.
    #[test]
    fn who_brings_a_package() {
        let main = r#"
=== src/tsconfig.json
{ "compilerOptions": { "moduleResolution": "bundler" }, "files": ["main.ts"] }
=== src/main.ts
import "./b"; import "./a";
=== src/a.ts
import "kit/client";
"#;
        let kit = "=== node_modules/kit/client.d.ts\ndeclare module \"cart\" {}\n";
        for (files, expected) in [
            ("=== src/b.ts\nimport 'kit/client';\n", "src/b.ts"),
            (
                "=== src/b.ts\n/// <reference types='kit/client' />\n",
                "src/b.ts",
            ),
            ("=== src/b.ts\nexport {};\n", "src/a.ts"),
            // The compiler finds nothing in a text.
            ("=== src/b.ts\nf(`\nimport 'kit/client';\n`);\n", "src/a.ts"),
            // It comes in with another package.
            (
                "=== src/b.ts\nimport 'tool';\n\
                 === node_modules/tool/index.d.ts\nexport * from './inner';\n\
                 === node_modules/tool/inner.d.ts\nimport 'tool'; import 'kit/client';\n",
                "src/b.ts",
            ),
            (
                "=== src/b.ts\nimport 'tool';\n\
                 === node_modules/tool/index.d.ts\n/// <reference types='kit/client' />\nexport {};\n",
                "src/b.ts",
            ),
        ] {
            assert_eq!(first(&format!("{main}{kit}{files}")), [expected], "{files}");
        }
    }

    #[test]
    fn packages_that_are_alike() {
        let main = r#"
=== src/tsconfig.json
{ "compilerOptions": { "moduleResolution": "bundler" }, "files": ["main.ts"] }
=== src/main.ts
import "./b"; import "./deep/a";
=== src/deep/a.ts
import "kit/client.js";
=== src/b.ts
import "kit/client.js";
"#;
        let cart = "declare module \"cart\" {}\n";
        // Each file has a package of its own, and one of them describes nothing.
        for (deep, near, expected) in [
            (cart, cart, &["src/b.ts", "src/deep/a.ts"][..]),
            (cart, "export {};\n", &["src/deep/a.ts"]),
            ("export {};\n", cart, &["src/b.ts"]),
            ("export {};\n", "export {};\n", &[]),
        ] {
            let files = format!(
                "=== src/deep/node_modules/kit/client.d.ts\n{deep}\
                 === node_modules/kit/client.d.ts\n{near}"
            );
            assert_eq!(first(&format!("{main}{files}")), expected, "{files}");
        }
        // Only with its ending the path leads anywhere.
        let files = format!(
            "=== node_modules/kit/package.json\n{{\"exports\": {{\"./client.js\": {{\"types\": \"./all.d.ts\"}}}}}}\n\
             === node_modules/kit/all.d.ts\n{cart}"
        );
        assert_eq!(first(&format!("{main}{files}")), ["src/b.ts"]);
    }

    /// Nobody writes the import from which the tags come. Only the config of the project says so.
    #[test]
    fn a_package_that_comes_with_tags() {
        for (here, there, expected) in [("kit", "", &["src/b.tsx"][..]), ("", "kit", &[])] {
            let options = |from: &str| match from {
                "" => r#""jsx": "react-jsx""#.to_owned(),
                from => format!(r#""jsx": "react-jsx", "jsxImportSource": "{from}""#),
            };
            let text = format!(
                "=== src/tsconfig.json\n{{ \"compilerOptions\": {{ {} }}, \"files\": [\"main.ts\"] }}\n\
                 === other/tsconfig.json\n{{ \"compilerOptions\": {{ {} }} }}\n\
                 === other/c.tsx\nexport const c = <div />;\n\
                 === src/main.ts\nimport \"./b\";\n\
                 === src/b.tsx\nexport const b = <div />;\n\
                 === node_modules/kit/jsx-runtime.d.ts\ndeclare module \"cart\" {{}}\n",
                options(here),
                options(there),
            );
            assert_eq!(first(&text), expected, "{text}");
        }
    }
}
