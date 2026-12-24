//! A conversation with a program that answers in JSON: a language server, or the analysis server of Dart in
//! its own protocol.
//!
//! Many questions can be on their way at a time, and the answers come in any order. A thread of its own
//! reads all the time, so the two never wait for each other with full pipes.

use std::collections::{HashMap, VecDeque};
use std::io::{self, BufRead, BufReader, ErrorKind, Read, Write};
use std::process::{ChildStdin, Command};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;
use serde_json::{Value, json};

use crate::{Context, Process, Reason, Refusal};

/// How a server writes, and wants to be written to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Protocol {
    /// JSON-RPC 2.0 with the length in front of each message: all language servers.
    LanguageServer,
    /// One message on each line: the analysis server of Dart with `--protocol=analyzer`.
    Dart,
}

/// A program that answers questions, started for one question of ours. It ends when this is dropped.
///
/// Two kinds of failure are kept apart. A [`Refusal`] means that the conversation is over, because the
/// server is gone or a limit is reached. A text means that the server has no answer to this one question,
/// and the others go on.
#[derive(Debug)]
pub struct Server {
    process: Process,
    input: Input,
    messages: Receiver<io::Result<Message>>,
    protocol: Protocol,
    asked: u32,
    /// Answers for which nobody has waited yet.
    early: HashMap<u32, Said>,
    notices: VecDeque<Notice>,
    /// Why the conversation is over.
    over: Option<Refusal>,
}

/// The way to a server.
#[derive(Debug, Clone)]
struct Input {
    pipe: Arc<Mutex<ChildStdin>>,
    protocol: Protocol,
}

impl Input {
    fn write(&self, mut body: Vec<u8>) -> io::Result<()> {
        let bytes = match self.protocol {
            Protocol::LanguageServer => {
                let mut bytes = format!("Content-Length: {}\r\n\r\n", body.len()).into_bytes();
                bytes.append(&mut body);
                bytes
            }
            Protocol::Dart => {
                body.push(b'\n');
                body
            }
        };
        let mut pipe = self.pipe.lock().unwrap_or_else(PoisonError::into_inner);
        pipe.write_all(&bytes)
    }
}

/// A question of the server. It waits until somebody answers it, in whatever thread.
#[derive(Debug)]
pub struct Waiting {
    id: Box<RawValue>,
    input: Input,
}

impl Waiting {
    /// Nobody hears about it when the server is gone: whoever waits for an answer from there finds out.
    pub fn answer(self, result: &[u8]) {
        let _ = self.input.write(answer(&self.id, result));
    }
}

/// What we say to a question of the server.
pub enum Word {
    /// JSON.
    Now(Vec<u8>),
    /// Somebody has taken it over.
    Later,
    /// Without an answer of ours it gets the usual one.
    Usual,
}

/// A question that is on its way.
#[derive(Debug)]
#[must_use = "the answer waits in `Server::answer`"]
pub struct Asked(u32);

/// Something that the server says without being asked.
#[derive(Debug)]
pub struct Notice {
    pub method: String,
    parameters: Option<Box<RawValue>>,
}

impl Notice {
    /// # Errors
    /// It has another form than `T`.
    pub fn read<T: DeserializeOwned>(&self) -> Result<T, String> {
        read(self.parameters.as_deref()).map_err(|error| format!("{}: {error}", self.method))
    }
}

/// What a server answers, or why it does not.
type Said = Result<Option<Box<RawValue>>, String>;

/// Our answer to a question of the server, given its method and its parameters.
type Reply<'a> = dyn FnMut(&str, Option<&RawValue>, &dyn Fn() -> Waiting) -> Word + 'a;

/// Any message of a server. Dart calls the method of a notice `event`.
#[derive(Debug, Deserialize)]
struct Message {
    id: Option<Box<RawValue>>,
    #[serde(alias = "event")]
    method: Option<String>,
    params: Option<Box<RawValue>>,
    result: Option<Box<RawValue>>,
    error: Option<Failure>,
}

#[derive(Debug, Deserialize)]
struct Failure {
    message: String,
}

