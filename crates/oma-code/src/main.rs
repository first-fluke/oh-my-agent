//! Answers questions about the code of a project and leaves nothing running: one question with `ask`, or many
//! of a coding agent with `mcp`.

mod answer;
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
    Answer, Body, Context, Engine, Language, Limits, ProjectPath, Question, Reason, Refusal, Reply,
    Symbol, with_room,
};

use crate::answer::{Experts, Results};
use crate::respond::{Options, print, respond};

/// The allocator of musl serves one thread at a time, and a question about symbols takes two to six times as
/// long with it. This one takes its place, also for the C code of the parsers.
#[cfg(target_env = "musl")]
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

const VERSION: &str = env!("CARGO_PKG_VERSION");

const HELP: &str = r#"Answers questions about the code of a project and leaves nothing running.

  oma-code ask [--project <folder>] [--timeout <seconds>]
      Reads one question as JSON from the standard input and writes the reply as JSON, like
      {"operation": "references", "path": "src/cart.ts", "name": "Cart/total"}
  oma-code mcp [--project <folder>] [--timeout <seconds>]
      Answers a coding agent over the Model Context Protocol, on standard input and output.
  oma-code --version

The project is the repository around the current folder, or the folder that is named here. Without
--timeout a question gets as much time as its language needs, usually 60 seconds.
"#;

/// More is no question. The longest part of one is the earlier text of a file.
const LARGEST_QUESTION: u64 = 16 * 1024 * 1024;

/// In seconds. Nobody waits longer for an answer.
const LONGEST_TIME: u64 = 3600;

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

#[derive(Debug, PartialEq, Eq)]
enum Command {
    Ask(Options),
    Mcp(Options),
    /// What `mcp` starts for each question, and nobody else. With the version of the server.
    Call(String, Options),
    Help,
    Version,
}

fn main() -> ExitCode {
    let written = match command(std::env::args_os().skip(1)) {
        Ok(Command::Ask(options)) => with_room(|| ask(&options)),
        Ok(Command::Mcp(options)) => serve(options),
        Ok(Command::Call(server, options)) => with_room(|| mcp::call(&server, &options, &Crates)),
        Ok(Command::Help) => print(HELP.trim_end()),
        Ok(Command::Version) => print(&format!("oma-code {VERSION}")),
        Err(message) => Err(format!("{message}\n\n{HELP}")),
    };
    match written {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("oma-code: {message}");
            ExitCode::from(2)
        }
    }
}

fn command(arguments: impl IntoIterator<Item = OsString>) -> Result<Command, String> {
    let mut arguments = arguments.into_iter();
    let first = arguments.next().unwrap_or_default();
    let server = match first.to_str() {
        Some("ask" | "mcp") => String::new(),
        Some("call") => arguments
            .next()
            .unwrap_or_default()
            .to_string_lossy()
            .into(),
        Some("--version" | "-V") => return Ok(Command::Version),
        Some("--help" | "-h" | "help") => return Ok(Command::Help),
        Some("") => return Err("say what to do".to_owned()),
        _ => return Err(format!("`{}` is no command", first.display())),
    };
    let mut options = Options::default();
    while let Some(name) = arguments.next() {
        let name = name.to_string_lossy();
        if !["--project", "--timeout", "--waited"].contains(&&*name) {
            return Err(format!("`{name}` is no option"));
        }
        let value = arguments.next();
        let value = value.ok_or_else(|| format!("`{name}` needs a value"))?;
        let number = value.to_str().and_then(|number| number.parse().ok());
        match &*name {
            "--project" => options.project = Some(value.into()),
            "--timeout" => {
                let seconds = number.filter(|seconds| (1..=LONGEST_TIME).contains(seconds));
                let wrong = || format!("`{name}` needs seconds, from 1 to {LONGEST_TIME}");
                options.time = Some(Duration::from_secs(seconds.ok_or_else(wrong)?));
            }
            _ => options.waited = Duration::from_millis(number.unwrap_or_default()),
        }
    }
    Ok(match first.to_str() {
        Some("call") => Command::Call(server, options),
        Some("mcp") => Command::Mcp(options),
        _ => Command::Ask(options),
    })
}

/// One question and its reply. It counts as done when there is a reply, whatever that says.
fn ask(options: &Options) -> Result<(), String> {
    let input = std::io::stdin();
    if input.is_terminal() {
        return Err(format!(
            "`ask` reads the question from the standard input\n\n{HELP}"
        ));
    }
    let json = |reply: &Reply<Results>| serde_json::json!(reply).to_string();
    match read(input.lock()) {
        Ok(question) => respond(&question, options, &Crates, json),
        Err(refusal) => print(&json(&refusal.into())),
    }
}

/// Every question gets a process of this same program.
fn serve(options: Options) -> Result<(), String> {
    // Where it lies now. An update can change what the system says about it later.
    let program = std::env::current_exe().map_err(|error| error.to_string())?;
    let processors = thread::available_parallelism().map_or(1, usize::from);
    let processes = mcp::Processes {
        most: processors.clamp(2, 8),
        patience: options.time.unwrap_or(Limits::default().time),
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
    use std::path::PathBuf;

    use super::*;

    fn read_command(arguments: &[&str]) -> Result<Command, String> {
        command(arguments.iter().map(OsString::from))
    }

    #[test]
    fn what_to_do() {
        let none = Options::default();
        assert_eq!(read_command(&["ask"]), Ok(Command::Ask(none.clone())));
        assert_eq!(read_command(&["mcp"]), Ok(Command::Mcp(none.clone())));
        let options = Options {
            project: Some(PathBuf::from("a")),
            time: Some(Duration::from_secs(90)),
            ..none
        };
        let both = ["ask", "--timeout", "90", "--project", "a"];
        assert_eq!(read_command(&both), Ok(Command::Ask(options.clone())));
        let call = [&["call", "1.2.3", "--waited", "1500"], &both[1..]].concat();
        let options = Options {
            waited: Duration::from_millis(1500),
            ..options
        };
        let expected = Command::Call("1.2.3".to_owned(), options);
        assert_eq!(read_command(&call), Ok(expected));
        assert_eq!(read_command(&["--version"]), Ok(Command::Version));
        assert_eq!(read_command(&["-h"]), Ok(Command::Help));
        for wrong in [
            &[][..],
            &["asks"],
            &["ask", "--root", "a"],
            &["ask", "--project"],
            &["ask", "--timeout", "0"],
            &["ask", "--timeout", "1m"],
        ] {
            assert!(read_command(wrong).is_err(), "{wrong:?}");
        }
    }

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
