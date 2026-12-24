//! A conversation with `tsc --api`, the compiler as a program that answers questions about a project.
//!
//! While it works on a question that loads files it asks back for their texts and waits for nothing but them.
//! So such a question goes out alone, and only questions that load nothing are sent many at a time. There are
//! two ways to talk with it, see [`Talk`].

use std::collections::HashMap;
use std::io::{self, BufReader, ErrorKind, Read, Write};
use std::panic::resume_unwind;
use std::process::{ChildStdin, ChildStdout, Command};
use std::sync::mpsc;
use std::thread;

use oma_code_core::{Context, Process, Protocol, Reason, Refusal, Say, Server, Tool, Waiting};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::value::RawValue;

/// How we talk with the compiler.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Talk {
    /// One message after the other. The compiler answers in the order of the questions, and it asks for one
    /// text at a time.
    InTurn,
    /// Everybody at the same time. The compiler asks for many texts at once, so it loads a large project
    /// sooner. It would work on many questions at once, too, and then chance would decide which one comes
    /// first: so each of them waits for the answer to the last one. It writes no syntax trees then.
    Overlapping,
}

/// Kinds of messages.
const QUESTION: u8 = 1;
const TEXT: u8 = 2;
const ANSWER: u8 = 4;
const ERROR: u8 = 5;
const WANTS_TEXT: u8 = 6;

/// So much fits into an empty pipe on every system.
const FITS: usize = 4096;

/// Why a step has no result.
#[derive(Debug)]
pub enum Failure {
    /// The question is over: a limit is reached, or the compiler is not there or ended.
    Refused(Refusal),
    /// The compiler fails at this. It can still answer others.
    Unexpected(String),
}

impl From<Refusal> for Failure {
    fn from(refusal: Refusal) -> Self {
        Self::Refused(refusal)
    }
}

impl From<Failure> for Refusal {
    fn from(failure: Failure) -> Self {
        match failure {
            Failure::Refused(refusal) => refusal,
            Failure::Unexpected(message) => Self::new(Reason::EngineFailed, message),
        }
    }
}

/// A result for each of many questions. A text says why the compiler has no answer to one of them.
pub type Each<T> = Vec<Result<T, String>>;

/// A question to the compiler, ready to send, and how its answer is read.
pub struct Request<T> {
    message: Vec<u8>,
    read: fn(Vec<u8>) -> Result<T, String>,
}

impl<T: DeserializeOwned> Request<T> {
    pub fn new(method: &str, parameters: &impl Serialize) -> Self {
        Self::with(method, parameters, |answer| {
            // Without a text the compiler says that there is nothing.
            let json = if answer.is_empty() { b"null" } else { &*answer };
            serde_json::from_slice(json).map_err(|error| error.to_string())
        })
    }
}

impl<T> Request<T> {
    /// For an answer that is not JSON.
    pub fn with(
        method: &str,
        parameters: &impl Serialize,
        read: fn(Vec<u8>) -> Result<T, String>,
    ) -> Self {
        let parameters = serde_json::to_vec(parameters).expect("parameters are plain data");
        Self {
            message: message(QUESTION, method.as_bytes(), &parameters),
            read,
        }
    }

    /// Two requests with the same bytes have the same answer as long as nothing is loaded.
    pub fn bytes(&self) -> &[u8] {
        &self.message
    }

    /// What an answer says that came to the same request without being read.
    pub fn read_bytes(&self, answer: &[u8]) -> Result<T, String> {
        (self.read)(answer.to_vec())
    }

    /// The same request for whoever wants the answer as it came.
    pub fn raw(self) -> Request<Vec<u8>> {
        Request {
            message: self.message,
            read: Ok,
        }
    }

    fn read(&self, answer: Message) -> Result<T, String> {
        let method = String::from_utf8_lossy(&answer.method).into_owned();
        let failed = |why: &str| format!("tsc, {method}: {why}");
        match answer.kind {
            ANSWER => (self.read)(answer.payload).map_err(|why| failed(&why)),
            ERROR => {
                // A panic comes with everything that led to it; its first line says what it was.
                let message = String::from_utf8_lossy(&answer.payload);
                Err(failed(message.lines().next().unwrap_or_default()))
            }
            other => Err(failed(&format!("an answer of the kind {other}"))),
        }
    }
}

/// The running compiler. It ends when this is dropped.
pub enum Api {
    InTurn(Turns),
    Overlapping(Server),
    /// It was ended before its time.
    Ended,
}

