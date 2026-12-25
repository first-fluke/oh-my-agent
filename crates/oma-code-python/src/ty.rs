//! `ty server`: the type checker as a program that answers for one question.
//!
//! It gets its settings, the texts and all places at once, and answers in any order. One place that it
//! cannot answer does not spoil the others.

use std::borrow::Cow;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::ffi::OsStr;
use std::fs::File;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;
use std::sync::Arc;

use oma_code_core::{
    Context, Flag, Position, ProjectPath, Protocol, Reason, Refusal, Server, Severity, SourceText,
    Span, Tool, Unread, uri,
};
use oma_code_syntax::Outline;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::environment::{Installed, among_packages, is_among_links, real};
use crate::files::Files;
use crate::setup::{Setup, Temporary, unwritable, written};
use crate::tokens::{in_name, name_at};
use crate::typeshed;

/// The memory that `ty` needs for a question as a rule.
const USUAL_MB: u32 = 50;

/// So many questions wait for their answers at most. `ty` takes 2,048 and refuses more.
const WAITING: usize = 1000;

/// The number of threads with which `ty` looks at the parts of one file.
const THREADS: &str = "RAYON_NUM_THREADS";

/// What `ty` says about one of many things that it was asked, or why it could not.
pub type Said<T> = Result<T, String>;

/// A place in a file of the project, as an offset in its text.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Spot {
    pub path: ProjectPath,
    pub offset: usize,
}

impl Spot {
    pub fn new(path: &ProjectPath, offset: usize) -> Self {
        Self {
            path: path.clone(),
            offset,
        }
    }
}

/// What `ty` leads to.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Target {
    /// A name in a file of the project.
    Inside(Spot),
    /// A whole file of the project.
    Module(ProjectPath),
    /// In a package, or in the standard library. The files of the library go away with `ty`, and [`Ty::keep`] leads to
    /// those that stay.
    Outside(PathBuf, Position),
}

impl Target {
    /// The file of the project that it leads to.
    pub fn path(&self) -> Option<&ProjectPath> {
        match self {
            Self::Inside(Spot { path, .. }) | Self::Module(path) => Some(path),
            Self::Outside(..) => None,
        }
    }
}

/// What is known about a value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type {
    /// It is made from the class at this place, or is the class itself.
    Class(Target),
    /// It can have what was asked, whatever that is: nobody knows its type, or it is some module, a mock, or a
    /// `Mapping`, and every `TypedDict` is one.
    Any,
    /// A value that is declared as an `object` can be anything as well, but a class has nothing from it.
    Object,
    /// `ty` thinks that the program never comes here.
    Never,
    /// A function, or a type that stands for others.
    Other,
}

/// What `ty` says about a stretch of a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub span: Span,
    pub severity: Severity,
    pub code: Option<String>,
    pub message: String,
}

/// What `ty` has looked at for its answers.
#[derive(Debug, Default)]
pub struct Seen {
    /// The files that it was asked about, and the names at the places there.
    pub asked: BTreeSet<ProjectPath>,
    pub names: BTreeSet<String>,
    /// The files of the project in which it has followed imports.
    pub used: HashSet<ProjectPath>,
}

/// What stands before and behind the name of a file in the log of `ty`, after the word `Applying`.
const NAMING: [(&str, &str); 2] = [
    ("override for file `", "`: include=["),
    ("multiple overrides for file `", "`: (include=["),
];

/// The running `ty`. It ends when this is dropped.
pub struct Ty<'c> {
    context: &'c Context,
    server: Server,
    /// So many questions are on their way at a time.
    waiting: usize,
    /// The texts that `ty` has from here, with their versions.
    opened: HashMap<ProjectPath, (Arc<SourceText>, u32)>,
    /// The files that `ty` has named, by their addresses.
    named: HashMap<String, Named>,
    /// The files and names that it was asked about.
    asked: BTreeSet<ProjectPath>,
    names: BTreeSet<String>,
    /// It has written a file for the last answers.
    has_written: bool,
    /// The packages that it sees.
    installed: Option<Rc<Installed>>,
    /// They go when `ty` is gone.
    _temporary: Vec<Temporary>,
    /// Here are its log and its cache.
    folder: Temporary,
}

enum Named {
    Inside(ProjectPath),
    Outside(PathBuf),
    /// A file of the project that lies in the environment once more, and nobody knows which one.
    Copy(PathBuf),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
struct Row {
    line: u32,
    character: u32,
}

#[derive(Debug, Deserialize)]
struct Stretch {
    start: Row,
    end: Row,
}

#[derive(Debug, Deserialize)]
struct Located {
    uri: String,
    range: Stretch,
}

/// A class above another one.
#[derive(Deserialize)]
struct Above {
    uri: String,
    #[serde(rename = "selectionRange")]
    range: Stretch,
}

#[derive(Deserialize)]
struct Report {
    items: Vec<Reported>,
}

#[derive(Deserialize)]
struct Reported {
    range: Stretch,
    severity: Option<u8>,
    code: Option<Value>,
    message: String,
}

#[derive(Deserialize)]
struct Shown {
    #[serde(rename = "type")]
    kind: u8,
    message: String,
}

impl<'c> Ty<'c> {
    /// Starts `ty` in the root of the project, with this virtual environment. It loads nothing before
    /// [`begin`](Self::begin), so the settings can be put together while it gets up.
    pub fn start(context: &'c Context, environment: Option<&Path>) -> Result<Self, Refusal> {
        Self::run(context, environment, WAITING)
    }

    /// Starts a `ty` that does one thing after the other, for whoever compares what it says about two texts.
    /// Otherwise, where types need each other in a circle, it depends on the fastest thread whether there
    /// is an error, and how `ty` words it. A large file takes a third longer in this way.
    pub fn start_steady(context: &'c Context, environment: Option<&Path>) -> Result<Self, Refusal> {
        Self::run(context, environment, 1)
    }

