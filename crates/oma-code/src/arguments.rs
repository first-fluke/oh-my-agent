//! What the command line says.

use std::ffi::OsString;
use std::path::Path;
use std::slice;
use std::time::Duration;

use oma_code_core::Question;
use serde_json::{Map, Value, json};

use crate::offers::{Field, Kind, OFFERS, Offer};
use crate::respond::Options;

/// In seconds. Nobody waits longer for an answer.
const LONGEST_TIME: u64 = 3600;

/// The options of every command.
const COMMON: [(&str, &str); 2] = [
    (
        "--project <folder>",
        "The project; without it the repository around the current folder",
    ),
    (
        "--timeout <seconds>",
        "The time for a question; without it as much as its language needs, usually 60 seconds",
    ),
];

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    /// A question in the arguments. The reply is text as a model reads it, or JSON.
    One {
        question: Question,
        json: bool,
        options: Options,
    },
    /// A question on the standard input, in JSON like its reply.
    Ask(Options),
    Mcp(Options),
    /// What `mcp` starts for each question, and nobody else. With the version of the server.
    Call(String, Options),
    Help(String),
    Version,
    Licenses,
}

/// Reads the command line. A path is relative to the folder `here`, as everywhere in a shell, or to the
/// project when `--project` names it.
///
/// # Errors
/// What is wrong, and how it is right.
pub fn command(
    arguments: impl IntoIterator<Item = OsString>,
    here: &Path,
) -> Result<Command, String> {
    let mut arguments = arguments.into_iter();
    let first = arguments.next().unwrap_or_default();
    let offer = first.to_str().and_then(Offer::of);
    let command = match first.to_str() {
        Some("ask") => options(arguments).map(Command::Ask),
        Some("mcp") => options(arguments).map(Command::Mcp),
        Some("call") => {
            let server = arguments.next().unwrap_or_default();
            let server = server.to_string_lossy().into_owned();
            options(arguments).map(|options| Command::Call(server, options))
        }
        Some("--version" | "-V") => Ok(Command::Version),
        Some("licenses") => Ok(Command::Licenses),
        Some("--help" | "-h" | "help") => Ok(Command::Help(help())),
        Some("") => Err("say what to do".to_owned()),
        _ => match offer {
            Some(offer) => one(offer, arguments, here),
            None => Err(format!("`{}` is no command", first.display())),
        },
    };
    command.map_err(|message| format!("{message}\n\n{}", offer.map_or_else(help, help_of)))
}

/// For a command that takes nothing else.
fn options(mut arguments: impl Iterator<Item = OsString>) -> Result<Options, String> {
    let mut options = Options::default();
    while let Some(name) = arguments.next() {
        let name = name.to_string_lossy();
        if !is_common(&name, &mut arguments, &mut options)? {
            return Err(format!("`{name}` is no option"));
        }
    }
    Ok(options)
}

/// Is this an option of every command? Then its value is read, too.
fn is_common(
    name: &str,
    arguments: &mut impl Iterator<Item = OsString>,
    options: &mut Options,
) -> Result<bool, String> {
    if !["--project", "--timeout", "--waited"].contains(&name) {
        return Ok(false);
    }
    let value = value(name, arguments)?;
    let number = value.to_str().and_then(|number| number.parse().ok());
    match name {
        "--project" => options.project = Some(value.into()),
        "--timeout" => {
            let seconds = number.filter(|seconds| (1..=LONGEST_TIME).contains(seconds));
            let wrong = || format!("`{name}` needs seconds, from 1 to {LONGEST_TIME}");
            options.time = Some(Duration::from_secs(seconds.ok_or_else(wrong)?));
        }
        _ => options.waited = Duration::from_millis(number.unwrap_or_default()),
    }
    Ok(true)
}

fn value(name: &str, arguments: &mut impl Iterator<Item = OsString>) -> Result<OsString, String> {
    let value = arguments.next();
    value.ok_or_else(|| format!("`{name}` needs a value"))
}

