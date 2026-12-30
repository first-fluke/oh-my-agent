//! A toy language stands in for the engines. `def Cart/total` declares a method, `var x` a local name, `take total` makes
//! a name out of a method, and every other place with the name uses it. In `total: total` the method stands in front and
//! the local name behind it. Nobody knows if `maybe total` is the method. The compiler complains about lines with `wrong`
//! and `careful`, and when one begins with `perhaps`, only by some settings. It is not installed for a language when one of
//! the files begins with `# nobody`, and it falls over a name with `crash`. A name with `module` stands for the whole file
//! `cart`. Only the one for Python lists the uses of files: each place with such a name or with that of the file.
//! `wants cart.py total` is wrong when that file does not declare the name.

use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use oma_code_core::testing::Project;
use oma_code_core::{Before, Change, Checked, EngineStatus, Look, Next, Severity, UseKind};
use serde_json::{Value, json};

use super::*;

pub(super) struct Toy;
struct Engines(Language);

const ENGINES: [Engines; 3] = [
    Engines(Language::TypeScript),
    Engines(Language::Python),
    Engines(Language::Dart),
];

thread_local! {
    /// Which engines were asked, and whether they could leave their memory to the end of the process.
    static ASKED: RefCell<Vec<(Language, bool)>> = const { RefCell::new(Vec::new()) };
    /// At which files the compilers looked, and the files with another text than on the disk.
    pub(super) static LOOKS: RefCell<Vec<[String; 2]>> = const { RefCell::new(Vec::new()) };
}

impl Engines {
    fn is_asked(&self, context: &Context) {
        ASKED.with_borrow_mut(|asked| asked.push((self.0, context.ends_with_question())));
    }
}

impl Experts for Toy {
    fn engine(&self, language: Language) -> &dyn Engine {
        ENGINES.iter().find(|engine| engine.0 == language).unwrap()
    }

    fn outline(&self, context: &Context, path: &ProjectPath) -> Answer<Vec<Symbol>> {
        let text = context.read(path)?;
        let lines = text.as_str().lines().zip(1..);
        let symbols = lines.filter_map(|(line, number)| {
            let taken = line.strip_prefix("take ");
            let name = line.strip_prefix("def ").or(taken)?;
            let own = name.rsplit('/').next()?;
            Some(Symbol {
                name: name.to_owned(),
                own_name: own.to_owned(),
                kind: SymbolKind::Method,
                place: Place {
                    path: path.clone(),
                    at: Position::from_zero(number - 1, (line.len() - own.len()) as u32),
                },
                // As if a decorator stood in the line above.
                start_line: (number - 1).max(1),
                end_line: number,
                flags: taken.map(|_| Flag::Shorthand).into_iter().collect(),
            })
        });
        Ok(Found::new(symbols.collect(), broken(&text, path)))
    }

    fn find(
        &self,
        context: &Context,
        names: &[String],
        within: Option<&ProjectPath>,
    ) -> Answer<Vec<Symbol>> {
        let mut found = Found::new(vec![], vec![]);
        for path in within.map_or_else(
            || items(&context.files().unwrap()).clone(),
            |path| vec![path.clone()],
        ) {
            let named = |symbol: &Symbol| names.iter().any(|name| symbol.is_called(name));
            let here = self.outline(context, &path)?;
            found = found.join(here.map(|mut symbols| {
                symbols.retain(named);
                symbols
            }));
        }
        Ok(found)
    }

    /// Here a broken line hides nothing about what is found.
    fn find_places(
        &self,
        context: &Context,
        name: &str,
        path: &ProjectPath,
    ) -> Answer<Vec<Symbol>> {
        let found = self.find(context, &[name.to_owned()], Some(path))?;
        Ok(match items(&found).as_slice() {
            [] => found,
            some => Found::new(some.to_vec(), vec![]),
        })
    }

    fn bodies(
        &self,
        context: &Context,
        path: &ProjectPath,
        names: &[String],
        _: Option<u32>,
    ) -> Answer<Vec<Body>> {
        let found = self.find(context, names, Some(path))?;
        Ok(found.map(|symbols| {
            let text = |symbol: &Symbol| context.line(path, symbol.place.at).unwrap().to_string();
            let body = |symbol: Symbol| Body {
                text: text(&symbol),
                symbol,
            };
            symbols.into_iter().map(body).collect()
        }))
    }
}

fn broken(text: &SourceText, path: &ProjectPath) -> Vec<Open> {
    let at = text.as_str().find("???").map(|at| text.position(at));
    at.map(|at| Open::at(path.clone(), at, Why::Syntax, "this is no code"))
        .into_iter()
        .collect()
}

impl Engine for Engines {
    fn language(&self) -> Language {
        self.0
    }

    fn status(&self, _: &Context) -> EngineStatus {
        EngineStatus {
            language: self.0,
            engine: "toy".to_owned(),
            version: None,
            ready: true,
            message: None,
        }
    }

    fn limits(&self, operation: Operation) -> Limits {
        match (self.0, operation) {
            (Language::Dart, Operation::Diagnostics) => Limits {
                memory_mb: 2500,
                time: Duration::from_secs(180),
            },
            _ => Limits::default(),
        }
    }

    fn references(&self, context: &Context, symbol: &Symbol) -> Answer<Vec<Use>> {
        self.is_asked(context);
        let word = Word::new(&symbol.own_name, self.0);
        let files = context.files_with(self.0, &[&symbol.own_name])?;
        files.and_then(|files| {
            let (mut uses, mut open) = (Vec::new(), Vec::new());
            for (path, _) in files {
                let text = context.read(&path)?;
                for at in word.places(text.as_str()) {
                    let place = Place {
                        path: path.clone(),
                        at: text.position(at),
                    };
                    let line = text.line(place.at.line()).unwrap();
                    if line.starts_with("maybe ") && symbol.name.contains('/') {
                        open.push(Open::at(path.clone(), place.at, Why::Untyped, "who knows"));
                    } else if !line.starts_with("def ") && !line.starts_with("var ") {
                        uses.push(Use {
                            place,
                            kind: UseKind::Use,
                        });
                    }
                }
            }
            // An engine can find a place twice and in any order.
            uses.extend(uses.clone());
            uses.reverse();
            Ok(Found::new(uses, open))
        })
    }

