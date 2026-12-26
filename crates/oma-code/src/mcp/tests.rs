//! Server, question and the program that a question starts are processes of their own here as well. All of
//! them are this test program, started again.

use std::fs::File;
use std::hint::black_box;
use std::path::PathBuf;
use std::process::Child;
use std::sync::mpsc::{self, Receiver};

use oma_code_core::testing::{Project, helper, is_locked, wait_until, work};
use oma_code_core::{Answer, Body, Context, Engine, Found, Language, ProjectPath, Symbol};

use super::*;

const HELPER: &str = "mcp::tests::does_what_a_test_wants";

#[test]
fn does_what_a_test_wants() {
    let Some(work) = work() else {
        return;
    };
    // Something about this test can stand in the line already.
    println!();
    let mut words = work.splitn(4, ' ');
    let mut word = || words.next().unwrap();
    match word() {
        "server" => {
            let most = word().parse().unwrap();
            let patience = Duration::from_millis(word().parse().unwrap());
            let folder = word().to_owned();
            let start = move |_| {
                if PathBuf::from(&folder).join("updated").exists() {
                    return Command::new("oma-code-no-such-program");
                }
                helper(HELPER, &format!("question {folder}"))
            };
            let processes = Processes {
                start,
                most,
                patience,
            };
            serve(io::stdin().lock(), io::stdout(), processes).unwrap();
        }
        "question" => {
            let options = Options {
                project: Some(word().into()),
                ..Options::default()
            };
            call(VERSION, &options, &Toy).unwrap();
        }
        "lock" => {
            let _lock = lock(word());
            loop {
                thread::sleep(Duration::from_secs(60));
            }
        }
        work => panic!("nobody knows how to {work}"),
    }
}

fn lock(file: impl Into<PathBuf>) -> File {
    let file = File::create(file.into()).unwrap();
    file.lock().unwrap();
    file
}

/// Finds no declaration, and does on the way what the name says.
struct Toy;

impl Experts for Toy {
    fn find(
        &self,
        context: &Context,
        names: &[String],
        _: Option<&ProjectPath>,
    ) -> Answer<Vec<Symbol>> {
        let (work, name) = names[0].split_once(' ').unwrap();
        let file = |end: &str| context.root().path().join(format!("{name}.{end}"));
        match work {
            "hang" => {
                let _lock = lock(file("question"));
                let program = helper(HELPER, &format!("lock {}", file("program").display()));
                let mut started = context.start(program, 1)?;
                io::copy(&mut started.output, &mut io::sink()).unwrap();
                return Err(started.process.failure());
            }
            "wait" => {
                let _lock = lock(file("question"));
                wait_until("it may go on", || file("go").exists());
            }
            "tidy" => {
                let (lock, go) = (lock(file("question")), file("go"));
                context.afterwards(move |_| {
                    wait_until("it may end", || go.exists());
                    drop(lock);
                });
            }
            "crash" => process::exit(5),
            "fall" => {
                deeper(0);
            }
            _ => {}
        }
        Ok(Found::new(vec![], vec![]))
    }

    fn find_places(&self, _: &Context, _: &str, _: &ProjectPath) -> Answer<Vec<Symbol>> {
        unreachable!("nobody asks about uses")
    }

    fn engine(&self, _: Language) -> &dyn Engine {
        unreachable!("nobody asks about types")
    }

    fn outline(&self, _: &Context, _: &ProjectPath) -> Answer<Vec<Symbol>> {
        unreachable!("nobody asks about files")
    }

    fn bodies(
        &self,
        _: &Context,
        _: &ProjectPath,
        _: &[String],
        _: Option<u32>,
    ) -> Answer<Vec<Body>> {
        unreachable!("nobody asks for a text")
    }
}

/// Calls itself until the stack is full. No program can go on after that.
fn deeper(depth: u64) -> u64 {
    let here = black_box([depth; 64]);
    if here[0] == u64::MAX {
        return depth;
    }
    deeper(depth + 1) + here[1]
}

