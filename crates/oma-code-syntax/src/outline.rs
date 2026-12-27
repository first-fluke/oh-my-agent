//! The declarations of one file, and the questions to them.

use std::borrow::Borrow;
use std::collections::BTreeSet;
use std::iter;
use std::sync::{Arc, Mutex, PoisonError, Weak};

use oma_code_core::{
    Answer, Body, Context, Flag, Found, Language, Open, Position, ProjectPath, Reason, Refusal,
    SourceText, Span, Symbol, SymbolKind, Why, Word,
};

use crate::collect::{Collected, Collector};
use crate::stack::with_stack;
use crate::{dart, python, typescript};

/// What was read already, with the texts it was read from. Several steps of a question need the same outline, and
/// for most of them it costs more than all else that they do.
static READ: Mutex<Vec<(Weak<SourceText>, Arc<Outline>)>> = Mutex::new(Vec::new());

/// The declarations of one file.
#[derive(Debug, Clone)]
pub struct Outline {
    path: ProjectPath,
    /// All of them in the order of the text, also those inside of functions.
    symbols: Vec<Symbol>,
    /// What was not understood.
    gaps: Vec<Unread>,
    /// Has every bracket its partner? Nobody asks when all was understood.
    is_balanced: bool,
}

/// A place that was not understood.
#[derive(Debug, Clone)]
struct Unread {
    span: Span,
    /// The line in which the statement around it begins, and the one in which that ends.
    begin: u32,
    end: u32,
}

impl Outline {
    /// Reads a file, once for a question.
    ///
    /// # Errors
    /// The file cannot be read, or no parser is there for files of this kind.
    pub fn of(context: &Context, path: &ProjectPath) -> Result<Arc<Self>, Refusal> {
        let text = context.read(path)?;
        let known = || READ.lock().unwrap_or_else(PoisonError::into_inner);
        // Nobody else gets this text: another question reads the file itself.
        let same = Arc::downgrade(&text);
        if let Some((_, outline)) = known().iter().find(|(text, _)| text.ptr_eq(&same)) {
            return Ok(outline.clone());
        }
        let outline = Arc::new(Self::read(path, &text)?);
        let mut known = known();
        known.retain(|(text, _)| text.strong_count() > 0);
        known.push((same, outline.clone()));
        Ok(outline)
    }

    /// Reads a text that is not that of a file, but a part of it for example. The path only says how to read it.
    ///
    /// # Errors
    /// No parser is there for files of this kind.
    pub fn read(path: &ProjectPath, text: &SourceText) -> Result<Self, Refusal> {
        let language = Language::of(path).ok_or_else(|| {
            let message = format!("no parser here knows what {path} declares");
            Refusal::new(Reason::Unsupported, message)
        })?;
        let mut out = Collector::new(path, text);
        match language {
            Language::TypeScript => with_stack(&mut out, typescript::read),
            Language::Python => with_stack(&mut out, python::read),
            Language::Dart => dart::read(&mut out),
        }
        let Collected {
            symbols,
            gaps,
            is_balanced,
        } = out.finish();
        // One for each line is enough.
        let mut lines: Vec<Unread> = Vec::new();
        for gap in gaps {
            let span = text.span(gap.range.start, gap.range.end);
            let (begin, end) = (text.position(gap.begin), text.position(gap.end));
            let (begin, end) = (begin.line(), end.line());
            match lines.last_mut() {
                Some(last) if span.from.line() <= last.span.to.line() => {
                    last.span.to = last.span.to.max(span.to);
                    last.begin = last.begin.min(begin);
                    last.end = last.end.max(end);
                }
                _ => lines.push(Unread { span, begin, end }),
            }
        }
        Ok(Self {
            path: path.clone(),
            symbols,
            is_balanced,
            gaps: lines,
        })
    }

    /// Everything the file declares, also inside of functions.
    pub fn all(&self) -> &[Symbol] {
        &self.symbols
    }

