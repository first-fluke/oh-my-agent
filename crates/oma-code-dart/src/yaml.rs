//! What `pubspec.yaml` and `analysis_options.yaml` say, for our own use of them. Whether they are right, the analyzer
//! says itself.

use std::rc::Rc;

use granit_parser::{Event, Marker, Parser, ScalarStyle, StrInput};
use oma_code_core::Position;
use rustc_hash::FxHashMap;

/// A value, and where it begins.
#[derive(Debug, Clone)]
pub struct Node {
    pub at: Position,
    value: Value,
}

#[derive(Debug, Clone)]
enum Value {
    Nothing,
    /// Also numbers and the like.
    Text(Rc<str>),
    List(Rc<[Node]>),
    Map(Rc<[(Node, Node)]>),
}

impl Node {
    pub fn text(&self) -> Option<&str> {
        match &self.value {
            Value::Text(text) => Some(text),
            _ => None,
        }
    }

    /// The values of a list.
    pub fn list(&self) -> Option<&[Node]> {
        match &self.value {
            Value::List(list) => Some(list),
            _ => None,
        }
    }

    /// The keys and values of a map. Anything else has none.
    pub fn entries(&self) -> &[(Node, Node)] {
        match &self.value {
            Value::Map(entries) => entries,
            _ => &[],
        }
    }

    /// What stands behind a key.
    pub fn get(&self, key: &str) -> Option<&Node> {
        let entry = self.entries().iter().find(|(k, _)| k.text() == Some(key));
        entry.map(|(_, value)| value)
    }

    /// The same as a text.
    pub fn value(&self, key: &str) -> Option<&str> {
        self.get(key)?.text()
    }
}

/// When the first entry names the package, no other name can be valid. This is
/// only a hint. Before taking the package, read the whole document as usual.
pub fn first_name(text: &str) -> Option<String> {
    let mut events = Parser::new_from_str(text);
    let mut next = || Some(events.next_event()?.ok()?.0);
    if matches!(next()?, Event::StreamStart { .. })
        && matches!(next()?, Event::DocumentStart { .. })
        && matches!(next()?, Event::MappingStart { .. })
        && let Event::Scalar { value: key, .. } = next()?
        && key == "name"
        && let Event::Scalar { value, .. } = next()?
    {
        return Some(value.into_owned());
    }
    None
}

/// Nothing: this is no YAML. For Dart that is also a text with the same key twice, or with a second document.
pub fn read(text: &str) -> Option<Node> {
    let mut reader = Reader {
        events: Parser::new_from_str(text),
        named: FxHashMap::default(),
    };
    let mut document = None;
    loop {
        let (event, at) = reader.next()?;
        match event {
            Event::StreamEnd { .. } => {
                let value = Value::Nothing;
                return Some(document.unwrap_or(Node { at, value }));
            }
            Event::StreamStart { .. } | Event::DocumentStart { .. } | Event::DocumentEnd { .. } => {
            }
            _ if document.is_some() => return None,
            event => document = Some(reader.node(event, at)?),
        }
    }
}

struct Reader<'t> {
    events: Parser<'t, StrInput<'t>>,
    /// Values with a name, which other places can repeat.
    named: FxHashMap<usize, Value>,
}

impl<'t> Reader<'t> {
    fn next(&mut self) -> Option<(Event<'t>, Position)> {
        let (event, span) = self.events.next_event()?.ok()?;
        Some((event, position(&span.start)))
    }

