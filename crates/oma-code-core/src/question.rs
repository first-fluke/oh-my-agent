//! What can be asked. The same fields are the options of the command line and the input of the MCP tools.

use serde::{Deserialize, Deserializer, Serialize};

use crate::{Position, Reason, Refusal, Severity};

/// One question, as somebody wrote it: paths are not looked at yet.
///
/// In JSON: `{"operation": "references", "path": "src/cart.ts", "name": "Cart/total"}`. A field that the
/// operation does not know is an error, because the answer would not be to what was asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "operation", rename_all = "camelCase")]
pub enum Question {
    Search(Search),
    Files(Files),
    Symbols(Symbols),
    Body(Body),
    Definition(Definition),
    Definitions(Definitions),
    References(References),
    Diagnostics(Diagnostics),
    Status(Status),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Operation {
    Search,
    Files,
    Symbols,
    Body,
    Definition,
    Definitions,
    References,
    Diagnostics,
    Status,
}

impl Question {
    pub fn operation(&self) -> Operation {
        match self {
            Self::Search(_) => Operation::Search,
            Self::Files(_) => Operation::Files,
            Self::Symbols(_) => Operation::Symbols,
            Self::Body(_) => Operation::Body,
            Self::Definition(_) => Operation::Definition,
            Self::Definitions(_) => Operation::Definitions,
            Self::References(_) => Operation::References,
            Self::Diagnostics(_) => Operation::Diagnostics,
            Self::Status(_) => Operation::Status,
        }
    }
}

/// Lines that contain a pattern, in every text file.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct Search {
    /// A regular expression.
    pub pattern: String,
    /// The pattern is plain text.
    pub literal: bool,
    pub ignore_case: bool,
    /// The pattern can go over several lines.
    pub multiline: bool,
    /// Only in these files and folders.
    pub paths: Vec<String>,
    /// Only in files that fit one of these, like `*.ts`, `src/**/*.css` or the name of a folder; with `!` in
    /// front, not in those that fit.
    pub globs: Vec<String>,
    /// Also in files that Git ignores.
    pub ignored: bool,
    /// So many lines around each match.
    pub context: u32,
    /// At most so many items.
    pub limit: Option<usize>,
}

/// Names of files.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct Files {
    pub globs: Vec<String>,
    pub paths: Vec<String>,
    pub ignored: bool,
    pub limit: Option<usize>,
}

/// Declarations: all of a file, or those with some names in the whole project or in one file.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct Symbols {
    /// Each is `total`, or with what encloses it `Cart/total`.
    #[serde(deserialize_with = "one_or_several")]
    pub name: Vec<String>,
    pub path: Option<String>,
    pub limit: Option<usize>,
}

/// The text of declarations in one file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Body {
    pub path: String,
    /// As in [`Symbols`].
    #[serde(deserialize_with = "one_or_several")]
    pub name: Vec<String>,
    /// The line of the declaration, when several in the file have this name. It needs one name alone.
    #[serde(default)]
    pub line: Option<u32>,
}

/// A name alone is a list, too.
fn one_or_several<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged, expecting = "`name` has to be a text or a list of texts")]
    enum Names {
        One(String),
        Several(Vec<String>),
    }
    Ok(match Option::deserialize(deserializer)? {
        None => Vec::new(),
        Some(Names::One(name)) => vec![name],
        Some(Names::Several(names)) => names,
    })
}

/// Where the name at a place is declared.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Definition {
    pub path: String,
    pub line: u32,
    /// Where the name begins, or any place inside of it. Not needed with `name`.
    #[serde(default)]
    pub column: Option<u32>,
    /// The name as it stands in that line.
    #[serde(default)]
    pub name: Option<String>,
}

/// Where the names at several places are declared, in one go. The answer has a list for each place, in the
/// same order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Definitions {
    /// At most [`MOST_PLACES`].
    pub places: Vec<PlaceOfName>,
}