impl Server {
    /// Starts the program; see [`Context::start`]. Nothing is said yet. A language server wants to be
    /// greeted with `initialize` first, which can wait until everything is known that belongs into it.
    ///
    /// # Errors
    /// The question is over, or the program cannot be started.
    pub fn start(
        context: &Context,
        command: Command,
        usual_mb: u32,
        protocol: Protocol,
    ) -> Result<Self, Refusal> {
        let started = context.start(command, usual_mb)?;
        let mut output = BufReader::with_capacity(1 << 16, started.output);
        let (tell, messages) = mpsc::channel();
        // It ends with the output, and that ends with the program.
        thread::spawn(move || {
            loop {
                let message = receive(&mut output, protocol);
                let last = message.is_err();
                if tell.send(message).is_err() || last {
                    return;
                }
            }
        });
        Ok(Self {
            process: started.process,
            input: Input {
                pipe: Arc::new(Mutex::new(started.input)),
                protocol,
            },
            messages,
            protocol,
            asked: 0,
            early: HashMap::new(),
            notices: VecDeque::new(),
            over: None,
        })
    }

    pub fn process(&self) -> &Process {
        &self.process
    }

    /// Asks something and does not wait for the answer.
    ///
    /// # Errors
    /// The conversation is over.
    pub fn ask(&mut self, method: &str, parameters: impl Serialize) -> Result<Asked, Refusal> {
        self.asked += 1;
        let id = match self.protocol {
            Protocol::LanguageServer => Value::from(self.asked),
            Protocol::Dart => Value::from(self.asked.to_string()),
        };
        self.send(&Question {
            jsonrpc: "2.0",
            id: Some(id),
            method,
            params: parameters,
        })?;
        Ok(Asked(self.asked))
    }

    /// Says something that has no answer.
    ///
    /// # Errors
    /// The conversation is over.
    pub fn tell(&mut self, method: &str, parameters: impl Serialize) -> Result<(), Refusal> {
        self.send(&Question {
            jsonrpc: "2.0",
            id: None,
            method,
            params: parameters,
        })
    }

    /// Waits for the answer to a question. The inner error is what the server said instead of an answer.
    ///
    /// # Errors
    /// The conversation is over.
    pub fn answer<T: DeserializeOwned>(
        &mut self,
        asked: Asked,
    ) -> Result<Result<T, String>, Refusal> {
        self.answer_after(asked, &mut |_, _, _| Word::Usual)
    }

    /// The same when the server has questions of its own first, and `reply` knows the answers to them.
    ///
    /// # Errors
    /// The conversation is over.
    pub fn answer_after<T: DeserializeOwned>(
        &mut self,
        asked: Asked,
        reply: &mut Reply,
    ) -> Result<Result<T, String>, Refusal> {
        let said = loop {
            match self.early.remove(&asked.0) {
                Some(said) => break said,
                None => self.receive(reply)?,
            }
        };
        let name = self.process.name();
        Ok(said
            .and_then(|answer| read(answer.as_deref()))
            .map_err(|why| format!("{name}: {why}")))
    }

    /// Waits for the next thing that the server says by itself.
    ///
    /// # Errors
    /// The conversation is over.
    pub fn notice(&mut self) -> Result<Notice, Refusal> {
        loop {
            match self.notices.pop_front() {
                Some(notice) => return Ok(notice),
                None => self.receive(&mut |_, _, _| Word::Usual)?,
            }
        }
    }

    /// What the server has said by itself in the meantime. This does not wait: it is what came in front of
    /// the answers so far.
    pub fn notices(&mut self) -> impl Iterator<Item = Notice> {
        self.notices.drain(..)
    }

    /// Takes one message and puts it where it belongs.
    fn receive(&mut self, reply: &mut Reply) -> Result<(), Refusal> {
        if let Some(refusal) = &self.over {
            return Err(refusal.clone());
        }
        let message = match self.messages.recv() {
            Ok(Ok(message)) => message,
            Ok(Err(error)) if error.kind() == ErrorKind::InvalidData => {
                return Err(self.nonsense(&error.to_string()));
            }
            _ => return Err(self.gone()),
        };
        match (message.method, message.id) {
            (Some(method), Some(id)) => {
                let parameters = message.params.as_deref();
                let later = || Waiting {
                    id: id.clone(),
                    input: self.input.clone(),
                };
                return match reply(&method, parameters, &later) {
                    Word::Now(result) => self.write(answer(&id, &result)),
                    Word::Later => Ok(()),
                    Word::Usual => self.reply(&method, &id, parameters),
                };
            }
            (Some(method), None) => self.notices.push_back(Notice {
                method,
                parameters: message.params,
            }),
            (None, id) => {
                let said = message.error.map_or(Ok(message.result), |e| Err(e.message));
                let number = id.and_then(|id| id.get().trim_matches('"').parse().ok());
                match (number, said) {
                    (Some(number), said) => {
                        self.early.insert(number, said);
                    }
                    // It did not understand a question and cannot say which. Whoever waits for the answer
                    // would wait for ever.
                    (None, Err(why)) => return Err(self.nonsense(&why)),
                    (None, Ok(_)) => return Err(self.nonsense("an answer to no question")),
                }
            }
        }
        Ok(())
    }

