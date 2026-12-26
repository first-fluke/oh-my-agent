//! A module that somebody gets as a whole: `lazy(() => import("./cart"))`.
//!
//! What they take out of it has no name here, so for its default export the import itself is the place. That is a use
//! when the type that is expected there has a `default`. When it has none, or nobody says what is expected, the place is
//! open. But where names say what is taken, as in `(await import("./cart")).default`, each of them is a place of its own,
//! and the import says nothing.

use std::collections::HashSet;

use oma_code_core::Why;

use super::{Judge, Verdict};
use crate::doubt::{is_function, unknown};
use crate::names::Load;
use crate::pinned::{Kind, Part, symbols, types};
use crate::program::{File, Reply, Type};
use crate::property::is_exports;
use crate::statements::DEFAULT;
use crate::tree::Node;

const MESSAGE: &str = "who gets this whole module can take its default export out of it";

/// Nothing that is missing would say more.
const WHOLE: Verdict = Verdict::Undecided(MESSAGE);

const MISSING: Verdict = Verdict::Open(Why::Missing, MESSAGE);

/// An expression or a name that is the module, or will be.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Whole<'t> {
    node: Node<'t>,
    /// `import("./cart")` only promises it.
    is_promise: bool,
    /// It is this one in a list, as in `Promise.all([import("./cart")])`.
    place: Option<usize>,
}