    /// Everything the file declares, without what lies inside of functions.
    pub fn symbols(&self) -> Found<Vec<Symbol>> {
        let symbols = self.symbols.iter().filter(|symbol| !is_local(symbol));
        Found::new(symbols.cloned().collect(), self.open())
    }

    /// Every declaration with one of these names, `total` or `Cart/total`, also inside of functions.
    pub(crate) fn named(&self, names: &[impl AsRef<str>]) -> Found<Vec<Symbol>> {
        let is_named = |symbol: &&Symbol| names.iter().any(|name| symbol.is_called(name.as_ref()));
        let found = self.symbols.iter().filter(is_named);
        Found::new(found.cloned().collect(), self.open())
    }

    /// Those of them that a name means at first, for a question that needs only the places of their names.
    ///
    /// Then a place that was not understood is open only when it can hide something about them. Another declaration writes
    /// its name, and as long as every bracket has its partner, what stands in front of the statement with such a place was
    /// understood as what it is. So the name has to stand in that statement or behind it, and not as that of one of these.
    /// For `Cart/total` the place can also hide the end of `Cart`, when it lies between the two. And behind the place that of
    /// a function can be lost: then what lies in it looks as if it came before those that lie in others.
    pub(crate) fn placed(&self, text: &SourceText, name: &str) -> Found<Vec<Symbol>> {
        let mut found: Vec<_> = self.with_name(name).cloned().collect();
        let count = found.len();
        prefer_others_to_locals(&[name], &mut found);
        let own = name.rsplit('/').next().unwrap_or(name);
        // `operator ==` can be written with more blanks in it.
        let is_plain = own
            .chars()
            .all(|sign| sign.is_alphanumeric() || "_$#".contains(sign));
        let is_understood = is_plain && self.is_balanced && !found.is_empty();
        let language = Language::of(&self.path).filter(|_| is_understood);
        let Some(language) = language.filter(|_| !self.gaps.is_empty()) else {
            return Found::new(found, self.open());
        };
        let word = Word::new(own, language);
        let places = word.places(text.as_str()).map(|at| text.position(at));
        let is_found = |at: &Position| found.iter().any(|symbol| symbol.place.at == *at);
        let last = places.filter(|at| !is_found(at)).last();
        let ways = found.iter().map(|symbol| self.way_to(symbol, name));
        let ways: Vec<_> = ways.collect();
        let hides = |gap: &&Unread| {
            let is_behind = |at: Position| gap.begin <= at.line();
            let mut ways = ways.iter();
            last.is_some_and(is_behind)
                || ways.any(|(from, to)| gap.span.from <= *to && gap.span.to >= *from)
                || found.len() < count && found.iter().all(|symbol| is_behind(symbol.place.at))
        };
        let gaps = self.gaps.iter().filter(hides);
        let open = gaps.map(|gap| self.unread(gap)).collect();
        Found::new(found, open)
    }

    /// Where the name of the first declaration in `Cart/total` stands, and where that of the last one, which is `symbol`.
    fn way_to(&self, symbol: &Symbol, name: &str) -> (Position, Position) {
        let at = symbol.place.at;
        let names = iter::successors(Some(&*symbol.name), |name| Some(name.rsplit_once('/')?.0));
        let first = names.take(name.split('/').count()).last();
        let mut before = self.symbols.iter().rev();
        let first = before.find(|one| one.place.at <= at && Some(&*one.name) == first);
        (first.map_or(Position::START, |first| first.place.at), at)
    }

    fn with_name(&self, name: &str) -> impl Iterator<Item = &Symbol> {
        self.symbols
            .iter()
            .filter(move |symbol| symbol.is_called(name))
    }

