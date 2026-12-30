//! What the engine and TypeScript's own language server say about the same place, and why both can be right
//! when they say different things.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::time::Duration;

use oma_code_core::testing::Project as Folder;
use oma_code_core::{
    Context, Declaration, Engine, Limits, Location, Open, Place, Position, Root, Why, name_at,
};

use super::super::UNSEEN;
use crate::editor::Editor;
use crate::property::UNSAID;
use crate::{TypeScript, parts};

/// Words of the language. From most of them the language server goes to what comes next.
const WORDS: &str = " abstract accessor any as async asserts await boolean break case catch class const continue \
    debugger declare default delete do else enum export extends false finally for from function get global if \
    implements import in infer instanceof interface is keyof let module namespace never new null number \
    object of out override private protected public readonly require return satisfies set static string \
    switch symbol throw true try type typeof undefined unique unknown using var void while with yield ";

/// Lines for which only the engine has an answer, or a better one, without a mark on the key.
const BETTER: [&str; 25] = [
    // The server knows only one of two signatures (`tax` has no mark, or the key is open).
    "export const both: Both = { [name]: { total: 1, tax: 1 } };",
    "export const byId: Both = { [id]: { total: 1, tax: 1 } };",
    "export const sides: Both = { [name]: isFull ? { total: 1, tax: 1 } : ({ total: 2, tax: 2 }) };",
    "export const three: Three = { [name]: same({ total: 1, tax: 1 }) };",
    "export const shown: Shown = { [id]: shows({ total: 1 }) };",
    "export const makers: Makers = { [name]: () => ({ total: 1, tax: 1 }) };",
    "export const methods: Makers = { [name]() { return { total: 1, tax: 1 }; } };",
    "export const yields: Yields = { *[name]() { yield { total: 1, tax: 1 }; } };",
    "export const already: Both = { [name]: (() => ({ total: 1, tax: 1 }))() };",
    "export const later: Later = { [name]: (async () => ({ total: 1, tax: 1 }))() };",
    "export const apart: Apart = { [name]: same({ total: 1 }) };",
    "export const unasked: Unasked = { [name]: same({ total: 1 }) };",
    // Of a type that says two things about a name the server knows only one.
    "export const named: Named = { cart: { total: 1, tax: 1 } };",
    "export const deeper: { by: { cart?: Cart; }; } & { [name: string]: { [name: string]: Paid; }; } = { by: { cart: { total: 1, tax: 1 } } };",
    "export const held: Makers = { 1: hold({ total: 1, tax: 1 }) };",
    "export const waited: Later = { 1: wait({ total: 1, tax: 1 }) };",
    "export const mixed: { (): Order | Paid; (name: string): Cart | Paid; } = hold({ total: 1 });",
    "export const lesser: { [name: string]: { of: Cart; }; } & { [id: number]: { of: Order; } | { of: object; }; } = { [name]: { of: { total: 1 } } };",
    "export const nobody: ({ cart?: Cart; } & { [name: string]: Order; }) | { cart: Paid; } = { [KEY]: same({ total: 1, tax: 1 }) };",
    // A name in a type.
    r#"export const byIndex = (table: Table) => table["second"].cell;"#,
    // The property that goes into the variable.
    "({ box } = shelf);",
    "({ shape } = { shape: left });",
    // A config that extends another one by the name of a package.
    r#"import { washer } from "~based/a";"#,
    // Of one that is built the server knows only what the build has made.
    r#"import { label } from "@acme/built";"#,
    "export const i = label.text;",
];

pub const NO_LIMITS: Limits = Limits {
    memory_mb: 8000,
    time: Duration::from_secs(3600),
};

pub struct Case {
    pub place: Place,
    /// The name there, and the line around it.
    pub word: String,
    line: String,
    pub mine: BTreeSet<Declaration>,
    pub open: Option<Open>,
    pub theirs: BTreeSet<Declaration>,
    /// The server knows the name as one of a type, but not where it is declared.
    is_offered: bool,
}

pub fn is_word_of_language(word: &str) -> bool {
    WORDS.contains(&format!(" {word} "))
}

type Said = (BTreeSet<Declaration>, Option<Open>);

