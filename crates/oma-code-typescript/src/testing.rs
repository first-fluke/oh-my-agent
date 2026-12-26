//! For the tests of this crate.

use std::sync::Arc;

use oma_code_core::testing::Project;
use oma_code_core::{Context, Language, ProjectPath};
use serde::de::IgnoredAny;
use serde_json::{Value, json};

use crate::api::{Api, Request};
use crate::disk::{Disk, join};
use crate::given::Files;
use crate::parts;
use crate::tree::Tree;

/// The files of the language that somebody wrote.
pub fn sources(context: &Context) -> Vec<ProjectPath> {
    let (files, _) = parts(context.files().unwrap());
    let files = files.into_iter();
    let files = files.filter(|path| Language::of(path) == Some(Language::TypeScript));
    files.filter(|path| !context.is_ignored(path)).collect()
}

/// The syntax tree of a file with this name and text.
pub fn tree(name: &str, text: &str) -> Tree {
    let config = r#"{"compilerOptions": {"allowJs": true, "noLib": true, "types": []}}"#;
    let project = Project::new(&[("tsconfig.json", config), (name, text)]);
    let context = project.context();
    let disk = Disk::new(&context);
    let files = Arc::new(Files::new(&context, disk.folders()));
    let api = Api::start(&context, &files, 25).unwrap();
    let open = json!({ "openProjects": [join(disk.root(), "tsconfig.json")] });
    let opened = Request::<Value>::new("createSnapshot", &open);
    let opened = api.need(&opened).unwrap();
    let asked = json!({
        "snapshot": opened["snapshot"],
        "project": opened["projects"][0]["handle"],
        "file": join(disk.root(), name),
    });
    let asked = Request::<IgnoredAny>::new("getSourceFile", &asked);
    Tree::read(api.ask(&asked).unwrap().unwrap()).expect("it is a tree")
}