    fn lists_uses_of_files(&self) -> bool {
        self.0 == Language::Python
    }

    fn references_of_files(&self, context: &Context, files: &[ProjectPath]) -> Answer<Vec<Use>> {
        self.is_asked(context);
        let (mut uses, mut open) = (Vec::new(), Vec::new());
        let sources = items(&context.files()?).clone().into_iter();
        let sources = sources.filter(|path| Language::of(path) == Some(self.0));
        for path in sources {
            let text = context.read(&path)?;
            for file in files.iter().filter(|file| **file != path) {
                let name = file.name().split('.').next().unwrap();
                let module = format!("module_{name}");
                let words = [name, module.as_str()].map(|name| Word::new(name, self.0));
                let places = words.iter().flat_map(|word| word.places(text.as_str()));
                uses.extend(places.map(|at| Use {
                    place: Place {
                        path: path.clone(),
                        at: text.position(at),
                    },
                    kind: UseKind::Use,
                }));
            }
            if files.contains(&path) {
                open.extend(broken(&text, &path));
            }
        }
        Ok(Found::new(uses, open))
    }

    fn definition(&self, context: &Context, places: &[Place]) -> Answer<Vec<Vec<Declaration>>> {
        self.is_asked(context);
        let (mut lists, mut open) = (Vec::new(), Vec::new());
        for place in places {
            let text = context.read(&place.path)?;
            let name = &text.as_str()[name_at(&text, place.at).unwrap()];
            assert_ne!(name, "panic", "somebody asked for it");
            if name.starts_with("crash") {
                return Err(Refusal::new(Reason::EngineFailed, "it fell over"));
            }
            let mut list = Vec::new();
            if name.starts_with("lib") {
                let path = Location::Outside(PathBuf::from("/opt/lib/a.pyi"));
                list.push(Declaration {
                    path,
                    at: Position::START,
                });
            }
            if name.starts_with("module") {
                let ending = self.0.extensions()[0];
                let path = ProjectPath::new(&format!("cart.{ending}")).unwrap();
                list.push(Declaration {
                    path: Location::Project(path),
                    at: Position::START,
                });
            }
            if name.starts_with("unknown") {
                let message = "the type of `x` is not known";
                open.push(Open::at(
                    place.path.clone(),
                    place.at,
                    Why::Untyped,
                    message,
                ));
            }
            let line = text.line(place.at.line()).unwrap();
            let begin = place.at.column() as usize - 1;
            let is_key = line[begin..].starts_with(&format!("{name}:"));
            let is_value = line[..begin].ends_with(": ");
            let files = items(&context.files()?).clone().into_iter();
            for path in files.filter(|path| Language::of(path) == Some(self.0) && !is_value) {
                let outline = Toy.outline(context, &path)?;
                let named = items(&outline)
                    .iter()
                    .filter(|symbol| symbol.own_name == name);
                list.extend(named.map(|symbol| Declaration {
                    path: Location::Project(path.clone()),
                    at: symbol.place.at,
                }));
            }
            let local = text.as_str().find(&format!("var {name}\n"));
            list.extend(local.filter(|_| !is_key).map(|at| Declaration {
                path: Location::Project(place.path.clone()),
                at: text.position(at + "var ".len()),
            }));
            lists.push(list);
        }
        Ok(Found::new(lists, open))
    }

    fn diagnostics(&self, context: &Context, first: Look, next: &mut Next) -> Answer<()> {
        self.is_asked(context);
        // A file called `slow.dart` gets less time than usual.
        let slow = first.files.iter().any(|path| path.as_str() == "slow.dart");
        let usual = self.limits(Operation::Diagnostics);
        assert_eq!(context.limits().time < usual.time, slow);
        context.check()?;
        let mut texts = BTreeMap::<ProjectPath, Option<Arc<SourceText>>>::new();
        let read = |path: &ProjectPath, texts: &BTreeMap<_, Option<Arc<SourceText>>>| {
            let known = texts.get(path).cloned();
            known.unwrap_or_else(|| context.read(path).ok())
        };
        let check = |path: &ProjectPath, texts: &BTreeMap<_, _>| {
            let Some(text) = read(path, texts) else {
                return Err(context.read(path).unwrap_err().into());
            };
            if text.as_str().starts_with("# nobody") {
                return Err(Refusal::new(Reason::NotInstalled, "it is not here"));
            }
            assert!(!text.as_str().starts_with("# panic"), "it cannot go on");
            if text.as_str().starts_with("# excluded")
                && (!text.as_str().starts_with("# excluded before") || !texts.is_empty())
            {
                return Ok(Checked::Excluded);
            }
            let is_missing = |line: &str| {
                let (file, name) = line.strip_prefix("wants ")?.split_once(' ')?;
                let text = read(&ProjectPath::new(file).unwrap(), texts)?;
                Some(!declares(&text, name))
            };
            let found = text.as_str().lines().zip(1..).filter_map(|(line, number)| {
                let severity = match line {
                    line if line.contains("wrong") || line.starts_with("wants gone") => {
                        Severity::Error
                    }
                    line if line.starts_with("wants ") => match is_missing(line) {
                        Some(false) => return None,
                        _ => Severity::Error,
                    },
                    line if line.contains("careful") => Severity::Warning,
                    _ => return None,
                };
                let at = Position::new(number, 1)?;
                Some(Diagnostic {
                    path: path.clone(),
                    span: oma_code_core::Span { from: at, to: at },
                    severity,
                    code: Some("7".to_owned()),
                    message: "bad.\nBecause of that.".to_owned(),
                    doubt: line
                        .starts_with("perhaps ")
                        .then(|| "wrong by a.json".to_owned()),
                })
            });
            Ok(Checked::Analysed(found.collect()))
        };
        let mut look = Some(first);
        while let Some(now) = look {
            let names = |paths: Vec<&ProjectPath>| {
                let names: Vec<_> = paths.iter().map(|path| path.as_str()).collect();
                names.join(" ")
            };
            let named = [now.files.iter().collect(), now.texts.keys().collect()].map(names);
            LOOKS.with_borrow_mut(|looks| looks.push(named));
            texts.extend(now.texts);
            let files = now.files.iter();
            let checked = files.map(|path| check(path, &texts));
            let checked = checked.collect::<Result<_, Refusal>>()?;
            let unknown = now.files.iter().filter(|path| {
                read(path, &texts).is_some_and(|text| text.as_str().starts_with("# unknown"))
            });
            let gaps =
                unknown.map(|path| Open::file(path.clone(), Why::Undecided, "unknown settings"));
            look = next(Found::new(checked, gaps.collect()))?;
        }
        Ok(Found::new((), vec![]))
    }

