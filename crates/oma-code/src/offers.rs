//! What can be asked, over MCP and on the command line. A language model reads these texts to choose a tool,
//! and they are part of every session, so they are short.

use oma_code_core::{Question, Reason, Refusal};
use serde_json::{Map, Value, json};

/// How to use the tools, for the language model as well.
pub const INSTRUCTIONS: &str = "Answers questions about the code of this project as it is on disk now. \
    `code_search` and `code_files` work in every text file. The other tools know TypeScript, JavaScript, \
    Python and Dart and follow imports and types, so they tell apart what only has the same name. The first \
    line of each answer says whether it is complete, or how to see the rest. Places that could not be decided \
    stand at the end with the reason: look at them before you conclude that something is unused or does not \
    exist. All before them is certain and needs no second search. Paths are relative to the project; lines \
    and columns count from 1.";

/// One tool: an operation of [`Question`] with its fields.
#[derive(Debug)]
pub struct Offer {
    pub operation: &'static str,
    title: &'static str,
    pub help: &'static str,
    pub fields: &'static [Field],
    /// Fields that need no name on the command line, in this order.
    words: &'static [&'static str],
}

#[derive(Debug)]
pub struct Field {
    pub name: &'static str,
    pub kind: Kind,
    pub needed: bool,
    pub help: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Text,
    Texts,
    Number,
    Switch,
    Severity,
}

const fn needed(name: &'static str, kind: Kind, help: &'static str) -> Field {
    Field {
        name,
        kind,
        needed: true,
        help,
    }
}

const fn field(name: &'static str, kind: Kind, help: &'static str) -> Field {
    Field {
        name,
        kind,
        needed: false,
        help,
    }
}

const PATH: Field = needed("path", Kind::Text, "The file");
const PATHS: Field = field("paths", Kind::Texts, "Only in these files and folders");
const GLOBS: Field = field(
    "globs",
    Kind::Texts,
    "Only files that fit one of these, like `*.ts`, `src/**/*.css` or the name of a folder; with `!` in front, \
     not those that fit",
);
const IGNORED: Field = field("ignored", Kind::Switch, "Also files that Git ignores");
const LIMIT: Field = field("limit", Kind::Number, "At most so many results");
const NAME: &str = "`total`, or with what encloses it `Cart/total`";
const NAMES: &str = "One or several, each like `total`, or with what encloses it `Cart/total`";

/// The operation `definitions` is not among them: it is for programs, which ask about many places at once.
pub const OFFERS: &[Offer] = &[
    Offer {
        operation: "search",
        title: "Search text",
        help: "Finds the lines that match a regular expression, in every text file of the project",
        fields: &[
            needed("pattern", Kind::Text, "A regular expression"),
            field("literal", Kind::Switch, "The pattern is plain text"),
            field(
                "ignoreCase",
                Kind::Switch,
                "Upper and lower case are the same",
            ),
            field(
                "multiline",
                Kind::Switch,
                "The pattern can go over several lines",
            ),
            PATHS,
            GLOBS,
            IGNORED,
            field("context", Kind::Number, "So many lines around each match"),
            LIMIT,
        ],
        words: &["pattern", "paths"],
    },
    Offer {
        operation: "files",
        title: "List files",
        help: "Lists the files of the project, all or by pattern and folder",
        fields: &[GLOBS, PATHS, IGNORED, LIMIT],
        words: &["paths"],
    },
    Offer {
        operation: "symbols",
        title: "Find declarations",
        help: "Lists what a file declares, with `path`, or finds declarations by `name` in the whole project. \
               With both, it finds the names in that file",
        fields: &[
            field("name", Kind::Texts, NAMES),
            field("path", Kind::Text, "The file"),
            LIMIT,
        ],
        words: &["path"],
    },
    Offer {
        operation: "body",
        title: "Read declarations",
        help: "Shows the whole text of functions, classes and other declarations of a file, several in one call",
        fields: &[
            PATH,
            needed("name", Kind::Texts, NAMES),
            field(
                "line",
                Kind::Number,
                "For one name: its line, if the file declares it several times",
            ),
        ],
        words: &["path", "name"],
    },
    Offer {
        operation: "definition",
        title: "Go to the declaration",
        help: "Finds where the name at a place is declared, through imports and types. Give the line, and the \
               name or its column",
        fields: &[
            PATH,
            needed("line", Kind::Number, "The line in which the name stands"),
            field("name", Kind::Text, "The name as it stands there"),
            field(
                "column",
                Kind::Number,
                "The column in which the name begins",
            ),
        ],
        words: &["path", "line", "name"],
    },
    Offer {
        operation: "references",
        title: "Find uses",
        help: "Finds every use of a symbol in the project, also under another name, and nothing that is only \
               called the same. Each says what happens there: read, write, call, type, import and so on. Uses in files \
               that Git ignores are left out. Give the file that declares it and its name, or any place where it stands. \
               In Python a path alone, like `shop/cart.py` or `shop/__init__.py`, asks about the file as a whole: every \
               import of it, and every use of a name that stands for it",
        fields: &[
            PATH,
            field("name", Kind::Text, NAME),
            field(
                "line",
                Kind::Number,
                "Its line, if the file declares this name several times",
            ),
            field(
                "column",
                Kind::Number,
                "With `line`, the place of the name instead of the name",
            ),
            LIMIT,
        ],
        words: &["path", "name"],
    },
    Offer {
        operation: "diagnostics",
        title: "Check for errors",
        help: "Lists what the compiler or type checker of the language says about files",
        fields: &[
            needed("paths", Kind::Texts, "Files and folders"),
            field(
                "dependents",
                Kind::Switch,
                "Also check for errors in files that use these files",
            ),
            field(
                "severity",
                Kind::Severity,
                "Also what is less severe than an error",
            ),
            LIMIT,
        ],
        words: &["paths"],
    },
    Offer {
        operation: "status",
        title: "Show the state",
        help: "Shows the project folder and which languages are ready, and why not",
        fields: &[],
        words: &[],
    },
];

