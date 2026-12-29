//! A warning from config-layers.ts is an effect too, even on a warm
//! baseline. Accept only the block mappings, simple lists and scalar
//! spellings of the shipped config. Leave all other YAML to its parser.

use std::collections::HashSet;
use std::env;
use std::path::Path;

use super::quiet::read;

#[derive(Default)]
pub(super) struct Config {
    provider: String,
    guard: String,
    enabled: String,
    native: String,
}

impl Config {
    pub fn load(home: &Path, root: &Path) -> Option<Self> {
        if let Some(preset) = env::var_os("OMA_MODEL_PRESET")
            && preset
                .to_str()?
                .trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}')
                .is_empty()
        {
            return None;
        }
        let mut config = Self::default();
        for folder in [home, root] {
            let dir = folder.join(".agents");
            for stem in ["oma-config", "oma-config.local"] {
                if dir.join(format!("{stem}.cue")).try_exists().ok()? {
                    return None;
                }
                let path = dir.join(format!("{stem}.yaml"));
                if path.try_exists().ok()? {
                    config.layer(std::str::from_utf8(&read(&path)?).ok()?)?;
                }
            }
        }
        Some(config)
    }

    pub fn search(&self) -> Option<bool> {
        if self.provider.is_empty()
            || matches!(self.guard.as_str(), "off" | "false" | "warn")
            || env::var_os("OMA_CODE_INTELLIGENCE_UNAVAILABLE").as_deref() == Some("1".as_ref())
        {
            return Some(false);
        }
        (self.provider == "oma-code").then_some(true)
    }

    pub fn diagnostics(&self) -> bool {
        fn flag(name: &str, value: &str) -> Option<bool> {
            let parse = |s: &str| match s {
                "false" | "0" => Some(false),
                "true" | "1" => Some(true),
                _ => None,
            };
            env::var(name)
                .ok()
                .as_deref()
                .and_then(parse)
                .or_else(|| parse(value))
        }
        flag("OMA_DIAGNOSTIC_FEEDBACK", &self.enabled) != Some(false)
            && flag("OMA_HOST_DIAGNOSTICS", &self.native) != Some(true)
    }

    fn layer(&mut self, text: &str) -> Option<()> {
        let mut lines = Vec::new();
        for line in text.lines() {
            if line
                .chars()
                .any(|c| c.is_control() || matches!(c, '\u{feff}' | '\u{2028}' | '\u{2029}'))
            {
                return None;
            }
            let body = line.trim_start_matches(' ');
            if body.is_empty() || body.starts_with('#') {
                continue;
            }
            // A hash inside a value or a quoted escape needs a real parser.
            let value = body
                .split_once(" #")
                .map_or(body, |(v, _)| v)
                .trim_end_matches(' ');
            let indent = line.len() - body.len();
            // A list of mappings, e.g. scm.merge_invariants. Split its
            // compact first entry onto the same level as the other keys.
            if let Some(item) = value.strip_prefix("- ")
                && item.as_bytes().first()?.is_ascii_alphabetic()
                && item.contains(':')
            {
                lines.push((indent, "-"));
                lines.push((indent + 2, item));
            } else {
                lines.push((indent, value));
            }
        }
        if lines.first()?.0 != 0 || lines[0].1.starts_with('-') {
            return None;
        }
        let mut rest = lines.as_slice();
        self.block(&mut rest, 0, "")?;
        rest.is_empty().then_some(())
    }

    fn block(&mut self, lines: &mut &[(usize, &str)], indent: usize, parent: &str) -> Option<()> {
        if indent > 32 || lines.first()?.0 != indent {
            return None;
        }
        let list = lines[0].1.starts_with('-');
        let mut keys = HashSet::new();
        while let Some(&(spaces, body)) = lines.first() {
            if spaces < indent {
                break;
            }
            if spaces != indent {
                return None;
            }
            *lines = &lines[1..];
            if list {
                if body == "-" {
                    self.block(lines, indent + 2, "")?;
                } else {
                    scalar(body.strip_prefix("- ")?)?;
                }
                continue;
            }
            let (key, tail) = body.split_once(':')?;
            if key.len() > 1024
                || !key.as_bytes().first()?.is_ascii_alphabetic()
                || !key
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
                || matches!(key.to_ascii_lowercase().as_str(), "null" | "true" | "false")
                || !keys.insert(key)
            {
                return None;
            }
            let section = indent == 0 && matches!(key, "providers" | "diagnostic_feedback");
            let slot = match (parent, key) {
                ("providers", "code_intelligence") => Some(&mut self.provider),
                ("providers", "code_intelligence_guard") => Some(&mut self.guard),
                ("diagnostic_feedback", "enabled") => Some(&mut self.enabled),
                ("diagnostic_feedback", "host_diagnostics") => Some(&mut self.native),
                _ => None,
            };
            if tail.is_empty() {
                if slot.is_some() || section && lines.first()?.1.starts_with('-') {
                    return None;
                }
                self.block(lines, indent + 2, if section { key } else { "" })?;
                continue;
            }
            if section {
                return None;
            }
            let raw = tail.strip_prefix(' ')?.trim_start_matches(' ');
            if let Some(slot) = slot {
                let value = scalar(raw)?;
                // YAML numbers are not strings. Only explicit true/false
                // spellings can turn off a diagnostic check here.
                if parent == "diagnostic_feedback" && !matches!(value, "true" | "false") {
                    return None;
                }
                *slot = value.trim().to_ascii_lowercase();
            } else if let Some(items) = raw.strip_prefix('[').and_then(|v| v.strip_suffix(']')) {
                if !items.is_empty() {
                    for item in items.split(',') {
                        scalar(item.trim_matches(' '))?;
                    }
                }
            } else {
                scalar(raw)?;
            }
        }
        Some(())
    }
}

fn scalar(raw: &str) -> Option<&str> {
    if let Some(quoted) = raw.strip_prefix('"') {
        let text = quoted.strip_suffix('"')?;
        return (!text.contains(['"', '\\'])).then_some(text);
    }
    (raw.as_bytes().first()?.is_ascii_alphanumeric()
        && raw
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._/-".contains(&b)))
    .then_some(raw)
}

#[test]
fn layers_must_be_unambiguous() {
    let mut config = Config::default();
    config
        .layer("providers:\n  code_intelligence: oma-code\nscm:\n  merge_invariants:\n    - name: gate\n      base_branches: [main]")
        .unwrap();
    assert_eq!(config.provider, "oma-code");
    config
        .layer("vendors: [claude, codex]\nproviders:\n  code_intelligence_guard: off")
        .unwrap();
    assert_eq!(config.guard, "off");
    assert_eq!(config.provider, "oma-code");
    for bad in [
        "",
        "x",
        "a: [",
        "x: yes\nx: no",
        "a:\n  - yes\n  b: no",
        "providers: {}",
        "a: &ref 1",
        "a: 1\n    b: 2",
        "a:\n  b: [a, , b]",
        "x: ok\rinvalid",
        "a: 1\n  b: 2",
        "a:\n  - name: a\n    name: b",
    ] {
        assert!(Config::default().layer(bad).is_none(), "{bad:?}");
    }
}
