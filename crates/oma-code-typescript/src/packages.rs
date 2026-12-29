//! Packages whose types hold for everyone, like those of a test library: one file of a project imports them,
//! and from then on all of its files know `expect`.

use std::cell::RefCell;
use std::rc::Rc;

use rustc_hash::FxHashMap as HashMap;
use serde_json::Value;

use crate::disk::{Disk, folder, join, upward};
use crate::graph::{Graph, speaks_for_everyone};
use crate::own::package;

/// The import paths, used in the project with this config, that lead to such a package.
pub fn speaking(graph: &Graph, config: Option<&str>) -> Vec<String> {
    let found = graph.speaking(config).into_iter();
    found.map(|(path, _)| path.to_owned()).collect()
}

/// Where files find their packages: in the nearest folder around them that has some. All files of such a place find the same.
#[derive(Default)]
pub struct Places(RefCell<HashMap<String, Rc<str>>>);

impl Places {
    /// The place of the files in a folder.
    pub fn of(&self, disk: &Disk, home: &str) -> Rc<str> {
        if let Some(known) = self.0.borrow().get(home) {
            return known.clone();
        }
        let mut folders = upward(home);
        let place = folders.find(|at| disk.is_folder(&join(at, "node_modules")));
        let place: Rc<str> = place.unwrap_or_default().into();
        let mut known = self.0.borrow_mut();
        known.insert(home.to_owned(), place.clone());
        place
    }
}

/// Does this import path lead to types that declare something for everyone? `place`: see [`Places`].
pub fn speaks(disk: &Disk, place: &str, spec: &str) -> bool {
    with_entry(disk, place, spec, speaks_for_everyone)
}

/// Hundreds of small re-exports are cheap. Divide only for a package whose declarations alone
/// take at least a sixteenth of the allowance as text, before the compiler builds their trees.
pub fn large(disk: &Disk, place: &str, spec: &str, memory_mb: u32) -> bool {
    with_entry(disk, place, spec, |path, text| {
        let Some(paths) = crate::graph::many_imports(text) else {
            return false;
        };
        let Some(at) = folder(path) else {
            return false;
        };
        let mut left = (u64::from(memory_mb) << 20) / 16;
        for path in paths {
            let name = join(at, &format!("{path}.d.ts"));
            if let Ok(file) = std::fs::metadata(name) {
                left = left.saturating_sub(file.len());
                if left == 0 {
                    return true;
                }
            }
        }
        false
    })
}

fn with_entry(disk: &Disk, place: &str, spec: &str, test: impl Fn(&str, &str) -> bool) -> bool {
    // Nobody has installed any packages there.
    if place.is_empty() {
        return false;
    }
    let name = package(spec);
    let inner = spec[name.len()..].trim_start_matches('/');
    let described = name.trim_start_matches('@').replace('/', "__");
    let folders = [name.to_owned(), format!("@types/{described}")];
    let mut folders = upward(place).flat_map(|at| {
        let at = join(at, "node_modules");
        folders.iter().map(move |name| join(&at, name))
    });
    let found = folders.find_map(|folder| {
        let entries = match inner {
            _ if !disk.is_folder(&folder) => return None,
            "" => entries(disk, &folder),
            inner => vec![format!("{inner}.d.ts"), format!("{inner}/index.d.ts")],
        };
        entries.iter().find_map(|entry| {
            let path = join(&folder, entry);
            let text = disk.text(&path).ok()?;
            Some(test(&path, text.as_str()))
        })
    });
    found.unwrap_or(false)
}

/// Where the `package.json` in a folder says that the types are.
fn entries(disk: &Disk, folder: &str) -> Vec<String> {
    let about = disk.text(&join(folder, "package.json"));
    let about = about
        .ok()
        .and_then(|text| serde_json::from_str(text.as_str()).ok());
    let about: Value = about.unwrap_or_default();
    let mut found: Vec<_> = ["types", "typings"]
        .iter()
        .map(|name| &about[name])
        .collect();
    let mut queue = vec![&about["exports"]];
    while let Some(entry) = queue.pop() {
        if let Some(main) = entry.get(".") {
            queue.push(main);
        } else if entry.is_object() {
            let conditions = ["node", "default", "require", "import", "types"];
            queue.extend(conditions.iter().filter_map(|name| entry.get(name)));
        } else {
            found.push(entry);
        }
    }
    let found = found.into_iter().filter_map(Value::as_str);
    let types = [".d.ts", ".d.mts", ".d.cts"];
    let found = found.filter(|path| types.iter().any(|ending| path.ends_with(ending)));
    let mut found: Vec<_> = found.map(str::to_owned).collect();
    found.push("index.d.ts".to_owned());
    found
}

