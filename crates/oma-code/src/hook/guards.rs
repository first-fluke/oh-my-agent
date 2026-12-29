//! Necessary conditions from scm-guard, native-search and test-filter.
//! This is not a shell evaluator. If the spelling can hide an effect,
//! dispatch the original command, including its quoting, to Node.

use std::path::Path;

use serde_json::Value;

pub(super) enum Search {
    None,
    Project(&'static str),
    Unknown,
}

pub(super) fn shell(command: &str, cwd: &Path) -> Option<Search> {
    if command.len() > 4096 || command.matches(['(', '$', '`']).count() > 64 {
        return None;
    }
    // The SCM parsers match literal verbs even after removing mentions,
    // assignment prefixes and git options. Include merge-base and gh api.
    if (command.contains("git") || command.contains("gh"))
        && ["add", "stage", "commit", "merge", "push", "api"]
            .iter()
            .any(|v| command.contains(v))
    {
        return None;
    }
    if !cfg!(windows)
        && !command.contains("filter-test-output.sh")
        && ["test", "jest", "mocha", "rspec", "phpunit"]
            .iter()
            .any(|v| command.contains(v))
    {
        return None;
    }
    if !possible_search(command) {
        return Some(Search::None);
    }
    Some(literal_search(command, cwd).unwrap_or(Search::Unknown))
}

// A program basename from shell-command.ts can lose quotes, escapes and
// escaped newlines, even through nested sh -c. No expansion supplies a
// program name. Keep both boundaries of every possible word.
fn possible_search(command: &str) -> bool {
    const NAMES: &[&str] = &[
        "rg", "ag", "ack", "fd", "fdfind", "grep", "egrep", "fgrep", "ggrep", "find",
    ];
    let bytes = command.as_bytes();
    bytes.iter().enumerate().any(|(at, first)| {
        first.is_ascii_alphabetic()
            && (at == 0 || !bytes[at - 1].is_ascii_alphabetic())
            && NAMES.iter().any(|name| {
                let mut end = at;
                for b in name.bytes() {
                    while matches!(bytes.get(end), Some(b'\\' | b'\'' | b'"' | b'\n')) {
                        end += 1;
                    }
                    if bytes.get(end) != Some(&b) {
                        return false;
                    }
                    end += 1;
                }
                bytes.get(end).is_none_or(|b| !b.is_ascii_alphabetic())
            })
    })
}

// One unambiguous search. A tree rooted at the project itself cannot be
// ignored, and named regular files are allowed without asking Git.
fn literal_search(command: &str, cwd: &Path) -> Option<Search> {
    if !command
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b" ./_-".contains(&b))
    {
        return None;
    }
    let mut words = command.split_ascii_whitespace();
    let tool = match words.next()? {
        "rg" => "rg",
        "grep" => "grep",
        _ => return None,
    };
    let mut recursive = false;
    let mut files = false;
    for arg in words.by_ref() {
        if !arg.starts_with('-') {
            if files {
                return None;
            }
            break;
        }
        if arg == "--files" && tool == "rg" {
            files = true;
        } else if let Some(options) = arg.strip_prefix('-') {
            if options.is_empty() || !options.bytes().all(|b| b"niwFrR".contains(&b)) {
                return None;
            }
            recursive |= options.contains(['r', 'R']);
        }
    }
    let paths: Vec<_> = words.collect();
    if paths.iter().any(|p| p.starts_with('-')) {
        return None;
    }
    if tool == "grep" && !recursive {
        return Some(Search::None);
    }
    if paths.is_empty() || paths == ["."] {
        return Some(Search::Project(tool));
    }
    paths
        .iter()
        .all(|p| !p.contains("..") && !p.starts_with('/') && cwd.join(p).is_file())
        .then_some(Search::None)
}

