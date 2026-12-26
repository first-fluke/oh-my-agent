//! The program as others start it.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

use oma_code_core::testing::Project;
use serde_json::{Value, json};

fn run(arguments: &[&str], input: &[u8]) -> Output {
    let mut program = Command::new(env!("CARGO_BIN_EXE_oma-code"));
    program.args(arguments);
    program
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = program.spawn().unwrap();
    // The program reads all of it before it writes.
    child.stdin.take().unwrap().write_all(input).unwrap();
    child.wait_with_output().unwrap()
}

fn ask(project: &Project, input: &[u8]) -> Value {
    let folder = project.root().path().to_str().unwrap();
    let output = run(&["ask", "--project", folder], input);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(text.find('\n'), Some(text.len() - 1));
    serde_json::from_str(&text).unwrap()
}

#[test]
fn a_reply_for_every_question() {
    let project = Project::new(&[("a.ts", "const größe = 1;\n"), ("b.md", "größe")]);
    let found = ask(
        &project,
        r#"{"operation": "search", "pattern": "größe"}"#.as_bytes(),
    );
    let first = json!({"path": "a.ts", "line": 1, "column": 7, "text": "const größe = 1;"});
    let second = json!({"path": "b.md", "line": 1, "column": 1, "text": "größe"});
    assert_eq!(
        found,
        json!({"status": "complete", "result": [first, second]})
    );

    let wrong = ask(&project, br#"{"operation": "search", "patern": "a"}"#);
    assert_eq!(
        (&wrong["status"], &wrong["reason"]),
        (&json!("refused"), &json!("invalidQuestion"))
    );
    let nothing = ask(&project, b"");
    assert_eq!(nothing["reason"], "invalidQuestion");
}

/// For this one the program starts itself a second time.
#[test]
fn a_question_about_python() {
    let project = Project::new(&[("cart.py", "total: int = 'one'\n")]);
    let found = ask(
        &project,
        br#"{"operation": "diagnostics", "paths": ["cart.py"]}"#,
    );
    let errors = found["result"].as_array().unwrap();
    let codes: Vec<_> = errors.iter().map(|error| &error["code"]).collect();
    assert_eq!(codes, ["invalid-assignment"], "{found}");
}

#[test]
fn a_question_in_the_arguments() {
    let files = [("src/a.ts", "const größe = 1;\n"), ("b.md", "größe\n")];
    let project = Project::new(&files);
    project.write(".git/HEAD", "");
    let run = |folder: &str, arguments: &[&str]| {
        let mut program = Command::new(env!("CARGO_BIN_EXE_oma-code"));
        program.current_dir(project.root().path().join(folder));
        let output = program.args(arguments).output().unwrap();
        let text = String::from_utf8(output.stdout).unwrap();
        (output.status.code().unwrap(), text)
    };
    let both = "Complete: 2 matching lines in 2 files.\n\nb.md\n1:1: größe\n\nsrc/a.ts\n1:7: const größe = 1;\n";
    assert_eq!(run("src", &["search", "größe"]), (0, both.to_owned()));
    let here = "Complete: 1 matching line in 1 file.\n\nsrc/a.ts\n1:7: const größe = 1;\n";
    assert_eq!(run("src", &["search", "größe", "."]), (0, here.to_owned()));

    let (code, text) = run(".", &["files", "--limit", "1"]);
    assert!(text.starts_with("INCOMPLETE: 1 file, and 1 more that `limit` left out."));
    assert_eq!(code, 0);
    let (code, text) = run(".", &["files", "--limit", "1", "--json"]);
    let reply: Value = serde_json::from_str(&text).unwrap();
    assert_eq!((code, &reply["status"]), (0, &json!("incomplete")));

    let (code, text) = run("src", &["search", "größe", "b.md"]);
    let missing = Path::new("src").join("b.md");
    assert!(
        text.starts_with("No answer (noSuchFile): there is no "),
        "{text}"
    );
    assert!(text.contains(missing.to_str().unwrap()), "{text}");
    assert_eq!(code, 2);
}

#[test]
fn a_question_has_a_largest_size() {
    let project = Project::new(&[]);
    let earlier = "a".repeat(17 * 1024 * 1024);
    let question = json!({
        "operation": "diagnostics",
        "paths": ["a.ts"],
        "baseline": [{"path": "a.ts", "text": earlier}],
    });
    let reply = ask(&project, question.to_string().as_bytes());
    assert_eq!(reply["message"], "a question has at most 16 MB");
}

#[test]
fn its_version_and_its_help() {
    let version = run(&["--version"], b"");
    let expected = format!("oma-code {}\n", env!("CARGO_PKG_VERSION"));
    assert_eq!(String::from_utf8(version.stdout).unwrap(), expected);
    assert!(
        run(&["--help"], b"")
            .stdout
            .starts_with(b"Answers questions")
    );
    let wrong = run(&["rename"], b"");
    assert_eq!(
        (wrong.status.code(), wrong.stdout.as_slice()),
        (Some(2), &b""[..])
    );
    assert!(
        wrong
            .stderr
            .starts_with(b"oma-code: `rename` is no command")
    );
}

#[test]
fn the_licences_of_its_libraries() {
    let licences = run(&["licenses"], b"");
    let expected = include_str!("../third-party-licenses.txt");
    assert_eq!(String::from_utf8(licences.stdout).unwrap(), expected);
}