    fn searches_beside(&self) -> bool {
        self.0 == Language::Python
    }

    /// Those that want something of a changed file which is only in one of its texts. For Dart nobody knows them.
    fn dependents(&self, context: &Context, changes: &[Change]) -> Answer<Vec<ProjectPath>> {
        if self.0 == Language::Dart {
            let open = changes.iter().map(|change| change.path.clone());
            let open = open.map(|path| Open::file(path, Why::Undecided, "who uses it?"));
            return Ok(Found::new(vec![], open.collect()));
        }
        let is_other = |change: &Change, name: &str| {
            let is_there = |text: &SourceText| declares(text, name);
            let now = context.read(&change.path).is_ok_and(|text| is_there(&text));
            match &change.before {
                Before::Unknown => true,
                Before::Nothing => now,
                Before::Text(before) => is_there(before) != now,
            }
        };
        let sees = |line: &str, change: &Change| {
            let wanted = line
                .strip_prefix("wants ")
                .and_then(|line| line.split_once(' '));
            wanted
                .is_some_and(|(path, name)| path == change.path.as_str() && is_other(change, name))
        };
        let files = context.scan(self.0, |_, text| {
            let mut lines = text.as_str().lines();
            let has = lines.any(|line| changes.iter().any(|change| sees(line, change)));
            has.then_some(())
        })?;
        Ok(files.map(|files| files.into_iter().map(|(path, ())| path).collect()))
    }
}

/// Has it `def` with this name?
fn declares(text: &SourceText, name: &str) -> bool {
    let mut lines = text.as_str().lines();
    lines.any(|line| line.strip_prefix("def ") == Some(name))
}

const ORDER: &str = "def Order\ndef Order/total\ndef Refund/total\ndef pay\n";
const REPORT: &str = "var order\norder total\npay order\nlib_name\nunknown_name\npay lib_name\n";

fn shop() -> Project {
    Project::new(&[
        ("shop/order.py", ORDER),
        ("shop/report.py", REPORT),
        ("notes.md", "total"),
    ])
}

pub(super) fn ask(project: &Project, question: Value) -> Value {
    ask_in_time(project, question, None)
}

fn ask_in_time(project: &Project, question: Value, time: Option<Duration>) -> Value {
    let question = serde_json::from_value(question).unwrap();
    let reply = answer(&question, &mut project.context(), &Toy, time, &|_, _| {});
    serde_json::to_value(reply).unwrap()
}

/// Every place in a list as text, for a complete answer.
pub(super) fn places(reply: &Value) -> Vec<String> {
    let place = |item: &Value| {
        let path = item["path"].as_str().unwrap();
        format!("{path}:{}:{}", item["line"], item["column"])
    };
    assert_eq!(reply["status"], "complete", "{reply}");
    reply["result"]
        .as_array()
        .unwrap()
        .iter()
        .map(place)
        .collect()
}

fn refused(reply: &Value) -> (&str, &str) {
    assert_eq!(reply["status"], "refused", "{reply}");
    (
        reply["reason"].as_str().unwrap(),
        reply["message"].as_str().unwrap(),
    )
}

fn references(project: &Project, mut question: Value) -> Value {
    question["operation"] = "references".into();
    ask(project, question)
}

#[test]
fn uses_of_a_symbol_by_its_name() {
    let shop = shop();
    let reply = references(
        &shop,
        json!({"path": "shop/order.py", "name": "Order/total"}),
    );
    assert_eq!(places(&reply), ["shop/report.py:2:7"]);
    assert_eq!(reply["result"][0]["text"], "order total");

    let both = references(&shop, json!({"path": "shop/order.py", "name": "total"}));
    let message = "shop/order.py declares several `total`: Order/total, Refund/total";
    assert_eq!(refused(&both), ("ambiguousSymbol", message));
    assert_eq!(
        both["places"][1],
        json!({"path": "shop/order.py", "line": 3, "column": 12})
    );
    // The line of the declaration decides, also the one of its decorator.
    for line in [1, 3] {
        let one = references(
            &shop,
            json!({"path": "shop/order.py", "name": "total", "line": line}),
        );
        assert_eq!(places(&one).len(), 1, "{line}");
    }

    let none = references(&shop, json!({"path": "shop/order.py", "name": "tot"}));
    assert_eq!(
        refused(&none),
        ("noSymbol", "shop/order.py does not declare `tot`")
    );
}

