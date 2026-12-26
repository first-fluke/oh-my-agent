//! A question about uses at a place: first what the name means there, and then where all of that is used. The judge is
//! TypeScript's own language server, which gets the same place.

use std::collections::BTreeSet;
use std::fmt::Write;

use oma_code_core::{
    Context, Declaration, Engine, Flag, Location, Place, Position, Symbol, SymbolKind,
};

use super::{is_code, words};
use crate::editor::Editor;
use crate::testing::sources;
use crate::traps::write;
use crate::{TypeScript, parts};

/// Those in the repository.
fn inside(all: impl IntoIterator<Item = Declaration>) -> BTreeSet<Place> {
    let places = all.into_iter().filter_map(|one| match one.path {
        Location::Project(path) => Some(Place { path, at: one.at }),
        Location::Outside(_) => None,
    });
    places.collect()
}

/// Where the engine says that a name is declared, and where all of that is used. Nothing for a name that only the library
/// declares: nobody asks for the uses of that.
fn answer(context: &Context, place: &Place) -> Option<[BTreeSet<Place>; 2]> {
    let meant = TypeScript.meanings(context, std::slice::from_ref(place));
    let (mut meant, _) = parts(meant.unwrap());
    let meant = meant.remove(0);
    let is_known = !meant.is_empty();
    let declared = inside(meant);
    if is_known && declared.is_empty() {
        return None;
    }
    // The path of an import leads to a file, and that is no name with uses.
    let names = declared.iter().filter(|one| one.at != Position::START);
    let symbols = names.map(|place| Symbol {
        name: String::new(),
        own_name: String::new(),
        kind: SymbolKind::Variable,
        start_line: place.at.line(),
        end_line: place.at.line(),
        place: place.clone(),
        flags: [Flag::Exported].into(),
    });
    let symbols: Vec<_> = symbols.collect();
    let (uses, _) = parts(TypeScript.references_of_all(context, &symbols).unwrap());
    let uses = uses.into_iter().map(|one| one.place).collect();
    Some([declared, uses])
}

/// Asks for every name in the files of a repository, and says where the answers differ. The server names the declarations
/// among the uses and does not tell them apart.
fn differences(text: &str) -> String {
    let (folder, _) = write(text);
    let context = folder.context();
    let files = sources(&context);
    let places = files.iter().flat_map(|file| words(&context, file));
    // For the server equal texts are uses of each other.
    let is_text = |place: &Place| {
        let line = context.line(&place.path, place.at).unwrap();
        let front = line.chars().take(place.at.column() as usize - 1);
        front.filter(|sign| *sign == '"').count() % 2 == 1
    };
    let places = places.filter(|place| is_code(&context, place) && !is_text(place));
    let places: Vec<_> = places.collect();
    let mut editor = Editor::start(&context);
    files.iter().for_each(|file| editor.open(file));
    let theirs = editor.references(&places);
    // The engine waits until there is memory for it.
    drop(editor);

    let mut differences = String::new();
    for (place, theirs) in places.iter().zip(theirs) {
        let own = folder.context();
        let found = answer(&own, place);
        own.finish();
        let Some([declared, uses]) = found else {
            continue;
        };
        let theirs = inside(theirs);
        let lost = theirs.difference(&uses);
        for one in lost.filter(|one| !declared.contains(one)) {
            writeln!(differences, "{place}: only the server has {one}").unwrap();
        }
        for one in uses.difference(&theirs) {
            writeln!(differences, "{place}: only the engine has {one}").unwrap();
        }
    }
    context.finish();
    differences
}

/// `{ title }` in a pattern takes a property and makes a variable. In an object it reads a variable and makes a property,
/// or sets the one that is expected there.
#[test]
fn a_name_that_means_two_things() {
    let known = [
        // From a module in TypeScript the server does not find what `require` takes.
        "loads.ts:5:14: only the engine has script.js:1:9",
        "loads.ts:5:14: only the engine has script.js:2:1",
        // The declaration in the other part of the union.
        "objects.ts:20:28: only the server has objects.ts:20:47",
        "objects.ts:20:47: only the server has objects.ts:20:28",
        // `export const { path } = page()`: the imports name the variable and not the property.
        "props.ts:2:40: only the server has objects.ts:2:10",
        "props.ts:2:40: only the server has objects.ts:17:27",
        // An object that `satisfies` a type fills its properties.
        "props.ts:3:25: only the engine has objects.ts:15:14",
        "props.ts:5:51: only the server has objects.ts:2:10",
        "props.ts:5:51: only the server has objects.ts:17:27",
    ];
    let found = differences(include_str!("../../../traps/both.txt"));
    assert_eq!(found.lines().collect::<Vec<_>>(), known, "{found}");
}
