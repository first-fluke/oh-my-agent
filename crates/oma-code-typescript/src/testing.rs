//! For the tests of this crate, which run with the pinned compiler.

use oma_code_core::testing::Project;
use serde_json::{Value, json};

use crate::api::{Api, Request};
use crate::tree::Tree;

/// The syntax tree of a file with this name and text.
pub fn tree(name: &str, text: &str) -> Tree {
    let config = r#"{"compilerOptions": {"allowJs": true, "noLib": true, "types": []}}"#;
    let project = Project::new(&[("tsconfig.json", config), (name, text)]);
    let context = project.context();
    let mut api = Api::start(&context, 25).unwrap();
    let full =
        |path: &str| format!("{}/{path}", context.root().path().display()).replace('\\', "/");
    let open = json!({ "openProjects": [full("tsconfig.json")] });
    let on_disk = |_: &str| None::<&str>;
    let opened = Request::<Value>::new("updateSnapshot", &open);
    let opened = api.ask(&opened, on_disk).unwrap();
    let asked = json!({
        "snapshot": opened["snapshot"],
        "project": opened["projects"][0]["id"],
        "file": full(name),
    });
    let request = Request::with("getSourceFile", &asked, |bytes| {
        Tree::read(bytes).ok_or("this is no tree".to_owned())
    });
    api.ask(&request, on_disk).unwrap()
}
