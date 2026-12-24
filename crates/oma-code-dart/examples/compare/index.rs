//! What the analyzer says about the names of the files, and what the files declare.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;
use std::sync::Arc;

use oma_code_core::{Context, Place, ProjectPath, SourceText};
use oma_code_dart::syntax::arena::Arena;
use oma_code_dart::syntax::ast::{Class, ClassKind, Flags, Kind, N, Ns};
use oma_code_dart::syntax::parser::{self, Need, Parsed};
use serde::Deserialize;

/// What the index says about a file.
#[derive(Deserialize)]
struct Row {
    file: String,
    /// How many mistakes the analyzer sees in it.
    errors: usize,
    uses: Vec<Used>,
}

/// Where, how long, which kind, and what is used: its file, its name at the top level, its name in there, a parameter.
#[derive(Deserialize)]
struct Used(
    u32,
    u32,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
);

/// A declaration as the index names it: the file, the name at the top level, that of a member (`.new` is the unnamed
/// constructor), and that of a parameter.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Id {
    pub file: String,
    pub top: String,
    pub member: String,
    pub parameter: String,
}

impl std::fmt::Display for Id {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let file = self.file.rsplit('/').next().unwrap_or_default();
        write!(f, "{file}|{}|{}|{}", self.top, self.member, self.parameter)
    }
}

/// A file of the index.
pub struct File {
    pub path: ProjectPath,
    pub text: Arc<SourceText>,
    pub has_errors: bool,
    /// What is used at each offset.
    uses: BTreeMap<u32, BTreeSet<Id>>,
}

/// What the analyzer has written.
pub fn read(context: &Context, index: &Path) -> Vec<File> {
    let content = std::fs::read_to_string(index).expect("the index");
    let mut files = Vec::new();
    for line in content.lines() {
        let row: Row = serde_json::from_str(line).expect("a line of the index");
        let Some(path) = context.root().relative(Path::new(&row.file)) else {
            continue;
        };
        let text = context.read(&path).expect("a file of the index");
        let mut uses: BTreeMap<u32, BTreeSet<Id>> = BTreeMap::new();
        for Used(start, length, kind, file, top, member, parameter) in row.uses {
            let is_implied = length == 0 && kind != "IS_REFERENCED_BY_PATTERN_FIELD";
            let (Some(file), false) = (file, is_implied) else {
                continue;
            };
            let plain = |name: Option<String>| {
                let name = name.unwrap_or_default();
                match name.strip_suffix('=') {
                    Some(setter) if !matches!(name.as_str(), "==" | "<=" | ">=" | "[]=") => {
                        setter.to_owned()
                    }
                    _ => name,
                }
            };
            let mut top = plain(top);
            if top.starts_with("extension-") {
                // The number counts over all files of a library.
                top.truncate("extension-".len());
            }
            let id = Id {
                file: one_sdk(&file),
                top,
                member: plain(member),
                parameter: parameter.unwrap_or_default(),
            };
            let at = text.from_utf16(start) as u32;
            uses.entry(at).or_default().insert(id);
        }
        files.push(File {
            path,
            text,
            has_errors: row.errors > 0,
            uses,
        });
    }
    files
}

/// Flutter brings a second copy of the SDK.
pub fn one_sdk(path: &str) -> String {
    let path = path.replace('\\', "/");
    for folder in ["/dart-sdk/lib/", "/sky_engine/lib/"] {
        if let Some((_, inside)) = path.split_once(folder) {
            return format!("sdk/{inside}");
        }
    }
    path
}

pub fn all_of<'a>(arena: &'a Arena, text: &'a str) -> Parsed<'a> {
    parser::file(arena, 0, text, Need::All)
}

/// The line of a place, for messages.
pub fn line(context: &Context, place: &Place) -> String {
    let line = context.line(&place.path, place.at);
    line.unwrap_or_default().trim().to_owned()
}

