//! How the functions are written that a call can mean.

use std::rc::Rc;

use rustc_hash::FxHashSet as HashSet;

use super::found::finds;
use super::{FUNCTIONS, extended, plain};
use crate::class::is_class;
use crate::pinned::{Kind, Part, types};
use crate::program::{Checker, File, Handle, Reply, Type};
use crate::tree::{At, Node};
use crate::walk::Choice;
use crate::walk::compare::is_known;
use crate::walk::guards::By;

/// A function, or a class: `new Cart(…)` is a cart, whichever constructor makes it.
pub struct Form {
    file: Rc<File>,
    at: At,
}

impl Form {
    pub fn new(file: &Rc<File>, node: Node) -> Self {
        Self {
            file: file.clone(),
            at: node.at(),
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

    /// The functions that take something. A class has its constructors for that.
    fn takers(&self) -> Vec<Node<'_>> {
        let node = self.node();
        match is_class(node) {
            true => node
                .children()
                .filter(|one| one.kind() == Kind::CONSTRUCTOR)
                .collect(),
            false => vec![node],
        }
    }

    pub fn is_class(&self) -> bool {
        is_class(self.node())
    }

    /// Is it for `new`?
    pub fn makes(&self) -> bool {
        let makers = [Kind::CONSTRUCT_SIGNATURE, Kind::CONSTRUCTOR_TYPE];
        self.is_class() || makers.contains(&self.node().kind())
    }

    /// `class Order extends Cart {}`: whoever makes an order calls the constructor of the cart.
    fn has_makers_from_above(&self) -> bool {
        let mut parts = self.node().children();
        let is_below = parts.any(|one| one.kind() == Kind::HERITAGE_CLAUSE && !one.implements());
        self.is_class() && is_below && self.takers().is_empty()
    }

    /// Can more than one value say what stands for one of its type parameters, as in `<T>(one: T, other: T) => T`?
    fn is_mixed(&self) -> bool {
        let mut names = HashSet::default();
        let parameters = self.takers().into_iter().flat_map(parameters);
        parameters.into_iter().any(|one| {
            let takes_many = !one.child(Part::DotDotDotToken).is_missing();
            let type_ = one.child(Part::Type);
            let words = std::iter::once(type_).chain(type_.below());
            let mut own = words.filter(|word| self.is_own(*word));
            own.any(|word| takes_many || !names.insert(word.text()))
        })
    }

    /// How deep does the compiler look into a value to find out what stands for a type parameter? Not at all for `T`, and
    /// once for `T[]`. It is more for `{ cart: T }`, because there the type of a member says it.
    fn depth(&self, is_built_in: bool) -> usize {
        if self.has_makers_from_above() && self.is_generic() {
            // They have other names for it.
            return 2;
        }
        let parameters = self.takers().into_iter().flat_map(parameters);
        let depths = parameters.filter_map(|one| self.depth_in(one.child(Part::Type), is_built_in));
        depths.max().unwrap_or(0)
    }

    /// The same for one type. Nothing when it names no type parameter.
    fn depth_in(&self, type_: Node, is_built_in: bool) -> Option<usize> {
        let mut parts = type_.children();
        if type_.kind() == Kind::TYPE_REFERENCE
            && parts.next().is_some_and(|name| self.is_own(name))
        {
            return Some(0);
        }
        let parts = parts.filter_map(|part| self.depth_in(part, is_built_in));
        let inner = parts.max()?;
        Some(match type_.kind() {
            Kind::UNION_TYPE
            | Kind::PARENTHESIZED_TYPE
            | Kind::PARAMETER
            | Kind::PROPERTY_SIGNATURE
            | Kind::INDEX_SIGNATURE => inner,
            // `readonly T[]`, `keyof T`
            Kind::TYPE_OPERATOR => inner.max(1),
            Kind::TYPE_LITERAL | Kind::MAPPED_TYPE => inner + 2,
            // Nobody has looked where it stands in `Shelf<T>`.
            Kind::TYPE_REFERENCE if !is_built_in => inner + 2,
            _ => inner + 1,
        })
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
        std::iter::once(type_)
            .chain(type_.below())
            .any(|word| self.is_own(word))
    }

    /// Is this the name of one of its type parameters?
    fn is_own(&self, word: Node) -> bool {
        let parts = self.node().children();
        let mut own = parts.filter(|one| one.kind() == Kind::TYPE_PARAMETER);
        word.is_word() && own.any(|one| one.child(Part::Name).text() == word.text())
    }

    /// Does this type mean the same in the other function? They are next to each other, so the same names do. But when both
    /// write `{ total: number }`, each has a `total` of its own.
    fn shares(&self, type_: Node, other: &Self, there: Node) -> bool {
        let has_own = |part: Node| matches!(part.kind(), Kind::TYPE_LITERAL | Kind::MAPPED_TYPE);
        let is_same = || {
            let mut parts = std::iter::once(type_).chain(type_.below());
            says_same(type_, there) && !parts.any(has_own)
        };
        let is_clear = !type_.is_missing() && !self.is_named(type_);
        is_clear && self.file.key == other.file.key && (type_ == there || is_same())
    }

    /// It can say something about what it is given, like `node is Text`, or about what has it, like `this is Text`.
    /// When nobody has written that, the compiler finds out only the first.
    fn can_test(&self, by: By, checker: Checker) -> Reply<bool> {
        let result = self.result();
        let is_about_itself = result.child(Part::ParameterName).kind() == Kind::THIS_TYPE;
        Ok(match by {
            By::Given if result.is_missing() => {
                !finds(checker, &self.file, self.node())?.is_empty()
            }
            By::Given => result.kind() == Kind::TYPE_PREDICATE && !is_about_itself,
            By::Itself => is_about_itself,
            By::End => false,
        })
    }
}

/// All functions that a call can mean.
#[derive(Default)]
pub struct Forms {
    pub all: Vec<Form>,
    /// There are more, and nobody has written them: the compiler made them up.
    pub has_more: bool,
    /// The constructors of a class, for somebody who gives them something. A class without one has those of the class above.
    /// It says nothing when nobody has asked for them.
    pub makers: Vec<Handle>,
}

impl Forms {
    pub fn is_empty(&self) -> bool {
        self.all.is_empty() && !self.has_more
    }

