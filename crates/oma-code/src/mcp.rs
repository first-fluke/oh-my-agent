//! The server that coding agents talk to: `oma-code mcp`, with the Model Context Protocol over its standard
//! input and output.
//!
//! It only hands questions on. Each one gets a process of its own, so whatever a question takes is gone with
//! it, and a crash costs one answer and not the session. The server keeps the input of this process open as
//! long as somebody wants the answer, and the process ends when its input does: because the host cancels the
//! question or closes our input, and also when we are killed, because then the system closes it. What the
//! process has started ends with it in the same way.

use std::collections::BTreeMap;
use std::io::{self, BufRead, BufReader, Write};
use std::process::{self, ChildStdin, Command, Stdio};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use oma_code_core::{Question, Reason, Refusal, Reply, spawn};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::VERSION;
use crate::answer::{Experts, Results};
use crate::offers::{INSTRUCTIONS, OFFERS, Offer};
use crate::respond::{Options, print, respond};
use crate::text::text;

/// Since this version each request says for itself which version it speaks.
const PROTOCOL: &str = "2026-07-28";

/// The versions in which a session begins with `initialize`. Who asks there for one that nobody knows here
/// gets the first of these.
const EARLIER: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

/// The tools change only with the program. In milliseconds.
const FRESH: u32 = 3_600_000;

/// Many hosts give a tool 60 seconds. Whoever says something later is not heard, and the model only learns
/// that it failed.
pub const PATIENCE: Duration = Duration::from_secs(55);

/// What the process of a question writes: one line with this.
#[derive(Debug, Serialize, Deserialize)]
struct Said {
    text: String,
    refused: bool,
}

impl Said {
    fn new(question: Option<&Question>, reply: &Reply<Results>) -> Self {
        let mut text = text(question, reply);
        if let Reply::Refused { reason, .. } = reply
            && [Reason::NotInstalled, Reason::Internal].contains(reason)
        {
            // An update can take away what a running server needs, or put something else in its place.
            text.push_str("If OMA was updated during this session, restart the session.\n");
        }
        Self {
            text,
            refused: matches!(reply, Reply::Refused { .. }),
        }
    }

    fn refusal(reason: Reason, message: String) -> Self {
        Self::new(None, &Refusal::new(reason, message).into())
    }

    fn line(&self) -> String {
        json!(self).to_string()
    }
}

/// The process of one question. `server` is the version of the server that started it.
///
/// # Errors
/// The reply cannot be written.
pub fn call(server: &str, options: &Options, experts: &dyn Experts) -> Result<u8, String> {
    let mut line = String::new();
    // Less than a whole question is none, and that comes out below.
    let _ = io::stdin().read_line(&mut line);
    thread::spawn(|| {
        // There is nothing more to read. This waits until nobody wants the answer any more.
        let _ = io::copy(&mut io::stdin().lock(), &mut io::sink());
        process::exit(0);
    });
    let why = match serde_json::from_str::<Question>(&line) {
        _ if server != VERSION => {
            format!("this is oma-code {VERSION}, and the session began with {server}")
        }
        Err(error) => format!("this is no question: {error}"),
        Ok(question) => {
            let known = question.clone();
            let form = move |reply: &_| (Said::new(Some(&known), reply).line(), 0);
            let options = Options {
                // Whoever says how much time a question has knows the host.
                patience: options.time.is_none().then_some(PATIENCE),
                ..options.clone()
            };
            return respond(&question, &options, experts, form);
        }
    };
    print(&Said::refusal(Reason::Internal, why).line()).map(|()| 0)
}

/// How the server works with its processes.
pub struct Processes<S> {
    /// The command for a question that has waited so long already.
    pub start: S,
    /// So many run at a time.
    pub most: usize,
    /// So long a question waits until there is room.
    pub patience: Duration,
}

/// Talks to a host until it closes `input`.
///
/// # Errors
/// The input cannot be read.
pub fn serve<S>(
    input: impl BufRead,
    output: impl Write + Send + 'static,
    processes: Processes<S>,
) -> io::Result<()>
where
    S: Fn(Duration) -> Command + Send + Sync + 'static,
{
    let server = Arc::new(Server {
        processes,
        output: Mutex::new(Box::new(output)),
        table: Mutex::default(),
        changed: Condvar::new(),
    });
    let mut heard = Ok(());
    for line in input.split(b'\n') {
        match line {
            Ok(line) if line.trim_ascii().is_empty() => {}
            Ok(line) => server.hear(&line),
            Err(error) => {
                heard = Err(error);
                break;
            }
        }
    }
    server.table().open.clear();
    server.changed.notify_all();
    heard
}

struct Server<S> {
    processes: Processes<S>,
    output: Mutex<Box<dyn Write + Send>>,
    table: Mutex<Table>,
    /// Somebody can go on: there is room, or a question is not wanted any more.
    changed: Condvar,
}