/// Talks to a server like a coding agent.
struct Host {
    project: Project,
    server: Child,
    input: Option<ChildStdin>,
    answers: Receiver<Value>,
}

impl Host {
    fn new(most: usize, patience: u64) -> Self {
        let project = Project::new(&[]);
        let folder = project.root().path().display();
        let mut server = helper(HELPER, &format!("server {most} {patience} {folder}"));
        for name in ["TMPDIR", "TMP", "TEMP"] {
            // What its questions share they do not share with others on this computer.
            server.env(name, project.root().path());
        }
        server.stdin(Stdio::piped()).stdout(Stdio::piped());
        let mut server = spawn(&mut server).unwrap();
        let output = BufReader::new(server.stdout.take().unwrap()).lines();
        let (tell, answers) = mpsc::channel();
        thread::spawn(move || {
            let messages =
                output.filter_map(|line| serde_json::from_str::<Value>(&line.ok()?).ok());
            for message in messages.filter(Value::is_object) {
                let _ = tell.send(message);
            }
        });
        Self {
            input: server.stdin.take(),
            project,
            server,
            answers,
        }
    }

    fn send(&mut self, message: &Value) {
        writeln!(self.input.as_mut().unwrap(), "{message}").unwrap();
    }

    fn ask(&mut self, id: u32, work: &str) {
        let params = json!({ "name": "code_symbols", "arguments": { "name": work } });
        self.send(&json!({ "id": id, "method": "tools/call", "params": params }));
    }

    fn cancel(&mut self, id: u32) {
        let params = json!({ "requestId": id });
        self.send(&json!({ "method": "notifications/cancelled", "params": params }));
        // What came before this has been read when the answer is here.
        self.send(&json!({ "id": "all read", "method": "ping" }));
        assert_eq!(self.next()["id"], "all read");
    }

    fn next(&self) -> Value {
        self.answers.recv_timeout(Duration::from_secs(20)).unwrap()
    }

    /// The next answer: to which question, its text, and whether it is a refusal.
    fn answer(&self) -> (u64, String, bool) {
        let answer = self.next();
        let result = &answer["result"];
        let text = result["content"][0]["text"].as_str();
        (
            answer["id"].as_u64().unwrap(),
            text.unwrap().to_owned(),
            result["isError"].as_bool().unwrap(),
        )
    }

    fn runs(&self, name: &str) -> bool {
        is_locked(self.project.root().path().join(name))
    }

    fn wait_until_it_runs(&self, name: &str) {
        wait_until(name, || self.runs(name));
    }

    fn wait_until_it_ends(&self, name: &str) {
        wait_until(name, || !self.runs(name));
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        let _ = self.server.kill();
        let _ = self.server.wait();
    }
}

const FOUND_NOTHING: &str = "Complete: no declarations.";

#[test]
fn an_answer_does_not_wait_for_its_process() {
    let mut host = Host::new(1, 60_000);
    host.ask(1, "tidy a");
    let (question, text, refused) = host.answer();
    assert_eq!((question, refused), (1, false));
    assert!(text.starts_with(FOUND_NOTHING), "{text}");
    // There is room for the next one, too.
    host.ask(2, "find b");
    assert_eq!(host.answer().0, 2);
    assert!(host.runs("a.question"));
    // It cannot be cancelled any more, so it can finish what it is doing.
    host.cancel(1);
    assert!(host.runs("a.question"));
    host.project.write("a.go", "");
    host.wait_until_it_ends("a.question");
}

#[test]
fn a_cancelled_question_ends_and_gets_no_answer() {
    let mut host = Host::new(2, 60_000);
    host.ask(1, "hang a");
    host.ask(2, "wait b");
    host.ask(3, "wait c");
    host.wait_until_it_runs("a.program");
    host.wait_until_it_runs("b.question");
    // One that runs, and one that has not begun yet.
    host.cancel(3);
    host.cancel(1);
    host.wait_until_it_ends("a.program");
    host.wait_until_it_ends("a.question");
    assert!(host.runs("b.question"));
    host.project.write("b.go", "");
    assert_eq!(host.answer().0, 2);
    assert!(!host.project.root().path().join("c.question").exists());
}

