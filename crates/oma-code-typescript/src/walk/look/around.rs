//! What stands around an expression and says of which type it should be.

use super::forms::{Form, called};
use super::{FUNCTIONS, HANDING_ON, Look, is_const, is_element, is_inline};
use crate::pinned::{Kind, Part};
use crate::program::Reply;
use crate::property::is_exports;
use crate::role::key;
use crate::tree::Node;
use crate::walk::compare::is_known;
use crate::walk::{Choice, Lack, Step};

/// What is expected of one of these is expected of a part of it.
const THROUGH: [Kind; 9] = [
    Kind::ARRAY_LITERAL_EXPRESSION,
    Kind::AWAIT_EXPRESSION,
    Kind::CONDITIONAL_EXPRESSION,
    Kind::JSX_EXPRESSION,
    Kind::NON_NULL_EXPRESSION,
    Kind::PARENTHESIZED_EXPRESSION,
    Kind::SHORTHAND_PROPERTY_ASSIGNMENT,
    Kind::SPREAD_ASSIGNMENT,
    Kind::SPREAD_ELEMENT,
];

impl<'l> Look<'l, '_> {
    /// What stands around an expression can expect something of it. Does it?
    pub fn around(&mut self, node: Node<'l>) -> Reply<bool> {
        let mut inner = node;
        let mut is_expected = false;
        loop {
            let outer = inner.parent();
            let type_ = outer.child(Part::Type);
            match outer.kind() {
                Kind::CALL_EXPRESSION | Kind::NEW_EXPRESSION => {
                    // Whoever asks for a function wants to know what it takes.
                    let kind = Some(node.kind()).filter(|kind| FUNCTIONS.contains(kind));
                    self.takes_it(outer, inner, kind.filter(|_| inner == node))?;
                    return Ok(true);
                }
                Kind::TEMPLATE_SPAN => {
                    let call = outer.parent().parent();
                    let is_tagged = call.kind() == Kind::TAGGED_TEMPLATE_EXPRESSION;
                    if is_tagged {
                        self.takes_it(call, inner, None)?;
                    }
                    return Ok(is_tagged);
                }
                Kind::AS_EXPRESSION | Kind::TYPE_ASSERTION_EXPRESSION if is_const(type_) => {}
                // It gives back the value with its own type, and the next one asks for something, too.
                Kind::SATISFIES_EXPRESSION => {
                    self.names(type_);
                    is_expected = true;
                }
                Kind::AS_EXPRESSION
                | Kind::TYPE_ASSERTION_EXPRESSION
                | Kind::EXPORT_ASSIGNMENT
                | Kind::VARIABLE_DECLARATION => {
                    self.names(type_);
                    return Ok(is_expected || !type_.is_missing());
                }
                Kind::PARAMETER | Kind::PROPERTY_DECLARATION => {
                    self.names(type_);
                    let is_open = type_.is_missing() && is_inline(outer.parent());
                    if is_open {
                        // `run((cart = { total: 1 }) => cart)`
                        self.go(Step::Around, outer.parent());
                    }
                    return Ok(is_expected || is_open || !type_.is_missing());
                }
                Kind::RETURN_STATEMENT | Kind::YIELD_EXPRESSION | Kind::ARROW_FUNCTION => {
                    let around = std::iter::once(outer).chain(outer.above());
                    let mut functions = around.filter(|at| FUNCTIONS.contains(&at.kind()));
                    let function = functions.next().unwrap_or(outer.missing());
                    let result = function.child(Part::Type);
                    self.names(result);
                    if !result.is_missing() || !is_inline(function) {
                        return Ok(is_expected || !result.is_missing());
                    }
                    inner = function;
                    continue;
                }
                Kind::JSX_ATTRIBUTE => {
                    let name = outer.child(Part::Name).text().into_owned();
                    let expected = Step::Expected(self.at(outer.parent()), name);
                    self.seen.next.push(expected);
                    self.go(Step::Inside, outer.parent());
                    self.tag(outer.parent().parent())?;
                    return Ok(true);
                }
                // `<Load>{(cart) => cart.total}</Load>`
                Kind::JSX_ELEMENT => {
                    let tag = outer.child(Part::OpeningElement);
                    let attributes = tag.child(Part::Attributes);
                    let expected = Step::Expected(self.at(attributes), "children".to_owned());
                    self.seen.next.push(expected);
                    self.go(Step::Inside, attributes);
                    self.tag(tag)?;
                    return Ok(true);
                }
                // `module.exports = { total }`
                Kind::BINARY_EXPRESSION if is_exports(outer.child(Part::Left)) => return Ok(false),
                Kind::BINARY_EXPRESSION => {
                    // Also for `({ total } = cart)`: there it is the pattern that takes something. But
                    // `ok && { total: 1 }` says nothing about the object.
                    let through = [Kind::COMMA_TOKEN, Kind::AMPERSAND_AMPERSAND_TOKEN];
                    let operator = outer.child(Part::OperatorToken).kind();
                    if HANDING_ON.contains(&operator) && !through.contains(&operator) {
                        let is_left = outer.child(Part::Left) == inner;
                        let other = if is_left { Part::Right } else { Part::Left };
                        self.names(outer.child(other));
                        is_expected = true;
                    }
                }
                Kind::PROPERTY_ASSIGNMENT => {
                    let name = key(outer).text().into_owned();
                    let expected = Step::Expected(self.at(outer.parent()), name);
                    self.seen.next.push(expected);
                }
                Kind::OBJECT_LITERAL_EXPRESSION => self.expected_method(inner),
                // `({ show = (cart) => cart.total }: Views)`
                Kind::BINDING_ELEMENT => {
                    self.go(Step::Declared, outer);
                    return Ok(true);
                }
                // `<Load {...{ show: (cart) => cart.total }} />`
                Kind::JSX_SPREAD_ATTRIBUTE => {
                    self.go(Step::Inside, outer.parent());
                    self.tag(outer.parent().parent())?;
                    return Ok(true);
                }
                // `for ({ total } of carts)`: only the whole project says what the list holds, but not what other files add
                // to a type there.
                Kind::FOR_OF_STATEMENT | Kind::FOR_IN_STATEMENT => {
                    self.names(outer.child(Part::Expression));
                    self.seen.lacks.push(Lack::Unknown);
                    return Ok(true);
                }
                kind if THROUGH.contains(&kind) => {}
                _ => return Ok(is_expected),
            }
            inner = outer;
        }
    }

    /// `{ total() {} }`: the property of the object says what is expected of the function.
    fn expected_method(&mut self, function: Node<'l>) {
        let object = function.parent();
        let methods = [
            Kind::METHOD_DECLARATION,
            Kind::GET_ACCESSOR,
            Kind::SET_ACCESSOR,
        ];
        if methods.contains(&function.kind()) && object.kind() == Kind::OBJECT_LITERAL_EXPRESSION {
            let name = key(function).text().into_owned();
            let expected = Step::Expected(self.at(object), name);
            self.seen.next.push(expected);
        }
    }

    /// A function that is called says what it takes. What else it is given, and what is expected of its result,
    /// can decide about that. `function` says that only what the value itself takes is asked for.
    fn takes_it(&mut self, call: Node<'l>, value: Node<'l>, function: Option<Kind>) -> Reply<()> {
        if call.child(Part::Expression) == value {
            // `((cart) => cart.total)(first)`
            self.given(call, value);
            return Ok(());
        }
        self.seen.is_given = true;
        self.function(called(call));
        let written = call.child(Part::TypeArguments);
        self.names(written);
        let forms = self.forms(call)?;
        let settled = number(call, value).and_then(|number| forms.settled(number, function));
        if let Some(parameters) = settled {
            self.on(parameters.into_iter().map(Step::Declared));
            return Ok(());
        }
        if forms.is_open(written, Form::is_generic) {
            self.choose(forms.choice());
            self.given(call, value);
            self.fits(call, &forms)?;
            self.go(Step::Around, call);
            if !FUNCTIONS.contains(&value.kind()) {
                self.go(Step::Inside, value);
            }
        }
        self.takes(&forms);
        Ok(())
    }

    /// What the component of a tag takes.
    pub fn tag(&mut self, tag: Node<'l>) -> Reply<()> {
        self.seen.is_given = true;
        let name = tag.child(Part::TagName);
        let written = tag.child(Part::TypeArguments);
        self.names(written);
        if is_element(name) {
            match self.checker.symbol_at(self.file, name.end() - 1)? {
                Some(_) => self.names(name),
                None => self.untold(Lack::Tag(name.text().into_owned()))?,
            }
            return Ok(());
        }
        self.names(name);
        let forms = self.forms(tag)?;
        if forms.is_open(written, Form::is_generic) {
            // Only the types for tags say that the tag takes what stands in it, and how.
            let has_more = tag.kind() == Kind::JSX_OPENING_ELEMENT;
            let is_told =
                !has_more || is_known(self.checker.type_at(self.file, tag.parent())?.as_ref());
            self.choose(if is_told {
                forms.choice()
            } else {
                Choice::Here
            });
            self.fits(tag, &forms)?;
            self.go(Step::Inside, tag.child(Part::Attributes));
            self.given(tag, tag.missing());
            if tag.kind() == Kind::JSX_OPENING_ELEMENT {
                self.go(Step::Element, tag.parent());
            }
        }
        self.takes(&forms);
        Ok(())
    }
}

/// The number of the argument that this value is. Behind `...carts` nobody knows it.
fn number(call: Node, value: Node) -> Option<usize> {
    let given: Vec<_> = call.child(Part::Arguments).children().collect();
    let number = given.iter().position(|one| *one == value)?;
    let mut before = given[..=number].iter();
    let is_clear = before.all(|one| one.kind() != Kind::SPREAD_ELEMENT);
    is_clear.then_some(number)
}