    /// Does the compiler have to choose between them, or to find out what stands for a type parameter? Nobody
    /// has written it here, and only some of the functions have one that matters.
    pub fn is_open(&self, written: Node, matters: impl Fn(&Form) -> bool) -> bool {
        let is_generic = || written.is_missing() && self.all.iter().any(matters);
        self.are_many() || is_generic()
    }

    /// Does the compiler have to choose between them?
    pub fn are_many(&self) -> bool {
        self.has_more || self.all.len() > 1 || self.makers.len() > 1
    }

    /// What the compiler does with them when they are open. A class can have several constructors.
    pub fn choice(&self) -> Choice {
        match &self.all[..] {
            [one] if !self.has_more && !is_class(one.node()) => Choice::One,
            _ => Choice::Here,
        }
    }

    /// Those that take something. The one with the body behind the others is not for calls.
    pub fn takers(&self) -> Vec<Handle> {
        let is_told = |form: &&Form| form.is_class() && !self.makers.is_empty();
        let all = self.all.iter().filter(|form| !is_told(form));
        let all = all.flat_map(|form| form.takers().into_iter().map(|one| (&form.file, one)));
        let all: Vec<_> = all.collect();
        let has_body = |one: Node| !one.child(Part::Body).is_missing();
        let is_behind = |(file, one): &&(&Rc<File>, Node)| {
            let mut others = all.iter().filter(|(other, _)| other.key == file.key);
            has_body(*one)
                && others.any(|(_, other)| !has_body(*other) && other.parent() == one.parent())
        };
        let takers = all.iter().filter(|one| !is_behind(one));
        let takers = takers.map(|(file, one)| Handle::new(file, *one));
        takers.chain(self.makers.iter().cloned()).collect()
    }

    /// Does the compiler compare what they take with what they are given?
    pub fn is_compared(&self) -> bool {
        let is_mixed = self.all.iter().any(Form::is_mixed);
        self.has_more || is_mixed || self.takers().len() > 1
    }

    /// How deep does it look into the values for that? `is_built_in` says it of the files.
    pub fn depth(&self, is_built_in: impl Fn(&str) -> bool) -> usize {
        let depths = self
            .all
            .iter()
            .map(|form| form.depth(is_built_in(&form.file.key)));
        depths.max().unwrap_or(0)
    }

