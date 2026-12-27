//! What the compiler does not know around a place, so that nobody can say what the place means.
//!
//! Correct code gives no sign that something is missing: where a type is not known it is `any`, and `any`
//! takes every name. So before a place counts as something else, these functions make sure that the types
//! around it are known.

use std::collections::BTreeSet;

use oma_code_core::{Refusal, Why};

use crate::graph::Graph;
use crate::judge::{Judge, Places, Verdict, member};
use crate::pinned::{Kind, Part, types};
use crate::program::{Checker, File, Handle, Reply, Type};
use crate::role::key;
use crate::tree::Node;
use crate::walk::{Behind, Lack, Walk};
use crate::ways::Ways;

/// Functions that are written where somebody takes them.
const INLINE: [Kind; 3] = [
    Kind::FUNCTION_EXPRESSION,
    Kind::ARROW_FUNCTION,
    Kind::METHOD_DECLARATION,
];

/// What is expected of one of these is expected of what stands in it.
const SAME: [Kind; 5] = [
    Kind::PROPERTY_ASSIGNMENT,
    Kind::SPREAD_ASSIGNMENT,
    Kind::PARENTHESIZED_EXPRESSION,
    Kind::CONDITIONAL_EXPRESSION,
    Kind::JSX_EXPRESSION,
];

/// Expressions and their parts that hand on what is inside of them.
const THROUGH: [Kind; 15] = [
    Kind::PROPERTY_ASSIGNMENT,
    Kind::SHORTHAND_PROPERTY_ASSIGNMENT,
    Kind::OBJECT_LITERAL_EXPRESSION,
    Kind::ARRAY_LITERAL_EXPRESSION,
    Kind::PARENTHESIZED_EXPRESSION,
    Kind::CONDITIONAL_EXPRESSION,
    Kind::SPREAD_ASSIGNMENT,
    Kind::SPREAD_ELEMENT,
    Kind::NON_NULL_EXPRESSION,
    Kind::AWAIT_EXPRESSION,
    Kind::JSX_EXPRESSION,
    Kind::METHOD_DECLARATION,
    Kind::FUNCTION_EXPRESSION,
    Kind::TEMPLATE_EXPRESSION,
    Kind::TEMPLATE_SPAN,
];

/// What stands directly in one of these gets its type from nowhere else.
const ALONE: [Kind; 6] = [
    Kind::EXPRESSION_STATEMENT,
    Kind::SOURCE_FILE,
    Kind::BLOCK,
    Kind::EXPORT_ASSIGNMENT,
    Kind::CLASS_DECLARATION,
    Kind::CLASS_EXPRESSION,
];

/// Has a type something with a name?
#[derive(Debug, Clone, Copy, PartialEq)]
enum Has {
    Yes,
    No,
    /// It is `null` or `undefined`, and nobody asks those.
    Nothing,
    Unknown(Why),
}

/// Why the compiler knows nothing about a type; nothing when it knows it.
pub fn unknown(type_: &Type) -> Option<Why> {
    if !type_.flags.has(types::ANY) {
        return None;
    }
    Some(match type_.intrinsic_name() {
        "error" | "unresolved" => Why::Missing,
        _ => Why::Untyped,
    })
}

/// Does the compiler know nothing about this type because it has not found what stands there?
pub fn is_missing(type_: &Type) -> bool {
    unknown(type_) == Some(Why::Missing)
}

/// See [`Judge::is_moved`].
pub const MOVED: &str = "what this means depends on which file the compiler reads first";

/// Do these two stand in a file of the repository and in one of a package, and nobody knows which one comes first? In
/// the whole project a file that is not loaded here can import the package, and then that comes sooner than here, but
/// never later. So when it comes first here, it does so there, too. For that the files here have to be in the right
/// order, see [`Graph::arrange`]. The library always comes first.
pub fn can_change_places(checker: Checker, pair: &[Handle; 2]) -> Reply<bool> {
    let [one, other] = pair;
    let is_own = |one: &Handle| checker.path(one.file()).is_some();
    let (own, package) = match (is_own(one), is_own(other)) {
        (true, false) => (one, other),
        (false, true) => (other, one),
        _ => return Ok(false),
    };
    if checker.is_built_in(package.file()) {
        return Ok(false);
    }
    let before = |one: &Handle| checker.files_before(one.file());
    let is_first = before(package)
        .zip(before(own))
        .is_some_and(|(package, own)| package < own);
    Ok(!is_first || checker.project().order.is_empty())
}

