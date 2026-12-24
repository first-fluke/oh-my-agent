//! `oma-code ask` answers one question about the code of a project and leaves nothing running. The question
//! is JSON on the standard input, the reply is JSON on the standard output.

mod answer;
mod project;

use std::ffi::OsString;
use std::io::{IsTerminal, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use oma_code_core::{
    Answer, Body, Cancel, Context, Engine, Language, Limits, ProjectPath, Question, Reason,
    Refusal, Reply, Symbol, Tools,
};

use crate::answer::{Experts, Results, answer};

const HELP: &str = r#"Answers questions about the code of a project and leaves nothing running.

  oma-code ask [--project <folder>] [--timeout <seconds>]
      Reads one question as JSON from the standard input and writes the reply as JSON, like
      {"operation": "references", "path": "src/cart.ts", "name": "Cart/total"}
      The project is the repository around the current folder, or the folder that is named here.
      Without --timeout a question gets as much time as its language needs, usually 60 seconds.
  oma-code --version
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
    Help,
    Version,
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Options {
    project: Option<PathBuf>,
    time: Option<Duration>,
}

fn main() -> ExitCode {
    let written = match command(std::env::args_os().skip(1)) {
        Ok(Command::Ask(options)) => ask(&options),
        Ok(Command::Help) => print(HELP.as_bytes()),
        Ok(Command::Version) => {
            print(concat!("oma-code ", env!("CARGO_PKG_VERSION"), "\n").as_bytes())
        }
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
    match first.to_str() {
        Some("ask") => {}
        Some("--version" | "-V") => return Ok(Command::Version),
        Some("--help" | "-h" | "help") => return Ok(Command::Help),
        Some("") => return Err("say what to do".to_owned()),
        _ => return Err(format!("`{}` is no command", first.display())),
    }
    let mut options = Options::default();
    while let Some(name) = arguments.next() {
        let value = arguments.next();
        match (name.to_str(), value) {
            (Some("--project"), Some(folder)) => options.project = Some(folder.into()),
            (Some("--timeout"), Some(seconds)) => {
                let seconds = seconds.to_str().and_then(|seconds| seconds.parse().ok());
                let seconds = seconds.filter(|seconds| (1..=LONGEST_TIME).contains(seconds));
                let wrong = || format!("`--timeout` needs seconds, from 1 to {LONGEST_TIME}");
                options.time = Some(Duration::from_secs(seconds.ok_or_else(wrong)?));
            }
            (Some("--project" | "--timeout"), None) => {
                return Err(format!("`{}` needs a value", name.display()));
            }
            _ => return Err(format!("`{}` is no option of `ask`", name.display())),
        }
    }
    Ok(Command::Ask(options))
}

/// One question and its reply. It counts as done when there is a reply, whatever that says.
fn ask(options: &Options) -> Result<(), String> {
    let input = std::io::stdin();
    if input.is_terminal() {
        return Err(format!(
            "`ask` reads the question from the standard input\n\n{HELP}"
        ));
    }
    let project = options.project.as_deref();
    let asked = read(input.lock()).and_then(|question| Ok((question, project::root(project)?)));
    match asked {
        Ok((question, root)) => {
            let mut context = Context::new(root, tools(), Limits::default(), Cancel::default());
            write(&answer(&question, &mut context, &Crates, options.time))?;
            context.finish();
            Ok(())
        }
        Err(refusal) => write(&refusal.into()),
    }
}

fn write(reply: &Reply<Results>) -> Result<(), String> {
    let mut line = serde_json::to_vec(reply).map_err(|error| error.to_string())?;
    line.push(b'\n');
    print(&line)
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

/// Where `tsc` and `ty` lie: in the folder that `OMA_CODE_TOOLS` names, or beside this program.
fn tools() -> Tools {
    let named = std::env::var_os("OMA_CODE_TOOLS").map(PathBuf::from);
    Tools::in_folder(named.unwrap_or_else(|| {
        let program = std::env::current_exe().unwrap_or_default();
        program.parent().map(Path::to_path_buf).unwrap_or_default()
    }))
}

fn print(text: &[u8]) -> Result<(), String> {
    let mut output = std::io::stdout().lock();
    let written = output.write_all(text).and_then(|()| output.flush());
    written.map_err(|error| format!("cannot write: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read_command(arguments: &[&str]) -> Result<Command, String> {
        command(arguments.iter().map(OsString::from))
    }

    #[test]
    fn what_to_do() {
        let ask = |project: Option<&str>, seconds: Option<u64>| {
            Ok(Command::Ask(Options {
                project: project.map(PathBuf::from),
                time: seconds.map(Duration::from_secs),
            }))
        };
        assert_eq!(read_command(&["ask"]), ask(None, None));
        let both = ["ask", "--timeout", "90", "--project", "a"];
        assert_eq!(read_command(&both), ask(Some("a"), Some(90)));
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