    /// Has somebody written what comes back from each of them?
    pub fn are_written(&self) -> bool {
        let mut all = self.all.iter();
        !self.has_more && all.all(|form| !form.result().is_missing())
    }

    pub fn can_test(&self, by: By, checker: Checker) -> Reply<bool> {
        // All of them are asked at once.
        let all = self.all.iter().map(|form| form.can_test(by, checker));
        let all: Vec<_> = all.collect();
        let all: Reply<Vec<_>> = all.into_iter().collect();
        Ok(self.has_more || all?.contains(&true))
    }

    /// Can something more say that such a call never comes back? `halt(): Ends` can do it as long as nobody knows this
    /// type, and one of several functions when it is that which is called.
    pub fn can_end(&self, checker: Checker) -> Reply<bool> {
        let written = self.all.iter().filter(|form| {
            let result = form.result();
            !result.is_missing() && result.kind() != Kind::TYPE_PREDICATE
        });
        // All of them are asked at once.
        let types = written.map(|form| checker.type_at(&form.file, form.result()));
        let types: Vec<_> = types.collect();
        let types: Reply<Vec<_>> = types.into_iter().collect();
        let ends = |type_: &Type| self.are_many() && type_.flags.has(types::NEVER);
        let types = types?;
        let mut types = types.iter().map(Option::as_ref);
        Ok(self.has_more || types.any(|type_| !is_known(type_) || type_.is_some_and(ends)))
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
            let parameters: Vec<_> = parameters(form.node()).take(argument + 1).collect();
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

/// The parameters that get what a function is given.
pub fn parameters(function: Node) -> impl Iterator<Item = Node> {
    let parameters = function
        .children()
        .filter(|one| one.kind() == Kind::PARAMETER);
    parameters.filter(|one| one.child(Part::Name).text() != "this")
}

/// What stands between `<Cart>` and `</Cart>` is a property with this name.
pub const CHILDREN: &str = "children";

/// A value that a call or a tag gives to a function.
pub struct Given<'t> {
    /// The number of the parameter that gets it.
    pub number: usize,
    /// `<Cart total={1} />`: only this property of the parameter gets it. In `<Cart>{one}{two}</Cart>` the property `children` is
    /// a list, and the second value gets to the place `1` in there.
    pub path: Vec<String>,
    pub value: Node<'t>,
}

/// All that a call or a tag gives to a function.
pub fn given(call: Node) -> Vec<Given> {
    let numbered = |(number, value)| Given {
        number,
        path: Vec::new(),
        value,
    };
    match call.kind() {
        Kind::JSX_OPENING_ELEMENT | Kind::JSX_SELF_CLOSING_ELEMENT => {
            let attributes = call.child(Part::Attributes).children();
            let attributes = attributes.map(|one| match one.kind() {
                Kind::JSX_ATTRIBUTE => {
                    let name = one.child(Part::Name).text().into_owned();
                    (vec![name], one.child(Part::Initializer))
                }
                _ => (Vec::new(), one),
            });
            let whole = match call.kind() {
                Kind::JSX_OPENING_ELEMENT => call.parent(),
                _ => call.missing(),
            };
            let inner = whole.in_tag();
            let is_list = inner.len() > 1;
            let inner = inner.enumerate().map(|(place, one)| {
                let place = is_list.then(|| place.to_string());
                let path = [Some(CHILDREN.to_owned()), place];
                (path.into_iter().flatten().collect(), one)
            });
            let inner = inner.filter(|(_, one)| one.kind() == Kind::JSX_EXPRESSION);
            let all = attributes.chain(inner).map(|(path, value)| Given {
                number: 0,
                path,
                value: match value.child(Part::Expression) {
                    inner if inner.is_missing() => value,
                    inner => inner,
                },
            });
            // `<Cart isFull />`: nobody wrote a value.
            all.filter(|one| !one.value.is_missing()).collect()
        }
        // sql`${table}`: the first one gets the texts.
        Kind::TAGGED_TEMPLATE_EXPRESSION => {
            let spans = call.below().filter(|node| {
                node.kind() == Kind::TEMPLATE_SPAN && node.parent().parent() == call
            });
            let values = spans.map(|span| span.child(Part::Expression));
            (1..).zip(values).map(numbered).collect()
        }
        _ => {
            let values = call.child(Part::Arguments).children();
            values.enumerate().map(numbered).collect()
        }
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

/// Which node says what a call means? For `super(…)` it is what the class extends.
pub fn naming(call: Node) -> Node {
    let function = called(call);
    let mut above = function.above();
    let class = above.find(|outer| function.kind() == Kind::SUPER_KEYWORD && is_class(*outer));
    class
        .and_then(|class| extended(class).next())
        .unwrap_or(call)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::file;

    /// The deeper a type parameter stands in what a function takes, the more of a value decides what stands for it.
    #[test]
    fn how_deep_a_type_parameter_stands() {
        for (takes, wanted) in [
            ("", 0),
            ("one: number", 0),
            ("one: T", 0),
            ("one?: T | null, other: (T)", 0),
            ("...one: T[]", 1),
            ("one: readonly T[]", 1),
            ("one: keyof T", 1),
            ("one: { cart: T }", 2),
            ("one: { cart?: T; tax: number }", 2),
            ("one: { [name: string]: T }", 2),
            ("one: { [K in string]: T }", 2),
            ("one: () => T", 1),
            ("one: (cart: T) => void", 1),
            ("one: [T, number]", 1),
            ("one: T, other: { carts: T[] }", 3),
            ("one: { held: { cart: T } }", 4),
            ("one: { held: { cart: number } }", 0),
            ("one: Shelf<T>", 2),
            ("one: Shelf<number>", 0),
            ("one: Shelf<T[]>", 3),
            ("one: T.Cart", 0),
        ] {
            let text = format!("declare function pick<T>({takes}): T;");
            let file = file("a.ts", &text);
            let function = file.tree.root().children().next().unwrap();
            let forms = Forms {
                all: vec![Form::new(&file, function)],
                ..Forms::default()
            };
            assert_eq!(forms.depth(|_| false), wanted, "{takes}");
        }
        // Everything of a class counts that makes one.
        let text = "class Box<T> { constructor(one: T); constructor(one: Promise<T>); }";
        let file = file("a.ts", text);
        let class = file.tree.root().children().next().unwrap();
        let forms = Forms {
            all: vec![Form::new(&file, class)],
            ..Forms::default()
        };
        assert_eq!(
            [true, false].map(|is_built_in| forms.depth(|_| is_built_in)),
            [1, 2]
        );
    }

    /// What stands in a tag alone is the property `children` itself, and of several things each has a place in it. Space counts only
    /// where it is a text.
    #[test]
    fn where_the_values_of_a_tag_go() {
        for (text, wanted) in [
            ("<A one={one} {...two} />", "one=one =two"),
            ("<A one={one}>{two}</A>", "one=one children=two"),
            ("<A>\n {one}\n {}\n</A>", "children=one"),
            ("<A>{one}\n {}\n {two}</A>", "children/0=one children/1=two"),
            ("<A>{one} {two}</A>", "children/0=one children/2=two"),
            ("<A>a{one}<B />{two}</A>", "children/1=one children/3=two"),
            ("<A>\n <B>{one}</B>\n</A>", ""),
        ] {
            let file = file("a.tsx", text);
            let tags = [Kind::JSX_OPENING_ELEMENT, Kind::JSX_SELF_CLOSING_ELEMENT];
            let mut nodes = file.tree.root().below();
            let tag = nodes.find(|node| tags.contains(&node.kind())).unwrap();
            let given = given(tag).into_iter();
            let given = given.map(|one| format!("{}={}", one.path.join("/"), one.value.source()));
            assert_eq!(given.collect::<Vec<_>>().join(" "), wanted, "{text}");
        }
    }

    /// Without a constructor a class takes what the one above it does.
    #[test]
    fn how_deep_a_class_above_looks() {
        for (text, wanted) in [
            ("class Box<T> extends Case<T> {}", 2),
            ("class Box extends Case<number> {}", 0),
            ("class Box<T> implements Case<T> {}", 0),
            ("class Box<T> extends Case<T> { constructor(one: T); }", 0),
        ] {
            let file = file("a.ts", text);
            let class = file.tree.root().children().next().unwrap();
            let forms = Forms {
                all: vec![Form::new(&file, class)],
                ..Forms::default()
            };
            assert_eq!(forms.depth(|_| false), wanted, "{text}");
        }
    }
}