/// The fields of the question are options, and some of them are words without a name.
fn one(
    offer: &Offer,
    mut arguments: impl Iterator<Item = OsString>,
    here: &Path,
) -> Result<Command, String> {
    let (mut options, mut json) = (Options::default(), false);
    let (mut words, mut fields) = (Vec::new(), Map::new());
    while let Some(argument) = arguments.next() {
        let argument = unicode(argument)?;
        match argument.as_str() {
            "--json" => json = true,
            "--help" | "-h" => return Ok(Command::Help(help_of(offer))),
            // Behind it a word can begin with a dash.
            "--" => {
                for word in arguments.by_ref() {
                    words.push(unicode(word)?);
                }
            }
            word if !word.starts_with('-') => words.push(argument),
            name if is_common(name, &mut arguments, &mut options)? => {}
            name => {
                let field = offer.fields.iter().find(|field| option(field) == name);
                let field = field
                    .ok_or_else(|| format!("`{name}` is no option of `{}`", offer.operation))?;
                let text = match field.kind {
                    Kind::Switch => String::new(),
                    _ => unicode(value(name, &mut arguments)?)?,
                };
                add(&mut fields, field, text)?;
            }
        }
    }
    let mut words = words.into_iter();
    for field in offer.words() {
        let several = field.kind == Kind::Texts;
        for word in words.by_ref().take(if several { usize::MAX } else { 1 }) {
            add(&mut fields, field, word)?;
        }
    }
    if let Some(word) = words.next() {
        return Err(format!("`{word}` is one word too many"));
    }
    if options.project.is_none() {
        begin_at(here, &mut fields)?;
    }
    let question = offer.question(fields.into());
    Ok(Command::One {
        question: question.map_err(|refusal| refusal.message)?,
        json,
        options,
    })
}

/// Adds to a question what the command line says about one of its fields.
fn add(fields: &mut Map<String, Value>, field: &Field, text: String) -> Result<(), String> {
    let value = match field.kind {
        Kind::Text | Kind::Severity => text.into(),
        Kind::Switch => true.into(),
        Kind::Number => {
            let wrong = |_| format!("`{}` needs a number, not `{text}`", option(field));
            text.parse::<u32>().map_err(wrong)?.into()
        }
        Kind::Texts => {
            let mut texts = fields.remove(field.name).unwrap_or_else(|| json!([]));
            if let Value::Array(texts) = &mut texts {
                texts.push(text.into());
            }
            texts
        }
    };
    match fields.insert(field.name.to_owned(), value) {
        Some(_) => Err(format!("`{}` is given twice", option(field))),
        None => Ok(()),
    }
}

/// Makes the paths of a question absolute. They were written in the folder `here`.
fn begin_at(here: &Path, fields: &mut Map<String, Value>) -> Result<(), String> {
    for name in ["path", "paths"] {
        let paths = match fields.get_mut(name) {
            Some(Value::Array(several)) => several.as_mut_slice(),
            Some(one) => slice::from_mut(one),
            None => continue,
        };
        for path in paths {
            let full = here.join(path.as_str().unwrap_or_default());
            *path = unicode(full.into_os_string())?.into();
        }
    }
    Ok(())
}

fn unicode(text: OsString) -> Result<String, String> {
    let text = text.into_string();
    text.map_err(|text| format!("`{}` is not Unicode", text.display()))
}

/// `--ignore-case` for `ignoreCase`.
fn option(field: &Field) -> String {
    let mut name = "--".to_owned();
    for letter in field.name.chars() {
        if letter.is_ascii_uppercase() {
            name.push('-');
        }
        name.push(letter.to_ascii_lowercase());
    }
    name
}

/// `oma-code search <pattern> [<path>…]`
fn usage(offer: &Offer) -> String {
    let mut usage = format!("oma-code {}", offer.operation);
    for field in offer.words() {
        let word = match field.kind {
            Kind::Texts => format!("<{}>…", field.name.trim_end_matches('s')),
            _ => format!("<{}>", field.name),
        };
        usage.push_str(&match field.needed {
            true => format!(" {word}"),
            false => format!(" [{word}]"),
        });
    }
    usage
}