/// What the index says about a name. It records some of them at another place.
pub fn wanted_at(file: &File, name: N) -> BTreeSet<Id> {
    let at = |offset: u32| file.uses.get(&offset).cloned().unwrap_or_default();
    let is_sign = |id: &Id| {
        id.parameter.is_empty() && matches!(id.member.as_str(), "[]" | "[]=" | "unary-" | "~")
    };
    let clean =
        |ids: BTreeSet<Id>| -> BTreeSet<Id> { ids.into_iter().filter(|id| !is_sign(id)).collect() };
    let own = clean(at(name.start));
    if !own.is_empty() {
        return own;
    }
    let Some(parent) = name.parent() else {
        return own;
    };
    match parent.kind {
        // `:final x` is recorded at the colon.
        Kind::VariablePattern { .. } => {
            let mut around = name.ancestors();
            let field = around.find(|node| matches!(node.kind, Kind::FieldPattern { .. }));
            let is_first = |field: &N| {
                file.text.as_str()[field.start as usize..name.start as usize].starts_with(':')
            };
            field.filter(is_first).map_or(own, |field| at(field.start))
        }
        // The name of a constructor is recorded from the period on.
        Kind::Member { name: own, .. } | Kind::NamedType { name: own, .. } if own == name => {
            clean(at(name.start - 1))
        }
        Kind::NamedType {
            constructor: slot, ..
        }
        | Kind::ConstructorCall { name: slot, .. }
            if name.is(slot) =>
        {
            clean(at(name.start - 1))
        }
        _ => own,
    }
}

/// What is declared at each offset of a file.
pub type Declared = HashMap<u32, Vec<Id>>;

pub fn declared_in(file: &str, text: &str) -> Declared {
    let arena = Arena::default();
    let tree = all_of(&arena, text);
    let mut declared = Declared::new();
    for &node in tree.declarations {
        let mut put = |place: Option<N>, top: &str, member: &str, parameter: &str| {
            if let Some(place) = place {
                let id = Id {
                    file: file.to_owned(),
                    top: top.to_owned(),
                    member: member.to_owned(),
                    parameter: parameter.to_owned(),
                };
                declared.entry(place.start).or_default().push(id);
            }
        };
        match node.kind {
            Kind::Directive(_) => {}
            Kind::Fields(fields) => {
                for one in fields.list {
                    put(one.name_node(), one.name(), "", "");
                }
            }
            Kind::Function(function) => {
                put(function.name, function.word, "", "");
                for param in function.params {
                    put(param.name_node(), function.word, "", param.name());
                }
            }
            Kind::Class(class) => {
                let top = match class.word() {
                    "" => "extension-",
                    word => word,
                };
                put(class.name, top, "", "");
                members(&arena, text, node, class, |place, member, parameter| {
                    put(place, top, member, parameter)
                });
            }
            _ => put(node.name_node(), node.name(), "", ""),
        }
    }
    declared
}

/// Every member of a class, and every parameter of one.
fn members<'a>(
    arena: &'a Arena,
    text: &'a str,
    node: N<'a>,
    class: &'a Class<'a>,
    mut put: impl FnMut(Option<N<'a>>, &str, &str),
) {
    type Put<'p, 'a> = &'p mut dyn FnMut(Option<N<'a>>, &str, &str);
    let params = |put: Put<'_, 'a>, member: &str, params: Ns<'a>| {
        for param in params {
            put(param.name_node(), member, param.name());
            // From outside `this._x` is called `x`.
            if param.has(Flags::THIS | Flags::DECLARING)
                && let Some(name) = param.name().strip_prefix('_')
            {
                put(param.name_node(), member, name);
            }
        }
    };
    let constructor = |word: &str| format!(".{}", if word.is_empty() { "new" } else { word });
    let all = parser::members_of(arena, text, node, class).list;
    let is_constructor = |member: &N| {
        matches!(member.kind, Kind::Constructor(_)) && !member.has(Flags::PRIMARY_BODY)
    };
    // The class stands for what it has without declaring it.
    if class.primary.is_none() && !all.iter().any(is_constructor) {
        put(class.name, ".new", "");
    }
    if class.kind == ClassKind::Enum {
        put(class.name, "values", "");
    }
    if let Some(Kind::Primary(primary)) = class.primary.map(|primary| primary.kind) {
        let member = constructor(primary.word);
        put(primary.name.or(class.name), &member, "");
        params(&mut put, &member, primary.params);
        for param in primary.params {
            if class.kind == ClassKind::ExtensionType || param.has(Flags::DECLARING) {
                put(param.name_node(), param.name(), "");
            }
        }
    }
    for &member in all {
        match member.kind {
            Kind::Fields(fields) => {
                for &one in fields.list {
                    put(one.name_node(), one.name(), "");
                }
            }
            Kind::Function(function) => {
                put(function.name, function.word, "");
                params(&mut put, function.word, function.params);
            }
            Kind::Constructor(one) => {
                let member = constructor(one.word);
                put(one.name.or(one.head), &member, "");
                params(&mut put, &member, one.params);
            }
            // A constant of an enum.
            _ => put(member.name_node(), member.name(), ""),
        }
    }
}