impl<S> Server<S> {
    fn table(&self) -> MutexGuard<'_, Table> {
        self.table.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[derive(Default)]
struct Table {
    /// The questions that have no answer yet, in the order in which they came.
    open: BTreeMap<u64, Open>,
    /// So many questions have come.
    count: u64,
    /// So many processes work on an answer. Those that have given it and still tidy up do not count.
    running: usize,
}

/// A place among the processes that work on an answer. When it is dropped the next question gets it.
struct Room<'s, S>(&'s Server<S>);

impl<S> Drop for Room<'_, S> {
    fn drop(&mut self) {
        self.0.table().running -= 1;
        self.0.changed.notify_all();
    }
}

struct Open {
    /// What the host calls it.
    id: Value,
    waits: bool,
    /// The process ends when this is dropped.
    input: Option<ChildStdin>,
}

/// Who waits for an answer, and in which form.
struct Request {
    id: Value,
    /// It speaks [`PROTOCOL`].
    modern: bool,
}

#[derive(Deserialize)]
struct Message {
    /// Without one nobody waits for an answer.
    id: Option<Value>,
    method: String,
    #[serde(default)]
    params: Value,
}

/// The errors of the protocol. What is wrong with a question is an answer, because the model can do something
/// about it.
mod code {
    pub const NO_JSON: i32 = -32700;
    pub const NO_REQUEST: i32 = -32600;
    pub const NO_METHOD: i32 = -32601;
    pub const WRONG_PARAMS: i32 = -32602;
    pub const OTHER_VERSION: i32 = -32022;
}

