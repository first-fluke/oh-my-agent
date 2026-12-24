//! TypeScript's own language server, as an editor uses it. It opens whole projects and decides for itself, so
//! it is the judge of the answers that an editor can give, too.

use std::collections::BTreeSet;
use std::process::Command;

use oma_code_core::{
    Context, Declaration, Location, Place, ProjectPath, Protocol, Server, SourceText, Tool, uri,
};
use serde::Deserialize;
use serde_json::{Value, json};

pub struct Editor<'c> {
    context: &'c Context,
    server: Server,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Found {
    Many(Vec<There>),
    One(There),
}

#[derive(Deserialize)]
struct There {
    uri: String,
    range: Range,
}

#[derive(Deserialize)]
struct Range {
    start: Start,
}

#[derive(Deserialize)]
struct Start {
    line: u32,
    character: u32,
}

impl<'c> Editor<'c> {
    pub fn start(context: &'c Context) -> Self {
        let mut command = Command::new(context.tool(Tool::Tsc).unwrap());
        let root = context.root().path();
        command.args(["--lsp", "--stdio"]).current_dir(root);
        let mut server = Server::start(context, command, 300, Protocol::LanguageServer).unwrap();
        let hello = json!({
            "processId": null,
            "rootUri": uri::from_path(root),
            "capabilities": { "textDocument": { "definition": { "linkSupport": false } } },
            "initializationOptions": {
                "disablePushDiagnostics": true,
                // It would load packages from the network.
                "userPreferences": { "disableAutomaticTypeAcquisition": true },
            },
        });
        let asked = server.ask("initialize", hello).unwrap();
        server.answer::<Value>(asked).unwrap().unwrap();
        server.tell("initialized", json!({})).unwrap();
        Self { context, server }
    }

    fn uri(&self, path: &ProjectPath) -> String {
        uri::from_path(&self.context.root().absolute(path))
    }

    pub fn open(&mut self, path: &ProjectPath) {
        let text = self.context.read(path).unwrap();
        let language = match path.extension() {
            Some("tsx") => "typescriptreact",
            Some("jsx") => "javascriptreact",
            Some("js" | "mjs" | "cjs") => "javascript",
            _ => "typescript",
        };
        let document = json!({
            "uri": self.uri(path), "languageId": language, "version": 1, "text": text.as_str(),
        });
        let about = json!({ "textDocument": document });
        self.server.tell("textDocument/didOpen", about).unwrap();
    }

    /// Where each of these names is declared. The files have to be open.
    pub fn definition(&mut self, places: &[Place]) -> Vec<BTreeSet<Declaration>> {
        let mut asked = Vec::new();
        for Place { path, at } in places {
            let text = self.context.read(path).unwrap();
            let (line, character) = text.to_lsp(text.offset(*at).unwrap());
            let question = json!({
                "textDocument": { "uri": self.uri(path) },
                "position": { "line": line, "character": character },
            });
            let question = self.server.ask("textDocument/definition", question);
            asked.push(question.unwrap());
        }
        let answers = asked.into_iter().map(|asked| {
            let found: Option<Found> = self.server.answer(asked).unwrap().unwrap();
            let found = match found {
                None => Vec::new(),
                Some(Found::One(found)) => vec![found],
                Some(Found::Many(found)) => found,
            };
            let found = found.into_iter();
            found.filter_map(|one| place(self.context, one)).collect()
        });
        answers.collect()
    }
}

/// Nothing for a file that does not exist: it also names the files that an import looks for.
fn place(context: &Context, found: There) -> Option<Declaration> {
    let full = uri::to_path(&found.uri).expect("a path");
    let text = SourceText::from_bytes(std::fs::read(&full).ok()?);
    let Start { line, character } = found.range.start;
    let at = text.position(text.from_lsp(line, character).unwrap());
    let path = match full.strip_prefix(context.root().path()) {
        Ok(inside) if !inside.iter().any(|name| name == "node_modules") => {
            let inside = inside.to_string_lossy().replace('\\', "/");
            Location::Project(ProjectPath::new(&inside).unwrap())
        }
        _ => Location::Outside(full),
    };
    Some(Declaration { path, at })
}