    /// The one declaration that a question means. `line` decides between several: it is any line from
    /// the first decorator to the name. The forms of an overload are one declaration, and so are a
    /// getter and its setter and what TypeScript merges; the first of them stands for all.
    ///
    /// # Errors
    /// The file declares no such name, or several that are not the same.
    pub fn one(&self, name: &str, line: Option<u32>) -> Result<&Symbol, Refusal> {
        let found = self.choose(name, line)?;
        let (first, others) = (found[0], &found[1..]);
        if others.iter().all(|other| is_same(first, other)) {
            return Ok(first);
        }
        let names: BTreeSet<&str> = found.iter().map(|symbol| &*symbol.name).collect();
        let shown = found.iter().map(|symbol| {
            if names.len() == found.len() {
                return symbol.name.clone();
            }
            format!("{} in line {}", symbol.name, symbol.place.at.line())
        });
        let message = format!(
            "{} declares `{name}` {} times: {}",
            self.path,
            found.len(),
            shown.collect::<Vec<_>>().join(", ")
        );
        let places = found.iter().map(|symbol| symbol.place.clone()).collect();
        Err(Refusal::new(Reason::AmbiguousSymbol, message).with_places(places))
    }

    /// The declaration whose name stands at a place.
    pub fn at(&self, place: Position) -> Option<&Symbol> {
        self.symbols.iter().find(|symbol| {
            let begin = symbol.place.at;
            let end = begin.column() as usize + symbol.own_name.chars().count();
            begin.line() == place.line()
                && (begin.column() as usize..=end).contains(&(place.column() as usize))
        })
    }

    /// The declarations that a question means, with whole lines of the text. See [`one`](Self::one). A name that is not
    /// declared is open as long as another one is.
    pub(crate) fn bodies(
        &self,
        text: &SourceText,
        names: &[impl AsRef<str>],
        line: Option<u32>,
    ) -> Answer<Vec<Body>> {
        let (mut found, mut unknown) = (Vec::new(), Vec::new());
        for name in names.iter().map(AsRef::as_ref) {
            match self.choose(name, line) {
                Ok(named) => {
                    for symbol in named {
                        // `total` and `Cart/total` can be the same one.
                        if !found.contains(&symbol) {
                            found.push(symbol);
                        }
                    }
                }
                Err(_) => unknown.push(name),
            }
        }
        if found.is_empty() {
            return Err(self.declares_no(&unknown));
        }
        // The lines of a declaration can be wrong when something in it was not understood, or directly in front of it, where its
        // decorators stand. What stands elsewhere does not change them, unless a bracket is missing: then the parser can notice
        // that anywhere behind it.
        let gaps = self.gaps.iter().filter(|gap| {
            let (begin, last) = (gap.begin, gap.end);
            let reaches = |symbol: &&Symbol| {
                symbol.start_line <= last + 1 && (begin <= symbol.end_line || !self.is_balanced)
            };
            // Another declaration can stand where the question looks for it.
            let is_asked = line.is_some_and(|line| (begin..=last).contains(&line));
            is_asked || found.iter().any(reaches)
        });
        let mut open: Vec<_> = gaps.map(|gap| self.unread(gap)).collect();
        if !unknown.is_empty() {
            let message = self.declares_no(&unknown).message;
            open.push(Open::file(self.path.clone(), Why::NoName, message));
        }
        let body = |symbol: &Symbol| {
            let lines = (symbol.start_line..=symbol.end_line).filter_map(|line| text.line(line));
            Body {
                symbol: symbol.clone(),
                text: lines.collect::<Vec<_>>().join("\n"),
            }
        };
        Ok(Found::new(found.into_iter().map(body).collect(), open))
    }

    /// The declarations that a question means, at least one. When several have the name, the line
    /// decides; then those outside of functions come first, and then the one whose full name this is.
    fn choose(&self, name: &str, line: Option<u32>) -> Result<Vec<&Symbol>, Refusal> {
        let mut found: Vec<&Symbol> = self.with_name(name).collect();
        if let Some(line) = line {
            prefer(&mut found, |symbol| {
                (symbol.start_line..=symbol.place.at.line()).contains(&line)
            });
        }
        prefer_others_to_locals(&[name], &mut found);
        prefer(&mut found, |symbol| symbol.name == name);
        if found.is_empty() {
            return Err(self.declares_no(&[name]));
        }
        Ok(found)
    }

