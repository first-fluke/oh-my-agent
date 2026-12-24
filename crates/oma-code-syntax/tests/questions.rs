//! The questions of the study, put to the parser. Their answers were made with two other engines and
//! read by people.
//!
//! They are about large open-source projects, so this does not run by itself:
//!
//! ```sh
//! OMA_CODE_QUESTIONS=known.json OMA_CODE_REPOSITORIES=folder cargo test -p oma-code-syntax -- --ignored
//! ```

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::Arc;

use oma_code_core::{Cancel, Context, Found, Limits, ProjectPath, Root, Tools};
use oma_code_syntax::Outline;
use serde_json::Value;

struct Questions {
    all: Vec<Value>,
    /// One context for each repository that is there.
    repositories: HashMap<String, Context>,
}

impl Questions {
    fn load() -> Self {
        let folder = |name| {
            let value = std::env::var_os(name);
            PathBuf::from(value.unwrap_or_else(|| panic!("{name} says where they are")))
        };
        let text = std::fs::read_to_string(folder("OMA_CODE_QUESTIONS")).unwrap();
        let mut file: Value = serde_json::from_str(&text).unwrap();
        let Value::Array(all) = file["questions"].take() else {
            panic!("no questions");
        };
        let mut repositories = HashMap::new();
        for entry in std::fs::read_dir(folder("OMA_CODE_REPOSITORIES")).unwrap() {
            let entry = entry.unwrap();
            let root = Root::open(&entry.path()).unwrap();
            let tools = Tools::in_folder("");
            let context = Context::new(root, tools, Limits::default(), Cancel::default());
            repositories.insert(entry.file_name().into_string().unwrap(), context);
        }
        Self { all, repositories }
    }

    /// Those of a kind, each with the outline of its file.
    fn each(&self, kind: &str) -> impl Iterator<Item = (&Value, Arc<Outline>)> {
        let mut outlines = HashMap::new();
        self.all.iter().filter_map(move |question| {
            let text = |field: &str| question[field].as_str().unwrap();
            let context = self.repositories.get(text("repo"))?;
            if text("kind") != kind {
                return None;
            }
            let outline = outlines
                .entry((text("repo"), text("path")))
                .or_insert_with(|| {
                    let path = ProjectPath::new(text("path")).unwrap();
                    Arc::new(Outline::of(context, &path).unwrap())
                });
            Some((question, outline.clone()))
        })
    }
}

fn number(value: &Value) -> u32 {
    u32::try_from(value.as_u64().unwrap()).unwrap()
}

/// `must` has every declaration with the lines that count for it. `*/name` is a member of an extension
/// without a name.
#[test]
#[ignore = "needs OMA_CODE_QUESTIONS and OMA_CODE_REPOSITORIES"]
fn outlines_have_every_declaration() {
    let questions = Questions::load();
    let (mut count, mut names, mut wrong) = (0, 0, Vec::new());
    for (question, outline) in questions.each("outline") {
        count += 1;
        let Found::Complete(symbols) = outline.symbols() else {
            wrong.push(format!("{}: not read completely", question["id"]));
            continue;
        };
        let mut lines: BTreeMap<String, Vec<u32>> = BTreeMap::new();
        for symbol in symbols.items() {
            let line = symbol.place.at.line();
            lines
                .entry(symbol.name.replace(['"', '\''], ""))
                .or_default()
                .push(line);
            let any = format!("*/{}", symbol.own_name);
            lines.entry(any).or_default().push(line);
        }
        for (name, ranges) in question["must"].as_object().unwrap() {
            names += 1;
            let right = |line: &u32| {
                let mut ranges = ranges.as_array().unwrap().iter();
                ranges.any(|range| (number(&range[0])..=number(&range[1])).contains(line))
            };
            if !lines.get(name).is_some_and(|lines| lines.iter().any(right)) {
                let found = lines.get(name);
                wrong.push(format!(
                    "{}: {name} in {ranges}, found {found:?}",
                    question["id"]
                ));
            }
        }
    }
    println!("{count} outlines with {names} names");
    assert!(count > 0);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
#[ignore = "needs OMA_CODE_QUESTIONS and OMA_CODE_REPOSITORIES"]
fn a_question_for_references_names_one_declaration() {
    let questions = Questions::load();
    let (mut count, mut wrong) = (0, Vec::new());
    for (question, outline) in questions.each("references") {
        count += 1;
        let (id, name) = (&question["id"], question["name"].as_str().unwrap());
        let line = question.get("line").map(number);
        match outline.one(name, line) {
            Ok(symbol) if symbol.place.at.line() == number(&question["declared"]) => {}
            Ok(symbol) => wrong.push(format!("{id}: {name} {line:?} is {symbol:?}")),
            Err(refusal) => wrong.push(format!("{id}: {name} {line:?}: {refusal}")),
        }
    }
    println!("{count} names");
    assert!(count > 0);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