#[test]
fn uses_of_a_symbol_by_a_place() {
    let shop = shop();
    let at = |line, column| {
        references(
            &shop,
            json!({"path": "shop/report.py", "line": line, "column": column}),
        )
    };
    // Anywhere in the name.
    assert_eq!(
        places(&at(3, 2)),
        ["shop/report.py:3:1", "shop/report.py:6:1"]
    );
    // A name inside of a function is in no outline.
    assert_eq!(
        places(&at(2, 1)),
        ["shop/report.py:2:1", "shop/report.py:3:5"]
    );
    // The line alone does when the name stands in it.
    let by_line = references(
        &shop,
        json!({"path": "shop/report.py", "line": 2, "name": "order"}),
    );
    assert_eq!(by_line, at(2, 1));

    let own = references(
        &shop,
        json!({"path": "shop/order.py", "line": 2, "column": 11}),
    );
    assert_eq!(places(&own), ["shop/report.py:2:7"]);

    let both = at(2, 7);
    assert_eq!(places(&both), ["shop/report.py:2:7"]);
    let said = "`total` stands for several things at once, and these are the uses of all: \
                Order/total (shop/order.py:2:11), Refund/total (shop/order.py:3:12)";
    assert_eq!(both["note"], said);
    assert_eq!(refused(&at(4, 1)).0, "unsupported");
    let untyped = "nobody can tell which `unknown_name` this is: the type of `x` is not known";
    assert_eq!(refused(&at(5, 1)), ("noSymbol", untyped));
    let nothing = "no name stands at shop/report.py:3:4. That line is: pay order";
    assert_eq!(refused(&at(3, 4)), ("noSymbol", nothing));
    let behind = "no name stands at shop/report.py:9:1: shop/report.py has 7 lines";
    assert_eq!(refused(&at(9, 1)), ("noSymbol", behind));
}

/// `import * as cart from "./cart"` gives a name to all that is in a file, and not to what stands there first.
#[test]
fn a_name_for_a_whole_module() {
    let ask = |first: &str| {
        let project = Project::new(&[("cart.ts", first), ("a.ts", "module_cart total\n")]);
        references(&project, json!({"path": "a.ts", "line": 1, "column": 1}))
    };
    let message = "`module_cart` stands for the whole file cart.ts, and nobody here lists the uses of a whole file in \
                   TypeScript, only in Python. `search` finds its places in a.ts";
    let found = ask("export default () => 1;\n");
    assert_eq!(refused(&found), ("unsupported", message));
    // This one has no name, and begins there itself.
    let found = ask("export = () => 1;\n");
    assert_eq!(found["status"], "complete", "{found}");
}

/// Its name in another file says which one it is, and so does its path alone.
#[test]
fn the_uses_of_a_whole_file() {
    let text = "module_cart\ncart cart\n";
    let project = Project::new(&[("cart.py", "def total\n"), ("a.py", text), ("a.ts", text)]);
    let by_name = references(&project, json!({"path": "a.py", "line": 1, "column": 1}));
    assert_eq!(places(&by_name), ["a.py:1:1", "a.py:2:1", "a.py:2:6"]);
    let note = "These are the uses of the whole file cart.py";
    assert_eq!(by_name["note"], note);
    assert_eq!(references(&project, json!({"path": "cart.py"})), by_name);
    let some = references(&project, json!({"path": "cart.py", "limit": 1}));
    assert_eq!(
        (some["partial"].as_array().unwrap().len(), &some["omitted"]),
        (1, &json!(2))
    );

    let nobody = "nobody here lists the uses of a whole file in TypeScript, only in Python. Say which symbol: with `name`, \
                  or with `line` and `column`";
    let alone = references(&project, json!({"path": "a.ts"}));
    assert_eq!(refused(&alone), ("unsupported", nobody));
    let missing = references(&project, json!({"path": "b.py"}));
    assert_eq!(refused(&missing).0, "noSuchFile");

    let project = Project::new(&[("cart.py", "???\n"), ("a.py", text)]);
    let open = references(&project, json!({"path": "cart.py"}));
    assert_eq!(open["open"][0]["message"], "this is no code", "{open}");
}

/// `try: import cart` with `except ImportError: cart = None` behind it.
#[test]
fn a_name_for_a_file_and_for_something_else() {
    let text = "def Order/module_cart\nmaybe module_cart\npay module_cart\n";
    let files = ["cart.py", "cart.ts"].map(|path| (path, ""));
    let project = Project::new(&[files[0], files[1], ("a.py", text), ("a.ts", text)]);
    let at = |path| references(&project, json!({"path": path, "line": 3, "column": 5}));
    // A use of the file is in no doubt because of the other.
    let both = at("a.py");
    assert_eq!(places(&both), ["a.py:1:11", "a.py:2:7", "a.py:3:5"]);
    let said = "`module_cart` stands for several things at once, and these are the uses of all: \
                Order/module_cart (a.py:1:11), the whole file cart.py";
    assert_eq!(both["note"], said);
    let one = at("a.ts");
    let found = [&one["partial"][0]["line"], &one["open"][0]["message"]];
    assert_eq!(found, [&json!(3), &json!("who knows")], "{one}");
    let said = "These are the uses of Order/module_cart (a.ts:1:11); `module_cart` also stands for the whole file cart.ts, \
                and nobody here lists the uses of a whole file in TypeScript, only in Python";
    assert_eq!(one["note"], said);
}

/// In TypeScript a variable can stand beside a member with its name, and `{ total }` means both.
#[test]
fn an_attribute_that_two_branches_set() {
    let text = "def Order/total\nvar total\npay total\n";
    let project = Project::new(&[("a.py", text), ("a.ts", text)]);
    let at = |path| references(&project, json!({"path": path, "line": 3, "column": 5}));
    let (one, both) = (at("a.py"), at("a.ts"));
    assert_eq!(
        (places(&one), &one["note"]),
        (vec!["a.py:3:5".to_owned()], &Value::Null)
    );
    assert_eq!(places(&both), ["a.ts:3:5"]);
    let said = "`total` stands for several things at once, and these are the uses of all: \
                Order/total (a.ts:1:11), total (a.ts:2:5)";
    assert_eq!(both["note"], said);
}