fn every_process_ends_when(end: impl FnOnce(&mut Host)) {
    let mut host = Host::new(4, 60_000);
    let all = ["a.question", "a.program", "b.question", "b.program"];
    host.ask(1, "hang a");
    host.ask(2, "hang b");
    for name in all {
        host.wait_until_it_runs(name);
    }
    end(&mut host);
    let ended = || host.server.try_wait().unwrap().is_some();
    wait_until("the server has ended", ended);
    for name in all {
        host.wait_until_it_ends(name);
    }
}

#[test]
fn everything_ends_when_the_host_closes_the_input() {
    every_process_ends_when(|host| drop(host.input.take()));
}

#[test]
fn everything_ends_when_the_server_is_killed() {
    // On every system this is the end that nobody can prepare for.
    every_process_ends_when(|host| host.server.kill().unwrap());
}

#[test]
fn questions_run_side_by_side_as_far_as_there_is_room() {
    let mut host = Host::new(2, 60_000);
    for (id, work) in [(1, "wait a"), (2, "wait b"), (3, "wait c")] {
        host.ask(id, work);
    }
    host.wait_until_it_runs("a.question");
    host.wait_until_it_runs("b.question");
    thread::sleep(Duration::from_millis(100));
    assert!(!host.runs("c.question"));
    // The answers come as they are ready, and whoever waits comes next.
    host.project.write("b.go", "");
    assert_eq!(host.answer().0, 2);
    host.wait_until_it_runs("c.question");
    host.project.write("c.go", "");
    assert_eq!(host.answer().0, 3);
    host.project.write("a.go", "");
    assert_eq!(host.answer().0, 1);
}

#[test]
fn a_question_does_not_wait_for_ever() {
    let mut host = Host::new(1, 300);
    host.ask(1, "hang a");
    host.wait_until_it_runs("a.program");
    host.ask(2, "wait b");
    let (id, text, refused) = host.answer();
    assert_eq!((id, refused), (2, true));
    assert!(
        text.starts_with("No answer (busy): it has waited"),
        "{text}"
    );
    // The other one goes on.
    assert!(host.runs("a.program"));
}

#[test]
fn a_process_without_an_answer() {
    let mut host = Host::new(2, 60_000);
    let refusal = |host: &mut Host, work: &str, why: &str| {
        host.ask(1, work);
        let (_, text, refused) = host.answer();
        assert!(refused && text.contains(why), "{text}");
        assert!(text.ends_with("restart the session.\n"), "{text}");
    };
    for work in ["crash now", "fall down"] {
        refusal(&mut host, work, "ended without an answer, ");
    }
    // The next question has a process of its own.
    host.ask(2, "find it");
    assert!(host.answer().1.starts_with(FOUND_NOTHING));
    // An update has taken the program away.
    host.project.write("updated", "");
    refusal(&mut host, "find it", "does not start");
}

