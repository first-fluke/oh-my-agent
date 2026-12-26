//! Questions to the compiler. It is `tsrs`, TypeScript 7 in Rust, and a part of this program.
//!
//! It takes the questions of its own API, like the program `tsrs --api`, and gives the same answers. Which files it
//! finds says `given.rs`. What limits a question holds for it, too: [`Context::guard`] ends the process when it needs
//! too much or does not come to an end, and a panic of the compiler is the failure of one question to it.

use std::marker::PhantomData;
use std::mem;
use std::sync::Arc;

use oma_code_core::{Context, OwnWork, Reason, Refusal};
use serde::Serialize;
use serde::de::DeserializeOwned;
use tsrs_api::{Handler, Response, Session, SessionOptions};
use tsrs_vfs::bundled;

use crate::given::Files;

/// Why a step has no result.
#[derive(Debug)]
pub enum Failure {
    /// The question is over: a limit is reached, or nobody waits for the answer.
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

/// An answer as it comes, or why there is none.
pub type Raw = Result<Vec<u8>, String>;

/// A question to the compiler that has an answer in JSON.
pub struct Request<T> {
    method: &'static str,
    /// The name of the method, and behind it the parameters.
    bytes: Vec<u8>,
    answer: PhantomData<T>,
}

impl<T: DeserializeOwned> Request<T> {
    pub fn new(method: &'static str, parameters: &impl Serialize) -> Self {
        let mut bytes = method.as_bytes().to_vec();
        serde_json::to_writer(&mut bytes, parameters).expect("parameters are plain data");
        Self {
            method,
            bytes,
            answer: PhantomData,
        }
    }

    /// Two requests with the same bytes have the same answer as long as nothing is loaded.
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// What an answer to this says.
    pub fn read(&self, answer: &Raw) -> Result<T, String> {
        let json = match answer.as_ref().map_err(Clone::clone)?.as_slice() {
            // Without a text the compiler says that there is nothing.
            b"" => b"null",
            json => json,
        };
        serde_json::from_slice(json).map_err(|error| failed(self.method, &error.to_string()))
    }
}

fn failed(method: &str, why: &str) -> String {
    format!("tsrs, {method}: {why}")
}

/// The compiler of one question.
pub struct Api<'q> {
    context: &'q Context,
    /// Nothing once it was ended before its time.
    running: Option<Running>,
}

struct Running {
    session: Arc<Session>,
    memory: OwnWork,
}

impl<'q> Api<'q> {
    /// It loads nothing yet. `usual_mb` is the memory that this process normally needs with what it will load.
    pub fn start(context: &'q Context, files: &Arc<Files>, usual_mb: u32) -> Result<Self, Refusal> {
        let memory = context.work(usual_mb)?;
        let root = files.root().to_owned();
        let files = Arc::new(bundled::wrap_fs(files.clone()));
        let options = SessionOptions::new(root, bundled::lib_path(), files, true);
        let session = Session::new(options);
        Ok(Self {
            context,
            running: Some(Running { session, memory }),
        })
    }

    /// Memory for a step that needs more than the compiler was started for. `false`: others wait for it, so
    /// this one has to end and a new one has to wait, too.
    pub fn reserve(&self, usual_mb: u32) -> bool {
        let running = self.running.as_ref();
        running.is_some_and(|running| running.memory.reserve(usual_mb))
    }

    /// Ends the compiler before its time, and gives its memory back.
    pub fn end(&mut self) {
        if let Some(Running { session, .. }) = self.running.take() {
            session.close();
        }
    }

    /// Asks a question. The answer is JSON, or a syntax tree in the form of the compiler.
    ///
    /// # Errors
    /// The question is over.
    pub fn ask<T>(&self, request: &Request<T>) -> Result<Raw, Refusal> {
        self.context.check()?;
        let running = self.running.as_ref();
        let running = running.expect("nobody asks a compiler that was ended");
        let parameters = &request.bytes[request.method.len()..];
        let answer = running.session.handle_request(request.method, parameters);
        Ok(match answer {
            Ok(Response::Json(text)) => Ok(text.into_bytes()),
            Ok(Response::Binary(bytes)) => Ok(bytes),
            Err(error) => {
                // A panic comes with everything that led to it; its first line says what it was.
                let why = error.to_string();
                Err(failed(
                    request.method,
                    why.lines().next().unwrap_or_default(),
                ))
            }
        })
    }