#[cfg(test)]
mod tests {
    use oma_code_core::testing::Project;

    use super::*;
    use crate::config::Configs;
    use crate::graph::scan;
    use crate::own::Own;

    /// Each of them comes with a file of the project that imports it. Another project does not count.
    #[test]
    fn packages_that_a_project_imports() {
        let project = Project::new(&[
            (
                "node_modules/expect/index.d.ts",
                "declare const expect: any;",
            ),
            ("node_modules/other/index.d.ts", "declare const other: any;"),
            ("node_modules/plain/index.d.ts", "export const plain: any;"),
            ("web/tsconfig.json", "{}"),
            (
                "web/a.ts",
                "import { plain } from \"plain\"; export * from \"./b\";",
            ),
            ("web/b.ts", "import \"expect\"; import \"nobody\";"),
            ("app/tsconfig.json", "{}"),
            ("app/a.ts", "import \"other\";"),
        ]);
        let context = project.context();
        let scanned = scan(&context, None).unwrap();
        let disk = Disk::new(&context);
        let own = Own::new(&disk);
        let configs = Configs::new(&disk, &own, true);
        let graph = Graph::new(&context, &disk, &own, &configs, scanned);
        let found = |config: &str| {
            let config = join(disk.root(), config);
            let found = graph.speaking(Some(&config)).into_iter();
            let found = found.map(|(path, file)| format!("{path} in {file}"));
            found.collect::<Vec<_>>()
        };
        assert_eq!(found("web/tsconfig.json"), ["expect in web/b.ts"]);
        assert_eq!(found("app/tsconfig.json"), ["other in app/a.ts"]);
        assert!(graph.speaking(None).is_empty());
    }

    #[test]
    fn packages_that_declare_something_for_everyone() {
        let project = Project::new(&[
            (
                "node_modules/expect/index.d.ts",
                "declare const expect: any;",
            ),
            ("node_modules/plain/index.d.ts", "export const plain: any;"),
            (
                "node_modules/@types/scope__kit/package.json",
                r#"{"types": "./kit.d.ts"}"#,
            ),
            (
                "node_modules/@types/scope__kit/kit.d.ts",
                "export {}; declare global { var kit: 1 }",
            ),
            (
                "node_modules/test/package.json",
                r#"{"exports": {".": {"import": {"types": "./dist/test.d.mts"}}, "./globals": {}}}"#,
            ),
            (
                "node_modules/test/dist/test.d.mts",
                "export {}; declare module 'x' {}",
            ),
            (
                "node_modules/test/globals.d.ts",
                "declare function it(): void;",
            ),
            ("node_modules/test/inner/index.d.ts", "export {};"),
            (
                "app/node_modules/plain/index.d.ts",
                "declare const near: any;",
            ),
        ]);
        let context = project.context();
        let disk = Disk::new(&context);
        let places = Places::default();
        let speaks = |file: &str, spec| {
            let home = join(disk.root(), folder(file).unwrap_or_default());
            speaks(&disk, &places.of(&disk, &home), spec)
        };
        assert!(
            speaks("a.ts", "expect") && !speaks("a.ts", "plain") && speaks("app/a.ts", "plain")
        );
        assert!(speaks("app/src/a.ts", "@scope/kit") && speaks("a.ts", "test"));
        assert!(speaks("a.ts", "test/globals") && !speaks("a.ts", "test/inner"));
        assert!(!speaks("a.ts", "nobody") && !speaks("a.ts", "test/nothing"));
        // Nobody has installed anything around this file.
        assert!(!super::speaks(&disk, "", "expect"));
    }
}