/// What the engine says about these places.
pub fn answers(context: &Context, places: &[Place]) -> Vec<Said> {
    let (all, open) = parts(TypeScript.definition(context, places).unwrap());
    let open = open
        .into_iter()
        .map(|one| ((one.path.clone(), one.at), one));
    let open: BTreeMap<_, _> = open.collect();
    let answers = all.into_iter().zip(places).map(|(found, place)| {
        let open = open.get(&(place.path.clone(), Some(place.at)));
        (found.into_iter().collect(), open.cloned())
    });
    answers.collect()
}

/// Asks the engine and the language server, both at once. When the engine gets each place `alone`, no other one
/// has loaded what it needs.
pub fn cases(folder: &Folder, root: &Root, places: Vec<Place>, alone: bool) -> Vec<Case> {
    let [mine, theirs] = [(); 2].map(|()| folder.context_in(root.clone()));
    mine.set_limits(NO_LIMITS);
    theirs.set_limits(NO_LIMITS);
    let (answers, truth) = std::thread::scope(|scope| {
        let truth = scope.spawn(|| open(&theirs, &places).definition(&places));
        let questions = places.chunks(if alone { 1 } else { places.len().max(1) });
        let answers = questions.flat_map(|places| answers(&mine, places));
        (answers.collect::<Vec<_>>(), truth.join().unwrap())
    });
    let all = places.into_iter().zip(answers).zip(truth);
    let cases = all.map(|((place, (found, open)), theirs)| {
        let text = mine.read(&place.path).unwrap();
        let name = name_at(&text, place.at).unwrap();
        Case {
            word: text.as_str()[name].to_owned(),
            line: text.line(place.at.line()).unwrap().trim_end().to_owned(),
            is_offered: false,
            place,
            mine: found,
            open,
            theirs,
        }
    });
    let mut cases: Vec<_> = cases.collect();
    let unknown = cases.iter_mut().filter(|case| case.is_unknown());
    let mut unknown: Vec<_> = unknown.collect();
    if !unknown.is_empty() {
        // The server may not live longer than it has to: the engine waits until there is memory for it.
        let places: Vec<_> = unknown.iter().map(|case| case.place.clone()).collect();
        let mut editor = open(&theirs, &places);
        for case in &mut unknown {
            case.is_offered = editor.offers(&case.place, &case.word);
        }
    }
    mine.finish();
    theirs.finish();
    cases
}

/// Starts the language server and shows it the files of these places.
fn open<'c>(context: &'c Context, places: &[Place]) -> Editor<'c> {
    let mut editor = Editor::start(context);
    let files: BTreeSet<_> = places.iter().map(|place| &place.path).collect();
    files.into_iter().for_each(|file| editor.open(file));
    editor
}

/// A declaration with the line around it.
struct There<'c> {
    place: &'c Declaration,
    before: String,
    behind: String,
    /// It stands in `declare global { … }`.
    is_global: bool,
}

impl<'c> There<'c> {
    fn read(context: &Context, place: &'c Declaration) -> Self {
        let text = match &place.path {
            Location::Project(path) => context.read(path).unwrap(),
            Location::Outside(path) => context.read_outside(path).unwrap(),
        };
        let at = text.offset(place.at).unwrap();
        let line = text.line_range(place.at.line()).unwrap();
        let block = text.as_str()[..line.start].rsplit_once("declare global");
        Self {
            place,
            before: text.as_str()[line.start..at].to_owned(),
            behind: text.as_str()[at..line.end].to_owned(),
            is_global: block.is_some_and(|(_, block)| !block.contains("\n}")),
        }
    }

    fn line(&self) -> (&Location, u32) {
        (&self.place.path, self.place.at.line())
    }

    fn path(&self) -> String {
        match &self.place.path {
            Location::Project(path) => path.to_string(),
            Location::Outside(path) => path.to_string_lossy().into_owned(),
        }
    }

    /// The server also has what other files add to a module or to a type that holds for everyone, and two versions
    /// of a package can declare the same.
    fn is_added(&self) -> bool {
        let line = format!("{}{}", self.before, self.behind);
        let mut adds = ["declare module", "declare global"].iter();
        self.is_global
            || self.path().contains("node_modules")
            || self.path().ends_with(".d.ts")
            || adds.any(|words| line.contains(words))
    }