impl Judge<'_> {
    /// Does the compiler take something at this place only because of the order in which it has read the files, and can
    /// that be another one in the project of the place? Several projects are looked at together, and each has its own.
    ///
    /// # Errors
    /// The question is over.
    pub fn is_moved(
        &self,
        graph: &Graph,
        place: &Handle,
        behind: &Behind,
    ) -> Result<bool, Refusal> {
        let checker = self.checker;
        let Some(at) = checker.path(place.file()) else {
            return Ok(false);
        };
        if behind.ordered().next().is_none() {
            return Ok(false);
        }
        let files = checker.find(|| {
            let file = checker.file_by(place.file())?;
            let name = file.node(place).text();
            // The place can lead to a key, and that one to a member of a type. But all of them have the same name.
            let ordered = behind.ordered();
            let ordered = ordered.filter(|one| one.counts(|member| member.name == name));
            let pairs: Vec<_> = ordered.map(|one| &one.both).collect();
            for pair in &pairs {
                if can_change_places(checker, pair)? {
                    return Ok(None);
                }
            }
            let is_own = |one: &Handle| checker.path(one.file()).is_some();
            let mut found = BTreeSet::new();
            if !pairs.iter().any(|pair| pair.iter().all(is_own)) {
                return Ok(Some(found));
            }
            let files = pairs.iter().flat_map(|pair| pair.iter().map(Handle::file));
            for file in files.chain(behind.files()) {
                if let Some(path) = checker.path(file) {
                    let Some(place) = checker.files_before(file) else {
                        return Ok(None);
                    };
                    found.insert((place, path));
                }
            }
            Ok(Some(found))
        })?;
        let Ok(Some(files)) = files else {
            return Ok(true);
        };
        let files: Vec<_> = files.into_iter().map(|(_, file)| file).collect();
        let elsewhere = checker.project().elsewhere();
        Ok(!files.is_empty() && !graph.is_in_order(elsewhere, at, &files)?)
    }

    /// Where the compiler takes one of several ways, like one form of a function, and lacks something that
    /// decides which one, it takes a wrong one without a word. So what it says about a member counts only
    /// when nothing of that is missing.
    ///
    /// With everything nothing is, and then only those places are looked at that were [`MOVED`] before, or that are
    /// [`Verdict::Unsaid`].
    ///
    /// # Errors
    /// The question is over.
    pub fn doubt(
        &self,
        (graph, ways): (&Graph, &Ways),
        places: &Places,
        moved: &Places,
        verdicts: &mut [Verdict],
    ) -> Result<(), Refusal> {
        let is_unsaid = |verdict: &Verdict| matches!(verdict, Verdict::Unsaid(_));
        let is_known = self.is_complete && moved.is_empty() && !verdicts.iter().any(is_unsaid);
        if is_known || !self.subject.is_member && !self.names.as_property {
            return Ok(());
        }
        let mut left = verdicts;
        let (mut asked, mut handles) = (Vec::new(), Vec::new());
        for (path, places) in places {
            let (own, others) = left.split_at_mut(places.len());
            left = others;
            let moved = moved.get(path);
            let places = places.iter().zip(own).filter_map(|(at, verdict)| {
                let is_moved = moved.is_some_and(|moved| moved.contains(at));
                let is_known = self.is_complete && !is_moved && !is_unsaid(verdict);
                let is_open = matches!(verdict, Verdict::Open(..) | Verdict::Failed(_));
                (!is_known && !is_open).then_some((at, is_moved, verdict))
            });
            let mut places = places.peekable();
            if places.peek().is_none() {
                continue;
            }
            let Ok(file) = self.checker.find(|| self.checker.file(path))? else {
                continue;
            };
            for (at, is_moved, verdict) in places {
                if let Verdict::Undeclared(names) | Verdict::Unsaid(names) = &*verdict {
                    handles.extend(names.iter().cloned());
                }
                let Some(name) = member(&file, at, self.names.kin.as_ref().map(|_| graph)) else {
                    continue;
                };
                // What no module passes on by this name is no property of one, whatever its type is.
                if self.subject.is_member || self.names.is_public(&name.text()) {
                    asked.push((Handle::new(&file, name), is_moved, verdict));
                }
            }
        }
        handles.extend(asked.iter().map(|(handle, ..)| handle.clone()));
        let mut walk = Walk::new(ways).with_kin(self.names.kin.clone());
        walk.go(self.checker, &handles)?;
        for (handle, is_moved, verdict) in asked {
            let behind = walk.behind(&handle);
            verdict.unless_missing(behind.has_more(self.checker, self.is_complete));
            if verdict.is_open() || self.is_complete && !is_moved {
                continue;
            }
            let is_unknown = behind.lacks().any(|lack| *lack == Lack::Unknown);
            if !self.is_complete && (behind.is_chosen || is_unknown) {
                let message = "what decides the type here is not loaded";
                *verdict = Verdict::Open(Why::Missing, message);
            } else if let Verdict::Undeclared(names) = verdict
                && !self.is_complete
                && !names.iter().all(|name| walk.behind(name).is_undeclared())
            {
                let message = "something that can declare this name is not loaded";
                *verdict = Verdict::Open(Why::Missing, message);
            } else if self.is_moved(graph, &handle, &behind)? {
                *verdict = Verdict::Open(Why::Undecided, MOVED);
            }
        }
        Ok(())
    }
}