/// Nobody knows which of them is asked for, so the answer has the uses of all.
#[test]
fn a_name_that_means_several_things() {
    let text = "def Order/total\nvar total\ntotal: total\n";
    let project = Project::new(&[("a.ts", text)]);
    let ask = |mut question: Value| {
        question["path"] = "a.ts".into();
        question["line"] = 3.into();
        references(&project, question)
    };
    for column in [1, 8] {
        let one = ask(json!({ "column": column }));
        let found = (places(&one).len(), &one["note"]);
        assert_eq!(found, (2, &Value::Null), "{column}");
    }
    let said = "`total` stands for several things at once, and these are the uses of all: \
                Order/total (a.ts:1:11), total (a.ts:2:5)";
    assert_eq!(ask(json!({ "name": "total" }))["note"], said);
}

/// The declaration of a variable can take a member at the same time.
#[test]
fn a_variable_that_is_taken_out_of_something() {
    let text = "take total\npay total\ntake unknown_total\n";
    let project = Project::new(&[("a.ts", "def Order/total\n"), ("b.ts", text)]);
    let at = |line, column| {
        references(
            &project,
            json!({"path": "b.ts", "line": line, "column": column}),
        )
    };
    let taken = at(1, 6);
    assert_eq!(places(&taken), ["b.ts:1:6", "b.ts:2:5"]);
    let said = "`total` stands for several things at once, and these are the uses of all: \
                Order/total (a.ts:1:11), total (b.ts:1:6)";
    assert_eq!(taken["note"], said);
    // A use of one of them is in no doubt because of the other.
    project.write("c.ts", "maybe total\n");
    let found = references(&project, json!({"path": "a.ts", "name": "total"}));
    assert_eq!(found["status"], "incomplete");
    assert_eq!(places(&at(1, 6)), ["b.ts:1:6", "b.ts:2:5", "c.ts:1:7"]);
    // By its name it is only what this file declares.
    let own = references(&project, json!({"path": "b.ts", "name": "total"}));
    assert_eq!((places(&own).len(), &own["note"]), (3, &Value::Null));

    // Nobody knows what the other one is taken out of. The uses of the variable are all there, and only the declaration
    // would be in doubt, wherever in the name somebody asks.
    let half = at(3, 9);
    assert_eq!(places(&half), ["b.ts:3:6"]);
    let said = "These are the uses of unknown_total (b.ts:3:6); the type of `x` is not known";
    assert_eq!(half["note"], said);
}

#[test]
fn a_name_that_means_too_much() {
    let ask = |number: usize| {
        let all: String = (0..number)
            .map(|one| format!("def Order{one}/total\n"))
            .collect();
        let project = Project::new(&[("a.ts", &*(all + "pay total\n"))]);
        references(
            &project,
            json!({"path": "a.ts", "line": number + 1, "column": 5}),
        )
    };
    assert_eq!(places(&ask(MOST_SYMBOLS)).len(), 1);
    let more = ask(MOST_SYMBOLS + 1);
    assert_eq!(refused(&more).0, "ambiguousSymbol");
    assert_eq!(more["places"].as_array().unwrap().len(), MOST_SYMBOLS + 1);
}

/// One part of a union can come from a package. Its uses are in no answer, and nobody may think so.
#[test]
fn a_name_that_a_package_declares_too() {
    let text = "def Order/lib_total\npay lib_total\n";
    let project = Project::new(&[("a.ts", text)]);
    let found = references(&project, json!({"path": "a.ts", "line": 2, "column": 5}));
    assert_eq!(places(&found), ["a.ts:2:5"]);
    let said = "These are the uses of Order/lib_total (a.ts:1:11); `lib_total` is also declared outside of the \
                project, in /opt/lib/a.pyi, and nobody here lists the uses of that";
    assert_eq!(found["note"], said);
}

#[test]
fn where_a_name_is_declared() {
    let shop = shop();
    let define = |mut question: Value| {
        question["operation"] = "definition".into();
        ask(&shop, question)
    };
    let by_name = define(json!({"path": "shop/report.py", "line": 2, "name": "total"}));
    assert_eq!(
        places(&by_name),
        ["shop/order.py:2:11", "shop/order.py:3:12"]
    );
    assert_eq!(by_name["result"][0]["text"], "def Order/total");
    let by_place = define(json!({"path": "shop/report.py", "line": 6, "column": 5}));
    assert_eq!(places(&by_place), ["/opt/lib/a.pyi:1:1"]);
    // Nobody can read that file here.
    assert_eq!(by_place["result"][0].get("text"), None);

    let unknown = define(json!({"path": "shop/report.py", "line": 5, "column": 1}));
    assert_eq!(
        (&unknown["status"], &unknown["partial"]),
        (&json!("incomplete"), &json!([]))
    );
    let missing = define(json!({"path": "shop/report.py", "line": 3, "name": "total"}));
    let message = "line 3 of shop/report.py has no `total`. That line is: pay order";
    assert_eq!(refused(&missing), ("noSymbol", message));
    let notes = define(json!({"path": "notes.md", "line": 1, "column": 1}));
    assert!(refused(&notes).1.contains("`search`"));
    let folder = define(json!({"path": "shop", "line": 1, "column": 1}));
    assert_eq!(refused(&folder).0, "invalidQuestion");
}

