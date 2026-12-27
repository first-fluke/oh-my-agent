//! Answers questions about the code of a project and leaves nothing running: one question in the arguments or
//! with `ask`, or many of a coding agent with `mcp`.

mod answer;
mod arguments;
mod elsewhere;
mod hook;
mod mcp;
mod offers;
mod project;
mod respond;
mod text;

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

#[global_allocator]
static ALLOCATOR: oma_code_memory::Allocator = oma_code_memory::Allocator;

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
        names: &[String],
        within: Option<&ProjectPath>,
    ) -> Answer<Vec<Symbol>> {
        oma_code_syntax::find(context, names, within)
    }

    fn find_places(
        &self,
        context: &Context,
        name: &str,
        path: &ProjectPath,
    ) -> Answer<Vec<Symbol>> {
        oma_code_syntax::find_places(context, name, path)
    }

    fn bodies(
        &self,
        context: &Context,
        path: &ProjectPath,
        names: &[String],
        line: Option<u32>,
    ) -> Answer<Vec<Body>> {
        oma_code_syntax::bodies(context, path, names, line)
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

/// So many threads of the compiler of TypeScript read a project, or fewer on a small computer. Each one keeps memory of its
/// own, and more of them are no faster.
const THREADS: usize = 6;

/// Says how many threads that compiler has, unless somebody else does. It only looks for that in the environment.
fn limit_threads() {
    const NAME: &str = "RAYON_NUM_THREADS";
    if std::env::var_os(NAME).is_none() {
        let there = std::thread::available_parallelism().map_or(1, usize::from);
        // SAFETY: this is the only thread of the program, so nobody else reads the environment now.
        unsafe { std::env::set_var(NAME, there.min(THREADS).to_string()) };
    }
}

fn main() -> ExitCode {
    // One that is closed cannot be changed, and says so when it is used.
    #[cfg(unix)]
    let _ = let_streams_wait();
    // The installed hook must inherit the host's environment unchanged.
    let mut words = std::env::args_os().skip(1);
    if words.next().as_deref() == Some("hook".as_ref()) {
        return hook::run(&words.collect::<Vec<_>>());
    }
    forget_settings();
    limit_threads();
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
        Ok(Command::Help(help)) => print(help.trim_end()).map(|()| 0),
        Ok(Command::Version) => print(format!("oma-code {VERSION}")).map(|()| 0),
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
    let code = |reply: &Reply<Results>| match reply {
        Reply::Refused { .. } => 2,
        _ => 0,
    };
    if json {
        let form = move |reply: &_| (serde_json::json!(reply), code(reply));
        return respond(question, options, &Crates, form);
    }
    let asked = question.clone();
    respond(question, options, &Crates, move |reply| {
        let written = text(Some(&asked), reply);
        (written.trim_end().to_owned(), code(reply))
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
    let json = |reply: &Reply<Results>| (serde_json::json!(reply), 0);
    match read(input.lock()) {
        Ok(question) => respond(&question, options, &Crates, json),
        Err(refusal) => print(json(&refusal.into()).0).map(|()| 0),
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
