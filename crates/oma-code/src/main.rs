//! Answers questions about the code of a project and leaves nothing running: one question in the arguments or
//! with `ask`, or many of a coding agent with `mcp`.

mod answer;
mod arguments;
mod mcp;
mod offers;
mod project;
mod respond;
mod text;
#[cfg(target_os = "macos")]
mod unwatched;

use std::ffi::OsString;
use std::io::{IsTerminal, Read};
use std::process::ExitCode;
use std::thread;
use std::time::Duration;

use oma_code_core::{
    Answer, Body, Context, Engine, Language, ProjectPath, Question, Reason, Refusal, Reply, Symbol,
    with_room,
};

use crate::answer::{Experts, Results};
use crate::arguments::{Command, command, help};
use crate::respond::{Options, print, respond};
use crate::text::text;

/// The allocator of musl serves one thread at a time, and a question about symbols takes two to six times as
/// long with it. This one takes its place, also for the C code of the parsers. It would ask Linux for pages of 2 MB, and
/// then a question needs twice the memory for a few percent of its time: `no_thp` in `Cargo.toml` leaves that out.
#[cfg(target_env = "musl")]
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Those of the libraries in this program. `crates/README.md` says how the file is made.
const LICENSES: &str = include_str!("../third-party-licenses.txt");

/// More is no question. The longest part of one is the earlier text of a file.
const LARGEST_QUESTION: u64 = 16 * 1024 * 1024;

/// The crates of this workspace.
struct Crates;

impl Experts for Crates {
    fn engine(&self, language: Language) -> &dyn Engine {
        match language {
            Language::TypeScript => &oma_code_typescript::TypeScript,
            Language::Python => &oma_code_python::Python,
            Language::Dart => &oma_code_dart::Dart,
        }
    }

    fn outline(&self, context: &Context, path: &ProjectPath) -> Answer<Vec<Symbol>> {
        oma_code_syntax::outline(context, path)
    }

    fn find(
        &self,
        context: &Context,
        name: &str,
        within: Option<&ProjectPath>,
    ) -> Answer<Vec<Symbol>> {
        oma_code_syntax::find(context, name, within)
    }

    fn body(
        &self,
        context: &Context,
        path: &ProjectPath,
        name: &str,
        line: Option<u32>,
    ) -> Answer<Vec<Body>> {
        oma_code_syntax::body(context, path, name, line)
    }
}

/// Lets reading and writing wait again. Node hands over streams where both fail instead when it becomes this
/// program, as in `oma bridge`.
#[cfg(unix)]
fn let_streams_wait() -> std::io::Result<()> {
    use std::io::{stderr, stdin, stdout};
    use std::os::{fd::AsFd, unix::net::UnixStream};

    let (input, output, errors) = (stdin(), stdout(), stderr());
    for stream in [input.as_fd(), output.as_fd(), errors.as_fd()] {
        // It holds for every copy of a stream. Only the type here says that it is a socket.
        UnixStream::from(stream.try_clone_to_owned()?).set_nonblocking(false)?;
    }
    Ok(())
}

/// Takes the settings out of the environment that the compiler of TypeScript reads, like `TSRS_FAST`. Somebody sets
/// them for builds of their own, and here they would change what it finds.
fn forget_settings() {
    let set = std::env::vars_os().map(|(name, _)| name);
    let is_setting = |name: &OsString| {
        let name = name.to_ascii_uppercase();
        name.as_encoded_bytes().starts_with(b"TSRS_")
    };
    for name in set.filter(is_setting) {
        // SAFETY: this is the only thread of the program, so nobody else reads the environment now.
        unsafe { std::env::remove_var(name) };
    }
}

fn main() -> ExitCode {
    forget_settings();
    // One that is closed cannot be changed, and says so when it is used.
    #[cfg(unix)]
    let _ = let_streams_wait();
    let here = std::env::current_dir().unwrap_or_default();
    let done = match command(std::env::args_os().skip(1), &here) {
        Ok(Command::One {
            question,
            json,
            options,
        }) => with_room(|| one(&question, json, &options)),
        Ok(Command::Ask(options)) => with_room(|| ask(&options)),
        Ok(Command::Mcp(options)) => serve(options).map(|()| 0),
        Ok(Command::Call(server, options)) => with_room(|| mcp::call(&server, &options, &Crates)),
        Ok(Command::Ty) => with_room(ty).map(|()| 0),
        Ok(Command::Help(help)) => print(help.trim_end()).map(|()| 0),
        Ok(Command::Version) => print(&format!("oma-code {VERSION}")).map(|()| 0),
        Ok(Command::Licenses) => print(LICENSES.trim_end()).map(|()| 0),
        Err(message) => Err(message),
    };
    ExitCode::from(done.unwrap_or_else(|message| {
        eprintln!("oma-code: {}", message.trim_end());
        2
    }))
}