impl Offer {
    pub fn of(operation: &str) -> Option<&'static Self> {
        OFFERS.iter().find(|offer| offer.operation == operation)
    }

    /// `code_search` and so on.
    pub fn find(tool: &str) -> Option<&'static Self> {
        tool.strip_prefix("code_").and_then(Self::of)
    }

    pub fn words(&self) -> impl Iterator<Item = &'static Field> {
        let (words, fields) = (self.words, self.fields);
        let field = |name: &&str| fields.iter().find(|field| field.name == *name);
        words.iter().filter_map(field)
    }

    pub fn tool(&self) -> Value {
        let fields = self.fields.iter();
        let properties = fields.map(|field| (field.name.to_owned(), field.schema()));
        let needed = self.fields.iter().filter(|field| field.needed);
        json!({
            "name": format!("code_{}", self.operation),
            "title": self.title,
            "description": self.help,
            "inputSchema": {
                "type": "object",
                "properties": Map::from_iter(properties),
                "required": needed.map(|field| field.name).collect::<Vec<_>>(),
                "additionalProperties": false,
            },
            "annotations": { "readOnlyHint": true, "openWorldHint": false },
        })
    }

    /// The question that a call of this tool means. What a model often writes for "nothing" is understood as well,
    /// and one text and a list with one text are the same.
    pub fn question(&self, arguments: Value) -> Result<Question, Refusal> {
        let invalid = |message: String| Refusal::new(Reason::InvalidQuestion, message);
        let mut fields = match arguments {
            Value::Null => Map::new(),
            Value::Object(fields) => fields,
            _ => return Err(invalid("the arguments are no object".to_owned())),
        };
        fields.retain(|_, value| !value.is_null());
        for field in self.fields {
            let Some(value) = fields.get_mut(field.name) else {
                continue;
            };
            *value = match (field.kind, value.take()) {
                (Kind::Texts, Value::String(one)) => json!([one]),
                (Kind::Text, Value::Array(mut one)) if one.len() == 1 => one.remove(0),
                (_, value) => value,
            };
        }
        if fields.contains_key("operation") {
            return Err(invalid("unknown field `operation`".to_owned()));
        }
        fields.insert("operation".to_owned(), self.operation.into());
        let question = serde_json::from_value(fields.into());
        question.map_err(|error| invalid(error.to_string()))
    }
}

