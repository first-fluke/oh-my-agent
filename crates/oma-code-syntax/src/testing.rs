//! Short ways to say in a test what a text declares.

use oma_code_core::{ProjectPath, SourceText, Symbol, with_room};

use crate::outline::Outline;

/// On a thread with as much stack as those of a question.
pub(crate) fn outline(path: &str, text: &str) -> Outline {
    let read = || Outline::read(&ProjectPath::new(path).unwrap(), &SourceText::new(text));
    with_room(read).unwrap()
}

/// `Method Cart/total Static`: kind, name and flags.
pub(crate) fn describe(symbol: &Symbol) -> String {
    let mut words = vec![format!("{:?}", symbol.kind), symbol.name.clone()];
    words.extend(symbol.flags.iter().map(|flag| format!("{flag:?}")));
    words.join(" ")
}

/// Holds a text against its own comments. Behind `//:`, in Python `#:`, stands everything whose name is
/// declared in this line; a line without such a comment declares nothing.
pub(crate) fn check(path: &str, text: &str) {
    let outline = outline(path, text);
    let python = path.ends_with(".py") || path.ends_with(".pyi");
    let mark = if python { "#:" } else { "//:" };
    let mut wrong = Vec::new();
    for (line, code) in (1..).zip(text.lines()) {
        let said = code.split_once(mark).map_or("", |(_, said)| said.trim());
        let there = outline.all().iter().filter(|it| it.place.at.line() == line);
        let found = there.map(describe).collect::<Vec<_>>().join("; ");
        if found != said {
            wrong.push(format!("{line}: {code}\n    found: {found}"));
        }
    }
    assert!(wrong.is_empty(), "{path}\n{}", wrong.join("\n"));
    assert_eq!(outline.open(), [], "{path}");
}
