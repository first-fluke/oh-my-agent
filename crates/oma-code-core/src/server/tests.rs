use std::time::Duration;

use super::*;
use crate::Limits;
use crate::testing::{Project, helper, work};

const BOTH: [Protocol; 2] = [Protocol::LanguageServer, Protocol::Dart];

fn started(context: &Context, protocol: Protocol) -> Server {
    let program = helper("server::tests::serves", &format!("{protocol:?}"));
    Server::start(context, program, 1, protocol).unwrap()
}

/// Around what is written here the test program says how the test goes, so there is always something on the
/// output that is no message.
#[test]
fn serves() {
    let protocol = match work().as_deref() {
        Some("LanguageServer") => Protocol::LanguageServer,
        Some("Dart") => Protocol::Dart,
        _ => return,
    };
    let mut input = std::io::stdin().lock();
    let say = |message: Value| {
        let text = message.to_string();
        let mut out = std::io::stdout().lock();
        match protocol {
            Protocol::LanguageServer => write!(out, "Content-Length: {}\r\n\r\n{text}", text.len()),
            Protocol::Dart => writeln!(out, "{text}"),
        }
        .unwrap();
        out.flush().unwrap();
    };
    let event = |name: &str, parameters: Value| match protocol {
        Protocol::LanguageServer => say(json!({ "method": name, "params": parameters })),
        Protocol::Dart => say(json!({ "event": name, "params": parameters })),
    };
    let mut waiting = Vec::new();
    while let Ok(message) = receive(&mut input, protocol) {
        let (id, parameters) = (message.id, message.params);
        match message.method.as_deref().unwrap_or_default() {
            "echo" => say(json!({ "id": id, "result": parameters })),
            "nothing" => say(json!({ "id": id })),
            "later" => waiting.push(json!({ "id": id, "result": parameters })),
            "now" => {
                while let Some(answer) = waiting.pop() {
                    say(answer);
                }
            }
            "fail" => say(json!({ "id": id, "error": { "code": 1, "message": "no such place" } })),
            "ask back" => {
                say(json!({ "id": "mine", "method": "workspace/configuration",
                    "params": { "items": [{ "section": "a" }, {}] } }));
                let settings = receive(&mut input, protocol).unwrap();
                assert_eq!(settings.id.unwrap().get(), "\"mine\"");
                say(json!({ "id": 7, "method": "client/registerCapability", "params": {} }));
                assert!(receive(&mut input, protocol).unwrap().result.is_none());
                say(json!({ "id": id, "result": settings.result }));
            }
            "ask for texts" => {
                let files: Vec<String> = read(parameters.as_deref()).unwrap();
                for (number, file) in files.iter().enumerate() {
                    say(json!({ "id": number, "method": "text", "params": file }));
                }
                let texts = files
                    .iter()
                    .map(|_| receive(&mut input, protocol).unwrap().result);
                say(json!({ "id": id, "result": texts.collect::<Vec<_>>() }));
            }
            "say" => {
                event("shown", json!({ "text": "one" }));
                event("shown", json!({ "text": "two" }));
                say(json!({ "id": id, "result": null }));
                event("done", Value::Null);
            }
            "misunderstand" => say(json!({ "id": null, "error": { "message": "what?" } })),
            "babble" => {
                let mut out = std::io::stdout().lock();
                out.write_all(b"Content-Length: 4\r\n\r\nnope").unwrap();
                out.flush().unwrap();
            }
            "break" => {
                eprintln!("out of ideas");
                std::process::exit(3);
            }
            other => panic!("nobody knows {other}"),
        }
    }
}

#[test]
fn answers_come_in_any_order() {
    let project = Project::new(&[]);
    for protocol in BOTH {
        let context = project.context();
        let mut server = started(&context, protocol);
        let first = server.ask("later", json!({ "n": 1 })).unwrap();
        let second = server.ask("later", "two").unwrap();
        server.tell("now", json!({})).unwrap();
        let third = server.ask("echo", [3]).unwrap();
        assert_eq!(server.answer(third).unwrap(), Ok([3]));
        assert_eq!(server.answer(first).unwrap(), Ok(json!({ "n": 1 })));
        assert_eq!(server.answer(second).unwrap(), Ok("two".to_owned()));
    }
}

/// More than all pipes hold, in both directions, before anybody waits for an answer.
#[test]
fn many_questions_on_their_way() {
    let project = Project::new(&[]);
    let context = project.context();
    let long = "한".repeat(20_000);
    for protocol in BOTH {
        let mut server = started(&context, protocol);
        let asked = (0..50).map(|n| server.ask("echo", (n, &long)).unwrap());
        for (n, asked) in asked.collect::<Vec<_>>().into_iter().enumerate() {
            let answer = server.answer::<(usize, String)>(asked).unwrap();
            assert!(answer == Ok((n, long.clone())), "{n}");
        }
    }
}

#[test]
fn a_question_without_an_answer_spoils_nothing() {
    let project = Project::new(&[]);
    for protocol in BOTH {
        let context = project.context();
        let mut server = started(&context, protocol);
        let fails = server.ask("fail", json!({})).unwrap();
        let other = server.ask("echo", "text").unwrap();
        let nothing = server.ask("nothing", json!({})).unwrap();
        let why = server.answer::<Value>(fails).unwrap().unwrap_err();
        assert!(why.ends_with(": no such place"), "{why}");
        let why = server.answer::<u32>(other).unwrap().unwrap_err();
        assert!(why.contains("another form"), "{why}");
        assert_eq!(server.answer(nothing).unwrap(), Ok(None::<u32>));
    }
}