pub fn help() -> String {
    let usages = OFFERS.iter().map(|offer| format!("  {}\n", usage(offer)));
    let usages: String = usages.collect();
    let options = rows(COMMON.map(|(name, help)| (name.to_owned(), help.to_owned())));
    format!(
        r#"Answers questions about the code of a project and leaves nothing running.

{usages}      One question. The first line of the reply says whether it is complete. The exit code is 0 for an answer,
      also for an incomplete one, and 2 for none. `oma-code <question> --help` says more.
  oma-code ask
      Reads one question as JSON from the standard input and writes the reply as JSON, like
      {{"operation": "references", "path": "src/cart.ts", "name": "Cart/total"}}
  oma-code mcp
      Answers a coding agent over the Model Context Protocol, on standard input and output.
  oma-code licenses
      Prints the licences of the libraries that are part of this program.
  oma-code --version

{options}"#
    )
}

fn help_of(offer: &Offer) -> String {
    let fields = offer.fields.iter().map(|field| {
        let value = match field.kind {
            Kind::Text | Kind::Texts => " <text>",
            Kind::Number => " <number>",
            Kind::Switch => "",
            Kind::Severity => " <error|warning|info|hint>",
        };
        let several = field.kind == Kind::Texts;
        let again = if several { "; can be given again" } else { "" };
        (option(field) + value, format!("{}{again}", field.help))
    });
    let json = ("--json".to_owned(), "The reply as JSON".to_owned());
    let common = COMMON.map(|(name, help)| (name.to_owned(), help.to_owned()));
    let options = rows(fields.chain([json]).chain(common));
    format!("{}.\n\n  {}\n\n{options}", offer.help, usage(offer))
}

