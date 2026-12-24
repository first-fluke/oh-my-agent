//! What the compiler does not know around a place, so that nobody can say what the place means.
//!
//! Correct code gives no sign that something is missing: where a type is not known it is `any`, and `any`
//! takes every name. So before a place counts as something else, these functions make sure that the types
//! around it are known.

use oma_code_core::Why;

use crate::judge::Judge;
use crate::pinned::{Kind, Part, types};
use crate::program::{File, Reply, Type};
use crate::tree::Node;

/// Functions that are written where somebody takes them.
const INLINE: [Kind; 3] = [
    Kind::FUNCTION_EXPRESSION,
    Kind::ARROW_FUNCTION,
    Kind::METHOD_DECLARATION,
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

/// Why the compiler knows nothing about a type; nothing when it knows it.
pub fn unknown(type_: &Type) -> Option<Why> {
    if !type_.flags.has(types::ANY) {
        return None;
    }
    Some(match type_.intrinsic_name.as_str() {
        "error" | "unresolved" => Why::Missing,
        _ => Why::Untyped,
    })
}

impl Judge<'_> {
    fn unknown_at(&self, file: &File, node: Node) -> Reply<Option<Why>> {
        let type_ = self.checker.type_at(file, node)?;
        Ok(type_.as_ref().and_then(unknown))
    }

    /// Why a type can have something with this name that nobody sees: it is not known, or it takes every
    /// name and what it has there is not known.
    pub(crate) fn vague(&self, type_: &Type, name: &str) -> Reply<Option<Why>> {
        if let Some(why) = unknown(type_) {
            return Ok(Some(why));
        }
        if type_.flags.has(types::UNKNOWN) || self.checker.property(type_, name)?.is_some() {
            return Ok(None);
        }
        let indexes = self.checker.indexes(type_)?;
        Ok(indexes.iter().find_map(|index| unknown(&index.value_type)))
    }

    /// The same for a value out of which the name is taken. Nobody can take one out of `unknown`: there the
    /// compiler has not found the type, because something is missing.
    pub(crate) fn vague_value(&self, type_: &Type, name: &str) -> Reply<Option<Why>> {
        match type_.flags.has(types::UNKNOWN) {
            true => Ok(Some(Why::Undecided)),
            false => self.vague(type_, name),
        }
    }

    /// An object or a function gets its type from what stands around it. Why is that not known?
    pub(crate) fn vague_context(&self, file: &File, node: Node, name: &str) -> Reply<Option<Why>> {
        let mut inner = node;
        loop {
            let can_be_expected = is_expression(inner) || inner.kind() == Kind::JSX_ATTRIBUTES;
            if can_be_expected && let Some(expected) = self.checker.expected_at(file, inner)? {
                let why = unknown(&expected);
                if why == Some(Why::Untyped) && self.is_written(file, inner)? {
                    return Ok(None);
                }
                return match inner == node {
                    true => self.vague(&expected, name),
                    false => Ok(why),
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
                    return self.vague_attribute(file, outer.parent(), name, true);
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

    /// `<Cart total={1} />`: why is it not known what the tag takes? `inside`: it is about something in the
    /// value of an attribute, not about its name.
    pub(crate) fn vague_attribute(
        &self,
        file: &File,
        attributes: Node,
        name: &str,
        inside: bool,
    ) -> Reply<Option<Why>> {
        let tag = attributes.parent().child(Part::TagName);
        if tag.kind() == Kind::IDENTIFIER && tag.text().starts_with(char::is_lowercase) {
            // What an element of HTML takes is declared by a package.
            return Ok(None);
        }
        if let Some(why) = self.unknown_at(file, tag)? {
            return Ok(Some(why));
        }
        match self.checker.expected_at(file, attributes)? {
            None => Ok(Some(Why::Undecided)),
            Some(expected) if inside => Ok(unknown(&expected)),
            Some(expected) => self.vague(&expected, name),
        }
    }

    /// `const { total } = x` and `({ total }) => ...`: why is the type that is taken apart not known?
    pub(crate) fn vague_pattern(
        &self,
        file: &File,
        pattern: Node,
        name: &str,
    ) -> Reply<Option<Why>> {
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
        self.vague_context(file, function, name)
    }
}

fn is_expression(node: Node) -> bool {
    (Kind::ARRAY_LITERAL_EXPRESSION.0..=Kind::SATISFIES_EXPRESSION.0).contains(&node.kind().0)
}

fn is_function(node: Node) -> bool {
    let others = [
        Kind::FUNCTION_DECLARATION,
        Kind::CONSTRUCTOR,
        Kind::GET_ACCESSOR,
        Kind::SET_ACCESSOR,
    ];
    INLINE.contains(&node.kind()) || others.contains(&node.kind())
}

/// Does this function get its type from what stands around it? A method of a class does not.
fn is_inline(function: Node) -> bool {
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