    /// A mapped type can make a name from `"full"`, from `string` or from its own `K in Kind`.
    fn is_made(&self, word: &str) -> bool {
        let text = self.behind.strip_prefix(['"', '\'', '`']);
        let rest = text.and_then(|text| text.strip_prefix(word));
        rest.is_some_and(|rest| rest.starts_with(['"', '\'', '`']))
            || self.behind.starts_with("string")
            || self.behind.split(' ').nth(1) == Some("in")
    }

    /// The server has only the form of a function that is called here. It goes to the first statement of a module,
    /// and to the beginning of a line like `export default 1`.
    fn is_form(&self, word: &str) -> bool {
        let rest = self.behind.strip_prefix(word);
        rest.is_some_and(|rest| rest.starts_with(['(', '<']))
            || self.place.at == Position::START
            || self.behind.starts_with("default")
            || self.behind.starts_with("exports")
    }
}

/// The folder of the package that a file of the repository belongs to.
fn package<'p>(context: &Context, path: &'p Location) -> Option<&'p str> {
    let Location::Project(path) = path else {
        return None;
    };
    let above = |path: &&'p str| Some(path.rsplit_once('/')?.0);
    let mut folders = std::iter::successors(Some(path.as_str()), above).skip(1);
    let root = context.root().path();
    folders.find(|folder| root.join(folder).join("package.json").is_file())
}

impl Case {
    /// Does the engine name all that the server names, and beyond that only what is `marked` in this line? For some keys the
    /// server names the key itself.
    pub fn is_marked(&self, marked: &BTreeSet<Declaration>) -> bool {
        let Self { mine, theirs, .. } = self;
        let mut named = mine.iter();
        let mut said = theirs.iter();
        self.open.is_none()
            && !mine.is_empty()
            && named.all(|one| theirs.contains(one) || marked.contains(one))
            && said.all(|one| mine.contains(one) || self.is_itself(one))
    }

    /// Has the engine the same answer, or a reason for another one?
    pub fn is_right(&self, context: &Context) -> bool {
        let Self { mine, theirs, .. } = self;
        let is_number = self.word.parse::<u32>().is_ok();
        if let Some(open) = &self.open {
            // The server has an answer for some comments: what comes behind them.
            let is_none = is_number || is_word_of_language(&self.word) || self.is_comment();
            return theirs.is_subset(mine)
                || open.why == Why::NoName && is_none
                || open.message == UNSAID
                || open.message.starts_with(UNSEEN);
        }
        // The answer may not be silent about a place.
        if mine.is_empty() {
            return false;
        }
        let code = self.line.split(" //").next().unwrap_or_default();
        if mine == theirs || BETTER.contains(&code.trim()) {
            return true;
        }
        let read = |found: &BTreeSet<Declaration>, other: &BTreeSet<Declaration>| {
            let found = found.difference(other).cloned();
            found.collect::<Vec<_>>()
        };
        let (more, less) = (read(mine, theirs), read(theirs, mine));
        let more: Vec<_> = more.iter().map(|one| There::read(context, one)).collect();
        let less: Vec<_> = less.iter().map(|one| There::read(context, one)).collect();
        let here = Location::Project(self.place.path.clone());
        // For a name that a mapped type makes the server has nothing, or only the key that it was asked about. It
        // does not lead to the property behind `Record<keyof Cart, …>`.
        let is_made = |one: &There| {
            one.is_made(&self.word) || self.is_offered && one.behind.starts_with(&self.word)
        };
        if self.is_unknown() && more.iter().all(is_made) {
            return true;
        }
        if theirs.is_empty() {
            // The name is its own declaration, or some type takes this number in brackets.
            let itself = |one: &There| one.line() == (&here, self.place.at.line());
            // The server knows only packages that are installed, and those of the repository only when they are linked.
            let home = package(context, &here);
            let is_own_package = |one: &There| package(context, &one.place.path) != home;
            return is_number || more.iter().all(|one| itself(one) || is_own_package(one));
        }
        let is_on_the_way = |one: &There| {
            // For `{ total }` the server stops at the import, or where another module hands the name on.
            let line = one.before.trim_start();
            let is_import = one.place.path == here && line.starts_with("import ");
            is_import
                || ["export {", "exports."]
                    .iter()
                    .any(|way| line.starts_with(way))
        };
        let is_source = |one: &There| {
            // The server goes on to the source of a package when that is there.
            one.path().contains("node_modules") && !one.path().contains(".d.")
        };
        if less.len() == theirs.len()
            && (less.iter().all(is_on_the_way) || less.iter().all(is_source))
        {
            return true;
        }
        // Where a type is made from the object, the server names its keys, too: this one, or one beside it.
        let is_key = |one: &There| {
            let rest = one.behind.strip_prefix(&self.word);
            one.place.path == here && rest.is_some_and(|rest| rest.starts_with([',', ':', ' ']))
        };
        let is_same = |one: &There| one.behind.starts_with(&self.word);
        if !less.is_empty() && less.iter().all(is_key) && more.iter().all(is_same) {
            return true;
        }
        // `register({ total: 1, run() { this.total } })` with `register<T extends Cart>(cart: T & { note?: string })`: while
        // the compiler makes `T` from the object, `this` has the type that the function takes, and afterwards that of the
        // object. The server keeps what it has found first, so what it says here depends on what it was asked before.
        let is_own = |one: &There| one.place.path == here && is_same(one);
        let is_behind_this = self.around().0.ends_with("this.") && !more.is_empty();
        if is_behind_this
            && !less.is_empty()
            && more.iter().chain(&less).all(is_same)
            && (more.iter().all(is_own) || less.iter().all(is_own))
        {
            return true;
        }
        // `this` can be a parameter. Whether the server knows that depends on what it did before.
        let is_this = self.word == "this";
        let is_near = |one: &There| less.iter().any(|other| other.line() == one.line());
        let is_known =
            |one: &There| one.is_form(&self.word) || is_this || self.is_called() && is_near(one);
        let is_added = mine.iter().any(|one| There::read(context, one).is_added());
        more.iter().all(|one| one.is_added() || is_known(one))
            && less.iter().all(|one| {
                one.is_added() || is_added || self.is_called() || more.iter().any(is_known)
            })
    }