#[test]
fn a_server_asks_back() {
    let project = Project::new(&[]);
    let context = project.context();
    let mut server = started(&context, Protocol::LanguageServer);
    let asked = server.ask("ask back", json!({})).unwrap();
    assert_eq!(server.answer(asked).unwrap(), Ok(json!([null, null])));
}

/// Whoever waits for an answer can know what the server wants to know first. All of its questions can be on
/// their way at a time.
#[test]
fn a_server_gets_what_it_asks_for() {
    let project = Project::new(&[]);
    let context = project.context();
    let mut server = started(&context, Protocol::LanguageServer);
    let asked = server.ask("ask for texts", ["a.ts", "b.ts"]).unwrap();
    let mut wanted = Vec::new();
    let answer = server.answer_after(asked, &mut |method, file, _| {
        let file = file.map(RawValue::get).unwrap_or_default();
        wanted.push(format!("{method} {file}"));
        match file.contains('a') {
            true => Word::Now(br#"{"content":"one"}"#.to_vec()),
            false => Word::Usual,
        }
    });
    assert_eq!(answer.unwrap(), Ok(json!([{ "content": "one" }, null])));
    assert_eq!(wanted, [r#"text "a.ts""#, r#"text "b.ts""#]);
}

#[test]
fn a_server_speaks_by_itself() {
    #[derive(Deserialize)]
    struct Shown {
        text: String,
    }
    let project = Project::new(&[]);
    for protocol in BOTH {
        let context = project.context();
        let mut server = started(&context, protocol);
        let asked = server.ask("say", json!({})).unwrap();
        server.answer::<Value>(asked).unwrap().unwrap();
        let shown = server.notices().map(|notice| {
            assert_eq!(notice.method, "shown");
            assert!(notice.read::<u32>().unwrap_err().starts_with("shown: "));
            notice.read::<Shown>().unwrap().text
        });
        assert_eq!(shown.collect::<Vec<_>>(), ["one", "two"]);
        assert_eq!(server.notice().unwrap().method, "done");
        assert_eq!(server.notices().count(), 0);
    }
}

#[test]
fn a_server_that_ends() {
    let project = Project::new(&[]);
    let context = project.context();
    let mut server = started(&context, Protocol::LanguageServer);
    let answered = server.ask("echo", 1).unwrap();
    let asked = server.ask("break", json!({})).unwrap();
    let refusal = server.answer::<Value>(asked).unwrap_err();
    assert_eq!(refusal.reason, Reason::EngineFailed);
    assert!(refusal.message.contains("out of ideas"), "{refusal}");
    // What it said before still counts, and everything else has the same reason.
    assert_eq!(server.answer(answered).unwrap(), Ok(1));
    assert_eq!(server.ask("echo", 1).unwrap_err(), refusal);
    assert_eq!(server.notice().unwrap_err(), refusal);
}

#[test]
fn a_server_that_nobody_understands() {
    let project = Project::new(&[]);
    let context = project.context();
    for (word, why) in [("babble", "expected"), ("misunderstand", "what?")] {
        let mut server = started(&context, Protocol::LanguageServer);
        let asked = server.ask(word, json!({})).unwrap();
        let refusal = server.answer::<Value>(asked).unwrap_err();
        assert_eq!(refusal.reason, Reason::EngineFailed);
        assert!(refusal.message.contains("keep to its protocol"));
        assert!(refusal.message.contains(why), "{refusal}");
    }
    // Only this server is gone, not the question.
    assert_eq!(context.check(), Ok(()));
}

#[test]
fn a_server_that_does_not_answer_in_time() {
    let project = Project::new(&[]);
    let limits = Limits {
        time: Duration::from_millis(300),
        ..Limits::default()
    };
    let context = project.context_with(limits);
    let mut server = started(&context, Protocol::Dart);
    let asked = server.ask("later", json!({})).unwrap();
    let refusal = server.answer::<Value>(asked).unwrap_err();
    assert_eq!(refusal.reason, Reason::TimeLimit);
}

#[test]
fn forms_of_a_message() {
    let read = |text: &str, protocol| {
        let message = receive(&mut text.as_bytes(), protocol);
        message
            .map(|message| message.id.map(|id| id.get().to_owned()))
            .map_err(|error| error.kind())
    };
    let good = "content-type: x\r\nCONTENT-LENGTH:8\r\n\r\n{\"id\":1}";
    let one = || Ok(Some("1".to_owned()));
    assert_eq!(read(good, Protocol::LanguageServer), one());
    let noise = "a warning: b\n\n\nContent-Length: 8\n\n{\"id\":1}";
    assert_eq!(read(noise, Protocol::LanguageServer), one());
    assert_eq!(read("The VM says\n{\"id\":1}\n", Protocol::Dart), one());
    for (text, protocol, kind) in [
        ("", Protocol::LanguageServer, ErrorKind::UnexpectedEof),
        (
            &good[..good.len() - 1],
            Protocol::LanguageServer,
            ErrorKind::UnexpectedEof,
        ),
        (
            "Content-Length: 1\n\n{",
            Protocol::LanguageServer,
            ErrorKind::InvalidData,
        ),
        ("", Protocol::Dart, ErrorKind::UnexpectedEof),
        ("{\"id\":1}", Protocol::Dart, ErrorKind::UnexpectedEof),
        ("{\"id\":1\n", Protocol::Dart, ErrorKind::InvalidData),
    ] {
        assert_eq!(read(text, protocol), Err(kind), "{text:?}");
    }
}