    /// A question of the server, which may wait for the answer. We have nothing to say, and to most of these
    /// questions that is the usual answer. Whoever asks for settings then takes those it has itself.
    fn reply(
        &mut self,
        method: &str,
        id: &RawValue,
        parameters: Option<&RawValue>,
    ) -> Result<(), Refusal> {
        #[derive(Deserialize)]
        struct Settings {
            items: Vec<Value>,
        }
        let result = match method {
            "workspace/configuration" => {
                let wanted =
                    read::<Settings>(parameters).map_or(0, |settings| settings.items.len());
                vec![Value::Null; wanted].into()
            }
            _ => Value::Null,
        };
        self.send(&json!({ "jsonrpc": "2.0", "id": id, "result": result }))
    }

    fn send(&mut self, message: &impl Serialize) -> Result<(), Refusal> {
        if let Some(refusal) = &self.over {
            return Err(refusal.clone());
        }
        let body = serde_json::to_vec(message).expect("a message is plain data");
        self.write(body)
    }

    fn write(&mut self, body: Vec<u8>) -> Result<(), Refusal> {
        let sent = self.input.write(body);
        sent.map_err(|_| self.gone())
    }

    fn gone(&mut self) -> Refusal {
        let process = &self.process;
        self.over.get_or_insert_with(|| process.failure()).clone()
    }

    fn nonsense(&mut self, why: &str) -> Refusal {
        let message = format!(
            "`{}` does not keep to its protocol: {why}",
            self.process.name()
        );
        let refusal = Refusal::new(Reason::EngineFailed, message);
        self.over.get_or_insert(refusal).clone()
    }
}

/// Dart does not look at `jsonrpc`.
#[derive(Serialize)]
struct Question<'a, P> {
    jsonrpc: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<Value>,
    method: &'a str,
    params: P,
}

/// An answer of ours with a result that is JSON already.
fn answer(id: &RawValue, result: &[u8]) -> Vec<u8> {
    let begin = br#"{"jsonrpc":"2.0","id":"#;
    [begin, id.get().as_bytes(), br#","result":"#, result, b"}"].concat()
}

/// Nothing at all means the same as `null`.
fn read<T: DeserializeOwned>(json: Option<&RawValue>) -> Result<T, String> {
    let json = json.map_or("null", RawValue::get);
    serde_json::from_str(json).map_err(|error| format!("this has another form: {error}"))
}

/// The next message. What a program writes in between, a warning for example, is no part of the protocol and
/// is left out.
fn receive(from: &mut impl BufRead, protocol: Protocol) -> io::Result<Message> {
    let mut length = None;
    loop {
        let mut line = Vec::new();
        if from.read_until(b'\n', &mut line)? == 0 {
            return Err(ErrorKind::UnexpectedEof.into());
        }
        match protocol {
            // Without its end the line was cut off together with the program.
            Protocol::Dart if line.starts_with(b"{") && line.ends_with(b"\n") => {
                return message(&line);
            }
            Protocol::Dart => {}
            Protocol::LanguageServer => match (line.trim_ascii(), length) {
                (b"", Some(length)) => return body(from, length),
                (line, _) => length = content_length(line).or(length),
            },
        }
    }
}

fn message(json: &[u8]) -> io::Result<Message> {
    serde_json::from_slice(json).map_err(|error| io::Error::new(ErrorKind::InvalidData, error))
}

fn content_length(line: &[u8]) -> Option<u64> {
    let (name, value) = str::from_utf8(line).ok()?.split_once(':')?;
    let is_length = name.eq_ignore_ascii_case("content-length");
    is_length.then(|| value.trim().parse().ok())?
}

fn body(from: &mut impl BufRead, length: u64) -> io::Result<Message> {
    let mut body = Vec::new();
    from.take(length).read_to_end(&mut body)?;
    if body.len() as u64 != length {
        return Err(ErrorKind::UnexpectedEof.into());
    }
    message(&body)
}

#[cfg(test)]
mod tests;
