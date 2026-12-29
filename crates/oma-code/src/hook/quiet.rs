//! Installed hooks opt in through their own package.json. Protocol 1 keeps
//! the old narrow set. Protocol 2 also covers synchronous guards and checks
//! every foreground tool for diagnostic mail, even when checks are disabled.

use std::env;
use std::ffi::OsString;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use oma_code_core::Root;
use serde_json::Value;

use super::config::Config;
use super::guards::{self, Search};
use super::{edit, session};

pub struct Call {
    vendor: String,
    before: bool,
    version: [u32; 3],
    legacy: bool,
    pinned: bool,
}

impl Call {
    pub fn new(cli: &Path, words: &[OsString]) -> Option<Self> {
        let [run, flag, vendor, event_flag, event, rest @ ..] = words else {
            return None;
        };
        if run != "run" || flag != "--vendor" || event_flag != "--event" {
            return None;
        }
        match rest {
            [] => {}
            [key, value]
                if key == "--matcher"
                    && !value.is_empty()
                    && value.as_encoded_bytes().iter().all(u8::is_ascii_graphic) => {}
            _ => return None,
        }
        let vendor = vendor.to_str()?;
        if !matches!(vendor, "claude" | "codex") {
            return None;
        }
        let package = json(&cli.parent()?.parent()?.join("package.json"))?;
        if package["name"] != "oh-my-agent" {
            return None;
        }
        let legacy = match package["omaHookProtocol"].as_u64()? {
            1 => true,
            2 => false,
            _ => return None,
        };
        let before = match event.to_str()? {
            "PreToolUse" => true,
            "PostToolUse" => false,
            "PostToolUseFailure" if !legacy && vendor == "claude" => false,
            _ => return None,
        };
        Some(Self {
            vendor: vendor.to_owned(),
            before,
            version: version(&package)?,
            legacy,
            pinned: package["omaHookCodeVersion"] == env!("CARGO_PKG_VERSION"),
        })
    }

    pub fn answer(&self, bytes: &[u8]) -> Option<String> {
        let payload: Value = serde_json::from_slice(bytes).ok()?;
        let tool = payload["tool_name"].as_str()?;
        let input = &payload["tool_input"];
        input.as_object()?;
        let cwd = payload["cwd"].as_str()?;
        let folder = Root::open(Path::new(cwd)).ok()?;
        let cwd_path = folder.path();
        if cwd_path.to_str()? != cwd.replace('/', std::path::MAIN_SEPARATOR_STR) {
            return None;
        }
        let root = project(cwd_path)?;
        if env::var_os("OMA_SKIP_VERSION_CHECK").as_deref() != Some("1".as_ref()) {
            let marker = root.join(".agents/skills/_version.json");
            if marker.try_exists().ok()? {
                let installed = json(&marker)?;
                if version(&installed)? > self.version || installed["schemaVersion"].as_u64()? > 2 {
                    return None;
                }
            }
        }
        if self.legacy
            && (!matches!(tool, "Read" | "Bash")
                || cwd_path != root
                || !root.join(".git").try_exists().ok()?)
        {
            return None;
        }
        // skill-route serializes even nested paths. A native Skill always
        // goes to Node, including a duplicate, which can prune old routes.
        if !self.before {
            let text = serde_json::to_string(input).ok()?;
            if text.contains("SKILL.md") || text.contains("skill://") {
                return None;
            }
        }
        let mut baseline = false;
        match tool {
            "Read" | "LS" | "WebFetch" | "WebSearch" | "Agent" | "Task" | "TodoWrite"
            | "ToolSearch" => {}
            name if name.starts_with("mcp__") => {}
            "Grep" | "Glob" if self.before => {
                let config = Config::load(&session::oma_home()?, root)?;
                if config.search()? {
                    if cwd_path != root {
                        return None;
                    }
                    return self.block(&payload, guards::native(tool, input, cwd));
                }
            }
            "Grep" | "Glob" => {}
            "Skill" if self.before => {}
            "Bash" | "Shell" | "PowerShell" | "exec_command" => {
                let config = Config::load(&session::oma_home()?, root)?;
                let command = if input["command"].is_null() {
                    &input["CommandLine"]
                } else {
                    &input["command"]
                };
                let command = command.as_str()?;
                if self.legacy
                    && (!simple(command, self.before)
                        || session::id(&payload).is_none()
                        || payload.get("sessionId").is_some()
                        || !payload["session_id"].is_string()
                        || !input["command"].is_string()
                        || !config.diagnostics())
                {
                    return None;
                }
                if self.before && matches!(tool, "Bash" | "Shell") {
                    let search = guards::shell(command, cwd_path)?;
                    if !matches!(search, Search::None) && config.search()? {
                        if cwd_path != root {
                            return None;
                        }
                        return self.block(&payload, search);
                    }
                }
                baseline = config.diagnostics() && session::id(&payload).is_some();
                if !self.before
                    && baseline
                    && (tool == "PowerShell"
                        || cfg!(windows) && self.vendor != "claude"
                        || !simple(command, false))
                {
                    return None;
                }
            }
            "Edit" | "Write" | "MultiEdit" | "NotebookEdit" | "apply_patch" => {
                // Role checks resolve links, protected folders and note
                // locations. Never guess that a subagent can write a path.
                if self.before
                    && (payload["agent_type"].is_string() || payload["agentType"].is_string())
                {
                    return None;
                }
                if tool != "NotebookEdit"
                    && session::id(&payload).is_some()
                    && Config::load(&session::oma_home()?, root)?.diagnostics()
                {
                    edit::quiet(cwd_path, tool, input)?;
                }
            }
            _ => return None,
        }
        session::quiet(root, &self.vendor, &payload, baseline)?;
        Some(String::new())
    }