/// More places than this are no question any more.
pub const MOST_PLACES: usize = 1000;

/// Where a name stands: its beginning, or any place inside of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlaceOfName {
    pub path: String,
    pub line: u32,
    pub column: u32,
}

/// Every place that means a symbol. The symbol is given by the file that declares it and its name, or
/// by a place where its name stands. A file alone stands for itself: then these are the places that mean it as a whole.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct References {
    pub path: String,
    /// `total`, or with what encloses it `Cart/total`.
    #[serde(default)]
    pub name: Option<String>,
    /// The line of the declaration, when several in the file have this name; or the line of the place.
    #[serde(default)]
    pub line: Option<u32>,
    #[serde(default)]
    pub column: Option<u32>,
    #[serde(default)]
    pub limit: Option<usize>,
}

/// What the compiler of the language says about files.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct Diagnostics {
    /// Files, or folders for every file in them that has a compiler.
    pub paths: Vec<String>,
    /// Earlier texts of these files. The answer then has only what is new in them since, and everything that is wrong in the
    /// others. All of these texts together are the state before: a file without one was as it is now.
    pub baseline: Vec<Baseline>,
    /// Also new errors in the files that use what has changed. That are the files of `baseline`, also one that `paths` does
    /// not have because it is gone. Without any earlier text it is everything in `paths`, and then the answer has all
    /// errors of those files.
    pub dependents: bool,
    /// The answer comes when the question has taken so many milliseconds, with what is known by then about files that use
    /// something. What is wrong in those of `paths` it always says. Without it they get most of the time of a question.
    pub within_ms: Option<u32>,
    /// Nothing that is less severe. Without it only errors. In files that use something only errors count.
    pub severity: Option<Severity>,
    /// At most so many items, without those in files that use something.
    pub limit: Option<usize>,
}

/// The text that a file had before.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Baseline {
    pub path: String,
    /// Nothing, written as `null`: there was no such file.
    #[serde(deserialize_with = "Option::deserialize")]
    pub text: Option<String>,
}

/// What is installed and how busy it is.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Status {}

/// How a question names what it is about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target<'a> {
    /// By its name; the line decides between several.
    Name { name: &'a str, line: Option<u32> },
    /// By a place where the name stands.
    Place(Position),
}

impl Symbols {
    /// The names; none when it is about all declarations of a file.
    ///
    /// # Errors
    /// The fields say neither.
    pub fn names(&self) -> Result<&[String], Refusal> {
        if self.name.iter().any(String::is_empty) || self.name.is_empty() && self.path.is_none() {
            let message = "say which: with `name`, or all of a file with `path`";
            return Err(Refusal::new(Reason::InvalidQuestion, message));
        }
        Ok(&self.name)
    }
}

impl Body {
    /// The names, at least one.
    ///
    /// # Errors
    /// There is none, or `line` cannot say which one it is about.
    pub fn names(&self) -> Result<&[String], Refusal> {
        let message = match &*self.name {
            [] => "say which declaration: with `name`",
            names if names.iter().any(String::is_empty) => "one `name` is empty",
            [_, _, ..] if self.line.is_some() => {
                "`line` decides between several declarations with one name, so it needs one name alone"
            }
            names => return Ok(names),
        };
        Err(Refusal::new(Reason::InvalidQuestion, message))
    }
}

impl References {
    /// Nothing when it is about the file as a whole.
    ///
    /// # Errors
    /// The fields name no symbol.
    pub fn target(&self) -> Result<Option<Target<'_>>, Refusal> {
        if self.name.is_none() && self.line.is_none() && self.column.is_none() {
            return Ok(None);
        }
        target(self.name.as_deref(), self.line, self.column).map(Some)
    }
}

impl Definition {
    /// # Errors
    /// The fields name no place.
    pub fn target(&self) -> Result<Target<'_>, Refusal> {
        target(self.name.as_deref(), Some(self.line), self.column)
    }
}