/// What the code around it does with it.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Fate<'t> {
    /// This expression is the module, too.
    Is(Whole<'t>),
    /// So is this name, wherever it stands.
    Named(Whole<'t>),
    /// Somebody has written down which type it has here.
    Typed(Whole<'t>),
    /// Somebody gets it here.
    Given(Whole<'t>),
    /// This one is called with it.
    Called(Node<'t>),
}

impl<'t> Whole<'t> {
    fn at(self, node: Node<'t>) -> Self {
        Self { node, ..self }
    }

    /// Nothing when nobody gets it, or when a name says what is taken from it.
    fn fates(self) -> Vec<Fate<'t>> {
        let node = self.node;
        let outer = node.parent();
        let is = |part| outer.child(part) == node;
        match outer.kind() {
            Kind::PARENTHESIZED_EXPRESSION | Kind::NON_NULL_EXPRESSION => {
                vec![Fate::Is(self.at(outer))]
            }
            Kind::AS_EXPRESSION | Kind::SATISFIES_EXPRESSION | Kind::TYPE_ASSERTION_EXPRESSION => {
                vec![Fate::Typed(self.at(outer)), Fate::Is(self.at(outer))]
            }
            Kind::AWAIT_EXPRESSION => {
                let whole = self.at(outer);
                vec![Fate::Is(Self {
                    is_promise: false,
                    ..whole
                })]
            }
            Kind::CONDITIONAL_EXPRESSION if !is(Part::Condition) => vec![Fate::Is(self.at(outer))],
            Kind::BINARY_EXPRESSION => self.beside(outer),
            Kind::PROPERTY_ACCESS_EXPRESSION if is(Part::Expression) => self.asked(outer),
            Kind::ELEMENT_ACCESS_EXPRESSION if is(Part::Expression) => self.opened(outer),
            Kind::VARIABLE_DECLARATION | Kind::PARAMETER if is(Part::Initializer) => {
                self.held(outer)
            }
            // `{ ...cart }` has everything that the module has.
            Kind::SPREAD_ASSIGNMENT => vec![Fate::Is(self.at(outer.parent()))],
            Kind::ARRAY_LITERAL_EXPRESSION => self.listed(outer),
            Kind::ARROW_FUNCTION => self.returned(outer),
            Kind::RETURN_STATEMENT => {
                let function = outer.above().find(|outer| is_function(*outer));
                self.returned(function.unwrap_or(outer.missing()))
            }
            Kind::CONDITIONAL_EXPRESSION
            | Kind::EXPRESSION_STATEMENT
            | Kind::IF_STATEMENT
            | Kind::PREFIX_UNARY_EXPRESSION
            | Kind::QUALIFIED_NAME
            | Kind::TYPE_OF_EXPRESSION
            | Kind::TYPE_QUERY
            | Kind::VOID_EXPRESSION => Vec::new(),
            // Nobody can call a module.
            Kind::CALL_EXPRESSION | Kind::NEW_EXPRESSION if is(Part::Expression) => Vec::new(),
            _ => vec![Fate::Given(self)],
        }
    }

    /// It is one side of `both`.
    fn beside(self, both: Node<'t>) -> Vec<Fate<'t>> {
        let is_right = both.child(Part::Right) == self.node;
        match both.child(Part::OperatorToken).kind() {
            Kind::EQUALS_TOKEN
            | Kind::AMPERSAND_AMPERSAND_EQUALS_TOKEN
            | Kind::BAR_BAR_EQUALS_TOKEN
            | Kind::QUESTION_QUESTION_EQUALS_TOKEN
                if is_right =>
            {
                let left = both.child(Part::Left);
                let mut fates = match is_exports(left) {
                    // Who imports this file says what they take.
                    true => Vec::new(),
                    false => self.taken(left),
                };
                if left.kind() == Kind::IDENTIFIER {
                    fates.push(Fate::Typed(self.at(left)));
                }
                if both.parent().kind() != Kind::EXPRESSION_STATEMENT {
                    fates.push(Fate::Is(self.at(both)));
                }
                fates
            }
            Kind::QUESTION_QUESTION_TOKEN | Kind::BAR_BAR_TOKEN => vec![Fate::Is(self.at(both))],
            Kind::AMPERSAND_AMPERSAND_TOKEN | Kind::COMMA_TOKEN if is_right => {
                vec![Fate::Is(self.at(both))]
            }
            _ => Vec::new(),
        }
    }

    /// `import("./cart").then((cart) => …)`. All other names behind it say what is taken.
    fn asked(self, access: Node<'t>) -> Vec<Fate<'t>> {
        let call = access.parent();
        let is_called = call.child(Part::Expression) == access;
        if !self.is_promise || call.kind() != Kind::CALL_EXPRESSION || !is_called {
            return Vec::new();
        }
        let mut given = call.child(Part::Arguments).children();
        match (&*access.child(Part::Name).text(), given.next()) {
            ("catch" | "finally", _) | ("then", None) => vec![Fate::Is(self.at(call))],
            ("then", Some(function)) if is_function(function) => {
                let mut parts = function.children();
                let parameter = parts.find(|part| part.kind() == Kind::PARAMETER);
                let whole = Self {
                    is_promise: false,
                    ..self
                };
                parameter.map_or(Vec::new(), |parameter| whole.held(parameter))
            }
            ("then", Some(function)) => vec![Fate::Called(function)],
            _ => Vec::new(),
        }
    }

    /// `list[0]`. Which one `cart[name]` takes nobody knows.
    fn opened(self, access: Node<'t>) -> Vec<Fate<'t>> {
        let name = access.child(Part::ArgumentExpression);
        let is_known = name.is_quoted() || name.kind() == Kind::NUMERIC_LITERAL;
        let is_it = self.place.is_some_and(|at| name.text() == at.to_string());
        match is_known {
            true if is_it => vec![Fate::Is(self.alone(access))],
            true => Vec::new(),
            false => vec![Fate::Given(self)],
        }
    }

    /// The same without the list around it.
    fn alone(self, node: Node<'t>) -> Self {
        Self {
            node,
            place: None,
            ..self
        }
    }

    /// A list has it.
    fn listed(self, list: Node<'t>) -> Vec<Fate<'t>> {
        let call = list.parent();
        let called = call.child(Part::Expression);
        let is_all = self.place.is_none()
            && called.child(Part::Expression).text() == "Promise"
            && called.child(Part::Name).text() == "all";
        let place = list.children().position(|one| one == self.node);
        match is_all {
            true => vec![Fate::Is(Self {
                node: call,
                is_promise: true,
                place,
            })],
            false => vec![Fate::Given(self)],
        }
    }

    /// A function gives it back.
    fn returned(self, function: Node<'t>) -> Vec<Fate<'t>> {
        let call = function.parent();
        let called = call.child(Part::Expression);
        let is_next = call.kind() == Kind::CALL_EXPRESSION
            && called.kind() == Kind::PROPERTY_ACCESS_EXPRESSION
            && called.child(Part::Name).text() == "then";
        match is_next {
            // `ready().then(() => import("./cart"))` promises it, too.
            true => vec![Fate::Is(Self {
                is_promise: true,
                ..self.at(call)
            })],
            false => vec![Fate::Given(self)],
        }
    }

    /// A variable or a parameter has it from here on.
    fn held(self, declaration: Node<'t>) -> Vec<Fate<'t>> {
        let name = declaration.child(Part::Name);
        let mut fates = self.taken(name);
        if !declaration.child(Part::Type).is_missing() {
            fates.push(Fate::Typed(self.at(name)));
        }
        let statement = declaration.parent().parent();
        let mut words = statement.child(Part::Modifiers).children();
        if declaration.kind() == Kind::VARIABLE_DECLARATION
            && name.kind() == Kind::IDENTIFIER
            && words.any(|word| word.kind() == Kind::EXPORT_KEYWORD)
        {
            fates.push(Fate::Given(self));
        }
        fates
    }

    /// This name, or this pattern, has it from here on.
    fn taken(self, target: Node<'t>) -> Vec<Fate<'t>> {
        let nothing = target.missing();
        match (target.kind(), self.place) {
            (Kind::IDENTIFIER, _) => vec![Fate::Named(self.at(target))],
            (Kind::OBJECT_BINDING_PATTERN | Kind::OBJECT_LITERAL_EXPRESSION, None) => {
                // The names in it are places of their own, and `...rest` has all that is left.
                let mut parts = target.children();
                let rest = parts.find_map(|part| match part.kind() {
                    Kind::SPREAD_ASSIGNMENT => Some(part.child(Part::Expression)),
                    _ => (!part.child(Part::DotDotDotToken).is_missing())
                        .then(|| part.child(Part::Name)),
                });
                rest.map_or(Vec::new(), |rest| self.taken(rest))
            }
            (Kind::ARRAY_BINDING_PATTERN, Some(place)) => {
                let part = target.children().nth(place).unwrap_or(nothing);
                match part.child(Part::DotDotDotToken).is_missing() {
                    true => self.alone(self.node).taken(part.child(Part::Name)),
                    false => vec![Fate::Given(self)],
                }
            }
            (Kind::ARRAY_LITERAL_EXPRESSION, Some(place)) => {
                let part = target.children().nth(place).unwrap_or(nothing);
                self.alone(self.node).taken(part)
            }
            // Nobody takes this one out of the list.
            (Kind::UNKNOWN, _) => Vec::new(),
            _ => vec![Fate::Given(self)],
        }
    }
}

/// How a path brings the module into a file; nothing for a type, which names what it takes, and for a comment.
fn brought(path: Node) -> Option<Fate> {
    let ways = [
        Kind::CALL_EXPRESSION,
        Kind::EXPORT_DECLARATION,
        Kind::IMPORT_DECLARATION,
        Kind::IMPORT_EQUALS_DECLARATION,
    ];
    let mut outer = std::iter::once(path).chain(path.above());
    let outer = outer.find(|outer| ways.contains(&outer.kind()))?;
    let whole = |node, is_promise| Whole {
        node,
        is_promise,
        place: None,
    };
    match outer.kind() {
        Kind::CALL_EXPRESSION => {
            let called = outer.child(Part::Expression);
            let is_promise = called.kind() == Kind::IMPORT_KEYWORD;
            let is_it = is_promise || called.text() == "require";
            let first = outer.child(Part::Arguments).children().next();
            let is_it = is_it && first.is_some_and(|first| first.covers(path));
            is_it.then(|| Fate::Is(whole(outer, is_promise)))
        }
        // Whoever imports this file can hand it on.
        Kind::EXPORT_DECLARATION => {
            let mut parts = outer.children();
            let all = parts.find(|part| part.kind() == Kind::NAMESPACE_EXPORT)?;
            Some(Fate::Given(whole(all.child(Part::Name), false)))
        }
        Kind::IMPORT_DECLARATION => {
            let mut parts = outer.below();
            let all = parts.find(|part| part.kind() == Kind::NAMESPACE_IMPORT)?;
            Some(Fate::Named(whole(all.child(Part::Name), false)))
        }
        _ => Some(Fate::Named(whole(outer.child(Part::Name), false))),
    }
}

impl Judge<'_> {
    /// Does somebody take the default export of a module where the whole of it is loaded?
    pub(super) fn loaded(&self, file: &File, load: &Load) -> Reply<Verdict> {
        let path = file.tree.around(load.path.start);
        if load.is_one_of_many {
            // Who gets all of them takes one by its path.
            return Ok(match path.is_quoted() {
                true => WHOLE,
                false => Verdict::Other,
            });
        }
        let module = match brought(path) {
            Some(Fate::Is(call)) if load.is_itself && !call.is_promise => {
                return self.itself(file, call.node, load);
            }
            Some(Fate::Is(module) | Fate::Named(module)) => module,
            Some(Fate::Given(module)) => return self.exports_it(file, module, WHOLE),
            _ => return Ok(Verdict::Other),
        };
        let mut fates = match module.node.kind() {
            Kind::CALL_EXPRESSION => module.fates(),
            _ => vec![Fate::Named(module)],
        };
        let (mut verdict, mut named) = (Verdict::Other, HashSet::new());
        while let Some(fate) = fates.pop() {
            let found = match fate {
                Fate::Is(whole) => {
                    fates.extend(whole.fates());
                    continue;
                }
                Fate::Named(whole) => {
                    if named.insert(whole.node.index()) {
                        let wholes = self.mentions(file, whole)?;
                        fates.extend(wholes.into_iter().map(Fate::Is));
                    }
                    continue;
                }
                Fate::Typed(whole) => {
                    let type_ = self.checker.type_at(file, whole.node)?;
                    if self.takes(type_.as_ref(), whole.is_promise)? {
                        Verdict::Use
                    } else if self.is_missing(type_.as_ref(), whole.is_promise)? {
                        MISSING
                    } else {
                        continue;
                    }
                }
                Fate::Given(whole) => self.given(file, whole)?,
                Fate::Called(function) => self.called(file, function)?,
            };
            // What more can be loaded says more than what nobody can say.
            if found == Verdict::Use || !verdict.is_open() {
                verdict = found;
            }
            if verdict == Verdict::Use {
                break;
            }
        }
        match verdict {
            Verdict::Other => Ok(verdict),
            _ => self.exports_it(file, module, verdict),
        }
    }

    /// The other places in the file with this name where somebody gets what it is.
    fn mentions<'t>(&self, file: &'t File, whole: Whole<'t>) -> Reply<Vec<Whole<'t>>> {
        let name = whole.node;
        let text = name.text();
        let is_passed = [Kind::EXPORT_SPECIFIER, Kind::SHORTHAND_PROPERTY_ASSIGNMENT];
        let others = file.tree.root().below().filter(|node| {
            let outer = node.parent();
            node.kind() == Kind::IDENTIFIER
                && *node != name
                && (is_passed.contains(&outer.kind()) || outer.child(Part::Name) != *node)
                && node.text() == text
        });
        let others = others.map(|node| whole.at(node));
        let mut others: Vec<_> = others.filter(|other| !other.fates().is_empty()).collect();
        if others.is_empty() {
            return Ok(others);
        }
        let Some(own) = self.checker.symbol_at(file, name.end() - 1)? else {
            return Ok(Vec::new());
        };
        let mut found = Vec::new();
        for other in others.drain(..) {
            let outer = other.node.parent();
            let there = match outer.kind() {
                // The compiler takes this one for a name of its own.
                Kind::EXPORT_SPECIFIER if outer.child(Part::Name) == other.node => {
                    Some(own.clone())
                }
                Kind::SHORTHAND_PROPERTY_ASSIGNMENT => self.checker.shorthand_value(file, outer)?,
                _ => self.checker.symbol_at(file, other.node.end() - 1)?,
            };
            if there.is_some_and(|there| there.is(&own)) {
                found.push(other);
            }
        }
        Ok(found)
    }

    /// Does the type that is expected here say that the default export is taken?
    fn given(&self, file: &File, whole: Whole) -> Reply<Verdict> {
        if whole.node.parent().kind() == Kind::EXPORT_SPECIFIER {
            return Ok(WHOLE);
        }
        let expected = self.checker.expected_at(file, whole.node)?;
        if self.takes(expected.as_ref(), whole.is_promise)?
            || self.takes(self.written(file, whole.node)?.as_ref(), whole.is_promise)?
        {
            return Ok(Verdict::Use);
        }
        if self.is_missing(expected.as_ref(), whole.is_promise)? {
            return Ok(MISSING);
        }
        let why = self.doubts().vague_context(file, whole.node, None)?;
        Ok(match why {
            Some(why) if !self.is_complete => Verdict::Open(why, MESSAGE),
            _ => WHOLE,
        })
    }

    /// What a function takes here as it was written: `load: () => Promise<M>` with `M extends { default: Page }`. In the
    /// call the type of the module itself stands for `M`.
    fn written(&self, file: &File, value: Node) -> Reply<Option<Type>> {
        let outer = value.parent();
        let function = match outer.kind() {
            Kind::ARROW_FUNCTION => Some(outer),
            Kind::RETURN_STATEMENT => outer.above().find(|outer| is_function(*outer)),
            _ => None,
        };
        let given = function.unwrap_or(value);
        let call = given.parent();
        let mut all = call.child(Part::Arguments).children();
        let Some(position) = all.position(|one| one == given) else {
            return Ok(None);
        };
        let Some(called) = self.checker.called_at(file, call)? else {
            return Ok(None);
        };
        let parameters = self.checker.written_parameters(&called)?;
        let Some(parameter) = parameters.get(position) else {
            return Ok(None);
        };
        match (self.checker.type_of(parameter)?, function) {
            (Some(type_), Some(_)) => self.checker.given_back(&type_),
            (type_, _) => Ok(type_),
        }
    }

    /// The same for `import("./cart").then(show)`.
    fn called(&self, file: &File, function: Node) -> Reply<Verdict> {
        let type_ = self.checker.type_at(file, function)?;
        let why = type_.as_ref().and_then(unknown);
        if let Some(why) = why.filter(|_| !self.is_complete) {
            return Ok(Verdict::Open(why, MESSAGE));
        }
        let signatures = match &type_ {
            Some(type_) => self.checker.signatures(type_, false)?,
            None => Vec::new(),
        };
        for signature in &signatures {
            let parameters = self.checker.parameters(signature)?;
            if let Some(first) = parameters.first()
                && self.takes(self.checker.type_of(first)?.as_ref(), false)?
            {
                return Ok(Verdict::Use);
            }
        }
        Ok(WHOLE)
    }

    /// Has this type a `default` that somebody else declares? Whose type is that of the module itself hands it on, and
    /// says nothing about what is taken from it.
    fn takes(&self, of: Option<&Type>, is_promise: bool) -> Reply<bool> {
        let Some(of) = of.filter(|of| !of.flags.has(types::ANY) && !of.flags.has(types::UNKNOWN))
        else {
            return Ok(false);
        };
        let found = self.checker.each(of, |part| {
            if let Some(found) = self.checker.property(part, DEFAULT)? {
                return Ok(Some(!self.leads_here(Some(found))?));
            }
            if part.flags.has(types::UNION) || !is_promise {
                return Ok(None);
            }
            for promised in self.checker.arguments(part)? {
                if self.takes(Some(&promised), false)? {
                    return Ok(Some(true));
                }
            }
            Ok(None)
        })?;
        Ok(found.contains(&true))
    }

    /// Can this type, or what it promises, still be loaded?
    fn is_missing(&self, of: Option<&Type>, is_promise: bool) -> Reply<bool> {
        let Some(of) = of.filter(|_| !self.is_complete) else {
            return Ok(false);
        };
        let promised = match is_promise {
            true => self.checker.arguments(of)?,
            false => Vec::new(),
        };
        let mut all = std::iter::once(of).chain(&promised);
        Ok(all.any(|of| unknown(of) == Some(Why::Missing)))
    }

    /// `export default memo(Cart)` exports something else than `Cart`.
    fn exports_it(&self, file: &File, whole: Whole, verdict: Verdict) -> Reply<Verdict> {
        let mut module = self.checker.type_at(file, whole.node)?;
        if whole.is_promise
            && let Some(promise) = &module
        {
            module = self.checker.arguments(promise)?.into_iter().next();
        }
        let module = module.filter(|of| !of.flags.has(types::ANY) && !of.flags.has(types::UNKNOWN));
        let Some(module) = module else {
            // The path is made while the program runs, or it leads nowhere.
            return Ok(match self.is_complete {
                true => WHOLE,
                false => MISSING,
            });
        };
        let found = match self.checker.property(&module, DEFAULT)? {
            Some(found) if found.flags.has(symbols::ALIAS) => self.checker.aliased(&found)?,
            found => found,
        };
        Ok(match found {
            Some(found) => match self.imported(&found)? {
                Verdict::Use => verdict,
                other => other,
            },
            None => Verdict::Other,
        })
    }

    /// With `module.exports = Cart` it is the symbol itself that `require("./cart")` gives.
    fn itself(&self, file: &File, call: Node, load: &Load) -> Reply<Verdict> {
        let through = [
            Kind::PARENTHESIZED_EXPRESSION,
            Kind::NON_NULL_EXPRESSION,
            Kind::AS_EXPRESSION,
        ];
        let mut above = call.above();
        let outer = above.find(|outer| !through.contains(&outer.kind()));
        let outer = outer.unwrap_or(call.missing());
        if outer.kind() == Kind::EXPRESSION_STATEMENT {
            return Ok(Verdict::Other);
        }
        let name = outer.child(Part::Name);
        if outer.kind() == Kind::VARIABLE_DECLARATION && name.kind() == Kind::IDENTIFIER {
            let symbol = self.checker.symbol_at(file, name.end() - 1)?;
            if symbol.is_some_and(|symbol| symbol.flags.has(symbols::ALIAS)) {
                // This name is a place of its own.
                return Ok(Verdict::Other);
            }
        }
        Ok(match load.is_known {
            true => Verdict::Use,
            false => WHOLE,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::tree;

    fn shown(text: &str, fate: Fate) -> String {
        let units: Vec<_> = text.encode_utf16().collect();
        let of = |node: Node| {
            let range = node.begin() as usize..node.end() as usize;
            let text = String::from_utf16(&units[range]).unwrap();
            text.trim().to_owned()
        };
        let (word, whole) = match fate {
            Fate::Is(whole) => ("is", whole),
            Fate::Named(whole) => ("named", whole),
            Fate::Typed(whole) => ("typed", whole),
            Fate::Given(whole) => ("given", whole),
            Fate::Called(node) => return format!("called {}", of(node)),
        };
        let promise = if whole.is_promise { " later" } else { "" };
        let place = whole.place.map(|place| format!(" {place}"));
        let place = place.unwrap_or_default();
        format!("{word} {}{promise}{place}", of(whole.node))
    }

    /// What becomes of `import("./x")` in a text: the ends of all ways, but for names that have it from there on.
    fn fates(text: &str) -> Vec<String> {
        let tree = tree("a.tsx", text);
        let at = text.find("./x").unwrap();
        let mut left = vec![brought(tree.around(at as u32)).expect(text)];
        let mut found = Vec::new();
        while let Some(fate) = left.pop() {
            match fate {
                Fate::Is(whole) => left.extend(whole.fates()),
                fate => found.push(shown(text, fate)),
            }
        }
        found.reverse();
        found
    }

    #[test]
    fn how_a_path_brings_a_module_in() {
        for (text, wanted) in [
            ("a(import(\"./x\"));", Some("is import(\"./x\") later")),
            ("require(\"./x\").a;", Some("is require(\"./x\")")),
            ("import * as a from \"./x\";", Some("named a")),
            ("import a, * as b from \"./x\";", Some("named b")),
            ("import a = require(\"./x\");", Some("named a")),
            ("export * as a from \"./x\";", Some("given a")),
            ("import a from \"./x\";", None),
            ("export { a } from \"./x\";", None),
            ("a(\"./x\");", None),
            ("a(import(b, \"./x\"));", None),
            ("let a: typeof import(\"./x\");", None),
        ] {
            let tree = tree("a.tsx", text);
            let at = text.find("./x").unwrap();
            let fate = brought(tree.around(at as u32));
            let found = fate.map(|fate| shown(text, fate));
            assert_eq!(found.as_deref(), wanted, "{text}");
        }
    }

    #[test]
    fn what_becomes_of_a_module() {
        for (text, wanted) in [
            ("import(\"./x\");", vec![]),
            ("await import(\"./x\");", vec![]),
            ("void import(\"./x\");", vec![]),
            ("(await import(\"./x\")).a;", vec![]),
            ("import(\"./x\").then((a) => a.b);", vec!["named a"]),
            ("import(\"./x\").then(({ a }) => a);", vec![]),
            ("import(\"./x\").then(({ a, ...b }) => a);", vec!["named b"]),
            ("import(\"./x\").then(() => 1);", vec![]),
            ("import(\"./x\").then(a);", vec!["called a"]),
            ("import(\"./x\").catch(a).then((b) => b);", vec!["named b"]),
            (
                "a().then(() => import(\"./x\")).then((b) => b);",
                vec!["named b"],
            ),
            ("const a = import(\"./x\");", vec!["named a later"]),
            ("const a = await import(\"./x\");", vec!["named a"]),
            (
                "const a: B = await import(\"./x\");",
                vec!["named a", "typed a"],
            ),
            ("const { a } = await import(\"./x\");", vec![]),
            ("const { ...a } = await import(\"./x\");", vec!["named a"]),
            ("a = await import(\"./x\");", vec!["named a", "typed a"]),
            ("({ a, ...b } = await import(\"./x\"));", vec!["named b"]),
            (
                "a.b = await import(\"./x\");",
                vec!["given await import(\"./x\")"],
            ),
            (
                "const [, { a }] = await Promise.all([b, import(\"./x\")]);",
                vec![],
            ),
            (
                "const [a, b] = await Promise.all([c, import(\"./x\")]);",
                vec!["named b"],
            ),
            (
                "const [a] = await Promise.all([b, import(\"./x\")]);",
                vec![],
            ),
            (
                "const a = await Promise.all([b, import(\"./x\")]);",
                vec!["named a 1"],
            ),
            ("(await Promise.all([import(\"./x\")]))[0].a;", vec![]),
            (
                "load([import(\"./x\")]);",
                vec!["given import(\"./x\") later"],
            ),
            (
                "load(() => import(\"./x\"));",
                vec!["given import(\"./x\") later"],
            ),
            (
                "load(async () => { return (await import(\"./x\")); });",
                vec!["given (await import(\"./x\"))"],
            ),
            (
                "load(a ? import(\"./x\") : b);",
                vec!["given a ? import(\"./x\") : b later"],
            ),
            (
                "load({ a: import(\"./x\") });",
                vec!["given import(\"./x\") later"],
            ),
            (
                "load({ ...(await import(\"./x\")) });",
                vec!["given { ...(await import(\"./x\")) }"],
            ),
            (
                "export const a = await import(\"./x\");",
                vec!["named a", "given await import(\"./x\")"],
            ),
            (
                "a = <B c={import(\"./x\")} />;",
                vec!["given import(\"./x\") later"],
            ),
            (
                "(await import(\"./x\"))[a];",
                vec!["given (await import(\"./x\"))"],
            ),
            ("if (a && (await import(\"./x\")).b) {}", vec![]),
            ("if (!(await import(\"./x\"))) {}", vec![]),
            ("typeof (await import(\"./x\"));", vec![]),
            ("import * as a from \"./x\"; b(a);", vec!["named a"]),
        ] {
            assert_eq!(fates(text), wanted, "{text}");
        }
    }
}