#[test]
fn several_places_keep_their_order() {
    let shop = shop();
    shop.write("web/a.ts", "def show\nshow");
    let place = |path: &str, line, column| json!({"path": path, "line": line, "column": column});
    let places = [
        place("shop/report.py", 3, 5),
        place("web/a.ts", 2, 1),
        place("shop/report.py", 3, 4),
        place("shop/report.py", 5, 1),
        place("gone.py", 1, 1),
        place("notes.md", 1, 1),
        place("shop/order.py", 1, 5),
    ];
    let reply = ask(&shop, json!({"operation": "definitions", "places": places}));
    let lists = reply["partial"].as_array().unwrap();
    let list = |list: &Value| {
        let list = list.as_array().unwrap().iter();
        let texts: Vec<_> = list.map(|found| found["text"].as_str().unwrap()).collect();
        texts.join("|")
    };
    let texts: Vec<_> = lists.iter().map(list).collect();
    assert_eq!(
        texts,
        ["var order", "def show", "", "", "", "", "def Order"]
    );
    let mut open: Vec<_> = reply["open"]
        .as_array()
        .unwrap()
        .iter()
        .map(|open| {
            format!(
                "{}:{} {}",
                open["path"].as_str().unwrap(),
                open["line"],
                open["why"].as_str().unwrap()
            )
        })
        .collect();
    open.sort();
    let expected = [
        "gone.py:1 unread",
        "notes.md:1 undecided",
        "shop/report.py:3 noName",
        "shop/report.py:5 untyped",
    ];
    assert_eq!(open, expected);

    let outside = ask(
        &shop,
        json!({"operation": "definitions", "places": [place("../a.py", 1, 1)]}),
    );
    assert_eq!(refused(&outside).0, "noSuchFile");
}