/// What the server says to these lines, without any process.
fn said_to(lines: &str) -> Vec<Value> {
    #[derive(Clone, Default)]
    struct Output(Arc<Mutex<Vec<u8>>>);

    impl Write for Output {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0.lock().unwrap().write(bytes)
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    let output = Output::default();
    let processes = Processes {
        start: |_| unreachable!("no question comes that far"),
        most: 1,
        patience: Duration::ZERO,
    };
    serve(lines.as_bytes(), output.clone(), processes).unwrap();
    let said = output.0.lock().unwrap();
    let lines = said
        .split(|byte| *byte == b'\n')
        .filter(|line| !line.is_empty());
    lines
        .map(|line| serde_json::from_slice(line).unwrap())
        .collect()
}

fn said_to_one(message: &Value) -> Value {
    let mut said = said_to(&message.to_string());
    assert_eq!(said.len(), 1, "{said:?}");
    said.remove(0)
}

#[test]
fn a_session_that_begins_with_initialize() {
    let version = |asked: &str| {
        let params = json!({ "protocolVersion": asked, "capabilities": {} });
        let said = said_to_one(&json!({ "id": 0, "method": "initialize", "params": params }));
        let result = &said["result"];
        assert_eq!(result["capabilities"], json!({ "tools": {} }));
        assert_eq!(result["serverInfo"], this());
        assert_eq!(result["instructions"], INSTRUCTIONS);
        assert!(result["resultType"].is_null());
        result["protocolVersion"].as_str().unwrap().to_owned()
    };
    assert_eq!(version("2025-06-18"), "2025-06-18");
    assert_eq!(version("2077-01-01"), "2025-11-25");

    let session = r#"
        {"jsonrpc": "2.0", "method": "notifications/initialized"}
        {"jsonrpc": "2.0", "id": "a", "method": "ping"}
        {"jsonrpc": "2.0", "id": 7, "method": "tools/list"}
    "#;
    let said = said_to(session);
    assert_eq!(
        said[0],
        json!({ "jsonrpc": "2.0", "id": "a", "result": {} })
    );
    assert_eq!((said.len(), &said[1]["id"]), (2, &json!(7)));
    let tools = said[1]["result"]["tools"].as_array().unwrap();
    assert_eq!(tools.len(), OFFERS.len());
}

#[test]
fn a_host_that_says_its_version_each_time() {
    let ask = |method: &str, version: &str, more: Value| {
        let mut meta = json!({ "io.modelcontextprotocol/protocolVersion": version });
        meta.as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        said_to_one(&json!({ "id": 1, "method": method, "params": { "_meta": meta } }))
    };
    let able = json!({ "io.modelcontextprotocol/clientCapabilities": {} });
    let found = ask("server/discover", PROTOCOL, able.clone());
    let result = &found["result"];
    assert_eq!(result["supportedVersions"], json!([PROTOCOL]));
    assert_eq!(result["resultType"], "complete");
    assert_eq!(
        result["_meta"]["io.modelcontextprotocol/serverInfo"],
        this()
    );
    let listed = ask("tools/list", PROTOCOL, able.clone());
    assert_eq!(listed["result"]["resultType"], "complete");
    assert_eq!(listed["result"]["cacheScope"], "public");

    let other = ask("tools/list", "2077-01-01", able);
    assert_eq!(
        other["error"],
        json!({
            "code": -32022,
            "message": "Unsupported protocol version",
            "data": { "supported": [PROTOCOL], "requested": "2077-01-01" },
        })
    );
    let unable = ask("tools/list", PROTOCOL, json!({}));
    assert_eq!(unable["error"]["code"], -32602);
}

#[test]
fn what_the_server_does_not_understand() {
    let error = |line: &str| {
        let mut said = said_to(line);
        assert_eq!(said.len(), 1, "{said:?}");
        let said = said.remove(0);
        (said["id"].clone(), said["error"]["code"].as_i64().unwrap())
    };
    assert_eq!(error("{"), (Value::Null, -32700));
    assert_eq!(
        error(r#"[{"id": 1, "method": "ping"}]"#),
        (Value::Null, -32600)
    );
    assert_eq!(error(r#"{"id": 1, "result": {}}"#), (Value::Null, -32600));
    assert_eq!(
        error(r#"{"id": 1, "method": "prompts/list"}"#),
        (json!(1), -32601)
    );
    let unknown = r#"{"id": 1, "method": "tools/call", "params": {"name": "code_rename"}}"#;
    assert_eq!(error(unknown), (json!(1), -32602));

    // Wrong arguments are something that the model can repair, so it has to read about them.
    let params = json!({ "name": "code_search", "arguments": { "patern": "a" } });
    let wrong = said_to_one(&json!({ "id": 1, "method": "tools/call", "params": params }));
    assert_eq!(wrong["result"]["isError"], true);
    let text = wrong["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        text.starts_with("No answer (invalidQuestion): unknown field `patern`"),
        "{text}"
    );
}