    fn run(
        context: &'c Context,
        environment: Option<&Path>,
        waiting: usize,
    ) -> Result<Self, Refusal> {
        let folder = Temporary::new(|_| Ok(()))?;
        let mut command = Command::new(context.tool(Tool::Ty)?);
        command.arg("server").current_dir(context.root().path());
        command.env(typeshed::CACHE, folder.path());
        match environment {
            Some(folder) => command.env("VIRTUAL_ENV", folder),
            None => command.env_remove("VIRTUAL_ENV"),
        };
        if waiting == 1 {
            command.env(THREADS, "1");
        }
        let server = Server::start(context, command, USUAL_MB, Protocol::LanguageServer)?;
        Ok(Self {
            context,
            server,
            waiting,
            opened: HashMap::new(),
            named: HashMap::new(),
            asked: BTreeSet::new(),
            names: BTreeSet::new(),
            has_written: false,
            installed: None,
            _temporary: vec![],
            folder,
        })
    }

    /// Says how to look at the project, or at the part of it that this folder is. Everything else comes
    /// after this.
    pub fn begin(&mut self, folder: &ProjectPath, setup: Setup) -> Result<(), Refusal> {
        let root = self.uri(folder);
        let mut options = setup.options;
        self._temporary = setup.temporary;
        self.installed = setup.installed;
        options["logFile"] = written(&self.log()).into();
        options["logLevel"] = "debug".into();
        // `ty` asks for the settings of a file before it follows an import there, and writes down when they are not
        // those of all files. These say the same as without them.
        options["configuration"]["overrides"] = json!([{
            "include": ["**"],
            "analysis": { "allowed-unresolved-imports": [] },
        }]);
        // Without this the settings of a project could start `uv`, and that could want the network.
        options["untrustedWorkspace"] = true.into();
        options["diagnosticMode"] = "openFilesOnly".into();
        let hello = json!({
            "processId": std::process::id(),
            "rootUri": root,
            "workspaceFolders": [{ "uri": root, "name": "project" }],
            "initializationOptions": options,
            "capabilities": {
                "general": { "positionEncodings": ["utf-16"] },
                // Without this `ty` checks every text that is opened, and nobody has asked for it.
                "textDocument": { "diagnostic": {} },
            },
        });
        // The answer only says what `ty` can do, and that is known. So nobody waits for it.
        let _ = self.server.ask("initialize", hello)?;
        self.server.tell("initialized", json!({}))
    }

    fn log(&self) -> PathBuf {
        self.folder.path().join("log")
    }

    /// What it has looked at for everything that it has answered so far.
    pub fn seen(&self) -> Result<Seen, Refusal> {
        if self.asked.is_empty() {
            // Then its log can be missing.
            return Ok(Seen::default());
        }
        let failed = |why: &str| {
            let message = format!("cannot read what `ty` has written down: {why}");
            Refusal::new(Reason::EngineFailed, message)
        };
        let log = File::open(self.log()).map_err(|error| failed(&error.to_string()))?;
        let mut used = HashSet::new();
        for line in BufReader::new(log).lines() {
            let line = line.map_err(|error| failed(&error.to_string()))?;
            let Some((_, line)) = line.split_once("Applying ") else {
                continue;
            };
            for (before, behind) in NAMING {
                if let Some(named) = line.strip_prefix(before) {
                    let (file, _) = named
                        .split_once(behind)
                        .ok_or_else(|| failed("a line has no end"))?;
                    used.extend(in_project(self.context, Path::new(file)));
                }
            }
        }
        // `ty` does not say when the disk is full. Then places are missing in its answers, and lines in its log.
        probe_space(self.folder.path())?;
        Ok(Seen {
            asked: self.asked.clone(),
            names: self.names.clone(),
            used,
        })
    }

    /// Gives `ty` the text of a file as this question reads it.
    pub fn open(&mut self, path: &ProjectPath) -> Result<(), Refusal> {
        if self.opened.contains_key(path) {
            return Ok(());
        }
        let text = self.context.read(path)?;
        self.write(path, text)
    }

    /// Gives `ty` another text for a file than the one on the disk.
    pub fn write(&mut self, path: &ProjectPath, text: Arc<SourceText>) -> Result<(), Refusal> {
        let uri = self.uri(path);
        let content = text.as_str();
        let before = self.opened.get(path).map_or(0, |(_, version)| *version);
        let version = before + 1;
        if before == 0 {
            let document =
                json!({ "uri": uri, "languageId": "python", "version": version, "text": content });
            let opened = json!({ "textDocument": document });
            self.server.tell("textDocument/didOpen", opened)?;
        } else {
            let changed = json!({
                "textDocument": { "uri": uri, "version": version },
                "contentChanges": [{ "text": content }],
            });
            self.server.tell("textDocument/didChange", changed)?;
        }
        self.opened.insert(path.clone(), (text, version));
        Ok(())
    }

    /// Where the names at these places are declared. Imports on the way are followed, and the parameter of a test
    /// leads to the fixture that it asks for.
    pub fn definitions(&mut self, spots: &[Spot]) -> Result<Vec<Said<Vec<Target>>>, Refusal> {
        let mut all = self.about_places("textDocument/declaration", spots, &json!({}))?;
        self.go_on(spots, &mut all, |spot, target| {
            // Only the second question knows fixtures, and the source of a stub.
            matches!(target, Target::Inside(there) if there == spot)
                || target.path().is_some_and(is_stub)
        })?;
        // Many places lead to the same declaration.
        let mut known = HashMap::new();
        for targets in all.iter_mut().flatten() {
            targets.retain(|target| {
                let known = known.entry(target.clone());
                !*known.or_insert_with_key(|target| self.is_of_another(target))
            });
        }
        Ok(all)
    }