impl<S: Fn(Duration) -> Command + Send + Sync + 'static> Server<S> {
    fn hear(self: &Arc<Self>, line: &[u8]) {
        let message = match serde_json::from_slice::<Value>(line) {
            Ok(message) => message,
            Err(error) => return self.fail(&Value::Null, code::NO_JSON, &error.to_string()),
        };
        let Ok(message) = serde_json::from_value::<Message>(message) else {
            return self.fail(&Value::Null, code::NO_REQUEST, "this is no request");
        };
        let Some(id) = message.id else {
            if message.method == "notifications/cancelled" {
                self.cancel(&message.params["requestId"]);
            }
            return;
        };
        let meta = &message.params["_meta"];
        let version = &meta["io.modelcontextprotocol/protocolVersion"];
        let modern = !version.is_null();
        if modern && version != PROTOCOL {
            let data = json!({ "supported": [PROTOCOL], "requested": version });
            return self.write(&json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": {
                    "code": code::OTHER_VERSION,
                    "message": "Unsupported protocol version",
                    "data": data,
                },
            }));
        }
        if modern && !meta["io.modelcontextprotocol/clientCapabilities"].is_object() {
            let message = "`io.modelcontextprotocol/clientCapabilities` is missing in `_meta`";
            return self.fail(&id, code::WRONG_PARAMS, message);
        }
        let request = Request { id, modern };
        match message.method.as_str() {
            "initialize" => {
                let mut versions = EARLIER.iter();
                let asked = &message.params["protocolVersion"];
                let version = versions.find(|version| asked == **version);
                self.reply(
                    &request,
                    json!({
                        "protocolVersion": version.unwrap_or(&EARLIER[0]),
                        "capabilities": { "tools": {} },
                        "serverInfo": this(),
                        "instructions": INSTRUCTIONS,
                    }),
                );
            }
            "ping" => self.reply(&request, json!({})),
            "server/discover" => self.reply(
                &request,
                json!({
                    "supportedVersions": [PROTOCOL],
                    "capabilities": { "tools": {} },
                    "instructions": INSTRUCTIONS,
                    "ttlMs": FRESH,
                    "cacheScope": "public",
                }),
            ),
            "tools/list" => {
                let tools: Vec<_> = OFFERS.iter().map(Offer::tool).collect();
                self.reply(
                    &request,
                    json!({ "tools": tools, "ttlMs": FRESH, "cacheScope": "public" }),
                );
            }
            "tools/call" => self.call(request, message.params),
            other => self.fail(
                &request.id,
                code::NO_METHOD,
                &format!("no method `{other}`"),
            ),
        }
    }

    fn call(self: &Arc<Self>, request: Request, mut params: Value) {
        let Some(offer) = params["name"].as_str().and_then(Offer::find) else {
            let message = format!("Unknown tool: {}", params["name"]);
            return self.fail(&request.id, code::WRONG_PARAMS, &message);
        };
        let question = match offer.question(params["arguments"].take()) {
            Ok(question) => question,
            Err(refusal) => return self.say(&request, &Said::new(None, &refusal.into())),
        };
        let mut table = self.table();
        table.count += 1;
        let number = table.count;
        let open = Open {
            id: request.id.clone(),
            waits: true,
            input: None,
        };
        table.open.insert(number, open);
        drop(table);
        let server = self.clone();
        thread::spawn(move || server.answer(number, &request, &question));
    }

    /// The host does not want this answer any more, so it gets none.
    fn cancel(&self, id: &Value) {
        self.table().open.retain(|_, open| open.id != *id);
        self.changed.notify_all();
    }

    fn answer(&self, number: u64, request: &Request, question: &Question) {
        let begin = Instant::now();
        if let Some(room) = self.wait(number, begin) {
            self.run(number, begin.elapsed(), request, question, room);
        } else if self.table().open.remove(&number).is_some() {
            let message = format!(
                "it has waited for {} s, because {} other questions are being answered",
                self.processes.patience.as_secs(),
                self.processes.most
            );
            self.say(request, &Said::refusal(Reason::Busy, message));
            self.changed.notify_all();
        }
    }

    /// Waits for its turn and takes a place among the processes. None: there is none in time, or nobody wants
    /// the answer any more.
    fn wait(&self, number: u64, begin: Instant) -> Option<Room<'_, S>> {
        let mut table = self.table();
        loop {
            let next = table.open.iter().find(|(_, open)| open.waits);
            let next = next.map(|(number, _)| *number);
            if next == Some(number) && table.running < self.processes.most {
                table.running += 1;
                if let Some(open) = table.open.get_mut(&number) {
                    open.waits = false;
                }
                // There can be room for the next one as well.
                self.changed.notify_all();
                return Some(Room(self));
            }
            let left = self.processes.patience.saturating_sub(begin.elapsed());
            if left.is_zero() || !table.open.contains_key(&number) {
                return None;
            }
            let woken = self.changed.wait_timeout(table, left);
            (table, _) = woken.unwrap_or_else(PoisonError::into_inner);
        }
    }

    fn run(
        &self,
        number: u64,
        waited: Duration,
        request: &Request,
        question: &Question,
        room: Room<'_, S>,
    ) {
        let mut command = (self.processes.start)(waited);
        command.stdin(Stdio::piped()).stdout(Stdio::piped());
        let mut process = match spawn(&mut command) {
            Ok(process) => process,
            Err(error) => {
                let program = command.get_program().display();
                let why = format!("{program} does not start: {error}");
                if self.table().open.remove(&number).is_some() {
                    self.say(request, &Said::refusal(Reason::NotInstalled, why));
                }
                return;
            }
        };
        if let Some(mut input) = process.stdin.take() {
            // One that ends before it has read this gives no answer either, and that is noticed below.
            let _ = writeln!(input, "{}", json!(question));
            match self.table().open.get_mut(&number) {
                Some(open) => open.input = Some(input),
                None => drop(input),
            }
        }
        let output = process.stdout.take().map(BufReader::new);
        let mut lines = output
            .into_iter()
            .flat_map(BufRead::lines)
            .map_while(Result::ok);
        let said = lines.find_map(|line| serde_json::from_str::<Said>(&line).ok());
        // From here on nobody can cancel it. The process has its input until it is done: it can tidy up.
        let open = self.table().open.remove(&number);
        if let (Some(_), Some(said)) = (&open, &said) {
            self.say(request, said);
        }
        drop(room);
        let ended = process.wait();
        if let (Some(_), None) = (&open, &said) {
            let how = ended.map_or_else(|error| error.to_string(), |status| status.to_string());
            let why = format!("the process of this question ended without an answer, {how}");
            self.say(request, &Said::refusal(Reason::Internal, why));
        }
    }

    fn say(&self, request: &Request, said: &Said) {
        let content = json!([{ "type": "text", "text": said.text }]);
        self.reply(
            request,
            json!({ "content": content, "isError": said.refused }),
        );
    }

    fn reply(&self, request: &Request, mut result: Value) {
        if request.modern {
            result["resultType"] = "complete".into();
            result["_meta"] = json!({ "io.modelcontextprotocol/serverInfo": this() });
        }
        self.write(&json!({ "jsonrpc": "2.0", "id": request.id, "result": result }));
    }

    fn fail(&self, id: &Value, code: i32, message: &str) {
        let error = json!({ "code": code, "message": message });
        self.write(&json!({ "jsonrpc": "2.0", "id": id, "error": error }));
    }

    /// A host that does not listen any more closes our input as well, so nothing has to happen here.
    fn write(&self, message: &Value) {
        let mut output = self.output.lock().unwrap_or_else(PoisonError::into_inner);
        let written = output.write_all(format!("{message}\n").as_bytes());
        let _ = written.and_then(|()| output.flush());
    }
}

fn this() -> Value {
    json!({ "name": "oma-code", "version": VERSION })
}

#[cfg(test)]
mod tests;