    /// The value that begins with this event.
    fn node(&mut self, event: Event<'t>, at: Position) -> Option<Node> {
        let (name, value) = match event {
            Event::Scalar {
                value,
                style,
                anchor_id,
                ..
            } => {
                let is_nothing = matches!(style, ScalarStyle::Plain { .. })
                    && matches!(&*value, "" | "~" | "null" | "Null" | "NULL");
                let value = if is_nothing {
                    Value::Nothing
                } else {
                    Value::Text(value.into())
                };
                (anchor_id, value)
            }
            Event::SequenceStart { anchor_id, .. } => {
                let mut list = Vec::new();
                loop {
                    match self.next()? {
                        (Event::SequenceEnd { .. }, _) => break,
                        (event, at) => list.push(self.node(event, at)?),
                    }
                }
                (anchor_id, Value::List(list.into()))
            }
            Event::MappingStart { anchor_id, .. } => {
                let mut entries: Vec<(Node, Node)> = Vec::new();
                loop {
                    let (event, at) = self.next()?;
                    if matches!(event, Event::MappingEnd { .. }) {
                        break;
                    }
                    let key = self.node(event, at)?;
                    let is_same = |other: &str| key.text() == Some(other);
                    let mut others = entries.iter().filter_map(|(other, _)| other.text());
                    if others.any(is_same) {
                        return None;
                    }
                    let (event, at) = self.next()?;
                    entries.push((key, self.node(event, at)?));
                }
                (anchor_id, Value::Map(entries.into()))
            }
            Event::Alias { anchor_id, .. } => (0, self.named.get(&anchor_id)?.clone()),
            _ => return None,
        };
        // A value without a name has the number 0.
        if name != 0 {
            self.named.insert(name, value.clone());
        }
        Some(Node { at, value })
    }
}

/// Lines count from 1 there, and columns from 0.
fn position(at: &Marker) -> Position {
    let line = at.line().saturating_sub(1);
    Position::from_zero(line as u32, at.col() as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(line: u32, column: u32) -> Position {
        Position::new(line, column).expect("a place")
    }

    /// The texts in a list. Another value in it is empty.
    fn texts(node: Option<&Node>) -> Vec<&str> {
        let list = node.and_then(Node::list).expect("a list").iter();
        list.map(|one| one.text().unwrap_or_default()).collect()
    }

    #[test]
    fn values() {
        let text = "# comment\nname: 'a'  # b\ndescription: >-\n  two\n  lines: 1\nempty:\n\
                    list: [a, \"b\\n\", 3]\ndeep:\n  é: {x: y, z: ~}\n  same: &s\n  - 1\n  -\n\
                    again: *s\n";
        let node = read(text).unwrap();
        assert_eq!(node.value("name"), Some("a"));
        assert_eq!(node.value("description"), Some("two lines: 1"));
        assert_eq!(node.value("empty"), None);
        assert!(node.get("empty").is_some());
        assert!(node.get("gone").is_none());
        let list = node.get("list");
        assert_eq!(texts(list), ["a", "b\n", "3"]);
        assert_eq!(list.unwrap().at, at(7, 7));
        let deep = node.get("deep").unwrap().get("é").unwrap();
        assert_eq!((deep.value("x"), deep.value("z")), (Some("y"), None));
        assert_eq!(deep.at, at(9, 6));
        assert_eq!(texts(node.get("again")), ["1", ""]);
        assert!(read("").unwrap().entries().is_empty());
        assert_eq!(read("--- text").unwrap().text(), Some("text"));
    }

    /// Dart takes all of these, also where YAML wants more spaces.
    #[test]
    fn what_people_write() {
        for text in [
            "a:\n  b: [\n    x/**,\n    y,\n  ]\n  c: d\n",
            "a:\r\n  b: [\r\n  x/**, # why\r\n  'y'\r\n]\r\n  c: d\r\n",
            "a:\n  b:\n  - x/**\n  - \"y\"\t# why\n  c: d\n",
            "a: {c: d, b: [x/**,\ny]}",
            "\u{feff}---\na:\n  c: |-\n    d\n  b:\n    -\tx/**\n   # odd\n    - y\n...\n",
        ] {
            let node = read(text).unwrap_or_else(|| panic!("{text}"));
            let a = node.get("a").unwrap();
            assert_eq!(texts(a.get("b")), ["x/**", "y"], "{text}");
            assert_eq!(a.value("c"), Some("d"), "{text}");
        }
    }

    #[test]
    fn texts_that_are_no_yaml() {
        for text in [
            "a: 1\nb:\n  c: 1\n  c: 2\n",
            "a: 1\n'a': 2\n",
            "a: 1\n---\nb: 1\n",
            "a: [1\nb: 2]x\n",
            "a: \"b\n",
            "a: **/b\n",
            "a:\n\tb: 1\n",
        ] {
            assert!(read(text).is_none(), "{text}");
        }
    }
}