    /// Goes on to the source where a name is declared in a stub of Python or of a package.
    pub fn sources(
        &mut self,
        spots: &[Spot],
        all: &mut [Said<Vec<Target>>],
    ) -> Result<(), Refusal> {
        self.go_on(spots, all, |_, target| target.path().is_none())
    }

    /// Leads to the files with the types of Python that stay when `ty` is gone.
    pub fn keep(&self, all: &mut [Said<Vec<Target>>]) -> Result<(), Refusal> {
        let ty = self.context.tool(Tool::Ty)?;
        let folder = self.folder.path();
        for said in all {
            let kept = said.iter_mut().flatten().try_for_each(|target| {
                if let Target::Outside(file, _) = target
                    && let Some(own) = typeshed::below(folder, file)
                {
                    *file = typeshed::keep(own, folder, &typeshed::lasting(&ty)?)?;
                }
                Ok(())
            });
            if let Err(error) = kept {
                *said = Err(unwritable(&error));
            }
        }
        Ok(())
    }

    /// Asks a second time where one of the declarations is like this.
    ///
    /// `ty` finds the source of a stub by the name of its module alone, and that can be another one with this name. So
    /// the source counts only when it belongs to the stub.
    fn go_on(
        &mut self,
        spots: &[Spot],
        all: &mut [Said<Vec<Target>>],
        has_more: impl Fn(&Spot, &Target) -> bool,
    ) -> Result<(), Refusal> {
        let places = all.iter().zip(spots).enumerate();
        let places = places.filter(|(_, (declared, spot))| {
            let mut declared = declared.iter().flatten();
            declared.any(|target| has_more(spot, target))
        });
        let (places, spots): (Vec<_>, Vec<_>) =
            places.map(|(at, (_, spot))| (at, spot.clone())).unzip();
        if places.is_empty() {
            return Ok(());
        }
        let further = self.about_places("textDocument/definition", &spots, &json!({}))?;
        for (at, further) in places.into_iter().zip(further) {
            let (Ok(declared), Ok(further)) = (&all[at], further) else {
                continue;
            };
            if further.is_empty() {
                continue;
            }
            let is_known = |target: &&Target| {
                let name = target.path().map(module);
                declared
                    .iter()
                    .any(|known| known.path().map(module) == name)
            };
            let stub = declared
                .iter()
                .find(|target| target.path().is_none_or(is_stub));
            let other = further.iter().find(|target| !is_known(target));
            all[at] = match stub.zip(other) {
                None => Ok(further),
                Some((stub, other)) => match stub.path().zip(other.path()) {
                    Some((stub, other)) => Err(format!(
                        "nobody knows whether {stub} is the stub of {other}"
                    )),
                    None => continue,
                },
            };
        }
        Ok(())
    }

    /// For `ty` the first parameter of every method is the object, and what the method puts into it declares
    /// attributes of the class. In a static method it is something else.
    fn is_of_another(&self, target: &Target) -> bool {
        let Target::Inside(Spot { path, offset }) = target else {
            return false;
        };
        let Ok(text) = self.text(path) else {
            return false;
        };
        let before = text.as_str()[..*offset].trim_end().strip_suffix('.');
        let object = before.and_then(|before| before.rsplit(|c| !in_name(c)).next());
        if matches!(object, None | Some("self")) {
            return false;
        }
        let line = text.position(*offset).line();
        Outline::of(self.context, path).is_ok_and(|outline| {
            let mut methods = outline.all().iter();
            methods.any(|method| {
                method.flags.contains(&Flag::Static)
                    && (method.start_line..=method.end_line).contains(&line)
            })
        })
    }

    /// Every place that means what the name at each of these places means, its declarations as well.
    pub fn references(&mut self, spots: &[Spot]) -> Result<Vec<Said<Vec<Target>>>, Refusal> {
        let context = json!({ "includeDeclaration": true });
        self.about_places("textDocument/references", spots, &context)
    }

    /// Where the types of the values at these places are declared.
    pub fn type_definitions(&mut self, spots: &[Spot]) -> Result<Vec<Said<Vec<Target>>>, Refusal> {
        self.about_places("textDocument/typeDefinition", spots, &json!({}))
    }

    /// Does this target from [`type_definitions`](Self::type_definitions) say that the program never comes here?
    pub fn is_never(&self, target: &Target) -> bool {
        self.type_at(target.clone()) == Type::Never
    }

    /// What the values at these places are: several where it can be one or the other, and nothing for what is
    /// written nowhere, like the method `get` of a `TypedDict`.
    pub fn types(&mut self, spots: &[Spot]) -> Result<Vec<Said<Vec<Type>>>, Refusal> {
        let all = self.type_definitions(spots)?;
        let all = all.into_iter().map(|targets| {
            let targets = targets?.into_iter();
            Ok(targets.map(|target| self.type_at(target)).collect())
        });
        Ok(all.collect())
    }

    /// The modules that the names at these places stand for. Of `shop.cart.Cart` this alone leads from `cart` to its file.
    pub fn modules(&mut self, spots: &[Spot]) -> Result<Vec<Option<Target>>, Refusal> {
        let all = self.about_places("textDocument/typeDefinition", spots, &json!({}))?;
        let all = all.into_iter().zip(spots).map(|(types, spot)| {
            let text = self.text(&spot.path).ok()?;
            let name = name_at(text.as_str(), spot.offset);
            types.ok()?.into_iter().find_map(|target| match target {
                // The range that `ty` gives is the whole file.
                Target::Inside(Spot { path, offset: 0 }) | Target::Module(path)
                    if is_called(Path::new(path.as_str()), name) =>
                {
                    Some(Target::Module(path))
                }
                Target::Outside(file, Position::START) if is_called(&file, name) => {
                    Some(Target::Outside(file, Position::START))
                }
                _ => None,
            })
        });
        Ok(all.collect())
    }

