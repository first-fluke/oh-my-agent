//! A real invocation, with oma-code itself standing in for Node. It rejects
//! the path to cli.js, so its diagnostic tells us that it was started.

use std::fmt::Write as _;
use std::io::Write;
use std::process::{Command, Stdio};

use oma_code_core::testing::Project;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const CODE: &str = env!("CARGO_BIN_EXE_oma-code");
const PACKAGE: &str = r#"{"name":"oh-my-agent","version":"29.16.3","omaHookProtocol":1}"#;

fn project() -> Project {
    Project::new(&[
        ("package.json", PACKAGE),
        ("bin/cli.js", ""),
        (".git/HEAD", ""),
        (
            ".agents/skills/_version.json",
            r#"{"version":"29.16.0","schemaVersion":2}"#,
        ),
    ])
}

fn hook(project: &Project, event: &str) -> Command {
    let root = project.root().path();
    let mut cmd = Command::new(CODE);
    cmd.args(["hook", CODE])
        .arg(root.join("bin/cli.js"))
        .args(["hook", "run", "--vendor", "claude", "--event", event])
        .env_remove("OMA_SKIP_VERSION_CHECK")
        .env_remove("OMA_STATE_HOME")
        .env_remove("OMA_PROFILE")
        .env("OMA_HOME", root.join("home"));
    cmd
}

fn skips(command: &mut Command, input: &[u8]) -> bool {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let _ = child.stdin.take().unwrap().write_all(input);
    let result = child.wait_with_output().unwrap();
    assert!(
        result.status.success() && result.stdout.is_empty(),
        "{result:?}"
    );
    if result.stderr.is_empty() {
        return true;
    }
    let said = String::from_utf8_lossy(&result.stderr);
    assert!(
        said.contains("cli.js") && said.contains("no command"),
        "{said}"
    );
    false
}

fn payload(project: &Project, tool: &str, input: Value) -> Value {
    json!({"cwd": project.root().path(), "session_id":"one", "tool_name":tool, "tool_input":input})
}

#[test]
fn ordinary_reads_but_no_skill_telemetry_or_guards() {
    let project = project();
    let mut post = hook(&project, "PostToolUse");
    for (tool, input, expected) in [
        ("Read", json!({"file_path":"README.md"}), true),
        ("Read", json!({"nested":["skill://foo"]}), false),
        ("Read", json!({"file_path":"x/SKILL.md"}), false),
        ("Skill", json!({"skill":"oma-docs"}), false),
        ("Edit", json!({"file_path":"cart.ts"}), false),
        ("Read", Value::Null, false),
    ] {
        let input = payload(&project, tool, input);
        assert_eq!(
            skips(&mut post, input.to_string().as_bytes()),
            expected,
            "{input}"
        );
    }
    for input in ["", "null", "[]", "{", "{}"] {
        assert!(!skips(&mut post, input.as_bytes()));
    }
}

#[test]
fn only_the_same_session_after_the_first_look() {
    let project = project();
    let mut before = hook(&project, "PreToolUse");
    let mut after = hook(&project, "PostToolUse");
    before.args(["--matcher", "Bash|Edit"]);
    let bash = |line: &str| payload(&project, "Bash", json!({"command":line})).to_string();
    let input = bash("ls");
    assert!(!skips(&mut before, input.as_bytes()));
    assert!(!skips(&mut after, input.as_bytes()));
    let root = project.root().path().display();
    let mut key = String::new();
    for byte in Sha256::digest(format!("{root}\0claude\0one")) {
        write!(key, "{byte:02x}").unwrap();
    }
    project.write(
        &format!("home/u/0/diagnostic-feedback/{key}/look/known.json"),
        "{}",
    );
    assert!(skips(&mut before, input.as_bytes()));
    assert!(skips(&mut after, input.as_bytes()));
    assert!(!skips(
        &mut after,
        input.replace("\"one\"", "\"two\"").as_bytes()
    ));
    assert!(!skips(before.env("OMA_PROFILE", "1"), input.as_bytes()));
    assert!(!skips(
        after.env("OMA_STATE_HOME", "relative"),
        input.as_bytes()
    ));
}

#[test]
fn version_updates_and_unrecognized_invocations_belong_to_node() {
    let project = project();
    let input = payload(&project, "Read", json!({"file_path":"README.md"})).to_string();
    let input = input.as_bytes();
    let mut post = hook(&project, "PostToolUse");
    assert!(!skips(&mut hook(&project, "SessionStart"), input));
    assert!(!skips(hook(&project, "PostToolUse").arg("--raw"), input));
    for marker in [
        r#"{"version":"29.17.0","schemaVersion":2}"#,
        r#"{"version":"29.16.0","schemaVersion":3}"#,
        "{",
    ] {
        project.write(".agents/skills/_version.json", marker);
        assert!(!skips(&mut post, input));
    }
    assert!(skips(post.env("OMA_SKIP_VERSION_CHECK", "1"), input));
    project.write(
        "package.json",
        r#"{"name":"oh-my-agent","version":"29.16.3"}"#,
    );
    assert!(!skips(&mut post, input));
}