impl Api {
    /// Starts the compiler in the root of the project. It loads nothing yet, and nobody waits for it.
    /// `usual_mb` is the memory that it normally needs for what it will load.
    pub fn start(context: &Context, talk: Talk, usual_mb: u32) -> Result<Self, Refusal> {
        let mut command = Command::new(context.tool(Tool::Tsc)?);
        command
            .args(["--api", "--callbacks", "readFile", "--cwd"])
            .arg(context.root().path())
            .current_dir(context.root().path())
            // It lives for one question, so it collects no garbage before it gets large.
            .envs([
                ("GOMAXPROCS", "8"),
                ("GOGC", "off"),
                ("GOMEMLIMIT", "600MiB"),
            ]);
        if talk == Talk::Overlapping {
            command.arg("--async");
            let server = Server::start(context, command, usual_mb, Protocol::LanguageServer)?;
            return Ok(Self::Overlapping(server));
        }
        let started = context.start(command, usual_mb)?;
        Ok(Self::InTurn(Turns {
            process: Ok(started.process),
            input: started.input,
            output: BufReader::with_capacity(1 << 16, started.output),
        }))
    }

    /// Memory for a step that needs more than the compiler was started for. `false`: others wait for it, so
    /// this one has to end and a new one has to wait, too.
    pub fn reserve(&self, usual_mb: u32) -> bool {
        let process = self.process();
        process.is_some_and(|process| process.reserve(usual_mb))
    }

    /// The same for a compiler that has loaded nothing yet: it waits for its turn.
    pub fn wait_for_memory(&self, usual_mb: u32) -> Result<(), Refusal> {
        let process = self.process();
        process.map_or(Ok(()), |process| process.wait_for_memory(usual_mb))
    }

    pub fn process(&self) -> Option<&Process> {
        match self {
            Self::InTurn(turns) => turns.process.as_ref().ok(),
            Self::Overlapping(server) => Some(server.process()),
            Self::Ended => None,
        }
    }

    /// Ends the compiler before its time.
    pub fn end(&mut self) {
        *self = Self::Ended;
    }

    /// Asks one question. `text` gives the texts of files that are not as on the disk for this compiler.
    pub fn ask<T, S: AsRef<str>>(
        &mut self,
        request: &Request<T>,
        mut text: impl FnMut(&str) -> Option<S>,
    ) -> Result<T, Failure> {
        let text = |path: &[u8]| {
            let path: String = serde_json::from_slice(path).ok()?;
            let text = text(&path)?;
            let content = text.as_ref();
            Some(serde_json::to_vec(&Content { content }).expect("a text is plain data"))
        };
        let answer = match self {
            Self::InTurn(turns) => turns.ask(&request.message, text)?,
            Self::Overlapping(server) => {
                let mut text = text;
                ask_overlapping(server, &request.message, |path, _| {
                    text(path).map_or(Say::Usual, Say::Now)
                })?
            }
            Self::Ended => {
                let nobody = "the compiler was ended before its time";
                return Err(Refusal::new(Reason::Internal, nobody).into());
            }
        };
        request.read(answer).map_err(Failure::Unexpected)
    }

    /// Asks one question while `rest` finds out the texts of the files that are `late`.
    pub fn ask_while<T, S: AsRef<str>>(
        &mut self,
        request: &Request<T>,
        mut text: impl FnMut(&str) -> Option<S> + Send,
        is_late: impl Fn(&str) -> bool + Send,
        rest: impl FnOnce() -> Result<HashMap<String, String>, Refusal>,
    ) -> Result<T, Failure> {
        let Self::Overlapping(server) = self else {
            panic!("only one that overlaps");
        };
        let (tell, wanted) = mpsc::channel::<(String, Waiting)>();
        let question = &*request.message;
        let answer = thread::scope(|scope| {
            let loads = scope.spawn(move || {
                ask_overlapping(server, question, |path, later| {
                    let Ok(path) = serde_json::from_slice::<String>(path) else {
                        return Say::Usual;
                    };
                    if is_late(&path) {
                        let _ = tell.send((path, later()));
                        return Say::Later;
                    }
                    let content = |text: S| {
                        let content = text.as_ref();
                        serde_json::to_vec(&Content { content }).expect("a text is plain data")
                    };
                    text(&path).map_or(Say::Usual, |text| Say::Now(content(text)))
                })
            });
            let rest = rest();
            // This ends with the conversation.
            for (path, waiting) in wanted {
                let content = rest.as_ref().ok().and_then(|rest| rest.get(&path));
                let content = content.map_or("", String::as_str);
                waiting.answer(&serde_json::to_vec(&Content { content }).expect("plain data"));
            }
            let answer = loads.join().unwrap_or_else(|panic| resume_unwind(panic));
            rest.and(answer)
        })?;
        request.read(answer).map_err(Failure::Unexpected)
    }

