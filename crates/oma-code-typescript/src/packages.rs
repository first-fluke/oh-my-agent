//! Packages whose types hold for everyone, like those of a test library: one file of a project imports them,
//! and from then on all of its files know `expect`.

use oma_code_core::ProjectPath;
use serde_json::Value;

use crate::config::Configs;
use crate::disk::{Disk, join, upward};
use crate::graph::{Graph, speaks_for_everyone};
use crate::own::package;

/// The import paths, used in the project with this config, that lead to such a package.
pub fn speaking(
    disk: &Disk,
    configs: &Configs,
    graph: &Graph,
    config: Option<&str>,
) -> Vec<String> {
    let mut found = Vec::new();
    for (spec, files) in graph.foreign_paths() {
        let mut files = files.into_iter();
        let file = files.find(|file| configs.of(file).as_deref() == config);
        if file.is_some_and(|file| speaks(disk, file, spec)) {
            found.push(spec.to_owned());
        }
    }
    found
}

/// Does this import path, written in a file, lead to types that declare something for everyone?
fn speaks(disk: &Disk, file: &ProjectPath, spec: &str) -> bool {
    let name = package(spec);
    let inner = spec[name.len()..].trim_start_matches('/');
    let described = name.trim_start_matches('@').replace('/', "__");
    let folders = [name.to_owned(), format!("@types/{described}")];
    let above = disk.full(file);
    let above = upward(&above).skip(1);
    let mut folders = above.flat_map(|at| {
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
            Some(speaks_for_everyone(&path, text.as_str()))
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
        let speaks = |file: &str, spec| speaks(&disk, &ProjectPath::new(file).unwrap(), spec);
        assert!(
            speaks("a.ts", "expect") && !speaks("a.ts", "plain") && speaks("app/a.ts", "plain")
        );
        assert!(speaks("app/src/a.ts", "@scope/kit") && speaks("a.ts", "test"));
        assert!(speaks("a.ts", "test/globals") && !speaks("a.ts", "test/inner"));
        assert!(!speaks("a.ts", "nobody") && !speaks("a.ts", "test/nothing"));
    }
}
