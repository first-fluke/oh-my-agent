//! A subset of cli/commands/hook/run.ts. These two hosts have no held
//! context, no tool-name translation and no environment override of cwd.

use std::env;
use std::ffi::OsString;
use std::fmt::Write;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use oma_code_core::Root;
use serde_json::Value;
use sha2::{Digest, Sha256};

pub struct Call {
    vendor: String,
    before: bool,
    version: [u32; 3],
}

impl Call {
    /// An older wrapper can outlive the CLI that wrote it. Only a CLI that
    /// opts into this particular set of early returns may use them.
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
        let before = match event.to_str()? {
            "PreToolUse" => true,
            "PostToolUse" => false,
            _ => return None,
        };
        let package = json(&cli.parent()?.parent()?.join("package.json"))?;
        if package["name"] != "oh-my-agent" || package["omaHookProtocol"] != 1 {
            return None;
        }
        Some(Self {
            vendor: vendor.to_owned(),
            before,
            version: version(&package)?,
        })
    }

    pub fn quiet(&self, bytes: &[u8]) -> bool {
        serde_json::from_slice(bytes)
            .ok()
            .and_then(|payload| self.check(&payload))
            .is_some()
    }

    fn check(&self, payload: &Value) -> Option<()> {
        let tool = payload.get("tool_name")?.as_str()?;
        let input = payload.get("tool_input")?.as_object()?;
        // skill-route serializes the whole input, including nested arguments.
        if !self.before {
            let text = serde_json::to_string(input).ok()?;
            if text.contains("SKILL.md") || text.contains("skill://") {
                return None;
            }
        }
        match tool {
            "Read" => (),
            "Bash" => {
                if !self.before && cfg!(windows) && self.vendor != "claude" {
                    return None;
                }
                if !simple(input.get("command")?.as_str()?, self.before) {
                    return None;
                }
            }
            _ => return None,
        }
        // Only a Git root. No ancestor search, home boundary, symlink or
        // spelling difference between Node's realpathSync and canonicalize.
        let cwd = payload.get("cwd")?.as_str()?;
        let root = Root::open(Path::new(cwd)).ok()?;
        let path = root.path();
        if path.to_str()? != cwd.replace('/', std::path::MAIN_SEPARATOR_STR)
            || !path.join(".git").try_exists().ok()?
        {
            return None;
        }
        if env::var_os("OMA_SKIP_VERSION_CHECK").as_deref() != Some("1".as_ref()) {
            let marker = path.join(".agents/skills/_version.json");
            if marker.try_exists().ok()? {
                let installed = json(&marker)?;
                if version(&installed)? > self.version || installed["schemaVersion"].as_u64()? > 2 {
                    return None;
                }
            }
        }
        if tool == "Bash" {
            // A first command can create the baseline even if it only reads.
            // Require the exact session spelling rather than guessing an alias.
            if payload.get("sessionId").is_some() {
                return None;
            }
            let sid = payload.get("session_id")?.as_str()?;
            if sid.is_empty() || !begun(path.to_str()?, &self.vendor, sid)? {
                return None;
            }
        }
        Some(())
    }
}

/// Read only small, regular manifests. An unreadable or unfamiliar one
/// leaves the CLI version check (and any background update) to Node.
fn json(path: &Path) -> Option<Value> {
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
    if bytes.len() as u64 > MAX {
        return None;
    }
    serde_json::from_slice(&bytes).ok()
}

fn version(value: &Value) -> Option<[u32; 3]> {
    let mut numbers = value.get("version")?.as_str()?.split('.');
    let result = [
        numbers.next()?.parse().ok()?,
        numbers.next()?.parse().ok()?,
        numbers.next()?.parse().ok()?,
    ];
    numbers.next().is_none().then_some(result)
}

/// session-storage.ts profileDir and diagnostic-feedback.ts beginCall.
/// No fallback to a different profile if an override is malformed.
fn begun(root: &str, vendor: &str, sid: &str) -> Option<bool> {
    let state = env::var_os("OMA_STATE_HOME")
        .or_else(|| env::var_os("OMA_HOME").filter(|s| !s.is_empty()))
        .map(PathBuf::from)
        .or_else(|| {
            let home = env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })?;
            Some(PathBuf::from(home).join(".oma"))
        })?;
    if !state.is_absolute()
        || state.to_str()?.chars().any(char::is_control)
        || state
            .components()
            .any(|c| c == std::path::Component::ParentDir)
    {
        return None;
    }
    let slot = env::var_os("OMA_PROFILE").unwrap_or_else(|| "0".into());
    let slot = slot.to_str()?;
    if slot.len() > 10 || slot.parse::<u64>().ok()?.to_string() != slot {
        return None;
    }
    let mut key = String::with_capacity(64);
    for byte in Sha256::digest(format!("{root}\0{vendor}\0{sid}")) {
        write!(key, "{byte:02x}").ok()?;
    }
    state
        .join("u")
        .join(slot)
        .join("diagnostic-feedback")
        .join(key)
        .join("look/known.json")
        .try_exists()
        .ok()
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