    /// What the declaration of a type says about its values.
    fn type_at(&self, target: Target) -> Type {
        let (text, offset, file) = match &target {
            Target::Module(_) => return Type::Any,
            Target::Inside(spot) => {
                let text = self.text(&spot.path).ok();
                (text, Some(spot.offset), None)
            }
            Target::Outside(path, at) => {
                let text = self.context.read_outside(path).ok();
                let offset = text.as_ref().and_then(|text| text.offset(*at));
                (
                    text,
                    offset,
                    path.file_stem().and_then(|name| name.to_str()),
                )
            }
        };
        let (Some(text), Some(offset)) = (text, offset) else {
            return Type::Other;
        };
        let (before, name) = text.as_str().split_at(offset);
        let end = name.find(|c| !in_name(c));
        match (file.unwrap_or_default(), &name[..end.unwrap_or(name.len())]) {
            ("typing" | "typing_extensions", "Never" | "NoReturn") => Type::Never,
            ("typing", "Any" | "Mapping")
            // `Unknown` is there, and only `ty` has it.
            | ("_internal", _)
            | ("builtins", "type")
            | ("types", "ModuleType")
            | ("mock", _) => Type::Any,
            ("builtins", "object") => Type::Object,
            _ if before.trim_end().ends_with("class") => Type::Class(target),
            _ => Type::Other,
        }
    }

    /// The classes in the brackets behind a class of the project. Of several that one can be it is the first, and
    /// those that `ty` is not sure about are missing.
    pub fn bases(&mut self, class: &Spot) -> Result<Said<Vec<Target>>, Refusal> {
        let (line, character) = self.text(&class.path)?.to_lsp(class.offset);
        let at = json!({ "line": line, "character": character });
        let range = json!({ "start": at, "end": at });
        let uri = self.uri(&class.path);
        let item = json!({
            "name": "", "kind": 5, "uri": uri, "range": range, "selectionRange": range,
        });
        let asked = [json!({ "item": item })];
        let mut said = self.ask_all::<Option<Vec<Above>>>("typeHierarchy/supertypes", &asked)?;
        let said = said.pop().expect("one answer for each question");
        Ok(said.and_then(|above| {
            let above = above.unwrap_or_default().into_iter();
            let places = above.map(|Above { uri, range }| Located { uri, range });
            places.map(|place| self.target(place)).collect()
        }))
    }

    /// What is wrong in these files, each in the text that was opened last.
    pub fn diagnostics(
        &mut self,
        paths: &[ProjectPath],
    ) -> Result<Vec<Said<Vec<Finding>>>, Refusal> {
        for path in paths {
            self.open(path)?;
            self.asked.insert(path.clone());
        }
        let questions = paths.iter().map(|path| {
            let document = json!({ "uri": self.uri(path) });
            json!({ "textDocument": document })
        });
        let questions: Vec<_> = questions.collect();
        let reports = self.ask_all::<Report>("textDocument/diagnostic", &questions)?;
        let reports = paths.iter().zip(reports).map(|(path, report)| {
            let (text, _) = &self.opened[path];
            let found = report?.items.into_iter().map(|found| finding(text, found));
            let found = found.collect::<Option<_>>();
            found.ok_or_else(|| other_text(path))
        });
        Ok(reports.collect())
    }

    fn about_places(
        &mut self,
        method: &str,
        spots: &[Spot],
        context: &Value,
    ) -> Result<Vec<Said<Vec<Target>>>, Refusal> {
        // All texts come first: one that is opened later makes `ty` begin anew with what it works on.
        for spot in spots {
            self.open(&spot.path)?;
        }
        for Spot { path, offset } in spots {
            if !self.asked.contains(path) {
                self.asked.insert(path.clone());
            }
            let name = name_at(self.opened[path].0.as_str(), *offset);
            if !self.names.contains(name) {
                self.names.insert(name.to_owned());
            }
        }
        let questions = spots.iter().map(|spot| {
            let (line, character) = self.opened[&spot.path].0.to_lsp(spot.offset);
            json!({
                "textDocument": { "uri": self.uri(&spot.path) },
                "position": { "line": line, "character": character },
                "context": context,
            })
        });
        let questions: Vec<_> = questions.collect();
        loop {
            self.has_written = false;
            let answers = self.ask_all::<Option<Vec<Located>>>(method, &questions)?;
            let answers = answers.into_iter().map(|answer| {
                let places = answer?.unwrap_or_default();
                places.into_iter().map(|place| self.target(place)).collect()
            });
            let answers = answers.collect();
            // Of two threads that write the same file at once, one leaves out its place. Now the file is there.
            if !self.has_written {
                return Ok(answers);
            }
        }
    }

    /// Asks the same about many things and waits for all answers.
    fn ask_all<T: DeserializeOwned>(
        &mut self,
        method: &str,
        questions: &[Value],
    ) -> Result<Vec<Said<T>>, Refusal> {
        let mut all = Vec::with_capacity(questions.len());
        for questions in questions.chunks(self.waiting) {
            let asked = questions.iter().map(|asked| self.server.ask(method, asked));
            let asked: Vec<_> = asked.collect::<Result<_, _>>()?;
            for asked in asked {
                all.push(self.server.answer(asked)?);
            }
        }
        match self.trouble() {
            Some(trouble) => Err(Refusal::new(Reason::EngineFailed, trouble)),
            None => Ok(all),
        }
    }