pub(super) fn native(tool: &str, input: &Value, cwd: &str) -> Search {
    if !matches!(input["path"].as_str(), None | Some("" | ".")) {
        return Search::Unknown;
    }
    if tool == "Grep" {
        return Search::Project("Grep");
    }
    match input["pattern"].as_str() {
        None => Search::Project("Glob"),
        // searchPathRoot scans the whole absolute target. A wildcard in
        // the project name itself would move the search outside it.
        Some(p) if p.starts_with('*') && !p.contains("..") && !cwd.contains(['*', '?', '[']) => {
            Search::Project("Glob")
        }
        _ => Search::Unknown,
    }
}

/// Byte-for-byte code-intelligence-guard.ts and hook-output.ts for the
/// shared Claude / Codex dialect. Only a block short-circuits toolFeedback.
pub(super) fn deny(tool: &str) -> String {
    let (detail, replacement) = match tool {
        "Grep" => (
            "native `Grep`".to_owned(),
            "`code_search` for text or `code_symbols` for declarations",
        ),
        "Glob" => ("native `Glob`".to_owned(), "`code_files`"),
        _ => (
            format!("shell search `{tool}`"),
            "`code_search` for content and `code_files` for paths",
        ),
    };
    let reason = format!(
        "[oma code-intelligence-guard] Blocked {detail}: oma-code is the configured code-intelligence provider \
        (providers.code_intelligence in .agents/oma-config.yaml). Use {replacement} instead; \
        load the deferred oma-code tools first if needed. \
        If oma-code MCP tools are absent from this session, `git ls-files` and scoped `Read` or non-recursive single-file `grep -n` reads are always permitted without bypassing the guard. \
        While oma-code answers, native search is only for paths outside this project or ignored paths. \
        When this guard lets a search of the project through without a hint, that search is fine. \
        Searches scoped entirely to ignored or external paths are already allowed; \
        narrow the path if this search was meant to be one of those. \
        Do not bypass this guard to search project source. \
        Set providers.code_intelligence_guard: off to disable this guard."
    );
    serde_json::json!({"hookSpecificOutput": {
        "hookEventName":"PreToolUse", "permissionDecision":"deny", "permissionDecisionReason":reason
    }})
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scope_must_be_the_whole_project() {
        let glob = serde_json::json!({"pattern":"**/*.ts"});
        assert!(matches!(
            native("Glob", &glob, "/shop"),
            Search::Project("Glob")
        ));
        assert!(matches!(native("Glob", &glob, "/[shop]"), Search::Unknown));
        let scoped = serde_json::json!({"path":"src"});
        assert!(matches!(native("Grep", &scoped, "/shop"), Search::Unknown));
        assert!(literal_search("grep word -r", Path::new(".")).is_none());
        assert!(matches!(
            literal_search("rg --files", Path::new(".")),
            Some(Search::Project("rg"))
        ));
    }

    #[test]
    fn nested_searches_never_look_quiet() {
        for command in [
            "r'g' x",
            "sh -c 'r\"g\" x'",
            "x=$(g\\rep -r foo)",
            "echo x\nrg x",
            "r\\\ng x",
            "git -C sub grep y",
            "sudo /bin/fd x",
            "find . -name x",
            "ag x",
            "ack",
            "ggrep",
            "fdfind",
        ] {
            assert!(possible_search(command), "{command}");
        }
        for command in [
            "git status && git diff",
            "cargo check",
            "Get-Content .\\target\\x",
            "sed -n '1,5p' a | head",
        ] {
            assert!(
                matches!(shell(command, Path::new(".")), Some(Search::None)),
                "{command}"
            );
        }
    }

    #[test]
    fn delegate_scm_and_rewrites() {
        for cmd in [
            "git -C repo add .",
            "ls; git stage .env",
            "git commit -a",
            "git merge-base a b",
            "gh pr merge 1",
            "gh api repos",
            "git push",
        ] {
            assert!(shell(cmd, Path::new(".")).is_none(), "{cmd}");
        }
        for cmd in [
            "cargo test",
            "uv run pytest",
            "npx jest",
            "mocha",
            "rspec",
            "phpunit",
        ] {
            assert_eq!(shell(cmd, Path::new(".")).is_some(), cfg!(windows));
        }
    }
}
