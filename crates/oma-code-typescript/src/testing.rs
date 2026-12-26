//! For the tests of this crate, which run with the pinned compiler.

use oma_code_core::testing::Project;
use oma_code_core::{Context, Language, ProjectPath};
use serde_json::{Value, json};

use crate::api::{Api, Request, Talk};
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
    let mut api = Api::start(&context, Talk::InTurn, 25).unwrap();
    let full =
        |path: &str| format!("{}/{path}", context.root().path().display()).replace('\\', "/");
    let open = json!({ "openProjects": [full("tsconfig.json")] });
    let on_disk = |_: &str| None::<&str>;
    let opened = Request::<Value>::new("createSnapshot", &open);
    let opened = api.ask(&opened, on_disk).unwrap();
    let asked = json!({
        "snapshot": opened["snapshot"],
        "project": opened["projects"][0]["handle"],
        "file": full(name),
    });
    let request = Request::with("getSourceFile", &asked, |bytes| {
        Tree::read(bytes).ok_or("this is no tree".to_owned())
    });
    api.ask(&request, on_disk).unwrap()
}