    /// Has only the engine an answer? For some keys the server names the key itself.
    fn is_unknown(&self) -> bool {
        let mut theirs = self.theirs.iter();
        self.mine != self.theirs && theirs.all(|one| self.is_itself(one))
    }

    /// Is this the place that was asked about?
    fn is_itself(&self, one: &Declaration) -> bool {
        one.at == self.place.at && one.path == Location::Project(self.place.path.clone())
    }

    /// The line in front of the word, and behind it.
    fn around(&self) -> (String, String) {
        let at = self.place.at.column() as usize - 1;
        let behind = self.line.chars().skip(at + self.word.chars().count());
        (self.line.chars().take(at).collect(), behind.collect())
    }

    pub fn is_comment(&self) -> bool {
        self.around().0.contains("//")
    }

    /// For something that is called the server has also the constructor, or the type of the function.
    fn is_called(&self) -> bool {
        let (before, behind) = self.around();
        let begins = ["new ", "<", "@", "instanceof "];
        self.word == "super"
            || behind.starts_with(['(', '<', '`'])
            || begins.iter().any(|word| before.ends_with(word))
            // `<Menu.Item />`
            || before.rsplit(' ').next().is_some_and(|word| word.starts_with('<'))
    }
}

impl fmt::Display for Case {
    fn fmt(&self, out: &mut fmt::Formatter) -> fmt::Result {
        let all = |found: &BTreeSet<Declaration>| {
            let found = found.iter().map(|one| match &one.path {
                Location::Project(path) => format!("{path}:{}", one.at),
                Location::Outside(path) => format!("{}:{}", path.display(), one.at),
            });
            found.collect::<Vec<_>>().join(" ")
        };
        let Self { place, word, .. } = self;
        writeln!(out, "{word} at {place} {}", self.line.trim())?;
        writeln!(out, "    engine: {}", all(&self.mine))?;
        writeln!(out, "    server: {}", all(&self.theirs))?;
        let open = self.open.as_ref().map_or("", |open| &open.message);
        writeln!(out, "    open:   {open}")
    }
}