    /// An error that `ty` shows to its user: it cannot work as it was told, and its answers mean nothing.
    fn trouble(&mut self) -> Option<String> {
        let shown = self.server.notices().filter_map(|notice| {
            let shown = notice.method == "window/showMessage";
            shown.then(|| notice.read::<Shown>().ok())?
        });
        // Where it only failed at one question, the answer to this one says so, too.
        let mut errors = shown
            .filter(|shown| shown.kind == 1 && !shown.message.starts_with("ty encountered a "));
        let message = errors.next()?.message;
        Some(if message.starts_with("Failed to load project") {
            "`ty` cannot work with the settings of this project, in `ty.toml` or `[tool.ty]` of \
             `pyproject.toml`; `ty check` tells what is wrong with them"
                .to_owned()
        } else {
            format!("ty: {message}")
        })
    }

    /// A place as `ty` names it.
    fn target(&mut self, place: Located) -> Said<Target> {
        let at = place.range.start;
        let context = self.context;
        let named = self.named.entry(place.uri);
        let named = named.or_insert_with_key(|uri| {
            let named = named_by(context, self.installed.as_deref(), uri);
            if let Named::Outside(file) = &named {
                self.has_written |= typeshed::below(self.folder.path(), file).is_some();
            }
            named
        });
        match named {
            // No name is empty, so this means the file as a module.
            Named::Inside(path) if at == place.range.end => Ok(Target::Module(path.clone())),
            Named::Inside(path) => {
                let path = path.clone();
                let text = self.text(&path).map_err(|unread| unread.message)?;
                let offset = name_in(&text, &place.range).ok_or_else(|| other_text(&path))?;
                Ok(Target::Inside(Spot { path, offset }))
            }
            Named::Outside(file) => {
                let text = context.read_outside(file).ok();
                let place = text.and_then(|text| {
                    let offset = name_in(&text, &place.range)?;
                    Some(text.position(offset))
                });
                let place = place.unwrap_or(Position::from_zero(at.line, at.character));
                Ok(Target::Outside(file.clone(), place))
            }
            Named::Copy(file) => {
                let file = file.display();
                Err(format!(
                    "nobody knows which file of the project is behind {file}"
                ))
            }
        }
    }

    /// The text of a file as `ty` has it.
    pub fn text(&self, path: &ProjectPath) -> Result<Arc<SourceText>, Unread> {
        match self.opened.get(path) {
            Some((text, _)) => Ok(text.clone()),
            None => self.context.read(path),
        }
    }

    fn uri(&self, path: &ProjectPath) -> String {
        uri::from_path(&self.context.root().absolute(path))
    }
}

/// The file that an address of `ty` means.
fn named_by(context: &Context, installed: Option<&Installed>, uri: &str) -> Named {
    let file = uri::to_path(uri).unwrap_or_else(|| uri.into());
    if is_among_links(&file) || installed.is_some_and(|all| all.has_copy(&file, context.root())) {
        return original(context, &file).map_or(Named::Copy(file), Named::Inside);
    }
    match in_project(context, &file) {
        Some(path) => Named::Inside(path),
        None => Named::Outside(file),
    }
}

/// The file of the project that a link or a copy was made from. A copy has the same name and the same text. Of several with
/// them the one counts that has the most folders with the same names around it.
fn original(context: &Context, copy: &Path) -> Option<ProjectPath> {
    let is_own = |path: &ProjectPath| {
        // setuptools leaves its own copies in `build/lib/` or `build/lib.<platform>/`.
        let folder = format!("/{}/", path.folder());
        let is_built = folder.contains("/build/lib/") || folder.contains("/build/lib.");
        let path = Path::new(path.as_str());
        !is_built && !is_among_links(path) && among_packages(path).is_none()
    };
    let behind = real(copy).ok().and_then(|file| in_project(context, &file));
    if let Some(path) = behind.filter(is_own) {
        return Some(path);
    }
    let text = context.read_outside(copy).ok()?;
    let expected = normalize_newlines(text.as_str());
    let alike = |path: &ProjectPath| {
        let names = copy.iter().rev().map(OsStr::to_str);
        let own = path.as_str().rsplit('/').map(Some);
        own.zip(names).take_while(|(own, name)| own == name).count()
    };
    let mut same = Files::new(context).all().ok()?;
    same.retain(|path| {
        let has_text = || {
            context
                .read(path)
                .is_ok_and(|own| normalize_newlines(own.as_str()) == expected)
        };
        alike(path) > 0 && is_own(path) && has_text()
    });
    same.sort_by_key(alike);
    let path = same.pop()?;
    let is_only = same.last().is_none_or(|next| alike(next) < alike(&path));
    is_only.then_some(path)
}

/// Is this the file of a module with this name?
fn is_called(file: &Path, name: &str) -> bool {
    let module = file.with_extension("");
    module.ends_with(name) || module.ends_with(Path::new(name).join("__init__"))
}

fn normalize_newlines(text: &str) -> Cow<'_, str> {
    if text.contains("\r\n") {
        Cow::Owned(text.replace("\r\n", "\n"))
    } else {
        Cow::Borrowed(text)
    }
}

/// Checks that the temporary folder can still take a typeshed file, without touching `ty`'s log.
fn probe_space(folder: &Path) -> Result<(), Refusal> {
    let probe = folder.join("probe");
    let written = File::create(&probe).and_then(|mut file| {
        let written = file.write_all(&vec![0; typeshed::LARGEST]);
        drop(file);
        let _ = std::fs::remove_file(&probe);
        written
    });
    written.map_err(|error| Refusal::new(Reason::EngineFailed, unwritable(&error)))
}