    fn block(&self, payload: &Value, search: Search) -> Option<String> {
        let Search::Project(tool) = search else {
            return None;
        };
        // Only the project registration can issue a denial without asking
        // foreign-host.ts whether another registration handles this event.
        if self.legacy
            || payload["cursor_version"].is_string()
            || [
                "OMA_HOOK_GLOBAL",
                "GROK_HOOK_EVENT",
                "GROK_HOOK_NAME",
                "COPILOT_HOOK_DEPTH",
            ]
            .iter()
            .any(|key| env::var_os(key).is_some())
        {
            return None;
        }
        let program = match env::var_os("OMA_CODE_BIN").filter(|s| !s.is_empty()) {
            Some(path) => PathBuf::from(path),
            None if self.pinned => session::oma_home()?
                .join("tools/oma-code")
                .join(env!("CARGO_PKG_VERSION"))
                .join(if cfg!(windows) {
                    "oma-code.exe"
                } else {
                    "oma-code"
                }),
            None => return None,
        };
        (program.is_absolute() && program.is_file()).then(|| guards::deny(tool))
    }
}

// fs-utils.ts walks at most twenty directories. Do not use a differently
// spelled ancestor as the key for realpathSync(root) in diagnostic-state.
fn project(cwd: &Path) -> Option<&Path> {
    let home = session::home()?;
    for dir in cwd.ancestors().take(20) {
        if dir.join(".git").try_exists().ok()? {
            return (dir != home).then_some(dir);
        }
        if dir == home {
            return None;
        }
        for marker in [
            ".agents/oma-config.yaml",
            ".agents/oma-config.local.yaml",
            ".agents/skills/_version.json",
        ] {
            if dir.join(marker).try_exists().ok()? {
                return Some(dir);
            }
        }
    }
    None
}

pub(super) fn json(path: &Path) -> Option<Value> {
    serde_json::from_slice(&read(path)?).ok()
}

pub(super) fn read(path: &Path) -> Option<Vec<u8>> {
    const MAX: u64 = 1024 * 1024;
    let meta = path.metadata().ok()?;
    if !meta.is_file() || meta.len() > MAX {
        return None;
    }
    let mut bytes = Vec::new();
    File::open(path)
        .ok()?
        .take(MAX + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    (bytes.len() as u64 <= MAX).then_some(bytes)
}

fn version(value: &Value) -> Option<[u32; 3]> {
    let raw = value.get("version")?.as_str()?;
    if !raw.bytes().all(|b| b == b'.' || b.is_ascii_digit()) {
        return None;
    }
    let mut numbers = raw.split('.');
    let result = [
        numbers.next()?.parse().ok()?,
        numbers.next()?.parse().ok()?,
        numbers.next()?.parse().ok()?,
    ];
    numbers.next().is_none().then_some(result)
}

/// One program with literal arguments only. Before it, exclude every
/// possible SCM guard, native search and test rewrite. Afterwards use
/// a subset of reading-command.ts. No quoting, redirection or expansion.
fn simple(command: &str, before: bool) -> bool {
    if !command
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b" ./_-,:=+".contains(&b))
    {
        return false;
    }
    let mut words = command.split_ascii_whitespace();
    let program = words.next().unwrap_or_default();
    if before {
        if command.contains("git") || command.contains("gh") {
            return false;
        }
        if matches!(
            program,
            "make" | "node" | "python" | "python3" | "cargo" | "bun" | "npm"
        ) {
            return !["test", "jest", "mocha", "rspec", "phpunit"]
                .iter()
                .any(|s| command.contains(s));
        }
    } else if program == "git" {
        return matches!(
            words.next(),
            Some("status" | "diff" | "log" | "show" | "ls-files")
        ) && words
            .all(|s| !s.starts_with('-') || (!s.contains('O') && !s.starts_with("--o")));
    }
    matches!(
        program,
        "cat"
            | "cd"
            | "cut"
            | "diff"
            | "du"
            | "echo"
            | "head"
            | "jq"
            | "ls"
            | "nl"
            | "printf"
            | "pwd"
            | "realpath"
            | "stat"
            | "tail"
            | "tr"
            | "true"
            | "wc"
            | "which"
    )
}

#[test]
fn only_literal_words_and_known_programs() {
    for line in ["ls -la", "cat src/cart.ts", "head -20 README.md"] {
        assert!(simple(line, true) && simple(line, false), "{line}");
    }
    for line in [
        "git add .env",
        "rg secret",
        "cat x > y",
        "echo $(make)",
        "ls; make",
        "npm test",
        "git diff --output=a",
        "git diff -Ofile",
        "git log --open",
        "ls\r\nmake",
        "find . -delete",
    ] {
        assert!(!simple(line, true) && !simple(line, false), "{line}");
    }
    assert!(simple("make", true) && !simple("make", false));
    assert!(!simple("git status", true) && simple("git status", false));
}