#[test]
fn symbols_and_bodies() {
    let shop = shop();
    let names = |question: Value| {
        let reply = ask(&shop, question);
        assert_eq!(reply["status"], "complete");
        let names = reply["result"].as_array().unwrap().iter();
        names
            .map(|symbol| symbol["name"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    let all = names(json!({"operation": "symbols", "path": "shop/order.py"}));
    assert_eq!(all, ["Order", "Order/total", "Refund/total", "pay"]);
    let named = names(json!({"operation": "symbols", "name": "total"}));
    assert_eq!(named, ["Order/total", "Refund/total"]);
    let named = names(json!({"operation": "symbols", "name": ["pay", "Order/total"]}));
    assert_eq!(named, ["Order/total", "pay"]);
    let body = |name: Value| {
        let question = json!({"operation": "body", "path": "shop/order.py", "name": name});
        let texts = ask(&shop, question)["result"].take();
        let texts = texts.as_array().unwrap().iter();
        texts
            .map(|body| body["text"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(body(json!("pay")), ["def pay"]);
    assert_eq!(body(json!(["Order", "pay"])), ["def Order", "def pay"]);
    for wrong in [
        json!({"operation": "symbols"}),
        json!({"operation": "symbols", "name": ""}),
        json!({"operation": "body", "path": "shop/order.py", "name": []}),
        json!({"operation": "body", "path": "shop/order.py", "name": ["Order", "pay"], "line": 1}),
    ] {
        assert_eq!(refused(&ask(&shop, wrong)).0, "invalidQuestion");
    }
}

/// That nothing is called so is an answer. Among several names nobody sees it, unless it is said.
#[test]
fn a_name_that_nothing_has() {
    let shop = shop();
    let note = |name: Value, limit: usize| {
        let mut reply = ask(
            &shop,
            json!({"operation": "symbols", "name": name, "limit": limit}),
        );
        reply["note"].take()
    };
    let said = "None of them is called `tax` or `Order/pay`";
    assert_eq!(note(json!(["pay", "tax", "Order/pay"]), 9), said);
    // The first line says already that there are none.
    for nothing in [json!("tax"), json!(["tax", "Order/pay"])] {
        assert_eq!(note(nothing, 9), Value::Null);
    }
    // This one is there, and only the limit hides it.
    assert_eq!(note(json!(["Order", "pay"]), 1), Value::Null);
}

/// What a file declares may stand in the part that nobody could read.
#[test]
fn a_broken_file_leaves_the_answer_open() {
    let text = "def pay\n???\npay";
    let project = Project::new(&[("a.py", text), ("a.ts", text), ("a.dart", text)]);
    let known = references(&project, json!({"path": "a.py", "name": "pay"}));
    assert_eq!(known["status"], "incomplete");
    assert_eq!(known["partial"].as_array().unwrap().len(), 1);
    // The engines of the others read the file themselves, and nothing here can be another `pay`.
    for path in ["a.ts", "a.dart"] {
        let known = references(&project, json!({"path": path, "name": "pay"}));
        assert_eq!(places(&known), [format!("{path}:3:1")]);
        // But what is not found can stand in the broken line.
        let gone = references(&project, json!({"path": path, "name": "tax"}));
        let message = format!("{path} does not declare `tax` (this is no code)");
        assert_eq!(refused(&gone), ("noSymbol", &*message));
    }
    let body = |name| {
        ask(
            &project,
            json!({"operation": "body", "path": "a.py", "name": name}),
        )
    };
    assert_eq!(body("other")["status"], "incomplete");
    assert_eq!(body("other")["open"][0]["text"], "???");
}

#[test]
fn what_a_compiler_finds() {
    let project = Project::new(&[
        ("a.py", "fine\nwrong\ncareful"),
        ("b/c.dart", "# excluded\nwrong"),
        ("b/d.ts", "wrong"),
        ("b/pubspec.yaml", "wrong"),
        ("b/other.yaml", "wrong"),
        ("docs/e.md", "wrong"),
    ]);
    let check = |mut question: Value| {
        question["operation"] = "diagnostics".into();
        ask(&project, question)
    };
    assert_eq!(places(&check(json!({"paths": ["a.py"]}))), ["a.py:2:1"]);
    let warnings = check(json!({"paths": ["a.py"], "severity": "warning"}));
    assert_eq!(places(&warnings), ["a.py:2:1", "a.py:3:1"]);
    let folder = check(json!({"paths": ["b", "a.py"]}));
    assert_eq!(
        places(&folder),
        ["a.py:2:1", "b/d.ts:1:1", "b/pubspec.yaml:1:1"]
    );
    assert_eq!(folder["excluded"], json!(["b/c.dart"]));
    let one = check(json!({"paths": ["."], "limit": 1}));
    assert_eq!(
        (&one["status"], &one["omitted"]),
        (&json!("incomplete"), &json!(2))
    );

    for (paths, reason) in [
        (json!([]), "invalidQuestion"),
        (json!(["docs/e.md"]), "unsupported"),
        (json!(["b/other.yaml"]), "unsupported"),
        (json!(["docs"]), "unsupported"),
        (json!(["none"]), "noSuchFile"),
    ] {
        assert_eq!(
            refused(&check(json!({"paths": paths}))).0,
            reason,
            "{paths}"
        );
    }
    let baseline = json!([{"path": "b/d.ts", "text": ""}]);
    let elsewhere = check(json!({"paths": ["a.py"], "baseline": baseline}));
    assert_eq!(refused(&elsewhere).0, "invalidQuestion");
}

/// One path that nobody can say anything about takes nothing away from the others.
#[test]
fn a_file_that_is_gone_among_others() {
    let project = Project::new(&[("a.py", "wrong"), ("b/c.ts", "wrong"), ("d.md", "")]);
    let check = |mut question: Value| {
        question["operation"] = "diagnostics".into();
        let mut reply = ask(&project, question);
        if reply["status"] == "refused" {
            return vec![reply["reason"].take().to_string()];
        }
        assert_eq!(reply["status"], "incomplete");
        let found = reply["partial"].as_array().unwrap().iter();
        let found = found.map(|found| found["path"].to_string());
        let open = reply["open"].as_array().unwrap().iter();
        let open = open.map(|open| open["message"].to_string());
        found.chain(open).collect()
    };
    let gone = r#""there is no b/gone.ts""#;
    let strange = r#""no compiler here looks at d.md""#;
    let paths = json!(["b", "d.md", "b/gone.ts", "a.py"]);
    let expected = [r#""a.py""#, r#""b/c.ts""#, gone, strange];
    assert_eq!(check(json!({"paths": paths})), expected);
    // Nothing is left that a compiler looks at.
    let none = json!({"paths": ["b/gone.ts", "d.md"]});
    assert_eq!(check(none), [r#""unsupported""#]);

    // The hook of an agent sends the text that a file had before, and the file can be deleted since then.
    let since = |paths: Value| {
        let baseline = json!([{"path": "b/gone.ts", "text": "wrong"}]);
        check(json!({"paths": paths, "baseline": baseline}))
    };
    assert_eq!(since(json!(["a.py", "b/gone.ts"])), [r#""a.py""#, gone]);
    assert_eq!(since(json!(["b/gone.ts"])), [r#""noSuchFile""#]);
    assert_eq!(since(json!(["a.py"])), [r#""noSuchFile""#]);
}

/// Neither does a language without a compiler.
#[test]
fn a_compiler_that_is_not_installed() {
    let project = Project::new(&[
        ("a.py", "wrong"),
        ("b.dart", "# nobody\nwrong"),
        ("c/d.dart", "wrong"),
        ("c/e.ts", "wrong"),
    ]);
    let check = |mut question: Value| {
        question["operation"] = "diagnostics".into();
        ask(&project, question)
    };
    let mut some = check(json!({"paths": ["."]}));
    let open = |path: &str| json!({"path": path, "why": "missing", "message": "it is not here"});
    assert_eq!(
        some["open"].take(),
        json!([open("b.dart"), open("c/d.dart")])
    );
    some["status"] = "complete".into();
    some["result"] = some["partial"].take();
    assert_eq!(places(&some), ["a.py:1:1", "c/e.ts:1:1"]);
    // Nothing is left that can answer.
    let none = check(json!({"paths": ["b.dart", "c/d.dart"]}));
    assert_eq!(refused(&none), ("notInstalled", "it is not here"));
    // Where the files with that compiler are not asked for, it is not missing.
    assert_eq!(places(&check(json!({"paths": ["c/e.ts"]}))), ["c/e.ts:1:1"]);
}

#[test]
fn an_engine_that_fails_for_some_places() {
    let project = Project::new(&[
        ("a.py", "def pay\npay\n"),
        ("b.ts", "crash\ndef tax\ntax\n"),
    ]);
    let ask_for = |places: &[(&str, u32)]| {
        let places = places.iter();
        let places = places.map(|(path, line)| json!({"path": path, "line": line, "column": 1}));
        let places: Vec<_> = places.collect();
        ask(
            &project,
            json!({"operation": "definitions", "places": places}),
        )
    };
    let some = ask_for(&[("b.ts", 1), ("a.py", 2), ("b.ts", 3)]);
    let found = some["partial"].as_array().unwrap().iter();
    let found: Vec<_> = found.map(|list| list.as_array().unwrap().len()).collect();
    assert_eq!(found, [0, 1, 0]);
    let open = some["open"].as_array().unwrap().iter();
    let open: Vec<_> = open.map(|open| (&open["line"], &open["why"])).collect();
    let why = json!("undecided");
    assert_eq!(open, [(&json!(1), &why), (&json!(3), &why)]);
    let none = ask_for(&[("b.ts", 1)]);
    assert_eq!(refused(&none), ("engineFailed", "it fell over"));
}

#[test]
fn a_limit_from_outside_counts() {
    let project = Project::new(&[("slow.dart", "wrong"), ("a.dart", "wrong")]);
    let check = |path: &str, time| {
        let question = json!({"operation": "diagnostics", "paths": [path]});
        ask_in_time(&project, question, time)
    };
    assert_eq!(places(&check("a.dart", None)), ["a.dart:1:1"]);
    let over = check("slow.dart", Some(Duration::ZERO));
    assert_eq!(refused(&over).0, "timeLimit");
}

#[test]
fn only_what_is_new() {
    let project = Project::new(&[("a.py", "new\nwrong 1\nwrong 3\nwrong 2\nwrong 1")]);
    let new = |old: &str| {
        let baseline = json!([{"path": "a.py", "text": old}]);
        places(&ask(
            &project,
            json!({"operation": "diagnostics", "paths": ["a.py"], "baseline": baseline}),
        ))
    };
    // The lines have moved, one is new, and one stands there twice now.
    assert_eq!(new("wrong 1\nwrong 2"), ["a.py:3:1", "a.py:5:1"]);
    // A line that was changed still has the message that it had.
    assert_eq!(new("wrong 1\nwrong 2\nwrong 4\nwrong 1"), [] as [&str; 0]);
    assert_eq!(new("wrong 1\nwrong 2\nwrong 5"), ["a.py:5:1"]);
    assert_eq!(new("").len(), 4);
    // Each file counts for itself: one without an earlier text has everything.
    project.write("b.py", "wrong 1");
    let baseline = json!([{"path": "a.py", "text": "wrong 1\nwrong 1\nwrong 2\nwrong 3"}]);
    let both = json!({"operation": "diagnostics", "paths": ["a.py", "b.py"], "baseline": baseline});
    assert_eq!(places(&ask(&project, both)), ["b.py:1:1"]);
    assert_eq!(new("# excluded").len(), 4);
}

/// The compiler looks at an earlier text only where it finds something in that of today, and then beside all other
/// earlier texts.
#[test]
fn what_is_worth_a_second_look() {
    let project = Project::new(&[
        ("a.py", "wrong"),
        ("b.py", "fine"),
        ("c.py", "careful"),
        ("d.py", "wrong"),
    ]);
    let looks = |paths: &[&str], severity: &str| {
        let earlier = ["a.py", "b.py", "c.py"].iter();
        let earlier = earlier.filter(|path| paths.contains(path));
        let baseline = earlier.map(|path| json!({"path": path, "text": "fine"}));
        let baseline: Vec<_> = baseline.collect();
        LOOKS.take();
        ask(
            &project,
            json!({"operation": "diagnostics", "paths": paths, "baseline": baseline, "severity": severity}),
        );
        LOOKS.take()
    };
    let all = ["a.py", "b.py", "c.py", "d.py"];
    let first = ["a.py b.py c.py d.py", ""];
    assert_eq!(looks(&all, "error"), [first, ["a.py", "a.py b.py c.py"]]);
    let both = ["a.py c.py", "a.py b.py c.py"];
    assert_eq!(looks(&all, "warning"), [first, both]);
    assert_eq!(looks(&["b.py"], "warning"), [["b.py", ""]]);
    // This one has no earlier text.
    assert_eq!(looks(&["d.py"], "error"), [["d.py", ""]]);
}

/// When nobody knows whether the settings count, the place is open.
#[test]
fn what_only_some_settings_find() {
    let project = Project::new(&[("a.py", "wrong\nperhaps wrong\nperhaps careful")]);
    let check = |mut question: Value| {
        question["operation"] = "diagnostics".into();
        question["paths"] = json!(["a.py"]);
        ask(&project, question)
    };
    let lines = |reply: &Value, list: &str| {
        let list = reply[list].as_array().unwrap().iter();
        let lines = list.map(|one| one["line"].as_u64().unwrap());
        lines.collect::<Vec<_>>()
    };
    let errors = check(json!({}));
    assert_eq!(errors["status"], "incomplete");
    assert_eq!(lines(&errors, "partial"), [1]);
    let place = json!({
        "path": "a.py",
        "line": 2,
        "column": 1,
        "why": "undecided",
        "message": "wrong by a.json: 7 bad",
        "text": "perhaps wrong",
    });
    assert_eq!(errors["open"], json!([place]));
    let warnings = check(json!({"severity": "warning"}));
    assert_eq!(lines(&warnings, "partial"), [1]);
    assert_eq!(lines(&warnings, "open"), [2, 3]);

    // What was open before is nothing new.
    let since = |old: &str| check(json!({"baseline": [{"path": "a.py", "text": old}]}));
    assert_eq!(places(&since("wrong\nperhaps wrong")), [] as [&str; 0]);
    let new = since("wrong");
    assert_eq!(lines(&new, "partial"), [] as [u64; 0]);
    assert_eq!(lines(&new, "open"), [2]);
}

#[test]
fn only_the_last_engine_leaves_its_memory_to_the_end() {
    let shop = shop();
    shop.write("web/a.ts", "def show\nshow");
    let asked = |question: Value| {
        let mut context = shop.context();
        context.guard(drop);
        let question = serde_json::from_value(question).unwrap();
        ASKED.take();
        answer(&question, &mut context, &Toy, None, &|_, _| {});
        ASKED.take()
    };
    let (script, python) = (Language::TypeScript, Language::Python);
    // All of them work in this process, one after the other.
    let several = [(script, false), (python, true)];
    let errors = json!({"operation": "diagnostics", "paths": ["shop", "web"]});
    assert_eq!(asked(errors), several);
    let place = |path: &str| json!({"path": path, "line": 2, "column": 1});
    let places = [place("shop/report.py"), place("web/a.ts")];
    assert_eq!(
        asked(json!({"operation": "definitions", "places": places})),
        several
    );
    // What a name means comes before its uses.
    let mut used = place("web/a.ts");
    used["operation"] = "references".into();
    assert_eq!(asked(used), [(script, false), (script, true)]);
    let by_name = json!({"operation": "references", "path": "web/a.ts", "name": "show"});
    assert_eq!(asked(by_name), [(script, true)]);
}

#[test]
fn a_mistake_in_here_is_a_reply() {
    let project = Project::new(&[("a.py", "panic")]);
    let reply = references(&project, json!({"path": "a.py", "line": 1, "column": 1}));
    let (reason, message) = refused(&reply);
    assert_eq!(reason, "internal");
    assert!(message.contains("somebody asked for it"), "{message}");
}

#[test]
fn what_there_is() {
    let project = Project::new(&[]);
    let reply = ask(&project, json!({"operation": "status"}));
    assert_eq!(reply["result"]["engines"][2]["language"], "dart");
    assert_eq!(
        reply["result"]["project"],
        json!(project.root().path().to_str().unwrap().replace('\\', "/"))
    );
}
