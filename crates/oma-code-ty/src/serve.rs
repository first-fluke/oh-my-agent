//! The side of the conversation that answers.

use std::io::{self, BufRead, ErrorKind};
use std::mem;

use serde::{Deserialize, Serialize};
use serde_json::value::{RawValue, to_raw_value};

use crate::followed;
use crate::messages::{Ask, Begin, Check, Followed, Look, Said, Write};
use crate::project::Project;

/// JSON-RPC 2.0, as language servers speak it.
#[derive(Deserialize)]
struct Message<'m> {
    id: Option<u32>,
    method: &'m str,
    #[serde(borrow)]
    params: &'m RawValue,
}

#[derive(Serialize)]
struct Reply {
    jsonrpc: &'static str,
    id: u32,
    #[serde(flatten)]
    said: Outcome,
}

#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
enum Outcome {
    Result(Box<RawValue>),
    Error { code: i32, message: String },
}

/// Answers one message after the other until nobody asks any more.
///
/// # Errors
/// What comes in is no message, or nobody reads the answers.
pub fn serve(mut input: impl BufRead, mut output: impl io::Write) -> io::Result<()> {
    followed::listen();
    let mut project = Err("nobody has said yet how to look at the project".to_owned());
    while let Some(message) = receive(&mut input)? {
        let Message { id, method, params } = serde_json::from_slice(&message)?;
        let said = answer(&mut project, method, params);
        let Some(id) = id else {
            continue;
        };
        let reply = serde_json::to_vec(&Reply {
            jsonrpc: "2.0",
            id,
            // `-32603` is an error inside of the program that answers.
            said: said.map_or_else(
                |message| Outcome::Error {
                    code: -32603,
                    message,
                },
                Outcome::Result,
            ),
        })?;
        write!(output, "Content-Length: {}\r\n\r\n", reply.len())?;
        output.write_all(&reply)?;
        output.flush()?;
    }
    // The process ends now. To take apart what `ty` has in memory would take longer than some questions.
    mem::forget(project);
    Ok(())
}

fn answer(project: &mut Said<Project>, method: &str, params: &RawValue) -> Said<Box<RawValue>> {
    match method {
        Begin::NAME => to::<Begin>(params, |begin| {
            *project = Project::begin(&begin);
            Ok(project.as_ref().map(|_| ()).map_err(String::clone))
        }),
        Look::NAME => to::<Look>(params, |look| Ok(begun(project)?.look(&look))),
        Check::NAME => to::<Check>(params, |check| Ok(begun(project)?.check(&check.files))),
        Followed::NAME => to::<Followed>(params, |_| Ok(followed::files())),
        Write::NAME => {
            let write: Write =
                serde_json::from_str(params.get()).map_err(|error| error.to_string())?;
            begun(project)?.write(&write.file, &write.text);
            Ok(RawValue::NULL.to_owned())
        }
        _ => Err(format!("`{method}` is no message")),
    }
}

/// The project, or why there is none.
fn begun(project: &mut Said<Project>) -> Said<&mut Project> {
    project.as_mut().map_err(|why| why.clone())
}

/// Reads the question, and writes what `work` says to it.
fn to<M: Ask>(params: &RawValue, work: impl FnOnce(M) -> Said<M::Answer>) -> Said<Box<RawValue>> {
    let failed = |error: serde_json::Error| error.to_string();
    let message = serde_json::from_str(params.get()).map_err(failed)?;
    to_raw_value(&work(message)?).map_err(failed)
}

/// The next message, or nothing at the end of the input.
fn receive(input: &mut impl BufRead) -> io::Result<Option<Vec<u8>>> {
    let mut length = None;
    let mut line = String::new();
    while input.read_line(&mut line)? > 0 {
        if let Some((name, value)) = line.split_once(':')
            && name.eq_ignore_ascii_case("content-length")
        {
            length = value.trim().parse().ok();
        }
        if line.trim().is_empty() {
            let mut message = vec![0; length.ok_or(ErrorKind::InvalidData)?];
            input.read_exact(&mut message)?;
            return Ok(Some(message));
        }
        line.clear();
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    fn framed(message: &Value) -> String {
        let message = message.to_string();
        format!("Content-Length: {}\r\n\r\n{message}", message.len())
    }

    /// Everything that it answers until nobody asks any more.
    fn said(input: &str) -> io::Result<Vec<Value>> {
        let mut output = Vec::new();
        serve(input.as_bytes(), &mut output)?;
        let mut output = output.as_slice();
        let messages = std::iter::from_fn(|| receive(&mut output).unwrap());
        Ok(messages
            .map(|message| serde_json::from_slice(&message).unwrap())
            .collect())
    }

    #[test]
    fn questions_without_an_answer() {
        let look =
            json!({ "id": 7, "method": "look", "params": { "about": "Type", "places": [] } });
        let unknown = json!({ "id": 8, "method": "guess", "params": null });
        let wrong = json!({ "id": 9, "method": "check", "params": { "files": 1 } });
        // Nobody waits for an answer to this one, and it does not end the conversation.
        let write = json!({ "method": "write", "params": { "file": "a.py", "text": "\"" } });
        let input: String = [&look, &write, &unknown, &wrong].map(framed).concat();
        let said = said(&input).unwrap();
        let expected = [
            (7, "nobody has said yet"),
            (8, "`guess` is no message"),
            (9, "invalid type"),
        ];
        assert_eq!(said.len(), expected.len());
        for (said, (id, why)) in said.iter().zip(expected) {
            assert_eq!(said["id"], id);
            assert_eq!(said["error"]["code"], -32603);
            let message = said["error"]["message"].as_str().unwrap();
            assert!(message.contains(why), "{message}");
        }
    }

    #[test]
    fn settings_that_ty_does_not_know() {
        let folder = std::env::temp_dir();
        let begin = json!({
            "id": 1,
            "method": "begin",
            "params": { "folder": folder, "settings": { "colour": 1 }, "is_steady": false },
        });
        let said = said(&framed(&begin)).unwrap();
        let why = said[0]["result"]["Err"].as_str().unwrap();
        assert!(why.contains("colour"), "{why}");
    }

    #[test]
    fn what_is_no_message() {
        assert_eq!(said("").unwrap(), [] as [Value; 0]);
        for input in [
            "Content-Length: 2\r\n\r\n{]",
            "Content-Length: 9\r\n\r\n{}",
            "\r\n",
        ] {
            assert!(said(input).is_err(), "{input}");
        }
    }
}