    /// Asks many questions that make the compiler read no file. Each has a result of its own.
    pub fn ask_all<T>(&mut self, requests: &[Request<T>]) -> Result<Each<T>, Refusal> {
        if let Self::InTurn(turns) = self {
            return turns.ask_all(requests);
        }
        let one_by_one = requests
            .iter()
            .map(|request| match self.ask(request, |_| None::<&str>) {
                Ok(answer) => Ok(Ok(answer)),
                Err(Failure::Unexpected(why)) => Ok(Err(why)),
                Err(Failure::Refused(refusal)) => Err(refusal),
            });
        one_by_one.collect()
    }
}

/// Asks one question in JSON-RPC. `text` gets the path of a file in JSON and gives what is said about it.
fn ask_overlapping(
    server: &mut Server,
    question: &[u8],
    mut text: impl FnMut(&[u8], &dyn Fn() -> Waiting) -> Say,
) -> Result<Message, Refusal> {
    let mut message = receive(&mut &*question).expect("we have written it");
    let method = String::from_utf8_lossy(&message.method);
    let parameters: &RawValue =
        serde_json::from_slice(&message.payload).expect("parameters are JSON");
    let asked = server.ask(&method, parameters)?;
    // It asks back for nothing but texts.
    let answer = server.answer_after::<Box<RawValue>>(asked, &mut |_, path, later| {
        text(path.map_or("null", RawValue::get).as_bytes(), later)
    })?;
    (message.kind, message.payload) = match answer {
        Ok(answer) => (ANSWER, answer.get().into()),
        // Every message gets the name of the program in front.
        Err(why) => (ERROR, why.trim_start_matches("tsc: ").into()),
    };
    Ok(message)
}

/// A conversation where one waits for the other. A message is a tuple in MessagePack: its kind, the name of a
/// method, and a JSON text.
pub struct Turns {
    /// What became of the compiler, after a mistake in the conversation: nobody knows then what the next message
    /// means.
    process: Result<Process, Refusal>,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
}

impl Turns {
    fn ask(
        &mut self,
        question: &[u8],
        mut text: impl FnMut(&[u8]) -> Option<Vec<u8>>,
    ) -> Result<Message, Refusal> {
        let mut talk = || {
            self.input.write_all(question)?;
            loop {
                let next = receive(&mut self.output)?;
                if next.kind != WANTS_TEXT {
                    return Ok(next);
                }
                let content = text(&next.payload).unwrap_or(b"null".to_vec());
                self.input
                    .write_all(&message(TEXT, &next.method, &content))?;
            }
        };
        let answer = talk();
        answer.map_err(|error| self.broken(&error))
    }

    fn ask_all<T>(&mut self, requests: &[Request<T>]) -> Result<Each<T>, Refusal> {
        let messages: Vec<_> = requests.iter().map(|request| &*request.message).collect();
        let messages = messages.concat();
        let Self {
            process,
            input,
            output,
            ..
        } = self;
        let mut receive_all = || -> io::Result<Vec<_>> {
            let answers = requests.iter().map(|_| receive(output));
            // When the compiler stays while nobody reads, whoever writes to it waits forever.
            answers
                .collect::<Result<_, _>>()
                .inspect_err(|error| end(process, error))
        };
        let answers = if messages.len() <= FITS {
            input.write_all(&messages).and_then(|()| receive_all())
        } else {
            // The compiler answers the first ones while the last are still on their way to it. If nobody
            // read these answers, both sides would wait for each other.
            std::thread::scope(|scope| {
                // It fails only when the compiler is gone, and then there are answers missing, too.
                scope.spawn(|| input.write_all(&messages));
                receive_all()
            })
        };
        let answers = answers.map_err(|error| self.broken(&error))?;
        let pairs = requests.iter().zip(answers);
        Ok(pairs
            .map(|(request, answer)| request.read(answer))
            .collect())
    }

    /// The conversation cannot go on, and this is why.
    fn broken(&mut self, error: &io::Error) -> Refusal {
        end(&mut self.process, error);
        let known = self.process.as_ref().err();
        known.expect("it has just been ended").clone()
    }
}