/// A question from a shell. There a command that has no answer has failed. One with an incomplete answer has
/// not: coding agents would throw the answer away, and its first line says what it is.
fn one(question: &Question, json: bool, options: &Options) -> Result<u8, String> {
    let asked = question.clone();
    respond(question, options, &Crates, move |reply| {
        let written = match json {
            true => serde_json::json!(reply).to_string(),
            false => text(Some(&asked), reply).trim_end().to_owned(),
        };
        let failed = matches!(reply, Reply::Refused { .. });
        (written, if failed { 2 } else { 0 })
    })
}

/// A question from a program. It counts as done when there is a reply, whatever that says.
fn ask(options: &Options) -> Result<u8, String> {
    let input = std::io::stdin();
    if input.is_terminal() {
        return Err(format!(
            "`ask` reads the question from the standard input\n\n{}",
            help()
        ));
    }
    let json = |reply: &Reply<Results>| (serde_json::json!(reply).to_string(), 0);
    match read(input.lock()) {
        Ok(question) => respond(&question, options, &Crates, json),
        Err(refusal) => print(&json(&refusal.into()).0).map(|()| 0),
    }
}

/// Every question gets a process of this same program.
fn serve(options: Options) -> Result<(), String> {
    // Where it lies now. An update can change what the system says about it later.
    let program = std::env::current_exe().map_err(|error| error.to_string())?;
    let processors = thread::available_parallelism().map_or(1, usize::from);
    let processes = mcp::Processes {
        most: processors.clamp(2, 8),
        patience: options.time.unwrap_or(mcp::PATIENCE),
        start: move |waited: Duration| {
            let mut command = std::process::Command::new(&program);
            command.args(["call", VERSION, "--waited"]);
            command.arg(waited.as_millis().to_string());
            if let Some(folder) = &options.project {
                command.arg("--project").arg(folder);
            }
            if let Some(time) = options.time {
                command.arg("--timeout").arg(time.as_secs().to_string());
            }
            command
        },
    };
    let served = mcp::serve(std::io::stdin().lock(), std::io::stdout(), processes);
    served.map_err(|error| format!("cannot read: {error}"))
}

/// The type checker for Python, in the process that a question has started for it.
fn ty() -> Result<(), String> {
    let served = oma_code_ty::serve(std::io::stdin().lock(), std::io::stdout().lock());
    served.map_err(|error| format!("cannot answer: {error}"))
}

fn read(mut input: impl Read) -> Result<Question, Refusal> {
    let invalid = |message: String| Refusal::new(Reason::InvalidQuestion, message);
    let failed = |error| invalid(format!("the question cannot be read: {error}"));
    let mut text = Vec::new();
    let most = input.by_ref().take(LARGEST_QUESTION + 1);
    { most }.read_to_end(&mut text).map_err(failed)?;
    if text.len() as u64 > LARGEST_QUESTION {
        // Whoever still writes would otherwise fail and miss the reply. Without end it is their mistake.
        let mut rest = input.take(16 * LARGEST_QUESTION);
        std::io::copy(&mut rest, &mut std::io::sink()).map_err(failed)?;
        let megabytes = LARGEST_QUESTION / 1024 / 1024;
        return Err(invalid(format!("a question has at most {megabytes} MB")));
    }
    // Some shells of Windows put a byte order mark in front of what they write.
    let text = text.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&text);
    serde_json::from_slice(text).map_err(|error| invalid(format!("this is no question: {error}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_no_question() {
        let message = |input: &[u8]| read(input).unwrap_err().message;
        assert_eq!(
            read(&b"\xEF\xBB\xBF{\"operation\":\"status\"}\r\n"[..])
                .unwrap()
                .operation(),
            { oma_code_core::Operation::Status }
        );
        assert!(message(b"").starts_with("this is no question: EOF"));
        assert!(message(br#"{"operation":"rename"}"#).contains("unknown variant `rename`"));
        let long = std::io::repeat(b' ').take(LARGEST_QUESTION + 1);
        assert_eq!(
            read(long).unwrap_err().message,
            "a question has at most 16 MB"
        );
    }
}
