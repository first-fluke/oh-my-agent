//! What stands around an expression and says of which type it should be.

use super::forms::{Form, called, naming};
use super::{FUNCTIONS, HANDING_ON, Look, extended, is_const, is_element, is_inline, plain};
use crate::pinned::{Kind, Part};
use crate::program::{Reply, Signature, Type};
use crate::property::is_exports;
use crate::role::{is_pattern, spelled};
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
        self.yields(node);
        loop {
            let outer = inner.parent();
            let type_ = outer.child(Part::Type);
            match outer.kind() {
                // `(() => ({ total: 1 }))()`: the function gives back what is expected of the call.
                Kind::CALL_EXPRESSION
                    if outer.child(Part::Expression) == inner
                        && plain(inner) != node
                        && FUNCTIONS.contains(&plain(inner).kind()) => {}
                Kind::CALL_EXPRESSION | Kind::NEW_EXPRESSION => {
                    // Whoever asks for a function wants to know what it takes, or what `yield` gives back in it.
                    let is_plain = node.child(Part::AsteriskToken).is_missing();
                    let kind = Some(node.kind()).filter(|kind| FUNCTIONS.contains(kind));
                    self.takes_it(outer, inner, kind.filter(|_| inner == node && is_plain))?;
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
                    self.yields(function);
                    inner = function;
                    continue;
                }
                Kind::JSX_ATTRIBUTE => {
                    // Also `on:done` in `<Load on:done={(cart) => cart.total} />`.
                    let name = outer.child(Part::Name).source().to_owned();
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
                // `({ cart: { total } } = shop)`
                Kind::PROPERTY_ASSIGNMENT | Kind::SHORTHAND_PROPERTY_ASSIGNMENT
                    if is_pattern(outer.parent()) =>
                {
                    let name = spelled(outer);
                    let taken = Step::Taken(self.at(outer.parent()), name);
                    self.seen.next.push(taken);
                    self.by_entry(outer);
                }
                Kind::PROPERTY_ASSIGNMENT => {
                    let name = spelled(outer);
                    let expected = Step::Expected(self.at(outer.parent()), name);
                    self.seen.next.push(expected);
                    self.by_entry(outer);
                }
                Kind::OBJECT_LITERAL_EXPRESSION => self.expected_method(inner),
                // `@((show, context) => …) show() {}`
                Kind::DECORATOR => {
                    self.go(Step::Declared, outer.parent());
                    self.go(Step::Parameters, outer.parent());
                    return Ok(true);
                }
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
            let name = spelled(function);
            let expected = Step::Expected(self.at(object), name);
            self.seen.next.push(expected);
            self.by_entry(function);
        }
    }

    /// A function that is called says what it takes. What else it is given, and what is expected of its result,
    /// can decide about that. `function` says that only what the value itself takes is asked for.
    fn takes_it(&mut self, call: Node<'l>, value: Node<'l>, function: Option<Kind>) -> Reply<()> {
        if call.child(Part::Expression) == value {
            // `((cart) => cart.total)(first)`
            self.given(call, value);
            // `hold({ total: 1 })()`: the function gives back what is expected of the call.
            self.go(Step::Around, call);
            return Ok(());
        }
        self.seen.is_given = true;
        let by = naming(call);
        self.function(called(by));
        if FUNCTIONS.contains(&called(by).kind()) {
            // `((cart) => cart)({ total: 1 })`: the cart has the type of the object, and something is expected of that.
            self.go(Step::Around, call);
        }
        let written = by.child(Part::TypeArguments);
        self.names(written);
        let mut forms = self.forms(by)?;
        self.makers(by, &mut forms)?;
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
        if forms.all.iter().any(Form::makes) {
            self.by_member(tag)?;
        }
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

    /// A class says with one of its members what its tag takes. Only the types for tags say with which one. As long as these
    /// are missing, the compiler goes by what the constructor takes first.
    fn by_member(&mut self, tag: Node<'l>) -> Reply<()> {
        let name = tag.child(Part::TagName);
        let class = self.checker.type_at(self.file, name)?;
        let makers = self.functions(tag, class)?;
        let made = makers
            .first()
            .map_or(Ok(None), |maker| self.checker.result(maker))?;
        let mut said = Vec::new();
        for taking in TAKING {
            said.extend(self.property(made.clone(), taking, None)?);
        }
        let said = said.first();
        let mut is_same = true;
        for maker in &makers {
            is_same &= match said {
                Some(said) => {
                    let taken = self.checker.parameters(maker)?.into_iter().next();
                    let taken = taken.map_or(Ok(None), |taken| self.checker.type_of(&taken))?;
                    taken == self.checker.type_of(said)?
                }
                None => self.is_as_above(maker, made.as_ref())?,
            };
        }
        let whole = match tag.kind() {
            Kind::JSX_OPENING_ELEMENT => tag.parent(),
            _ => tag,
        };
        let is_told = said.is_some() && is_known(self.checker.type_at(self.file, whole)?.as_ref());
        if !is_same && !is_told && !self.checker.has_everything() {
            self.untold(Lack::Tag(name.text().into_owned()))?;
        }
        Ok(())
    }

    /// The class that has this member is missing, as for `class Show extends Component<Props>`. Does the constructor take
    /// the same as is given to that class?
    fn is_as_above(&self, maker: &Signature, made: Option<&Type>) -> Reply<bool> {
        let Some(maker) = &maker.declaration else {
            return Ok(true);
        };
        let file = self.checker.file_by(maker.file())?;
        let mut parts = file.node(maker).children();
        let taken = parts.find(|part| part.kind() == Kind::PARAMETER);
        let taken = taken.map_or("", |taken| taken.child(Part::Type).source());
        let class = made.map_or(Ok(None), |made| self.checker.symbol_of(made))?;
        for declared in class.map_or(Vec::new(), |class| class.declarations) {
            let there = self.checker.file_by(declared.file())?;
            let is_same = extended(there.node(&declared)).all(|above| {
                let given = above.child(Part::TypeArguments).children().next();
                declared.file() == maker.file() && given.map_or("", Node::source) == taken
            });
            if !is_same {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

/// The member of a class that says what its tag takes, in React and in Vue.
const TAKING: [&str; 2] = ["props", "$props"];

/// The number of the argument that this value is. Behind `...carts` nobody knows it.
fn number(call: Node, value: Node) -> Option<usize> {
    let given: Vec<_> = call.child(Part::Arguments).children().collect();
    let number = given.iter().position(|one| *one == value)?;
    let mut before = given[..=number].iter();
    let is_clear = before.all(|one| one.kind() != Kind::SPREAD_ELEMENT);
    is_clear.then_some(number)
}