/// Ends the compiler because of a mistake in the conversation. The first reason counts.
fn end(process: &mut Result<Process, Refusal>, error: &io::Error) {
    let Ok(running) = process else { return };
    *process = Err(match error.kind() {
        ErrorKind::InvalidData => Refusal::new(Reason::EngineFailed, format!("tsc: {error}")),
        // It ended by itself, or at a limit of the question.
        _ => running.failure(),
    });
}

#[derive(Serialize)]
struct Content<'a> {
    content: &'a str,
}

struct Message {
    kind: u8,
    method: Vec<u8>,
    payload: Vec<u8>,
}

/// A list of three in MessagePack: a small number and two byte strings.
const TUPLE: u8 = 0x93;
const BYTES_8: u8 = 0xC4;
const BYTES_16: u8 = 0xC5;
const BYTES_32: u8 = 0xC6;

fn message(kind: u8, method: &[u8], payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(method.len() + payload.len() + 12);
    out.extend([TUPLE, kind]);
    for bytes in [method, payload] {
        let length = u32::try_from(bytes.len()).expect("no message has 4 GiB");
        match length.to_be_bytes() {
            [0, 0, 0, a] => out.extend([BYTES_8, a]),
            [0, 0, a, b] => out.extend([BYTES_16, a, b]),
            [a, b, c, d] => out.extend([BYTES_32, a, b, c, d]),
        }
        out.extend(bytes);
    }
    out
}

fn receive(from: &mut impl Read) -> io::Result<Message> {
    let [tuple, kind] = array(from)?;
    if tuple != TUPLE {
        return Err(io::Error::new(ErrorKind::InvalidData, "this is no message"));
    }
    Ok(Message {
        kind,
        method: bytes(from)?,
        payload: bytes(from)?,
    })
}

fn bytes(from: &mut impl Read) -> io::Result<Vec<u8>> {
    let length = match array(from)? {
        [BYTES_8] => u32::from(u8::from_be_bytes(array(from)?)),
        [BYTES_16] => u32::from(u16::from_be_bytes(array(from)?)),
        [BYTES_32] => u32::from_be_bytes(array(from)?),
        _ => return Err(io::Error::new(ErrorKind::InvalidData, "these are no bytes")),
    };
    let mut out = Vec::new();
    from.take(length.into()).read_to_end(&mut out)?;
    if out.len() < length as usize {
        return Err(ErrorKind::UnexpectedEof.into());
    }
    Ok(out)
}