/// Looks for them in a project that is loaded.
#[derive(Clone, Copy)]
pub struct Doubts<'c> {
    pub checker: Checker<'c>,
    /// Can something that holds for everyone add to what is in the library, like a list or an element like
    /// `<div>`?
    pub for_everyone: bool,
}

impl Doubts<'_> {
    fn unknown_at(&self, file: &File, node: Node) -> Reply<Option<Why>> {
        let type_ = self.checker.type_at(file, node)?;
        Ok(type_.as_ref().and_then(unknown))
    }

    /// Why a type can have something with this name that nobody sees. It is not known. Or it takes every name,
    /// and what it has there is not known. Or it has nothing with this name: correct code asks for nothing
    /// that is not there, so something is missing. The compiler says it nowhere: when `Model` is not known,
    /// `interface Cart extends Model<Priced>` just has nothing of `Priced`.
    fn vague(&self, type_: &Type, name: &str, is_key: bool) -> Reply<Option<Why>> {
        let parts = self
            .checker
            .each(type_, |part| self.vague_part(part, name, is_key))?;
        if let Some(why) = parts.iter().find_map(|part| match part {
            Has::Unknown(why) => Some(*why),
            _ => None,
        }) {
            return Ok(Some(why));
        }
        // `pet.name` needs it in both parts of `Cat | Dog`, `{ name: "" }` only in one.
        let is_missing = parts.contains(&Has::No) && !(is_key && parts.contains(&Has::Yes));
        Ok(is_missing.then_some(Why::Missing))
    }

    /// Has a type something with this name? Nothing for a union that does not have it as a whole.
    fn vague_part(&self, part: &Type, name: &str, is_key: bool) -> Reply<Option<Has>> {
        if let Some(why) = unknown(part) {
            return Ok(Some(Has::Unknown(why)));
        }
        if part.flags.has(types::UNDEFINED) || part.flags.has(types::NULL) {
            return Ok(Some(Has::Nothing));
        }
        if part.flags.has(types::UNKNOWN) || self.checker.property(part, name)?.is_some() {
            return Ok(Some(Has::Yes));
        }
        if part.flags.has(types::UNION) {
            return Ok(None);
        }
        let indexes = self.checker.indexes(part)?;
        if let Some(why) = indexes.iter().find_map(|index| unknown(&index.value_type)) {
            return Ok(Some(Has::Unknown(why)));
        }
        let mut indexes = indexes.iter();
        // The small library has only a few of the names that a list has.
        let takes_it = indexes.any(|index| !self.for_everyone || index.fits(name));
        Ok(Some(
            match takes_it || is_key && self.takes_every_key(part)? {
                true => Has::Yes,
                false => Has::No,
            },
        ))
    }

    /// `{}` and `object` take every key. An interface without properties can have lost them.
    fn takes_every_key(&self, type_: &Type) -> Reply<bool> {
        if self.checker.has_properties(type_)? {
            return Ok(false);
        }
        let symbol = self.checker.symbol_of(type_)?;
        let is_declared = symbol.is_some_and(|symbol| {
            let mut declarations = symbol.declarations.iter();
            declarations.any(|one| one.kind() == Kind::INTERFACE_DECLARATION)
        });
        Ok(!is_declared)
    }

    /// Why is it not known what this name is in a value? Nobody can take one out of `unknown`: there the
    /// compiler has not found the type, because something is missing.
    pub fn vague_value(&self, type_: &Type, name: &str) -> Reply<Option<Why>> {
        match type_.flags.has(types::UNKNOWN) {
            true => Ok(Some(Why::Undecided)),
            false => self.vague(type_, name, false),
        }
    }

    /// Why is it not known what this name is in a default value of a pattern, as in
    /// `({ cart: { total = 0 } = {} } = bills)`? An empty object or fallback without this property is
    /// normal there; only `any`, `unknown`, or an index of `any` leaves it open.
    pub fn vague_default(&self, type_: &Type, name: &str) -> Reply<Option<Why>> {
        if type_.flags.has(types::UNKNOWN) {
            return Ok(Some(Why::Undecided));
        }
        let parts = self
            .checker
            .each(type_, |part| self.vague_part(part, name, true))?;
        Ok(parts.iter().find_map(|part| match part {
            Has::Unknown(why) => Some(*why),
            _ => None,
        }))
    }

    /// An object or a function gets its type from what stands around it. Why is that not known? `name` is the
    /// key of the object that it is about.
    pub fn vague_context(&self, file: &File, node: Node, name: Option<&str>) -> Reply<Option<Why>> {
        let mut inner = node;
        // What the type around must have, so that something is expected here: further out this is the key
        // that leads to the object.
        let mut name = name.map(str::to_owned);
        loop {
            let others = [Kind::JSX_ATTRIBUTES, Kind::IDENTIFIER];
            let can_be_expected = is_expression(inner) || others.contains(&inner.kind());
            if can_be_expected && let Some(expected) = self.checker.expected_at(file, inner)? {
                let why = unknown(&expected);
                if why == Some(Why::Untyped) && self.is_written(file, inner)? {
                    return Ok(None);
                }
                return match name {
                    Some(name) => self.vague(&expected, &name, true),
                    None => Ok(why),
                };
            }
            let mut outer = inner.parent();
            match outer.kind() {
                Kind::RETURN_STATEMENT => {
                    let Some(function) = outer.above().find(|at| is_function(*at)) else {
                        return Ok(None);
                    };
                    if !is_inline(function) {
                        return Ok(None);
                    }
                    outer = function;
                }
                // `({ total } = something)`
                Kind::BINARY_EXPRESSION if outer.child(Part::Left) == inner => {
                    return self.unknown_at(file, outer.child(Part::Right));
                }
                Kind::JSX_ATTRIBUTE => {
                    let name = outer.child(Part::Name).text();
                    return self.vague_attribute(file, outer.parent(), &name);
                }
                // `<Load from={load}>{({ total }) => total}</Load>`: only the component knows it.
                Kind::JSX_ELEMENT => {
                    let tag = outer.child(Part::OpeningElement).child(Part::TagName);
                    return self.unknown_at(file, tag);
                }
                Kind::PROPERTY_ASSIGNMENT
                | Kind::SHORTHAND_PROPERTY_ASSIGNMENT
                | Kind::SPREAD_ASSIGNMENT
                | Kind::JSX_EXPRESSION
                | Kind::METHOD_DECLARATION => {}
                _ if is_expression(outer) => {}
                _ => return Ok(None),
            }
            name = match outer.kind() {
                Kind::OBJECT_LITERAL_EXPRESSION if inner.kind() != Kind::SPREAD_ASSIGNMENT => {
                    Some(key(inner).text().into_owned())
                }
                kind if SAME.contains(&kind) => name,
                _ => None,
            };
            inner = outer;
        }
    }

    /// Is it `any` because somebody wrote that, as in `x as any` or `JSON.stringify(value: any)`, and not
    /// because something is missing?
    fn is_written(&self, file: &File, node: Node) -> Reply<bool> {
        let through = [
            Kind::PROPERTY_ASSIGNMENT,
            Kind::OBJECT_LITERAL_EXPRESSION,
            Kind::ARRAY_LITERAL_EXPRESSION,
            Kind::PARENTHESIZED_EXPRESSION,
            Kind::CONDITIONAL_EXPRESSION,
            Kind::SPREAD_ASSIGNMENT,
        ];
        let (mut inner, mut outer) = (node, node.parent());
        while through.contains(&outer.kind()) {
            (inner, outer) = (outer, outer.parent());
        }
        match outer.kind() {
            Kind::AS_EXPRESSION | Kind::SATISFIES_EXPRESSION | Kind::TYPE_ASSERTION_EXPRESSION => {
                Ok(true)
            }
            Kind::VARIABLE_DECLARATION | Kind::PROPERTY_DECLARATION | Kind::PARAMETER => {
                Ok(!outer.child(Part::Type).is_missing())
            }
            Kind::CALL_EXPRESSION | Kind::NEW_EXPRESSION => {
                let called = outer.child(Part::Expression);
                Ok(called != inner && self.unknown_at(file, called)?.is_none())
            }
            _ => Ok(false),
        }
    }

    /// `<Cart total={1} />`: why is it not known whether the tag takes something with this name?
    pub fn vague_attribute(&self, file: &File, attributes: Node, name: &str) -> Reply<Option<Why>> {
        let tag = attributes.parent().child(Part::TagName);
        if is_of_element(attributes) {
            // What an element like `<div>` takes is declared by a package. Only what holds for everyone can
            // add to it.
            if !self.for_everyone {
                return Ok(None);
            }
        } else if let Some(why) = self.unknown_at(file, tag)? {
            return Ok(Some(why));
        }
        match self.checker.expected_at(file, attributes)? {
            None => Ok(Some(Why::Undecided)),
            Some(expected) => self.vague(&expected, name, true),
        }
    }

    /// `const { total } = x` and `({ total }) => ...`: why is the type that is taken apart not known?
    pub fn vague_pattern(&self, file: &File, pattern: Node, name: &str) -> Reply<Option<Why>> {
        let taken = self.checker.type_at(file, pattern)?;
        if let Some(taken) = &taken
            && let Some(why) = self.vague_value(taken, name)?
        {
            return Ok(Some(why));
        }
        let mut whole = pattern;
        while whole.parent().kind() == Kind::BINDING_ELEMENT {
            whole = whole.parent().parent();
        }
        let parameter = whole.parent();
        let function = parameter.parent();
        if parameter.kind() != Kind::PARAMETER
            || !parameter.child(Part::Type).is_missing()
            || !INLINE.contains(&function.kind())
        {
            return Ok(None);
        }
        // When nobody tells the compiler a type for a parameter it makes one from the pattern.
        let found = match &taken {
            Some(taken) => self.checker.property(taken, name)?,
            None => None,
        };
        let is_made_up = found.is_some_and(|found| found.declarations.is_empty());
        if is_made_up && is_given(function) {
            return Ok(Some(Why::Undecided));
        }
        self.vague_context(file, function, None)
    }
}

