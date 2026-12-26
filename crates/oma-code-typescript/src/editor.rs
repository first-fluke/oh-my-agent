//! TypeScript's own language server, as an editor uses it. It opens whole projects and decides for itself, so
//! it is the judge of the answers that an editor can give, too.

use std::collections::BTreeSet;
use std::process::Command;

use oma_code_core::{
    Context, Declaration, Diagnostic, Location, Place, ProjectPath, Protocol, Server, Severity,
    SourceText, Tool, uri,
};
use serde::Deserialize;
use serde_json::{Value, json};
use tsrs_vfs::bundled;

use crate::built_in;
use crate::disk::with_slashes;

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
    start: Spot,
    end: Spot,
}

#[derive(Deserialize)]
struct Spot {
    line: u32,
    character: u32,
}

impl Spot {
    fn offset(&self, text: &SourceText) -> usize {
        text.from_lsp(self.line, self.character).unwrap()
    }
}

#[derive(Deserialize)]
struct Report {
    items: Vec<Wrong>,
}

#[derive(Deserialize)]
struct Wrong {
    range: Range,
    severity: u32,
    code: u32,
    message: String,
}

#[derive(Deserialize)]
struct Offers {
    items: Vec<Offer>,
}

#[derive(Deserialize)]
struct Offer {
    label: String,
    kind: Option<u32>,
}

/// The kind of a property in the protocol.
const FIELD: u32 = 5;

impl<'c> Editor<'c> {
    pub fn start(context: &'c Context) -> Self {
        let mut command = Command::new(context.tool(Tool::Tsrs).unwrap());
        let root = context.root().path();
        command.args(["--lsp", "--stdio"]).current_dir(root);
        let mut server = Server::start(context, command, 300, Protocol::LanguageServer).unwrap();
        let hello = json!({
            "processId": null,
            "rootUri": uri::from_path(root),
            "capabilities": { "textDocument": { "definition": { "linkSupport": false } } },
            "initializationOptions": {
                "disablePushDiagnostics": true,
                "userPreferences": {
                    // It would load packages from the network.
                    "disableAutomaticTypeAcquisition": true,
                    // What is an error for the project is only a warning for an editor, like an unused name.
                    "reportStyleChecksAsWarnings": false,
                },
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
        self.show(path, text.as_str());
    }

    /// Opens a file with this text, whatever the disk has.
    pub fn show(&mut self, path: &ProjectPath, text: &str) {
        let language = match path.extension() {
            Some("tsx") => "typescriptreact",
            Some("jsx") => "javascriptreact",
            Some("js" | "mjs" | "cjs") => "javascript",
            Some("json") => "json",
            _ => "typescript",
        };
        let document = json!({
            "uri": self.uri(path), "languageId": language, "version": 1, "text": text,
        });
        let about = json!({ "textDocument": document });
        self.server.tell("textDocument/didOpen", about).unwrap();
    }

    pub fn close(&mut self, path: &ProjectPath) {
        let about = json!({ "textDocument": { "uri": self.uri(path) } });
        self.server.tell("textDocument/didClose", about).unwrap();
    }

    /// What is wrong in a file that is open with this text.
    pub fn diagnostics(&mut self, path: &ProjectPath, text: &SourceText) -> Vec<Diagnostic> {
        let about = json!({ "textDocument": { "uri": self.uri(path) } });
        let asked = self.server.ask("textDocument/diagnostic", about).unwrap();
        let report: Report = self.server.answer(asked).unwrap().unwrap();
        // On Windows it writes the drive as `c:`.
        let root = with_slashes(self.context.root().path());
        let theirs = root[..1].to_lowercase() + &root[1..];
        let found = report.items.into_iter().map(|one| Diagnostic {
            path: path.clone(),
            span: text.span(one.range.start.offset(text), one.range.end.offset(text)),
            severity: match one.severity {
                1 => Severity::Error,
                2 => Severity::Warning,
                3 => Severity::Info,
                _ => Severity::Hint,
            },
            code: Some(one.code.to_string()),
            message: one.message.replace(&theirs, &root),
            doubt: None,
        });
        found.collect()
    }

    fn at(&self, Place { path, at }: &Place) -> Value {
        let text = self.context.read(path).unwrap();
        let (line, character) = text.to_lsp(text.offset(*at).unwrap());
        json!({
            "textDocument": { "uri": self.uri(path) },
            "position": { "line": line, "character": character },
        })
    }

    /// Has the type that is expected or used at this place such a name? The file has to be open.
    pub fn offers(&mut self, place: &Place, name: &str) -> bool {
        let asked = self
            .server
            .ask("textDocument/completion", self.at(place))
            .unwrap();
        let found: Option<Offers> = self.server.answer(asked).unwrap().unwrap();
        let mut items = found.map_or(Vec::new(), |found| found.items).into_iter();
        items.any(|one| one.kind == Some(FIELD) && one.label.trim_end_matches('?') == name)
    }

    /// Where each of these names is declared. The files have to be open.
    pub fn definition(&mut self, places: &[Place]) -> Vec<BTreeSet<Declaration>> {
        self.places("textDocument/definition", places)
    }

    /// Where each of these names is used and declared. The files have to be open.
    pub fn references(&mut self, places: &[Place]) -> Vec<BTreeSet<Declaration>> {
        self.places("textDocument/references", places)
    }

    fn places(&mut self, method: &str, places: &[Place]) -> Vec<BTreeSet<Declaration>> {
        let mut asked = Vec::new();
        for place in places {
            let mut about = self.at(place);
            // Only a question about uses looks at this.
            about["context"] = json!({ "includeDeclaration": true });
            asked.push(self.server.ask(method, about).unwrap());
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
    let at = text.position(found.range.start.offset(&text));
    let path = match full.strip_prefix(context.root().path()) {
        Ok(inside) if !inside.iter().any(|name| name == "node_modules") => {
            let inside = inside.to_string_lossy().replace('\\', "/");
            Location::Project(ProjectPath::new(&inside).unwrap())
        }
        // This compiler has the files of the library beside it, and ours has them in it.
        _ if full.parent().is_some_and(|home| home.ends_with("tsrs")) => {
            let name = full.file_name().unwrap_or_default().to_string_lossy();
            Location::Outside(format!("{}/{name}", bundled::lib_path()).into())
        }
        _ => Location::Outside(full),
    };
    let mut found = Declaration { path, at };
    built_in::show(context, &mut found).unwrap();
    Some(found)
}