fn array<const N: usize>(from: &mut impl Read) -> io::Result<[u8; N]> {
    let mut out = [0; N];
    from.read_exact(&mut out)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use oma_code_core::testing::Project;
    use serde_json::{Value, json};

    use super::*;

    const BOTH: [Talk; 2] = [Talk::InTurn, Talk::Overlapping];

    const NOTHING: fn(&str) -> Option<&'static str> = |_| None;

    /// Opens a config and gives the parameters that every question about its files has.
    fn open(api: &mut Api, context: &Context, text: impl FnMut(&str) -> Option<String>) -> Value {
        let config = format!("{}/tsconfig.json", context.root().path().display());
        let request = Request::<Value>::new("updateSnapshot", &json!({ "openProjects": [config] }));
        let answer = api.ask(&request, text).unwrap();
        json!({ "snapshot": answer["snapshot"], "project": answer["projects"][0]["id"] })
    }

    fn symbol_at(program: &Value, file: &str, position: usize) -> Request<Value> {
        let mut parameters = program.clone();
        parameters["file"] = file.into();
        parameters["position"] = position.into();
        Request::new("getSymbolAtPosition", &parameters)
    }

    #[test]
    fn a_question_and_its_answer() {
        let project = Project::new(&[("tsconfig.json", "{}"), ("a.ts", "export const total = 1;")]);
        for talk in BOTH {
            let context = project.context();
            let mut api = Api::start(&context, talk, 25).unwrap();
            let file = format!("{}/a.ts", context.root().path().display());
            let program = open(&mut api, &context, |path| {
                // The compiler gets a text that is not the one on the disk.
                path.ends_with("a.ts")
                    .then(|| "/* é🚀 */ let other = 2;".to_owned())
            });
            let symbol = api.ask(&symbol_at(&program, &file, 14), NOTHING).unwrap();
            assert_eq!(symbol["name"], "other");
            let nothing = api.ask(&symbol_at(&program, &file, 2), NOTHING).unwrap();
            assert_eq!(nothing, Value::Null);
        }
    }

    /// More than fits into the pipes in both directions.
    #[test]
    fn many_questions_at_a_time() {
        let names: Vec<_> = (0..3000).map(|n| format!("name{n:04}")).collect();
        let text: String = names.iter().map(|name| format!("let {name};\n")).collect();
        let project = Project::new(&[("tsconfig.json", "{}"), ("a.ts", &text)]);
        for talk in BOTH {
            let context = project.context();
            let mut api = Api::start(&context, talk, 25).unwrap();
            let file = format!("{}/a.ts", context.root().path().display());
            let program = open(&mut api, &context, |_| None);
            let requests: Vec<_> = (0..names.len())
                .map(|n| symbol_at(&program, &file, 14 * n + 4))
                .collect();
            let found = api.ask_all(&requests).unwrap();
            let symbols = found.iter().map(|symbol| symbol.as_ref().unwrap());
            assert!(symbols.map(|symbol| &symbol["name"]).eq(&names));
            assert_eq!(api.ask_all(&requests[..3]).unwrap(), found[..3]);
            assert_eq!(api.ask_all::<Value>(&[]).unwrap(), []);
        }
    }

    #[test]
    fn a_question_that_fails() {
        let project = Project::new(&[("tsconfig.json", "{}"), ("a.ts", "let a;")]);
        let messages = BOTH.map(|talk| {
            let context = project.context();
            let mut api = Api::start(&context, talk, 25).unwrap();
            let program = open(&mut api, &context, |_| None);
            let wrong = Request::<Value>::new("noSuchMethod", &program);
            let Failure::Unexpected(message) = api.ask(&wrong, NOTHING).unwrap_err() else {
                panic!("no limit is reached");
            };
            // The conversation goes on, and the others have their answers.
            let file = format!("{}/a.ts", context.root().path().display());
            let right = symbol_at(&program, &file, 4);
            let both = api.ask_all(&[wrong, right]).unwrap();
            assert_eq!(both[0], Err(message.clone()));
            assert_eq!(both[1].as_ref().unwrap()["name"], "a");
            message
        });
        assert!(
            messages[0].starts_with("tsc, noSuchMethod: "),
            "{messages:?}"
        );
        assert_eq!(messages[0], messages[1]);
    }

    #[test]
    fn a_compiler_that_is_gone() {
        let project = Project::new(&[("tsconfig.json", "{}"), ("a.ts", "let a;")]);
        for talk in BOTH {
            let context = project.context();
            let mut api = Api::start(&context, talk, 25).unwrap();
            let program = open(&mut api, &context, |_| None);
            assert!(api.reserve(25));
            kill(api.process().unwrap().id());
            let requests = vec![0; 5000];
            let requests: Vec<_> = requests
                .iter()
                .map(|_| symbol_at(&program, "/a.ts", 4))
                .collect();
            for few in [5000, 1] {
                let refusal = api.ask_all(&requests[..few]).unwrap_err();
                assert_eq!(refusal.reason, Reason::EngineFailed);
                assert!(refusal.message.contains("`tsc` ended"), "{refusal:?}");
            }
            api.end();
            let refusal = api.ask_all(&requests[..1]).unwrap_err();
            assert_eq!(refusal.reason, Reason::Internal);
            assert!(!api.reserve(25));
        }
    }

    /// As the system does when it needs the memory.
    fn kill(id: u32) {
        let mut command = if cfg!(windows) {
            let mut command = Command::new("taskkill");
            command.args(["/F", "/PID"]);
            command
        } else {
            let mut command = Command::new("kill");
            command.arg("-KILL");
            command
        };
        assert!(command.arg(id.to_string()).status().unwrap().success());
    }

    #[test]
    fn a_message_of_every_length() {
        for length in [0, 1, 255, 256, 65_535, 65_536] {
            let payload = vec![b'x'; length];
            let sent = message(QUESTION, b"method", &payload);
            let got = receive(&mut &*sent).unwrap();
            assert_eq!((got.kind, &*got.method), (QUESTION, &b"method"[..]));
            assert_eq!(got.payload, payload);
            let cut = &sent[..sent.len() - 1];
            assert_eq!(
                receive(&mut &*cut).err().map(|error| error.kind()),
                Some(ErrorKind::UnexpectedEof)
            );
        }
        assert!(receive(&mut &b"Content-Length: 3"[..]).is_err());
    }
}