pub fn is_stub(path: &ProjectPath) -> bool {
    path.name().ends_with(".pyi")
}

/// The path of a module, which a stub has in common with its source. The stubs of `shop` can lie beside it in `shop-stubs`.
fn module(path: &ProjectPath) -> String {
    let (path, _) = path.as_str().rsplit_once('.').unwrap_or_default();
    let path = path.strip_suffix("/__init__").unwrap_or(path);
    format!("{path}/").replace("-stubs/", "/")
}

/// The path of a file in the project. What is installed is no part of it, although it can lie in its folder.
fn in_project(context: &Context, file: &Path) -> Option<ProjectPath> {
    if among_packages(file).is_some() {
        return None;
    }
    let root = context.root();
    // It can be spelled in another way than the root, through a link for example.
    root.relative(file)
        .or_else(|| root.locate(file.to_str()?).ok())
}

/// Where the name stands in what `ty` gives as a declaration. For an attribute that is all of `self.total`.
fn name_in(text: &SourceText, declared: &Stretch) -> Option<usize> {
    let from = text.from_lsp(declared.start.line, declared.start.character)?;
    let to = text.from_lsp(declared.end.line, declared.end.character)?;
    let declared = text.as_str().get(from..to)?;
    let is_part = |c: char| in_name(c) || c.is_whitespace() || c == '.';
    let name = match declared.rsplit_once('.') {
        Some((_, name)) if declared.chars().all(is_part) => name.trim_start(),
        _ => declared,
    };
    Some(to - name.len())
}

/// About a place that is not in the text that was read for the question.
fn other_text(path: &ProjectPath) -> String {
    format!("{path} changed while the question was answered")
}

fn finding(text: &SourceText, found: Reported) -> Option<Finding> {
    let from = text.from_lsp(found.range.start.line, found.range.start.character)?;
    let to = text.from_lsp(found.range.end.line, found.range.end.character)?;
    Some(Finding {
        span: text.span(from, to),
        severity: match found.severity {
            Some(1) | None => Severity::Error,
            Some(2) => Severity::Warning,
            Some(3) => Severity::Info,
            Some(_) => Severity::Hint,
        },
        code: found.code.map(|code| match code {
            Value::String(code) => code,
            other => other.to_string(),
        }),
        message: found.message,
    })
}

#[cfg(test)]
mod tests {
    use oma_code_core::testing::Project;

    use super::*;
    use crate::testing::path;

    fn inside(targets: &Said<Vec<Target>>) -> Vec<(&str, usize)> {
        let targets = targets.as_ref().unwrap().iter();
        let spots = targets.filter_map(|target| match target {
            Target::Inside(spot) => Some((spot.path.as_str(), spot.offset)),
            Target::Module(_) | Target::Outside(..) => None,
        });
        spots.collect()
    }