    /// The same for a step that cannot go on without the answer.
    ///
    /// # Errors
    /// The question is over, or the compiler fails.
    pub fn need<T: DeserializeOwned>(&self, request: &Request<T>) -> Result<T, Failure> {
        let answer = self.ask(request)?;
        request.read(&answer).map_err(Failure::Unexpected)
    }
}

impl Drop for Api<'_> {
    fn drop(&mut self) {
        if self.context.ends_with_question()
            && let Some(Running { session, .. }) = self.running.take()
        {
            // To take it apart costs a tenth of a second after a large project, and the system does not need that.
            mem::forget(session);
        }
        self.end();
    }
}

#[cfg(test)]
mod tests {
    use oma_code_core::testing::Project;
    use serde_json::{Value, json};

    use super::*;
    use crate::disk::{Disk, join};

    /// A project in which `a.ts` is open, and the parameters of a question about it.
    fn opened(api: &Api, disk: &Disk) -> Value {
        let open = json!({ "openProjects": [join(disk.root(), "tsconfig.json")] });
        let opened: Value = api.need(&Request::new("createSnapshot", &open)).unwrap();
        json!({
            "snapshot": opened["snapshot"],
            "project": opened["projects"][0]["handle"],
            "file": join(disk.root(), "a.ts"),
        })
    }

    #[test]
    fn an_answer_or_why_there_is_none() {
        let project = Project::new(&[("tsconfig.json", "{}"), ("a.ts", "const total = 1;")]);
        let context = project.context();
        let disk = Disk::new(&context);
        let files = Arc::new(Files::new(&context, disk.folders()));
        let api = Api::start(&context, &files, 25).unwrap();
        let mut about = opened(&api, &disk);
        about["position"] = 6.into();
        let symbol = Request::<Value>::new("getSymbolAtPosition", &about);
        assert_eq!(api.need(&symbol).unwrap()["name"], "total");
        // What is no answer to a question says why, and the next one has one again.
        let wrong = Request::<u32>::new("getSymbolAtPosition", &about);
        let unknown = Request::<Value>::new("noSuchMethod", &about);
        let whys = [api.need(&wrong).map(drop), api.need(&unknown).map(drop)];
        for (why, begin) in whys
            .into_iter()
            .zip(["getSymbolAtPosition", "noSuchMethod"])
        {
            let Err(Failure::Unexpected(why)) = why else {
                panic!("{begin}: {why:?}");
            };
            assert!(why.starts_with(&format!("tsrs, {begin}: ")), "{why}");
        }
        assert_eq!(api.need(&symbol).unwrap()["name"], "total");
    }

    #[test]
    fn nobody_takes_a_compiler_apart_at_the_end() {
        let project = Project::new(&[("tsconfig.json", "{}"), ("a.ts", "")]);
        for ends_with_question in [false, true] {
            let context = project.context();
            if ends_with_question {
                context.guard(drop);
            }
            let disk = Disk::new(&context);
            let files = Arc::new(Files::new(&context, disk.folders()));
            let mut api = Api::start(&context, &files, 25).unwrap();
            opened(&api, &disk);
            let session = Arc::downgrade(&api.running.as_ref().unwrap().session);
            // One that ends before its time gives its memory back in any case.
            api.end();
            assert!(session.upgrade().is_none());
            let api = Api::start(&context, &files, 25).unwrap();
            let session = Arc::downgrade(&api.running.as_ref().unwrap().session);
            drop(api);
            assert_eq!(session.upgrade().is_some(), ends_with_question);
        }
    }
}
