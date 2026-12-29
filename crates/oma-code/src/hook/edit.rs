//! Exclude every file diagnostic-feedback.ts could snapshot. Node owns
//! the before/after pair, including removal on cooldown and failed edits.

use std::path::{Component, Path};

use serde_json::Value;

fn uncompiled(name: &str) -> bool {
    !matches!(
        name.rsplit_once('.').map(|(_, ext)| ext),
        Some("js" | "mjs" | "cjs" | "jsx" | "ts" | "mts" | "cts" | "tsx" | "py" | "pyi" | "dart")
    )
}

fn plain(cwd: &Path, name: &str) -> Option<()> {
    let path = Path::new(name);
    let leaf = path.file_name()?.to_str()?;
    if !name.ends_with(leaf)
        || leaf.ends_with([' ', '.'])
        || leaf.contains([':', '\0'])
        || !uncompiled(leaf)
        || path.components().any(|part| part == Component::ParentDir)
        || (path.has_root() && !path.is_absolute())
    {
        return None;
    }
    let target = cwd.join(path);
    if !target.is_absolute() {
        return None;
    }
    // A link named README.md can point at cart.ts. Even a new file
    // can have a linked parent, but its final component stays the same.
    match target.symlink_metadata() {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Some(()),
        Ok(meta) if meta.is_file() && !meta.is_symlink() => {
            let real = target.canonicalize().ok()?;
            (real.file_name()?.to_str()? == leaf).then_some(())
        }
        _ => None,
    }
}

pub(super) fn quiet(cwd: &Path, tool: &str, input: &Value) -> Option<()> {
    if tool == "apply_patch" {
        // Check all candidates, independent of object iteration order.
        for text in input.as_object()?.values().filter_map(Value::as_str) {
            for line in text.lines() {
                if let Some(path) = line
                    .strip_prefix("*** Update File: ")
                    .or_else(|| line.strip_prefix("*** Add File: "))
                {
                    plain(
                        cwd,
                        path.trim_matches(|c: char| {
                            c.is_whitespace() && c != '\u{85}' || c == '\u{feff}'
                        }),
                    )?;
                }
            }
        }
    } else {
        for key in [
            "file_path",
            "filePath",
            "notebook_path",
            "path",
            "Path",
            "TargetFile",
        ] {
            if let Some(path) = input[key].as_str() {
                plain(cwd, path)?;
            }
        }
    }
    Some(())
}

#[test]
fn every_compiler_extension_needs_a_snapshot() {
    for ext in [
        "js", "mjs", "cjs", "jsx", "ts", "mts", "cts", "tsx", "py", "pyi", "dart",
    ] {
        assert!(!uncompiled(&format!("cart.{ext}")));
        assert!(!uncompiled(&format!(".{ext}")));
    }
    assert!(uncompiled("README.md"));
    assert!(uncompiled("cart.ts.bak"));
}
