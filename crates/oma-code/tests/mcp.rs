//! `oma-code mcp` as a coding agent starts it.

use std::fs;
use std::io::{BufRead, BufReader, Lines, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use oma_code_core::spawn;
use oma_code_core::testing::Project;
use serde_json::{Value, json};

const PROGRAM: &str = env!("CARGO_BIN_EXE_oma-code");

struct Host {
    server: Child,
    input: Option<ChildStdin>,
    output: Lines<BufReader<ChildStdout>>,
}

impl Host {
    fn new(program: &Path, project: &Project) -> Self {
        let mut server = Command::new(program);
        server.args(["mcp", "--timeout", "30", "--project"]);
        server.arg(project.root().path());
        server.stdin(Stdio::piped()).stdout(Stdio::piped());
        let mut server = spawn(&mut server).unwrap();
        Self {
            input: server.stdin.take(),
            output: BufReader::new(server.stdout.take().unwrap()).lines(),
            server,
        }
    }

    fn ask(&mut self, method: &str, params: Value) -> Value {
        let message = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params });
        writeln!(self.input.as_mut().unwrap(), "{message}").unwrap();
        let line = self.output.next().unwrap().unwrap();
        serde_json::from_str::<Value>(&line).unwrap()["result"].take()
    }

    fn call(&mut self, tool: &str, arguments: Value) -> String {
        let result = self.ask(
            "tools/call",
            json!({ "name": tool, "arguments": arguments }),
        );
        result["content"][0]["text"].as_str().unwrap().to_owned()
    }

    /// Closes the input, and gives back how the server ended.
    fn end(mut self) -> Option<i32> {
        drop(self.input.take());
        self.server.wait().unwrap().code()
    }
}

#[test]
fn a_session() {
    let project = Project::new(&[("a.ts", "const größe = 1;\n"), ("b.md", "größe\n")]);
    let mut host = Host::new(Path::new(PROGRAM), &project);
    let begun = host.ask("initialize", json!({ "protocolVersion": "2025-11-25" }));
    assert_eq!(begun["serverInfo"]["version"], env!("CARGO_PKG_VERSION"));
    let tools = host.ask("tools/list", json!({}));
    assert_eq!(tools["tools"][0]["name"], "code_search");

    let found = host.call("code_search", json!({ "pattern": "größe" }));
    let expected = "Complete: 2 matching lines in 2 files.

a.ts
1:7: const größe = 1;

b.md
1:1: größe
";
    assert_eq!(found, expected);
    // Each question sees the disk as it is now.
    project.write("b.md", "nothing\n");
    let files = host.call("code_files", json!({ "globs": "*.md" }));
    assert_eq!(files, "Complete: 1 file.\n\nb.md\n");
    let found = host.call(
        "code_search",
        json!({ "pattern": "größe", "paths": ["b.md"] }),
    );
    assert!(found.starts_with("Complete: no matching lines."), "{found}");
    let status = host.call("code_status", json!({}));
    let folder = project.root().path().display();
    assert!(
        status.contains(&format!("\nproject: {folder}\n")),
        "{status}"
    );
    assert_eq!(host.end(), Some(0));
}

/// Node leaves such streams behind when it becomes this program.
#[cfg(unix)]
#[test]
fn streams_that_do_not_wait() {
    use std::os::{fd::OwnedFd, unix::net::UnixStream};

    let stream = || {
        let (ours, theirs) = UnixStream::pair().unwrap();
        theirs.set_nonblocking(true).unwrap();
        (OwnedFd::from(ours), OwnedFd::from(theirs))
    };
    let project = Project::new(&[("a.md", "")]);
    let (input, its_input) = stream();
    let (output, its_output) = stream();
    let mut server = Command::new(PROGRAM);
    server.args(["mcp", "--project"]);
    server.arg(project.root().path());
    server.stdin(its_input).stdout(its_output);
    let mut host = Host {
        server: spawn(&mut server).unwrap(),
        input: Some(input.into()),
        output: BufReader::new(ChildStdout::from(output)).lines(),
    };
    drop(server);
    // While it looks for the first answer it waits for the next question.
    for _ in 0..2 {
        let files = host.call("code_files", json!({}));
        assert_eq!(files, "Complete: 1 file.\n\na.md\n");
    }
    assert_eq!(host.end(), Some(0));
}

/// While a session runs an update can take the program away, or put another one in its place.
#[test]
fn an_update_during_a_session() {
    let project = Project::new(&[("tools/note", "")]);
    let program = project
        .root()
        .path()
        .join("tools")
        .join(format!("oma-code{}", std::env::consts::EXE_SUFFIX));
    fs::copy(PROGRAM, &program).unwrap();
    let mut host = Host::new(&program, &project);
    let ask = json!({ "globs": ["note"] });
    assert_eq!(
        host.call("code_files", ask.clone()),
        "Complete: 1 file.\n\ntools/note\n"
    );
    // A program that runs can be renamed on every system, and not removed on Windows.
    let aside = program.with_extension("old");
    fs::rename(&program, &aside).unwrap();
    let gone = host.call("code_files", ask.clone());
    assert!(gone.starts_with("No answer (notInstalled): "), "{gone}");
    assert!(gone.ends_with("restart the session.\n"), "{gone}");
    fs::copy(&aside, &program).unwrap();
    assert!(host.call("code_files", ask).starts_with("Complete: 1 file"));
    assert_eq!(host.end(), Some(0));
}

/// What the server gets from the process of a question.
fn called(arguments: &[&str], input: &str) -> Value {
    let mut call = Command::new(PROGRAM);
    call.arg("call").args(arguments);
    call.stdin(Stdio::piped()).stdout(Stdio::piped());
    let mut call = spawn(&mut call).unwrap();
    // It stays open until the answer is here.
    let mut open = call.stdin.take().unwrap();
    open.write_all(input.as_bytes()).unwrap();
    let mut line = String::new();
    BufReader::new(call.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    assert!(call.wait().unwrap().success());
    serde_json::from_str(&line).unwrap()
}

#[test]
fn a_question_from_a_server() {
    let search = "{\"operation\":\"search\",\"pattern\":\"a\"}\n";
    let project = Project::new(&[("a.md", "a")]);
    let folder = project.root().path().to_str().unwrap();
    let now = env!("CARGO_PKG_VERSION");
    let found = called(&[now, "--project", folder], search);
    assert_eq!(found["refused"], false, "{found}");

    let text = |said: &Value| {
        assert_eq!(said["refused"], true, "{said}");
        said["text"].as_str().unwrap().to_owned()
    };
    // Another version is there now.
    let other = text(&called(&["99.0.0", "--project", folder], search));
    assert!(other.contains("the session began with 99.0.0"), "{other}");
    assert!(other.ends_with("restart the session.\n"), "{other}");
    // All of its time was over before it began.
    let options = [
        now,
        "--project",
        folder,
        "--timeout",
        "5",
        "--waited",
        "6000",
    ];
    let late = text(&called(&options, search));
    assert_eq!(late, "No answer (timeLimit): it takes longer than 5 s\n");
}