/// Names and what they mean, one below the other.
fn rows(options: impl IntoIterator<Item = (String, String)>) -> String {
    let options: Vec<_> = options.into_iter().collect();
    let width = options.iter().map(|(name, _)| name.len()).max();
    let width = width.unwrap_or_default();
    let row = |(name, help): &(String, String)| format!("  {name:width$}  {help}\n");
    options.iter().map(row).collect()
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    const HERE: &str = if cfg!(windows) { r"C:\shop" } else { "/shop" };

    fn read(arguments: &[&str]) -> Result<Command, String> {
        command(arguments.iter().map(OsString::from), Path::new(HERE))
    }

    #[test]
    fn a_command_with_options() {
        let none = Options::default();
        assert_eq!(read(&["ask"]), Ok(Command::Ask(none.clone())));
        assert_eq!(read(&["mcp"]), Ok(Command::Mcp(none.clone())));
        let options = Options {
            project: Some(PathBuf::from("a")),
            time: Some(Duration::from_secs(90)),
            ..none
        };
        let both = ["ask", "--timeout", "90", "--project", "a"];
        assert_eq!(read(&both), Ok(Command::Ask(options.clone())));
        let call = [&["call", "1.2.3", "--waited", "1500"], &both[1..]].concat();
        let options = Options {
            waited: Duration::from_millis(1500),
            ..options
        };
        assert_eq!(read(&call), Ok(Command::Call("1.2.3".to_owned(), options)));
        assert_eq!(read(&["--version"]), Ok(Command::Version));
        assert_eq!(read(&["licenses"]), Ok(Command::Licenses));
        assert_eq!(read(&["-h"]), Ok(Command::Help(help())));
        for wrong in [
            &[][..],
            &["asks"],
            &["ask", "--root", "a"],
            &["ask", "--project"],
            &["ask", "--timeout", "0"],
            &["ask", "--timeout", "1m"],
            &["ask", "--json"],
        ] {
            assert!(read(wrong).unwrap_err().ends_with(&help()), "{wrong:?}");
        }
    }

    /// Each is the same question as in JSON.
    #[test]
    fn a_question_in_the_arguments() {
        for (line, same) in [
            (
                "search --ignore-case total src lib --globs *.ts --globs !*.d.ts --context 2",
                json!({
                    "operation": "search",
                    "pattern": "total",
                    "ignoreCase": true,
                    "paths": ["src", "lib"],
                    "globs": ["*.ts", "!*.d.ts"],
                    "context": 2,
                }),
            ),
            (
                "search --literal -- --json",
                json!({ "operation": "search", "pattern": "--json", "literal": true }),
            ),
            ("files", json!({ "operation": "files" })),
            (
                "symbols src/cart.ts",
                json!({ "operation": "symbols", "path": "src/cart.ts" }),
            ),
            (
                "symbols --name total --limit 5",
                json!({ "operation": "symbols", "name": "total", "limit": 5 }),
            ),
            (
                "symbols src/cart.ts --name total --name tax",
                json!({ "operation": "symbols", "path": "src/cart.ts", "name": ["total", "tax"] }),
            ),
            (
                "body src/cart.ts Cart/total",
                json!({ "operation": "body", "path": "src/cart.ts", "name": "Cart/total" }),
            ),
            (
                "body src/cart.ts Cart/total tax",
                json!({ "operation": "body", "path": "src/cart.ts", "name": ["Cart/total", "tax"] }),
            ),
            (
                "definition src/cart.ts 12 total",
                json!({ "operation": "definition", "path": "src/cart.ts", "line": 12, "name": "total" }),
            ),
            (
                "references src/cart.ts --line 12 --column 7",
                json!({ "operation": "references", "path": "src/cart.ts", "line": 12, "column": 7 }),
            ),
            (
                "diagnostics src --severity warning",
                json!({ "operation": "diagnostics", "paths": ["src"], "severity": "warning" }),
            ),
            ("status", json!({ "operation": "status" })),
        ] {
            let words: Vec<_> = line.split(' ').collect();
            // The project is named, so the paths begin there.
            let words = [&words[..1], &["--project", "shop"], &words[1..]].concat();
            let command = Command::One {
                question: serde_json::from_value(same).unwrap(),
                json: false,
                options: Options {
                    project: Some(PathBuf::from("shop")),
                    ..Options::default()
                },
            };
            assert_eq!(read(&words), Ok(command), "{line}");
        }
    }

    #[test]
    fn a_path_begins_in_the_current_folder() {
        let asked = |words: &[&str]| match read(words) {
            Ok(Command::One { question, json, .. }) => (json!(question), json),
            other => panic!("{other:?}"),
        };
        let full = |path: &str| json!(Path::new(HERE).join(path).to_str().unwrap());
        let (question, json) = asked(&["body", "../lib/a.ts", "total", "--json"]);
        assert_eq!((&question["path"], json), (&full("../lib/a.ts"), true));
        let (question, json) = asked(&["search", "src", "lib", "."]);
        assert_eq!(question["pattern"], "src");
        assert_eq!(question["paths"], json!([full("lib"), full(".")]));
        assert!(!json);
    }

    #[test]
    fn what_is_wrong_with_a_question() {
        for (line, why) in [
            ("body src/cart.ts", "missing field `name`"),
            ("references a b c", "`c` is one word too many"),
            ("body a b --path c", "`--path` is given twice"),
            ("status now", "`now` is one word too many"),
            (
                "definition a.ts here",
                "`--line` needs a number, not `here`",
            ),
            ("files --glob *.ts", "`--glob` is no option of `files`"),
            ("files --limit", "`--limit` needs a value"),
            ("diagnostics . --severity bad", "unknown variant `bad`"),
        ] {
            let words: Vec<_> = line.split(' ').collect();
            let message = read(&words).unwrap_err();
            assert!(message.starts_with(why), "{message}");
            assert!(message.contains(&usage(Offer::of(words[0]).unwrap())));
        }
    }

    #[test]
    fn help_for_everything() {
        let help = help();
        assert!(help.contains("\n  oma-code search <pattern> [<path>…]\n"));
        assert!(help.contains("\n  oma-code definition <path> <line> [<name>]\n"));
        assert!(help.contains("\n  oma-code body <path> <name>…\n"));
        for offer in OFFERS {
            assert!(help.contains(&usage(offer)));
            let Ok(Command::Help(help)) = read(&[offer.operation, "--help"]) else {
                panic!("{}", offer.operation);
            };
            for field in offer.fields {
                assert!(help.contains(&option(field)) && help.contains(field.help));
            }
        }
    }
}