/// Does this name stand in a tag, for an element like `<div>`? All others are variables.
pub fn is_element(name: Node) -> bool {
    let tags = [
        Kind::JSX_OPENING_ELEMENT,
        Kind::JSX_CLOSING_ELEMENT,
        Kind::JSX_SELF_CLOSING_ELEMENT,
    ];
    let text = name.text();
    let is_plain = text.starts_with(|first: char| first.is_ascii_lowercase()) || text.contains('-');
    name.kind() == Kind::IDENTIFIER && tags.contains(&name.parent().kind()) && is_plain
}

/// Are these the attributes of one?
pub fn is_of_element(attributes: Node) -> bool {
    is_element(attributes.parent().child(Part::TagName))
}

fn is_expression(node: Node) -> bool {
    (Kind::ARRAY_LITERAL_EXPRESSION.0..=Kind::SATISFIES_EXPRESSION.0).contains(&node.kind().0)
}

pub fn is_function(node: Node) -> bool {
    let others = [
        Kind::FUNCTION_DECLARATION,
        Kind::CONSTRUCTOR,
        Kind::GET_ACCESSOR,
        Kind::SET_ACCESSOR,
    ];
    INLINE.contains(&node.kind()) || others.contains(&node.kind())
}

/// Does this function get its type from what stands around it? A method of a class does not.
pub fn is_inline(function: Node) -> bool {
    let of_object = function.parent().kind() == Kind::OBJECT_LITERAL_EXPRESSION;
    INLINE.contains(&function.kind()) && (function.kind() != Kind::METHOD_DECLARATION || of_object)
}

/// Is this function, or the object it stands in, given to somebody who can say what it takes?
/// `const f = ({ total }) => total` is not.
fn is_given(function: Node) -> bool {
    for outer in function.above() {
        let declares = [Kind::VARIABLE_DECLARATION, Kind::PROPERTY_DECLARATION];
        if declares.contains(&outer.kind()) {
            return !outer.child(Part::Type).is_missing();
        }
        if ALONE.contains(&outer.kind()) {
            return false;
        }
        if !THROUGH.contains(&outer.kind()) {
            return true;
        }
    }
    false
}