impl Field {
    fn schema(&self) -> Value {
        let mut schema = match self.kind {
            Kind::Text => json!({ "type": "string" }),
            Kind::Texts => json!({ "type": "array", "items": { "type": "string" } }),
            Kind::Number => json!({ "type": "integer", "minimum": 1 }),
            Kind::Switch => json!({ "type": "boolean" }),
            Kind::Severity => json!({ "enum": ["error", "warning", "info", "hint"] }),
        };
        schema["description"] = self.help.into();
        schema
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    /// The table has every field that a question of this kind knows, and no other.
    #[test]
    fn the_fields_are_those_of_a_question() {
        for offer in OFFERS {
            let some = |field: &Field| {
                let value = match field.kind {
                    Kind::Text => json!("a"),
                    Kind::Texts => json!(["a"]),
                    Kind::Number => json!(1),
                    Kind::Switch => json!(true),
                    Kind::Severity => json!("hint"),
                };
                (field.name.to_owned(), value)
            };
            let all: Map<_, _> = offer.fields.iter().map(some).collect();
            let question = offer.question(all.clone().into()).unwrap();
            let mut known = serde_json::to_value(question).unwrap();
            let known = known.as_object_mut().unwrap();
            assert_eq!(known.remove("operation"), Some(offer.operation.into()));
            // Only for programs: a model does not have the text that a file had before.
            for name in ["baseline", "withinMs"] {
                known.remove(name);
            }
            assert_eq!(known, &all);
            // And those that are needed are enough.
            let needed = offer.fields.iter().filter(|field| field.needed);
            let needed: Map<_, _> = needed.map(some).collect();
            assert!(offer.question(needed.clone().into()).is_ok());
            for name in needed.keys() {
                let mut less = needed.clone();
                less.remove(name);
                let without = offer.question(less.into());
                // An empty pattern and no paths are refused later, with a better reason.
                let later = ["pattern", "paths"].contains(&name.as_str());
                assert_eq!(without.is_ok(), later, "{}: {name}", offer.operation);
            }
        }
    }

    #[test]
    fn words_of_the_command_line() {
        for offer in OFFERS {
            let words: Vec<_> = offer.words().collect();
            assert_eq!(words.len(), offer.words.len(), "each is a field");
            let named = |field: &&Field| offer.words.contains(&field.name);
            assert!(
                { offer.fields.iter() }
                    .filter(|field| field.needed)
                    .all(|field| named(&field))
            );
            // Several take everything that is left, and what is needed cannot come after what is not.
            let last = words.len().saturating_sub(1);
            assert!({ words.iter().take(last) }.all(|word| word.kind != Kind::Texts));
            assert!(words.is_sorted_by_key(|word| !word.needed));
        }
    }

    #[test]
    fn a_tool_for_the_host() {
        let tools = OFFERS.iter().map(Offer::tool);
        let names: BTreeSet<_> = tools.map(|tool| tool["name"].to_string()).collect();
        assert_eq!(names.len(), OFFERS.len());
        assert_eq!(
            Offer::find("code_body").unwrap().tool(),
            json!({
                "name": "code_body",
                "title": "Read declarations",
                "description": "Shows the whole text of functions, classes and other declarations of a file, several \
                                in one call",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "path": { "type": "string", "description": "The file" },
                        "name": { "type": "array", "items": { "type": "string" }, "description": NAMES },
                        "line": {
                            "type": "integer",
                            "minimum": 1,
                            "description": "For one name: its line, if the file declares it several times",
                        },
                    },
                    "required": ["path", "name"],
                    "additionalProperties": false,
                },
                "annotations": { "readOnlyHint": true, "openWorldHint": false },
            })
        );
        assert!(Offer::find("body").is_none() && Offer::find("code_rename").is_none());
    }

    #[test]
    fn what_models_write() {
        let files = Offer::find("code_files").unwrap();
        let asked = files
            .question(json!({ "globs": "*.ts", "paths": null }))
            .unwrap();
        let Question::Files(asked) = asked else {
            panic!("{asked:?}");
        };
        assert_eq!(
            (asked.globs, asked.paths),
            (vec!["*.ts".to_owned()], vec![])
        );
        assert!(files.question(Value::Null).is_ok());
        // `name` is a list for some tools, and one text for the others.
        for tool in ["code_body", "code_references"] {
            let ask = |name: Value| {
                let tool = Offer::find(tool).unwrap();
                tool.question(json!({ "path": "a.ts", "name": name }))
            };
            assert!(ask(json!("total")).is_ok(), "{tool}");
            assert_eq!(ask(json!("total")), ask(json!(["total"])), "{tool}");
            let several = ask(json!(["total", "tax"]));
            assert_eq!(several.is_ok(), tool == "code_body", "{several:?}");
        }
        for (wrong, why) in [
            (
                json!({ "glob": "*.ts" }),
                "unknown field `glob`, expected one of `globs`",
            ),
            (json!({ "limit": "10" }), "invalid type: string \"10\""),
            (json!({ "operation": "body" }), "unknown field `operation`"),
            (json!([]), "no object"),
        ] {
            let refusal = files.question(wrong).unwrap_err();
            assert!(refusal.message.contains(why), "{refusal}");
        }
    }
}
