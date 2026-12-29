//! Read the same snapshot as dispatch.ts toolFeedback. Only Node claims
//! answers, resumes children, expires leases or starts a new baseline.

use std::env;
use std::fmt::Write;
use std::path::{Component, Path, PathBuf};

use serde_json::Value;
use sha2::{Digest, Sha256};

use super::quiet::json;

pub(super) fn home() -> Option<PathBuf> {
    let dir = env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })?;
    absolute(PathBuf::from(dir))
}

pub(super) fn oma_home() -> Option<PathBuf> {
    match env::var_os("OMA_HOME").filter(|s| !s.is_empty()) {
        Some(path) => absolute(path.into()),
        None => Some(home()?.join(".oma")),
    }
}

fn absolute(path: PathBuf) -> Option<PathBuf> {
    (path.is_absolute()
        && !path.to_str()?.chars().any(char::is_control)
        && !path.components().any(|c| c == Component::ParentDir))
    .then_some(path)
}

pub(super) fn id(payload: &Value) -> Option<&str> {
    [
        "sessionId",
        "session_id",
        "conversationId",
        "conversation_id",
    ]
    .iter()
    .map(|key| &payload[key])
    .find(|v| !v.is_null())?
    .as_str()
    .filter(|s| !s.is_empty())
}

fn directory(root: &Path, vendor: &str, sid: &str) -> Option<PathBuf> {
    let state = match env::var_os("OMA_STATE_HOME") {
        Some(path) => absolute(path.into())?,
        None => oma_home()?,
    };
    let slot = env::var_os("OMA_PROFILE").unwrap_or_else(|| "0".into());
    let slot = slot.to_str()?;
    if slot.len() > 10 || slot.parse::<u64>().ok()?.to_string() != slot {
        return None;
    }
    let mut key = String::with_capacity(64);
    for byte in Sha256::digest(format!("{}\0{vendor}\0{sid}", root.to_str()?)) {
        write!(key, "{byte:02x}").ok()?;
    }
    Some(
        state
            .join("u")
            .join(slot)
            .join("diagnostic-feedback")
            .join(key),
    )
}

fn empty(work: &Value, agent: &Value) -> bool {
    let key = format!("@{}", agent.as_str().unwrap_or_default());
    let delivery = &work["mail"][key];
    delivery["answer"].is_null() && delivery["parent"].is_null()
}

pub(super) fn quiet(root: &Path, vendor: &str, payload: &Value, baseline: bool) -> Option<()> {
    let Some(sid) = id(payload) else {
        return Some(());
    };
    let dir = directory(root, vendor, sid)?;
    if baseline && !dir.join("look/known.json").try_exists().ok()? {
        return None;
    }
    let file = dir.join("work.json");
    if file.try_exists().ok()? && !empty(&json(&file)?, &payload["agent_id"]) {
        return None;
    }
    Some(())
}

#[test]
fn thread_and_session_are_independent() {
    use serde_json::json;
    assert_eq!(id(&json!({"sessionId":"a","session_id":"b"})), Some("a"));
    assert_eq!(id(&json!({"sessionId":"","session_id":"b"})), None);
    assert_eq!(
        id(&json!({"session_id":null,"conversationId":"c"})),
        Some("c")
    );
    let work = json!({"owner":{"pid":1},"mail":{
        "@":{"answer":"pending"}, "@child":{"parent":"@"}, "@other":{"sent":"hash","stopUntil":1}
    }});
    for agent in [Value::Null, json!(123), json!(""), json!("child")] {
        assert!(!empty(&work, &agent));
    }
    for agent in ["other", "another", "__proto__"] {
        assert!(empty(&work, &json!(agent)));
    }
}