    fn begun(context: &Context) -> Ty<'_> {
        let mut ty = Ty::start(context, None).unwrap();
        ty.begin(&ProjectPath::root(), setup(json!({}))).unwrap();
        ty
    }

    fn setup(options: Value) -> Setup {
        Setup {
            options,
            environment: None,
            installed: None,
            temporary: vec![],
        }
    }

    #[test]
    fn questions_and_their_answers() {
        let model = "def total(): ...\n";
        let shop = "'🚀é', (lambda: total()); from model import total as sum; len\n";
        let project = Project::new(&[("model.py", model), ("the shop/größe.py", shop)]);
        let context = project.context();
        let mut ty = begun(&context);
        let shop_path = path("the shop/größe.py");
        let at = |name: &str| Spot::new(&shop_path, shop.find(name).unwrap());
        let places = [at("total"), at("sum"), at("len"), at("lambda"), at("model")];
        let found = ty.definitions(&places).unwrap();
        assert_eq!(inside(&found[0]), []);
        // The model is found from its neighbour folder only because that is the root.
        assert_eq!(inside(&found[1]), [("model.py", 4)]);
        let Ok([Target::Outside(file, _)]) = found[2].as_deref() else {
            panic!("`len` is declared in the standard library: {:?}", found[2]);
        };
        assert!(file.ends_with("builtins.pyi"), "{file:?}");
        assert_eq!(found[3], Ok(vec![]));
        assert_eq!(found[4], Ok(vec![Target::Module(path("model.py"))]));
        let uses = ty.references(&[Spot::new(&path("model.py"), 4)]).unwrap();
        let from = shop.find("total as").unwrap();
        assert_eq!(
            inside(&uses[0]),
            [("model.py", 4), ("the shop/größe.py", from)]
        );
    }

    /// Here many threads of `ty` want to write the same files at once.
    #[test]
    fn types_that_were_never_written() {
        let modules = "abc ast bisect calendar cmath code codecs copy csv datetime decimal difflib dis enum \
                       fractions getpass glob gzip heapq hmac";
        let lines = modules.split(' ').map(|name| {
            let uses = format!("{name}; ").repeat(8);
            format!("import {name}\n{uses}\n")
        });
        let text: String = lines.collect();
        let project = Project::new(&[("a.py", &text)]);
        let ends = text.match_indices([';', '\n']).map(|(end, _)| end);
        let ends = ends.filter(|end| text[..*end].ends_with(in_name));
        let spots: Vec<_> = ends.map(|end| Spot::new(&path("a.py"), end - 1)).collect();
        assert_eq!(spots.len(), 20 * 9);
        let ask = || {
            let context = project.context();
            let mut ty = begun(&context);
            let mut found = ty.definitions(&spots).unwrap();
            ty.seen().unwrap();
            ty.keep(&mut found).unwrap();
            found
        };
        let found = ask();
        let lasting = typeshed::lasting(&project.context().tool(Tool::Ty).unwrap()).unwrap();
        for (spot, found) in spots.iter().zip(&found) {
            let Ok([Target::Outside(file, _)]) = found.as_deref() else {
                panic!("{found:?} for {}", &text[..=spot.offset]);
            };
            assert!(file.starts_with(&lasting) && file.exists(), "{file:?}");
        }
        assert_eq!(ask(), found);
    }

    /// Its log is not there before it has something to do.
    #[test]
    fn nothing_was_asked() {
        let project = Project::new(&[("a.py", "")]);
        let context = project.context();
        assert_eq!(begun(&context).seen().unwrap().used, HashSet::new());
    }

    #[test]
    fn a_disk_that_takes_no_more() {
        let project = Project::new(&[("a.py", "len\n")]);
        let context = project.context();
        let mut ty = begun(&context);
        ty.definitions(&[Spot::new(&path("a.py"), 0)]).unwrap();
        ty.seen().unwrap();
        assert!(!std::fs::read(ty.log()).unwrap().contains(&0));
        assert!(!ty.folder.path().join("probe").exists());
        std::fs::create_dir(ty.folder.path().join("probe")).unwrap();
        let refusal = ty.seen().unwrap_err();
        assert_eq!(refusal.reason, Reason::EngineFailed);
        assert!(refusal.message.starts_with("cannot write into "));
    }

    #[test]
    fn probe_space_uses_temporary_file() {
        let folder = Temporary::new(|dir| std::fs::write(dir.join("log"), "line\n")).unwrap();
        probe_space(folder.path()).unwrap();
        assert_eq!(
            std::fs::read_to_string(folder.path().join("log")).unwrap(),
            "line\n"
        );
        assert!(!folder.path().join("probe").exists());
        std::fs::create_dir(folder.path().join("probe")).unwrap();
        let refusal = probe_space(folder.path()).unwrap_err();
        assert_eq!(refusal.reason, Reason::EngineFailed);
        assert!(refusal.message.starts_with("cannot write into "));
    }

    #[test]
    fn original_matches_crlf_and_real_build_paths() {
        let lf = "def total():\n    return 1\n";
        let crlf = "def total():\r\n    return 1\r\n";
        let project = Project::new(&[
            ("src/shop/cart.py", crlf),
            ("build/lib/shop/cart.py", lf),
            ("build/lib.linux-x86_64-cpython-312/shop/cart.py", lf),
            ("src/build/library.py", lf),
            ("src/build/lib.py", lf),
        ]);
        let wheel = Temporary::new(|dir| {
            std::fs::create_dir_all(dir.join("shop"))?;
            std::fs::create_dir_all(dir.join("build"))?;
            std::fs::write(dir.join("shop/cart.py"), lf)?;
            std::fs::write(dir.join("build/library.py"), crlf)?;
            std::fs::write(dir.join("build/lib.py"), lf)?;
            std::fs::write(dir.join("shop/other.py"), "def other():\n    return 2\n")
        })
        .unwrap();
        let context = project.context();
        assert_eq!(
            original(&context, &wheel.path().join("shop/cart.py")),
            Some(path("src/shop/cart.py"))
        );
        assert_eq!(
            original(&context, &wheel.path().join("build/library.py")),
            Some(path("src/build/library.py"))
        );
        assert_eq!(
            original(&context, &wheel.path().join("build/lib.py")),
            Some(path("src/build/lib.py"))
        );
        assert_eq!(
            original(&context, &wheel.path().join("shop/other.py")),
            None
        );
    }

    /// The answers are only as good as this list, so another `ty` must not word it otherwise.
    #[test]
    fn files_in_which_imports_were_followed() {
        let shop = "from two import cart\nfrom three import Cart\ncart.size\n";
        let project = Project::new(&[
            ("the `shop`/größe.py", shop),
            (
                "two.py",
                "import four\nfrom three import Cart\ncart = Cart()\n",
            ),
            ("three.py", "import four\nclass Cart:\n    size = 1\n"),
            ("four.py", ""),
        ]);
        let shop_path = path("the `shop`/größe.py");
        let ask = |options| {
            let context = project.context();
            let mut ty = Ty::start(&context, None).unwrap();
            ty.begin(&ProjectPath::root(), setup(options)).unwrap();
            let size = Spot::new(&shop_path, shop.find("size").unwrap());
            let found = ty.definitions(&[size]).unwrap();
            assert_eq!(inside(&found[0]), [("three.py", 28)]);
            ty.seen().unwrap()
        };
        let seen = ask(json!({}));
        assert_eq!(seen.asked, [shop_path.clone()].into());
        assert_eq!(seen.names, ["size".to_owned()].into());
        assert_eq!(seen.used, [shop_path.clone(), path("two.py")].into());
        // Another line names a file for which the project has settings.
        let settings = "[[overrides]]\ninclude = ['two.py']\nrules = { all = 'warn' }\n";
        project.write("ty.toml", settings);
        assert_eq!(ask(json!({})).used, seen.used);
    }

    #[test]
    fn what_is_known_about_values() {
        let text = "from typing import Any\nfrom unittest.mock import Mock\n\
                    class Base: ...\nclass Cart(Base, dict): ...\nclass Item(Cart): ...\n\
                    class Far: ...\n\
                    def f(any: Any, no, mock: Mock, all: object, one: Cart, two: Item | Far, new: type[Cart]):\n    \
                    [any, no, mock, all, one, two, new, Cart, f]\n    return\n    one\n";
        let project = Project::new(&[("a.py", text)]);
        let context = project.context();
        let mut ty = begun(&context);
        let spot = |offset| Spot::new(&path("a.py"), offset);
        let class = |name: &str| {
            let at = text.find(&format!("class {name}")).unwrap() + "class ".len();
            Type::Class(Target::Inside(spot(at)))
        };
        let list = text.find("[any").unwrap();
        let mut say = |name: &str| {
            let at = match name {
                "" => text.rfind("one").unwrap(),
                _ => list + text[list..].find(name).unwrap(),
            };
            ty.types(&[spot(at)]).unwrap().remove(0).unwrap()
        };
        for name in ["any", "no", "mock"] {
            assert_eq!(say(name), [Type::Any], "{name}");
        }
        assert_eq!(say("all"), [Type::Object]);
        for name in ["one", "new", "Cart"] {
            assert_eq!(say(name), [class("Cart")], "{name}");
        }
        assert_eq!(say("two"), [class("Item"), class("Far")]);
        assert_eq!(say("f]"), [Type::Other]);
        assert_eq!(say(""), [Type::Never]);

        let mut bases = |name| {
            let Type::Class(Target::Inside(class)) = class(name) else {
                panic!("it is in the project");
            };
            ty.bases(&class).unwrap().unwrap()
        };
        let [Target::Inside(base), Target::Outside(dict, _)] = &bases("Cart")[..] else {
            panic!("there are two");
        };
        assert_eq!(class("Base"), Type::Class(Target::Inside(base.clone())));
        assert!(dict.ends_with("builtins.pyi"), "{dict:?}");
        assert_eq!(bases("Item").len(), 1);
    }

    #[test]
    fn the_name_in_a_declaration() {
        let text = SourceText::new("é; self.total = 1\nself . size, a[b.c]\n");
        let name = |line, start, end| {
            let row = |character| Row { line, character };
            let declared = Stretch {
                start: row(start),
                end: row(end),
            };
            name_in(&text, &declared).map(|at| text.position(at).column())
        };
        assert_eq!(name(0, 3, 13), Some(9));
        assert_eq!(name(0, 8, 13), Some(9));
        assert_eq!(name(1, 0, 11), Some(8));
        assert_eq!(name(1, 13, 19), Some(14));
        assert_eq!(name(9, 0, 1), None);
    }

    /// More questions than `ty` lets wait, and more bytes than a pipe holds.
    #[test]
    fn many_questions_at_a_time() {
        let text: String = (0..2500).map(|n| format!("name{n:04} = {n}\n")).collect();
        let project = Project::new(&[("a.py", &text)]);
        let context = project.context();
        let mut ty = begun(&context);
        let places = text.match_indices("name");
        let places: Vec<_> = places
            .map(|(offset, _)| Spot::new(&path("a.py"), offset))
            .collect();
        let found = ty.definitions(&places).unwrap();
        let found = found.iter().flat_map(inside).map(|(_, offset)| offset);
        assert!(found.eq(places.iter().map(|place| place.offset)));
        assert_eq!(ty.definitions(&[]).unwrap(), []);
    }

    #[test]
    fn texts_that_are_not_on_the_disk() {
        let project = Project::new(&[("a.py", "size: int = 1\n"), ("b.py", "")]);
        let context = project.context();
        let mut ty = begun(&context);
        let b = path("b.py");
        let mut say = |text: &str| {
            ty.write(&b, Arc::new(SourceText::new(text))).unwrap();
            let mut found = ty.diagnostics(std::slice::from_ref(&b)).unwrap();
            found.remove(0).unwrap()
        };
        assert_eq!(say("from a import size\n'é🚀'; x: int = size\n"), []);
        let found = say("from a import size\n'é🚀'; x: str = size\n");
        let [found] = found.as_slice() else {
            panic!("there is one error: {found:?}");
        };
        assert_eq!(found.span.from, Position::new(2, 16).unwrap());
        assert_eq!(found.span.to, Position::new(2, 20).unwrap());
        assert_eq!(found.severity, Severity::Error);
        assert_eq!(found.code.as_deref(), Some("invalid-assignment"));
        assert_eq!(say("x = 1\n"), []);
    }

    #[test]
    fn settings_that_nobody_can_work_with() {
        let config = "[environment]\npython = 'nowhere'\n";
        let project = Project::new(&[("a.py", "a = 1\n"), ("ty.toml", config)]);
        let context = project.context();
        let place = [Spot::new(&path("a.py"), 0)];
        let refusal = begun(&context).definitions(&place).unwrap_err();
        assert_eq!(refusal.reason, Reason::EngineFailed);
        assert!(refusal.message.contains("ty.toml"), "{}", refusal.message);
        // An option that does not exist is a mistake of ours and never passes in silence.
        let mut ty = Ty::start(&context, None).unwrap();
        let options = json!({ "configuration": { "environment": { "pyton": "." } } });
        ty.begin(&ProjectPath::root(), setup(options)).unwrap();
        let refusal = ty.definitions(&place).unwrap_err();
        assert!(refusal.message.contains("pyton"), "{}", refusal.message);
    }

    #[test]
    fn a_file_that_is_not_there() {
        let project = Project::new(&[]);
        let context = project.context();
        let refusal = begun(&context).open(&path("a.py")).unwrap_err();
        assert_eq!(refusal.reason, Reason::NoSuchFile);
    }

    #[test]
    fn what_is_installed_is_not_the_project() {
        let project = Project::new(&[("a.py", ""), (".venv/lib/site-packages/b.py", "")]);
        let context = project.context();
        let is_inside = |file: &str| {
            let file = context.root().absolute(&path(file));
            let named = named_by(&context, None, &uri::from_path(&file));
            matches!(named, Named::Inside(_))
        };
        assert!(is_inside("a.py"));
        assert!(!is_inside(".venv/lib/site-packages/b.py"));
        let other = named_by(&context, None, "untitled:1");
        assert!(matches!(other, Named::Outside(file) if file.as_os_str() == "untitled:1"));
    }
}
