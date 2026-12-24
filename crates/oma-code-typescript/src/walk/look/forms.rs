//! How the functions are written that a call can mean.

use std::rc::Rc;

use super::{FUNCTIONS, plain};
use crate::class::is_class;
use crate::pinned::{Kind, Part};
use crate::program::{File, Handle};
use crate::tree::Node;
use crate::walk::guards::{WHOLE, is_constructor};

/// A function, or a class: `new Cart(…)` is a cart, whichever constructor makes it.
pub struct Form {
    file: Rc<File>,
    at: u32,
}

impl Form {
    pub fn new(file: &Rc<File>, node: Node) -> Self {
        Self {
            file: file.clone(),
            at: node.index(),
        }
    }

    fn node(&self) -> Node<'_> {
        self.file.tree.node(self.at)
    }

    fn result(&self) -> Node<'_> {
        self.node().child(Part::Type)
    }

    pub fn handle(&self) -> Handle {
        Handle::new(&self.file, self.node())
    }

    /// It has type parameters, so each value that it is given can say something about the other ones.
    pub fn is_generic(&self) -> bool {
        let mut parts = self.node().children();
        parts.any(|one| one.kind() == Kind::TYPE_PARAMETER)
    }

    /// What comes back depends on what it is called with: its result names one of its type parameters.
    pub fn is_echo(&self) -> bool {
        self.is_generic() && (self.result().is_missing() || self.is_named(self.result()))
    }

    /// Does this type name one of its type parameters?
    fn is_named(&self, type_: Node) -> bool {
        let parts = self.node().children();
        let names = parts.filter(|one| one.kind() == Kind::TYPE_PARAMETER);
        let names: Vec<_> = names.map(|one| one.child(Part::Name).text()).collect();
        let mut words = std::iter::once(type_).chain(type_.below());
        words.any(|word| word.is_word() && names.contains(&word.text()))
    }

    /// Does this type mean the same in the other function? They are next to each other, so the same names do.
    fn shares(&self, type_: Node, other: &Self, there: Node) -> bool {
        let is_clear = !type_.is_missing() && !self.is_named(type_);
        is_clear && self.file.key == other.file.key && says_same(type_, there)
    }

    /// It can say something about what it is given, like `node is Text`.
    fn can_test(&self) -> bool {
        match self.result().is_missing() {
            true => !findings(self.node()).is_empty(),
            false => self.result().kind() == Kind::TYPE_PREDICATE,
        }
    }

    pub fn has_body(&self) -> bool {
        !self.node().child(Part::Body).is_missing()
    }
}

/// All functions that a call can mean.
#[derive(Default)]
pub struct Forms {
    pub all: Vec<Form>,
    /// There are more, and nobody has written them: the compiler made them up.
    pub has_more: bool,
}

impl Forms {
    pub fn is_empty(&self) -> bool {
        self.all.is_empty() && !self.has_more
    }

    /// Does the compiler have to choose between them, or to find out what stands for a type parameter? Nobody
    /// has written it here, and only some of the functions have one that matters.
    pub fn is_open(&self, written: Node, matters: impl Fn(&Form) -> bool) -> bool {
        let is_generic = || written.is_missing() && self.all.iter().any(matters);
        self.has_more || self.all.len() > 1 || is_generic()
    }

    pub fn can_test(&self) -> bool {
        self.has_more || self.all.iter().any(Form::can_test)
    }

    /// Does the same come back from all of them, whatever they are given?
    pub fn is_same(&self) -> bool {
        let Some(first) = self.all.first().filter(|_| !self.has_more) else {
            return false;
        };
        let mut all = self.all.iter();
        all.all(|form| form.shares(form.result(), first, first.result()))
    }