    fn declares_no(&self, names: &[&str]) -> Refusal {
        let mut message = format!(
            "{} declares no `{}`; parameters, imports and names of loops do not count",
            self.path,
            names.join("` and no `")
        );
        if let Some(Unread { span, begin, .. }) = self.gaps.iter().min_by_key(|gap| gap.begin) {
            let line = span.from.line();
            let there = match *begin < line {
                true => format!("in line {begin}"),
                false => "there".to_owned(),
            };
            message += &format!(". Line {line} was not understood, so it can be {there} or behind");
        }
        // `total, pay` and `total|pay` are written like that by those who want both.
        if names.iter().any(|name| name.contains([',', '|'])) {
            message += ". Several names are a list and not one text";
        }
        Refusal::new(Reason::NoSymbol, message)
    }

    /// The places that were not understood.
    pub(crate) fn open(&self) -> Vec<Open> {
        self.gaps.iter().map(|gap| self.unread(gap)).collect()
    }

    fn unread(&self, Unread { span, begin, .. }: &Unread) -> Open {
        let lines = match (span.from.line(), span.to.line()) {
            (from, to) if from == to => format!("line {from}"),
            (from, to) => format!("lines {from} to {to}"),
        };
        let there = match *begin < span.from.line() {
            // A bracket without its partner is noticed at the end of the file.
            true => format!("from line {begin} on"),
            false => "there and behind".to_owned(),
        };
        let message = format!("not understood: {lines}. Declarations {there} can be missing");
        Open::at(self.path.clone(), span.from, Why::Syntax, message)
    }
}

/// Keeps what fits, or everything when nothing does.
fn prefer<S: Borrow<Symbol>>(found: &mut Vec<S>, fits: impl Fn(&Symbol) -> bool) {
    if found.iter().any(|symbol| fits(symbol.borrow())) {
        found.retain(|symbol| fits(symbol.borrow()));
    }
}

/// What lies inside of functions counts when it is called with its function, or when nothing else has
/// the name. All of these have one of the names.
pub(crate) fn prefer_others_to_locals<S: Borrow<Symbol>>(
    names: &[impl AsRef<str>],
    found: &mut Vec<S>,
) {
    let has_others = |name: &str| {
        let mut others = found
            .iter()
            .map(Borrow::borrow)
            .filter(|one| !is_local(one));
        others.any(|symbol: &Symbol| symbol.is_called(name))
    };
    let names = names.iter().map(AsRef::as_ref);
    let names: Vec<_> = names
        .filter(|name| name.contains('/') || !has_others(name))
        .collect();
    found.retain(|symbol| {
        let symbol = symbol.borrow();
        !is_local(symbol) || names.iter().any(|name| symbol.is_called(name))
    });
}

fn is_local(symbol: &Symbol) -> bool {
    symbol.flags.contains(&Flag::Local)
}

