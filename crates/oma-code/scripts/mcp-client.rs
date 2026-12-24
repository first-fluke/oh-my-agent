//! Talks to `oma-code mcp` with the official client library for Rust, which Codex uses. The workflow makes a
//! package of it, so that this library and what it needs stay out of the workspace.

use rmcp::ServiceExt;
use rmcp::model::CallToolRequestParams;
use rmcp::transport::{ConfigureCommandExt, TokioChildProcess};
use serde_json::{Value, json};
use tokio::process::Command;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let arguments: Vec<_> = std::env::args().collect();
    let server = Command::new(&arguments[1]).configure(|command| {
        command.args(["mcp", "--project", &arguments[2]]);
    });
    let client = ().serve(TokioChildProcess::new(server)?).await?;
    assert_eq!(client.list_tools(None).await?.tools.len(), 8);
    let search = async |fields: Value| {
        let fields = fields.as_object().unwrap().clone();
        let question = CallToolRequestParams::new("code_search").with_arguments(fields);
        let answer = client.call_tool(question).await;
        answer.map(|answer| format!("{answer:?}"))
    };
    let found = search(json!({ "pattern": "oma-code mcp", "literal": true })).await?;
    assert!(found.contains("matching line"), "{found}");
    let wrong = search(json!({ "patern": "a" })).await?;
    assert!(wrong.contains("unknown field"), "{wrong}");
    client.cancel().await?;
    println!("Rust: fine");
    Ok(())
}