    /// The parameters that get the argument with this number, when nothing else that is given decides what they
    /// take. Of a function only what it takes itself counts: `carts.map((cart) => …)` gives it a cart, whatever
    /// comes back.
    pub fn settled(&self, argument: usize, function: Option<Kind>) -> Option<Vec<Handle>> {
        let mut found: Vec<(&Form, Node)> = Vec::new();
        for form in &self.all {
            let parts = form.node().children();
            let parameters = parts.filter(|one| one.kind() == Kind::PARAMETER);
            let parameters = parameters.filter(|one| one.child(Part::Name).text() != "this");
            let parameters: Vec<_> = parameters.take(argument + 1).collect();
            let takes_many = |one: &Node| one.child(Part::DotDotDotToken).is_missing();
            if is_class(form.node()) || !parameters.iter().all(takes_many) {
                return None;
            }
            // The compiler does not take a function that has no place for the argument.
            found.extend(parameters.get(argument).map(|one| (form, *one)));
        }
        let (first, there) = *found.first().filter(|_| !self.has_more)?;
        let there = counted(there, function);
        let is_same = |(form, parameter): &(&Form, Node)| {
            let here = counted(*parameter, function);
            let mut both = here.iter().zip(&there);
            here.len() == there.len() && both.all(|(one, other)| form.shares(*one, first, *other))
        };
        let handle = |(form, parameter): &(&Form, Node)| Handle::new(&form.file, *parameter);
        let is_settled = found.iter().all(is_same);
        is_settled.then(|| found.iter().map(handle).collect())
    }
}

/// The parts of a parameter's type that count for such an argument.
fn counted(parameter: Node, function: Option<Kind>) -> Vec<Node> {
    let type_ = parameter.child(Part::Type);
    function.map_or(vec![type_], |kind| taken(type_, kind))
}

/// What a function takes when it is of this type. For a type that is no function it is everything.
fn taken(type_: Node, function: Kind) -> Vec<Node> {
    match type_.kind() {
        // `((cart: Cart) => void) | null`
        Kind::UNION_TYPE | Kind::PARENTHESIZED_TYPE => {
            let parts = type_.children();
            parts.flat_map(|part| taken(part, function)).collect()
        }
        Kind::FUNCTION_TYPE => {
            let result = type_.child(Part::Type);
            let parts = type_.children().filter(|part| *part != result);
            // An arrow function does not take `this`.
            let has_this = function != Kind::ARROW_FUNCTION;
            let is_this = |part: &Node| part.child(Part::Name).text() == "this";
            parts.filter(|part| has_this || !is_this(part)).collect()
        }
        _ => vec![type_],
    }
}

/// Do these two say the same, word by word?
fn says_same(one: Node, other: Node) -> bool {
    let [ones, others] = [one, other].map(|node| node.children().collect::<Vec<_>>());
    let mut both = ones.iter().zip(&others);
    one.kind() == other.kind()
        && one.text() == other.text()
        && ones.len() == others.len()
        && both.all(|(one, other)| says_same(*one, *other))
}

/// What a call calls, or what a tag names.
pub fn called(call: Node) -> Node {
    plain(match call.kind() {
        Kind::TAGGED_TEMPLATE_EXPRESSION => call.child(Part::Tag),
        Kind::JSX_OPENING_ELEMENT | Kind::JSX_SELF_CLOSING_ELEMENT => call.child(Part::TagName),
        _ => call.child(Part::Expression),
    })
}

/// The values that a function returns from this block.
pub fn returned(block: Node) -> Vec<Node> {
    let mut values = Vec::new();
    block.visit(|node| {
        match node.kind() {
            Kind::RETURN_STATEMENT | Kind::YIELD_EXPRESSION => {
                values.push(node.child(Part::Expression));
            }
            kind => return !FUNCTIONS.contains(&kind) && !is_class(node),
        }
        false
    });
    values
}

/// `(node) => node instanceof Text`: the compiler finds out by itself what a function with a single result says
/// about what it is given. These are the tests in it.
pub fn findings(function: Node) -> Vec<Node> {
    let body = function.child(Part::Body);
    let results = match body.kind() {
        Kind::BLOCK => returned(body),
        _ => vec![body],
    };
    let mut parts = function.children();
    let is_open = parts.any(|part| part.kind() == Kind::PARAMETER);
    let mut tests = Vec::new();
    if let ([result], true) = (&results[..], is_open) {
        result.visit(|node| {
            let operator = node.child(Part::OperatorToken).kind();
            let mut sides = [Part::Left, Part::Right]
                .map(|side| node.child(side))
                .into_iter();
            let is_test = node.kind() == Kind::CALL_EXPRESSION
                || operator == Kind::INSTANCE_OF_KEYWORD
                || sides.any(is_constructor);
            if is_test {
                tests.push(node);
            }
            !is_test && WHOLE.contains(&node.kind())
        });
    }
    tests
}