/// Are two declarations parts of one? Then a question about one of them is a question about both.
fn is_same(one: &Symbol, other: &Symbol) -> bool {
    use SymbolKind::{Class, Enum, Function, Getter, Interface, Namespace, Setter};
    let differ = |flag| one.flags.contains(&flag) != other.flags.contains(&flag);
    if one.name != other.name || differ(Flag::Static) {
        return false;
    }
    let has = |symbol: &Symbol, flag| symbol.flags.contains(&flag);
    let has_forms = |symbol| {
        has(symbol, Flag::Signature) || has(symbol, Flag::Ambient) || has(symbol, Flag::Conditional)
    };
    match (one.kind, other.kind) {
        (Getter | Setter, Getter | Setter) => true,
        // TypeScript merges these.
        (Interface | Class, Interface)
        | (Interface | Namespace, Class)
        | (Class | Enum | Function | Namespace, Namespace)
        | (Namespace, Enum | Function)
        | (Enum, Enum) => true,
        // The forms of an overload, or the two ways in which `if` or `try` declare a name.
        (kind, other_kind) if kind == other_kind => has_forms(one) || has_forms(other),
        _ => has(one, Flag::Conditional) && has(other, Flag::Conditional),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{describe, outline};

    const CART: &str = r#"
export class Cart {
  @Input() size = 1;
  total(): number {
    const sum = 1;
    return sum;
  }
}
export class Order {
  total(tax: number): number;
  total(tax: unknown) { return tax; }
  @Log()
  @Cached()
  get price() { return 1; }
  set price(value) {}
}
function checkout() {
  const sum = 2, total = 3;
  function helper() {}
}
"#;

    /// `4 Method Cart/total`
    fn chosen(outline: &Outline, name: &str, line: Option<u32>) -> Vec<String> {
        let show = |symbol: &&Symbol| format!("{} {}", symbol.place.at.line(), describe(symbol));
        let found = outline.choose(name, line);
        found.map_or(Vec::new(), |found| found.iter().map(show).collect())
    }

    fn refused(result: Result<&Symbol, Refusal>) -> (Reason, String, usize) {
        let refusal = result.unwrap_err();
        (refusal.reason, refusal.message, refusal.places.len())
    }

    #[test]
    fn an_outline_leaves_out_what_functions_declare() {
        let Found::Complete(all) = outline("a.ts", CART).symbols() else {
            panic!("it is complete");
        };
        let names: Vec<&str> = all.items().iter().map(|symbol| &*symbol.name).collect();
        let expected = [
            "Cart",
            "Cart/size",
            "Cart/total",
            "Order",
            "Order/total",
            "Order/total",
            "Order/price",
            "Order/price",
            "checkout",
        ];
        assert_eq!(names, expected);
    }

    #[test]
    fn a_place_and_the_lines_of_a_declaration() {
        let outline = outline("a.ts", CART);
        let lines = |name: &str| {
            let show = |symbol: &&Symbol| {
                let at = symbol.place.at;
                let (from, to) = (symbol.start_line, symbol.end_line);
                format!("{}:{} in {from} to {to}", at.line(), at.column())
            };
            outline
                .choose(name, None)
                .unwrap()
                .iter()
                .map(show)
                .collect::<Vec<_>>()
        };
        assert_eq!(lines("Cart"), ["2:14 in 2 to 8"]);
        assert_eq!(lines("size"), ["3:12 in 3 to 3"]);
        assert_eq!(
            lines("Order/total"),
            ["10:3 in 10 to 10", "11:3 in 11 to 11"]
        );
        assert_eq!(lines("price"), ["14:7 in 12 to 14", "15:7 in 15 to 15"]);
    }

    #[test]
    fn what_a_name_means() {
        let outline = outline("a.ts", CART);
        // The variable in `checkout` does not count, because others have the name.
        let total = [
            "4 Method Cart/total",
            "10 Method Order/total Signature",
            "11 Method Order/total",
        ];
        assert_eq!(chosen(&outline, "total", None), total);
        assert_eq!(chosen(&outline, "Cart/total", None), total[..1]);
        assert_eq!(chosen(&outline, "total", Some(11)), total[2..]);
        // It does when the question says so.
        let local = ["18 Variable checkout/total Local"];
        assert_eq!(chosen(&outline, "checkout/total", None), local);
        assert_eq!(chosen(&outline, "total", Some(18)), local);
        let sums = [
            "5 Variable Cart/total/sum Local",
            "18 Variable checkout/sum Local",
        ];
        assert_eq!(chosen(&outline, "sum", None), sums);
        assert_eq!(chosen(&outline, "otal", None), [""; 0]);
        assert_eq!(chosen(&outline, "art/total", None), [""; 0]);
    }

    #[test]
    fn a_full_name_comes_before_the_end_of_another() {
        let outline = outline("a.ts", "class A { b() {} }\nfunction b() {}");
        assert_eq!(chosen(&outline, "b", None), ["2 Function b"]);
        assert_eq!(chosen(&outline, "b", Some(1)), ["1 Method A/b"]);
        // A list has both.
        let Found::Complete(all) = outline.named(&["b"]) else {
            panic!("it is complete");
        };
        assert_eq!(all.items().len(), 2);
    }

    #[test]
    fn one_declaration() {
        let outline = outline("a.ts", CART);
        let line = |name, line| outline.one(name, line).unwrap().place.at.line();
        assert_eq!(line("Cart/total", None), 4);
        // The forms of an overload, a getter and its setter.
        assert_eq!(line("Order/total", None), 10);
        assert_eq!(line("price", None), 14);
        // Any line from the first decorator to the name.
        for (asked, answer) in [(12, 14), (13, 14), (14, 14), (15, 15)] {
            assert_eq!(line("price", Some(asked)), answer);
        }
        assert_eq!(line("total", Some(11)), 11);
        // A line that fits none of them does not help.
        assert_eq!(line("Cart/total", Some(99)), 4);
        let (reason, message, places) = refused(outline.one("total", Some(99)));
        assert_eq!((reason, places), (Reason::AmbiguousSymbol, 3));
        assert_eq!(
            message,
            "a.ts declares `total` 3 times: Cart/total in line 4, Order/total in line 10, Order/total in line 11"
        );
        assert_eq!(
            refused(outline.one("sum", None)).1,
            "a.ts declares `sum` 2 times: Cart/total/sum, checkout/sum"
        );
        let (reason, message, _) = refused(outline.one("nothing", None));
        assert_eq!(reason, Reason::NoSymbol);
        assert!(
            message.starts_with("a.ts declares no `nothing`;"),
            "{message}"
        );
    }

    #[test]
    fn several_declarations_can_be_one() {
        let same = |path: &str, text: &str| outline(path, text).one("a", None).is_ok();
        for text in [
            "interface a {} interface a {}",
            "class a {} interface a {}",
            "function a() {} namespace a {}",
            "enum a {} namespace a {}",
            "enum a { one } enum a { two = 2 }",
            "namespace a { let b } namespace a { let c }",
            "declare function a(b: 1): 1; declare function a(b: 2): 2;",
            "class b { get a() { return 1 } set a(c) {} }",
        ] {
            assert!(same("a.ts", text), "{text}");
        }
        for text in [
            "type a = 1; const a = 1;",
            "interface a {} const a = 1;",
            "class b { static a() {} a() {} }",
            "class b { a() {} } class c { a() {} }",
        ] {
            assert!(!same("a.ts", text), "{text}");
        }
        assert!(same("a.py", "if b:\n    a = 1\nelse:\n    def a(): pass\n"));
        assert!(same(
            "a.py",
            "try:\n    def a(): pass\nexcept b:\n    def a(): pass\n"
        ));
        assert!(!same("a.py", "def a(): pass\ndef a(): pass\n"));
        assert!(same("a.dart", "int get a => 1; set a(int b) {}"));
    }

    #[test]
    fn the_declaration_at_a_place() {
        let outline = outline("a.ts", "let 한글 = 1, b = 2;");
        let at = |column| {
            let place = Position::new(1, column)?;
            Some(outline.at(place)?.name.as_str())
        };
        let names: Vec<_> = (3..=14).map(at).collect();
        let (first, second) = (Some("한글"), Some("b"));
        let nothing = None;
        assert_eq!(names[..6], [nothing, nothing, first, first, first, nothing]);
        assert_eq!(names[9..], [nothing, second, second]);
    }

    #[test]
    fn a_body_has_whole_lines() {
        let outline = outline("a.ts", CART);
        let text = |name, line| {
            let Ok(Found::Complete(bodies)) = outline.bodies(&SourceText::new(CART), &[name], line)
            else {
                panic!("{name} is there and complete");
            };
            let texts = bodies.into_items().into_iter().map(|body| body.text);
            texts.collect::<Vec<_>>()
        };
        assert_eq!(text("size", None), ["  @Input() size = 1;"]);
        assert_eq!(
            text("total", Some(4)),
            ["  total(): number {\n    const sum = 1;\n    return sum;\n  }"]
        );
        assert_eq!(text("price", None).len(), 2);
    }

    #[test]
    fn several_bodies() {
        let outline = outline("a.ts", CART);
        let bodies = |names: &[&str]| {
            let found = outline.bodies(&SourceText::new(CART), names, None);
            let (bodies, open) = match found.map_err(|refusal| refusal.message)? {
                Found::Complete(all) => (all.into_items(), Vec::new()),
                Found::Incomplete(some) => (some.items().clone(), some.open().to_vec()),
            };
            let line =
                |body: &Body| format!("{} {}", body.symbol.place.at.line(), body.symbol.name);
            let open = open
                .into_iter()
                .map(|open| (open.at, open.why, open.message));
            Ok::<_, String>((bodies.iter().map(line).collect::<Vec<_>>(), open.collect()))
        };
        // In the order of the names, and each once.
        let names = ["price", "Cart/total", "Cart/size", "size"];
        let expected = [
            "14 Order/price",
            "15 Order/price",
            "4 Cart/total",
            "3 Cart/size",
        ];
        assert_eq!(
            bodies(&names),
            Ok((expected.map(str::to_owned).into(), vec![]))
        );

        // One that is not there takes nothing away from the others.
        let (found, open) = bodies(&["gone", "size", "nothing"]).unwrap();
        assert_eq!(found, ["3 Cart/size"]);
        let end = "; parameters, imports and names of loops do not count";
        let message = format!("a.ts declares no `gone` and no `nothing`{end}");
        assert_eq!(open, [(None, Why::NoName, message)]);
        for (names, message) in [
            (&["nothing"][..], format!("a.ts declares no `nothing`{end}")),
            (
                &["gone", "nothing"],
                format!("a.ts declares no `gone` and no `nothing`{end}"),
            ),
            (
                &["size, price"],
                format!(
                    "a.ts declares no `size, price`{end}. Several names are a list and not one text"
                ),
            ),
        ] {
            assert_eq!(bodies(names), Err(message));
        }
    }

    #[test]
    fn a_body_whose_lines_are_not_sure() {
        let ts = [
            // It has no bracket at its beginning, and the parser notices that at its end.
            ("function pay()\n  tax();\n}\n", "pay", None, true),
            (
                "class Cart {\n  pay() {\n  tax() {}\n}\n",
                "pay",
                None,
                true,
            ),
            // A decorator belongs to it.
            ("@Entity)\nclass Cart {}\n", "Cart", None, true),
            ("let = ;\n\nclass Cart {}\n", "Cart", None, false),
            ("class Cart {}\nlet = ;\n", "Cart", None, false),
            // The one in the line that the question names can be hidden.
            ("function pay() {}\nconst = pay;\n", "pay", Some(2), true),
            ("function pay() {}\nconst = pay;\n", "pay", Some(1), false),
        ];
        let py = [
            // The decorator is a part of what stands in front of it, because a bracket is missing there.
            (
                "size = [(]\n\n@log(\n    1,\n)\ndef pay(): pass\n",
                "pay",
                None,
                true,
            ),
            // The first one belongs to it no more.
            (
                "@log\n cached(\n    1,\n)\n@late\ndef pay(): pass\n",
                "pay",
                None,
                true,
            ),
            ("size 1\n\ndef pay(): pass\n", "pay", None, false),
            ("def pay(): pass\nsize 1\n", "pay", None, false),
        ];
        let texts = ts.map(|one| ("a.ts", one)).into_iter();
        for (path, (text, name, line, is_open)) in texts.chain(py.map(|one| ("a.py", one))) {
            let found = outline(path, text).bodies(&SourceText::new(text), &[name], line);
            let found = matches!(found, Ok(Found::Incomplete(_)));
            assert_eq!(found, is_open, "{name} in {text}");
        }
    }

    /// The parser notices a bracket without its partner only at the end, and what it has read since then can be wrong.
    #[test]
    fn where_something_can_be_missing() {
        for (path, text, expected, refusal) in [
            (
                "a.ts",
                "pay();\nclass Cart {\n  pay() {}\n  total() {}\n",
                "line 5. Declarations from line 2 on",
                "Line 5 was not understood, so it can be in line 2 or behind",
            ),
            // As long as the method in front of it is open, `total() {}` is a mistake, too.
            (
                "a.ts",
                "pay();\nclass Cart {\n  pay() {\n    tax();\n  total() {}\n}\n",
                "lines 5 to 7. Declarations from line 2 on",
                "Line 5 was not understood, so it can be in line 2 or behind",
            ),
            (
                "a.ts",
                "pay();\nclass Cart {}\nconst = 1;\n",
                "line 3. Declarations there and behind",
                "Line 3 was not understood, so it can be there or behind",
            ),
            (
                "a.dart",
                "void pay() {}\nint tax(\n  int one,\n  int = ) {}\n",
                "line 4. Declarations from line 2 on",
                "Line 4 was not understood, so it can be in line 2 or behind",
            ),
        ] {
            let outline = outline(path, text);
            let open = outline.open();
            let expected = format!("not understood: {expected} can be missing");
            assert_eq!((open.len(), &*open[0].message), (1, &*expected), "{text}");
            let message = refused(outline.one("nothing", None)).1;
            assert!(message.ends_with(refusal), "{message}");
        }
    }

    /// An error can hide what stands behind it, so nothing about the file is complete. A declaration
    /// without an error in it is.
    #[test]
    fn what_is_not_understood_is_named() {
        let text = "class A {\n  one() { return 1; }\n  two() { if (x { } }\n  three() {}\n}\n";
        let outline = outline("a.ts", text);
        let Found::Incomplete(some) = outline.symbols() else {
            panic!("an error stays unnoticed");
        };
        let open = &some.open()[0];
        assert_eq!((open.why, open.at.unwrap().line()), (Why::Syntax, 3));
        assert!(matches!(outline.named(&["nothing"]), Found::Incomplete(_)));
        let body = |name| outline.bodies(&SourceText::new(text), &[name], None);
        let body = |name| body(name).unwrap();
        assert!(matches!(body("one"), Found::Complete(_)));
        assert!(matches!(body("A"), Found::Incomplete(_)));
        let message = refused(outline.one("nothing", None)).1;
        assert!(message.contains("Line 3 was not understood"), "{message}");
    }

    #[test]
    fn a_line_is_named_once() {
        let outline = outline("a.ts", "let a = ; let b = ;\nlet c = 1;\nlet d = ;\n");
        let lines: Vec<u32> = outline
            .open()
            .iter()
            .map(|it| it.at.unwrap().line())
            .collect();
        assert_eq!(lines, [1, 3]);
    }

    /// Nobody writes this, but a file can have it, and the stack of a thread is small.
    #[test]
    fn deep_code_is_not_read_to_its_end() {
        let deep = |open: &str, close: &str| open.repeat(5000) + &close.repeat(5000);
        for (path, text) in [
            ("a.ts", deep("function a() {", "}")),
            ("a.ts", deep("b(() => {", "});")),
            ("a.ts", deep("namespace a {", "}")),
            ("a.ts", deep("(class { a = ", "})")),
            ("a.dart", deep("void a() {", "}")),
            (
                "a.dart",
                format!("var a = {};", deep("() { var b = ", ";}")),
            ),
        ] {
            let Found::Incomplete(some) = outline(path, &text).symbols() else {
                panic!("{}", &text[..40]);
            };
            assert!(some.items().len() < 200);
        }
        for (path, text) in [
            ("a.ts", "if (a) {} else ".repeat(5000) + "{ let b }"),
            (
                "a.ts",
                format!("let {}a{} = b", "[".repeat(5000), "]".repeat(5000)),
            ),
            (
                "a.py",
                format!("{}a{} = b", "(".repeat(5000), ",)".repeat(5000)),
            ),
        ] {
            assert!(matches!(outline(path, &text).symbols(), Found::Complete(_)));
        }
    }
}