impl Definitions {
    /// # Errors
    /// There are too many places, or one of them is none.
    pub fn places(&self) -> Result<Vec<(&str, Position)>, Refusal> {
        let invalid = |message: String| Refusal::new(Reason::InvalidQuestion, message);
        if self.places.len() > MOST_PLACES {
            return Err(invalid(format!(
                "at most {MOST_PLACES} places in one question"
            )));
        }
        let place = |asked: &'_ PlaceOfName| Position::new(asked.line, asked.column);
        let places = self.places.iter().map(|asked| {
            let at = place(asked).ok_or_else(|| invalid(COUNTING.to_owned()))?;
            Ok((asked.path.as_str(), at))
        });
        places.collect()
    }
}

const COUNTING: &str = "lines and columns count from 1";

fn target(
    name: Option<&str>,
    line: Option<u32>,
    column: Option<u32>,
) -> Result<Target<'_>, Refusal> {
    let invalid = |message| Err(Refusal::new(Reason::InvalidQuestion, message));
    if line == Some(0) || column == Some(0) {
        return invalid(COUNTING);
    }
    match (name, line, column) {
        (_, Some(line), Some(column)) => match Position::new(line, column) {
            Some(at) => Ok(Target::Place(at)),
            None => invalid(COUNTING),
        },
        (_, None, Some(_)) => invalid("`column` needs `line`"),
        (Some(""), _, None) | (None, _, None) => {
            invalid("say which symbol: with `name`, or with `line` and `column`")
        }
        (Some(name), line, None) => Ok(Target::Name { name, line }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(json: &str) -> Result<Question, String> {
        serde_json::from_str(json).map_err(|error| error.to_string())
    }

    #[test]
    fn a_question_in_json() {
        let question = read(r#"{"operation":"references","path":"a.ts","name":"Cart/total"}"#);
        let Ok(Question::References(asked)) = question else {
            panic!("{question:?}");
        };
        let name = "Cart/total";
        let target = Target::Name { name, line: None };
        assert_eq!(asked.target(), Ok(Some(target)));
        let search = read(r#"{"operation":"search","pattern":"a+","ignoreCase":true}"#).unwrap();
        assert_eq!(search.operation(), Operation::Search);
        assert!(matches!(search, Question::Search(asked) if asked.ignore_case && !asked.literal));
        assert_eq!(
            read(r#"{"operation":"status"}"#),
            Ok(Question::Status(Status {}))
        );
    }

    #[test]
    fn several_names_in_one_question() {
        let body = |fields: &str| {
            let question = read(&format!(r#"{{"operation":"body","path":"a.ts"{fields}}}"#))?;
            let Question::Body(asked) = question else {
                panic!("{question:?}");
            };
            let names = asked.names().map(<[String]>::to_vec);
            names.map_err(|refusal| refusal.message)
        };
        let names = |names: &[&str]| Ok(names.iter().map(|name| (*name).to_owned()).collect());
        assert_eq!(body(r#","name":"pay""#), names(&["pay"]));
        assert_eq!(body(r#","name":["pay"],"line":3"#), names(&["pay"]));
        assert_eq!(
            body(r#","name":["Cart/total","pay"]"#),
            names(&["Cart/total", "pay"])
        );
        for (fields, why) in [
            (r#","name":[]"#, "say which declaration"),
            (r#","name":["pay",""]"#, "one `name` is empty"),
            (
                r#","name":["pay","total"],"line":3"#,
                "needs one name alone",
            ),
            ("", "missing field `name`"),
            (r#","name":3"#, "a text or a list of texts"),
            (r#","name":["pay",3]"#, "a text or a list of texts"),
        ] {
            let message = body(fields).unwrap_err();
            assert!(message.contains(why), "{fields}: {message}");
        }

        let symbols = |fields: &str| {
            let question = read(&format!(r#"{{"operation":"symbols"{fields}}}"#)).unwrap();
            let Question::Symbols(asked) = question else {
                panic!("{question:?}");
            };
            asked.names().map(<[String]>::len).ok()
        };
        assert_eq!(symbols(r#","name":["pay","total"]"#), Some(2));
        assert_eq!(symbols(r#","path":"a.ts","name":null"#), Some(0));
        assert_eq!(symbols(r#","path":"a.ts","name":"""#), None);
        assert_eq!(symbols(""), None);
    }

    #[test]
    fn several_places_in_one_question() {
        let places = |count: usize, column| Definitions {
            places: vec![
                PlaceOfName {
                    path: "a.ts".to_owned(),
                    line: 2,
                    column,
                };
                count
            ],
        };
        let at = Position::new(2, 3).unwrap();
        assert_eq!(places(2, 3).places(), Ok(vec![("a.ts", at), ("a.ts", at)]));
        for wrong in [places(1, 0), places(MOST_PLACES + 1, 3)] {
            let refusal = wrong.places().unwrap_err();
            assert_eq!(refusal.reason, Reason::InvalidQuestion);
        }
    }

    /// Whoever forgets the text does not mean that there was no file.
    #[test]
    fn an_earlier_text() {
        let texts = |baseline: &str| {
            let question = read(&format!(
                r#"{{"operation":"diagnostics","paths":["a.ts"],"dependents":true,"withinMs":2500,"baseline":[{baseline}]}}"#
            ))?;
            let Question::Diagnostics(asked) = question else {
                panic!("{question:?}");
            };
            assert!(asked.dependents && asked.within_ms == Some(2500));
            let texts = asked.baseline.into_iter().map(|one| one.text);
            Ok::<_, String>(texts.collect::<Vec<_>>())
        };
        let both = texts(r#"{"path":"a.ts","text":""},{"path":"b.ts","text":null}"#);
        assert_eq!(both, Ok(vec![Some(String::new()), None]));
        let forgotten = texts(r#"{"path":"a.ts"}"#).unwrap_err();
        assert!(forgotten.contains("missing field `text`"), "{forgotten}");
    }

    #[test]
    fn an_unknown_field_is_an_error() {
        for wrong in [
            r#"{"operation":"search","pattern":"a","ignorecase":true}"#,
            r#"{"operation":"status","path":"a"}"#,
            r#"{"operation":"body","path":"a.ts"}"#,
            r#"{"operation":"rename","path":"a.ts"}"#,
        ] {
            assert!(read(wrong).is_err(), "{wrong}");
        }
    }

    /// Only a path alone means the whole file. With an empty name, or a line alone, something was forgotten.
    #[test]
    fn the_uses_of_a_file() {
        let target = |fields: &str| {
            let json = format!(r#"{{"operation":"references","path":"a.py"{fields}}}"#);
            let Question::References(asked) = read(&json).unwrap() else {
                panic!("{json}");
            };
            asked.target().map(|target| target.is_none()).ok()
        };
        assert_eq!(target(""), Some(true));
        assert_eq!(target(r#","name":null,"limit":3"#), Some(true));
        assert_eq!(target(r#","name":"total""#), Some(false));
        for forgotten in [r#","name":"""#, r#","line":3"#] {
            assert_eq!(target(forgotten), None, "{forgotten}");
        }
    }

    #[test]
    fn what_a_question_is_about() {
        let place = Position::new(3, 4).unwrap();
        assert_eq!(target(None, Some(3), Some(4)), Ok(Target::Place(place)));
        assert_eq!(
            target(Some("a"), Some(3), Some(4)),
            Ok(Target::Place(place))
        );
        for (name, line, column) in [
            (None, None, None),
            (None, Some(3), None),
            (Some(""), None, None),
            (Some("a"), None, Some(4)),
            (Some("a"), Some(0), None),
            (None, Some(3), Some(0)),
        ] {
            let refusal = target(name, line, column).unwrap_err();
            assert_eq!(refusal.reason, Reason::InvalidQuestion);
        }
    }
}
