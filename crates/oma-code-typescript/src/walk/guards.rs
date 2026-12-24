//! What a file says about its values apart from their declarations: which tests they go through, and what is
//! assigned to them.
//!
//! Behind `if (shape instanceof Derived)` the type of `shape` is another one than that of its declaration.
//! When the class is not loaded, the compiler leaves the type as it was and does not say so. Which test holds
//! at which place is for the compiler to say. Here each one counts for all that follows it in the function around
//! it, and for all of a loop.

use std::collections::{HashMap, HashSet};
use std::ops::Range;

use super::look::{FUNCTIONS, called, plain};
use crate::pinned::{Kind, Part};
use crate::role::Role;
use crate::tree::{Node, Tree};

#[derive(Debug, Default)]
pub struct Guards {
    tests: Vec<Test>,
    /// What only says which part of a union a value is, by the way to that: `cart.kind === "full"` for `cart`. An
    /// assignment says it, too.
    picking: HashMap<String, Vec<Test>>,
    /// Tests of a name that can stand for a member: `kind === "full"`.
    members: HashMap<String, Vec<Test>>,
    /// Names that get their values together, and what these are members of, as in `const { kind, price } = cart`:
    /// a test of the kind also says which price and which cart it is. For each the way and the number of its node.
    together: Vec<Vec<(String, u32)>>,
    /// In which of these a value is.
    groups: HashMap<String, Vec<usize>>,
    /// Values, by the way to what they are assigned to.
    assigned: HashMap<String, Vec<u32>>,
}

/// What a test says about a value.
#[derive(Debug, Clone, Copy)]
enum Says {
    /// Of which type it is: `shape instanceof Derived`.
    Type,
    /// The same by a function that the value has itself: `node.isText()`.
    Own,
    /// Which part of a union it is: `cart === empty`.
    Part,
    /// Which part something is that has this as a member: `cart.kind === "full"`, and `kind === "full"` behind
    /// `const { kind } = cart`.
    Whole,
}

/// How does a test say something about a value?
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum By {
    /// The value stands in it: `shape instanceof Derived`, `isText(node)`.
    Given,
    /// It is a call of a function that the value has itself: `node.isText()`.
    Itself,
    /// `stop();` behind another test. That test holds when this call never comes back.
    End,
}

#[derive(Debug, Clone)]
pub struct Test {
    /// The way to what is tested.
    pub way: String,
    /// The number of the variable at its beginning. Another function can have one with the same name.
    pub root: u32,
    pub by: By,
    /// The number of the node of the test, or of a call that depends on it. For `for (cart of carts)` it is that
    /// of the carts.
    pub node: u32,
    /// Where that stands. It says nothing about what is inside of it.
    place: Range<u32>,
    /// The function around it. No other one knows what it says.
    inside: Range<u32>,
    /// The loop or the `switch` around it. Only there it also says something about what stands in front of it.
    around: Range<u32>,
}

impl Test {
    /// `place`: what it says nothing about. There is no way to what a call returns.
    fn new(tested: Node, by: Node, place: Node) -> Option<Self> {
        let tested = handed(tested);
        let (mut inside, mut around) = (0..u32::MAX, 0..0);
        for node in by.above() {
            let place = node.begin()..node.end();
            if FUNCTIONS.contains(&node.kind()) {
                inside = place;
                break;
            }
            if COMING_BACK.contains(&node.kind()) {
                around = place;
            }
        }
        Some(Self {
            way: way(tested)?,
            root: root(tested).index(),
            by: By::Given,
            node: by.index(),
            place: place.begin()..place.end(),
            inside,
            around,
        })
    }

    /// What is left of the way to a value behind that which is tested. Nothing when this is about another value.
    pub fn rest<'v>(&self, value: &'v str) -> Option<&'v str> {
        let mut rest = Some(value);
        for own in self.way.split('.') {
            let (part, behind) = match rest?.split_once('.') {
                Some((part, behind)) => (part, Some(behind)),
                None => (rest?, None),
            };
            // Nobody knows which one `cart[KEY]` is.
            let can_be = own.starts_with('[') != part.starts_with('[');
            if own != part && !can_be {
                return None;
            }
            rest = behind;
        }
        Some(rest.unwrap_or_default())
    }

    /// Can it say something about a value with a sign at this place?
    fn holds_at(&self, at: u32) -> bool {
        let is_before = self.place.end <= at || self.around.contains(&at);
        self.inside.contains(&at) && !self.place.contains(&at) && is_before
    }
}

impl Guards {
    pub fn read(tree: &Tree) -> Self {
        let mut out = Self::default();
        // What is tested, by which test, and what that says.
        let mut tests = Vec::new();
        // What gets a value, and from what.
        let mut given = Vec::new();
        let mut statements = Vec::new();
        let mut conditions = HashSet::new();
        for node in tree.root().below() {
            match node.kind() {
                Kind::IDENTIFIER
                | Kind::PROPERTY_ACCESS_EXPRESSION
                | Kind::ELEMENT_ACCESS_EXPRESSION => {
                    let is_condition = is_condition(node);
                    if is_condition || is_optional(node) {
                        // `if (cart.error)`, `cart.items ?? cart.total`
                        tests.push((node, node, Says::Whole));
                    }
                    if is_condition && node.is_word() {
                        conditions.insert(node.text());
                    }
                }
                Kind::BINARY_EXPRESSION => {
                    let sides = [Part::Left, Part::Right].map(|side| plain(node.child(side)));
                    match node.child(Part::OperatorToken).kind() {
                        Kind::INSTANCE_OF_KEYWORD => tests.push((sides[0], node, Says::Type)),
                        // `#total in cart` says of which class it is.
                        Kind::IN_KEYWORD if sides[0].kind() == Kind::PRIVATE_IDENTIFIER => {
                            tests.push((sides[1], node, Says::Type));
                        }
                        // `"price" in cart`
                        Kind::IN_KEYWORD => tests.push((sides[1], node, Says::Part)),
                        kind if ASSIGNING.contains(&kind) => {
                            out.assign(sides[0], sides[1]);
                            given.extend(targets(sides[0]).map(|target| (target, node)));
                        }
                        kind if COMPARING.contains(&kind) => {
                            for side in sides.map(compared) {
                                if is_constructor(side) {
                                    // `shape.constructor === Derived`
                                    tests.push((side.child(Part::Expression), node, Says::Type));
                                }
                                // `cart === empty`, `typeof cart.kind === "string"`
                                tests.push((side, node, Says::Part));
                                tests.push((side, node, Says::Whole));
                            }
                        }
                        _ => {}
                    }
                }
                Kind::CASE_CLAUSE => {
                    // `switch (cart.kind) { case Kind.Full: … }`
                    let by = node.child(Part::Expression);
                    let of = compared(plain(node.parent().parent().child(Part::Expression)));
                    tests.push((of, by, Says::Part));
                    tests.push((of, by, Says::Whole));
                }
                Kind::CALL_EXPRESSION => {
                    let function = called(node);
                    let of = function.child(Part::Expression);
                    let (is_condition, is_statement) = (is_condition(node), is_statement(node));
                    let given = || node.child(Part::Arguments).children().map(plain);
                    if is_condition || is_statement {
                        tests.extend(given().map(|value| (value, node, Says::Type)));
                        // `node.isText()`, `node.check();`
                        tests.push((of, node, Says::Own));
                        // `check(cart.kind);`. As a condition it says nothing about the whole cart, except in
                        // `isFull(cart?.kind)`.
                        let whole = given().filter(|value| is_statement || is_chained(*value));
                        tests.extend(whole.map(|value| (value, node, Says::Whole)));
                    }
                    if is_statement {
                        statements.push(node);
                    }
                    if ["push", "unshift"].contains(&function.child(Part::Name).text().as_ref()) {
                        let given = node.child(Part::Arguments).children();
                        given.for_each(|value| out.assign(of, value));
                    }
                }
                Kind::FOR_OF_STATEMENT | Kind::FOR_IN_STATEMENT => {
                    // `for (cart of carts)`
                    let from = node.child(Part::Expression);
                    out.assign(node.child(Part::Initializer), from);
                    let targets = targets(node.child(Part::Initializer));
                    given.extend(targets.map(|target| (target, from)));
                }
                Kind::VARIABLE_DECLARATION => {
                    let (name, value) = (node.child(Part::Name), node.child(Part::Initializer));
                    let is_typed = !node.child(Part::Type).is_missing();
                    if is_typed && !value.is_missing() {
                        // `const cart: Full | Empty = load();`
                        given.extend(targets(name).map(|target| (target, node)));
                    } else if name.is_word() {
                        // `const kind = cart.kind;`
                        out.join(&[name, plain(value).child(Part::Expression)]);
                    }
                }
                Kind::OBJECT_BINDING_PATTERN | Kind::ARRAY_BINDING_PATTERN => {
                    let mut names = taken(node.children());
                    if node.parent().kind() == Kind::VARIABLE_DECLARATION {
                        names.push(node.parent().child(Part::Initializer));
                    }
                    out.join(&names);
                }
                kind if FUNCTIONS.contains(&kind) => {
                    // `(kind, price) => …` for a `(...cart: Full | Empty) => void`
                    let parameters = node.children();
                    out.join(&taken(
                        parameters.filter(|one| one.kind() == Kind::PARAMETER),
                    ));
                }
                _ => {}
            }
        }
        // `if (!(shape instanceof Derived)) { process.exit(); }`: when this call never comes back, the test holds
        // from there on.
        let mut later = Vec::new();
        for call in statements {
            let above = call
                .above()
                .take_while(|node| !FUNCTIONS.contains(&node.kind()));
            let conditions = above.filter(|node| node.kind() == Kind::IF_STATEMENT);
            for condition in conditions.map(|node| node.child(Part::Expression)) {
                // The tests are in the order of the text.
                let first = tests.partition_point(|(_, test, _)| test.begin() < condition.begin());
                let tests = tests[first..].iter();
                let inside = tests.take_while(|(_, test, _)| condition.covers(*test));
                later.extend(inside.map(|(tested, _, says)| (*tested, call, *says)));
            }
        }
        let tests = tests.into_iter().map(|test| (test, false));
        let later = later.into_iter().map(|test| (test, true));
        for ((tested, test, says), is_end) in tests.chain(later) {
            // `const is = isText(node)`: it says something where `is` is a condition.
            let holder = holder(test);
            if !holder.is_missing() && !conditions.contains(&holder.child(Part::Name).text()) {
                continue;
            }
            let whole = tested.child(Part::Expression);
            let by = match says {
                _ if is_end => By::End,
                Says::Own => By::Itself,
                _ => By::Given,
            };
            let new = |tested| {
                Some(Test {
                    by,
                    ..Test::new(tested, test, test)?
                })
            };
            match says {
                Says::Type | Says::Own => out.tests.extend(new(tested)),
                Says::Part => keep(&mut out.picking, new(tested)),
                Says::Whole if tested.is_word() => keep(&mut out.members, new(tested)),
                Says::Whole => keep(&mut out.picking, new(whole)),
            }
        }
        // `cart = next(cart)` in a loop also says something about the second cart.
        for (target, by) in given {
            keep(&mut out.picking, Test::new(target, by, target));
        }
        out
    }

    /// Takes names that get their values together.
    fn join(&mut self, all: &[Node]) {
        let all = all
            .iter()
            .filter_map(|one| Some((way(*one)?, root(*one).index())));
        let all: Vec<_> = all.collect();
        if all.len() > 1 {
            for (way, _) in &all {
                let groups = self.groups.entry(way.clone()).or_default();
                groups.push(self.together.len());
            }
            self.together.push(all);
        }
    }

    fn assign(&mut self, target: Node, value: Node) {
        let target = plain(target);
        let patterns = [
            Kind::ARRAY_LITERAL_EXPRESSION,
            Kind::OBJECT_LITERAL_EXPRESSION,
        ];
        let ways: Vec<_> = match patterns.contains(&target.kind()) {
            // `[cart] = carts`
            true => target.below().filter_map(way).collect(),
            // `carts[next()] = cart`
            false => {
                let list = || way(target.child(Part::Expression));
                way(target).or_else(list).into_iter().collect()
            }
        };
        for way in ways {
            self.assigned.entry(way).or_default().push(value.index());
        }
    }

    /// The tests that can say something about a value with a sign at this place.
    pub fn about(&self, value: &str, at: u32) -> impl Iterator<Item = &Test> {
        // Files can have thousands of tests, and only a few are about this place.
        let tests = self.tests.iter().filter(move |test| test.holds_at(at));
        tests.filter(move |test| test.rest(value).is_some())
    }

    /// Those that only say which part of a union it is, and what is assigned to it. None is about a part of it.
    pub fn picking(&self, value: &str, at: u32) -> impl Iterator<Item = Test> {
        let own = self.picking.get(value).into_iter().flatten().cloned();
        let groups = self.groups.get(value).into_iter().flatten();
        let others = groups.flat_map(move |group| {
            let group = self.together[*group].iter();
            let (own, others): (Vec<_>, Vec<_>) = group.partition(|(way, _)| way == value);
            let tests = others
                .into_iter()
                .filter_map(|(way, _)| self.members.get(way));
            let root = own[0].1;
            // It is about the other one, but here it counts for this value.
            tests.flatten().map(move |test| Test {
                root,
                ..test.clone()
            })
        });
        own.chain(others).filter(move |test| test.holds_at(at))
    }

    /// The nodes of all values that the file assigns to a variable or a field, and of those that it puts into
    /// a list.
    pub fn assigned(&self, way: &str) -> &[u32] {
        self.assigned.get(way).map_or(&[], Vec::as_slice)
    }
}

fn keep(tests: &mut HashMap<String, Vec<Test>>, test: Option<Test>) {
    if let Some(test) = test {
        tests.entry(test.way.clone()).or_default().push(test);
    }
}

/// What gets or hands on a value: `cart` for `(cart = load())`.
fn handed(value: Node) -> Node {
    let value = plain(value);
    match value.child(Part::OperatorToken).kind() {
        Kind::COMMA_TOKEN => handed(value.child(Part::Right)),
        operator if ASSIGNING.contains(&operator) => handed(value.child(Part::Left)),
        _ => value,
    }
}

/// What a comparison is about: `cart.kind` in `typeof cart.kind === "string"`.
fn compared(side: Node) -> Node {
    let side = handed(side);
    let is_value = side.is_word() || last(side).is_some();
    let inner = plain(side.child(Part::Expression));
    if is_value || inner.is_missing() {
        side
    } else {
        inner
    }
}

/// The names that take what comes just as it is.
fn taken<'t>(all: impl Iterator<Item = Node<'t>>) -> Vec<Node<'t>> {
    let has_nothing_else = |one: &Node| {
        let others = [Part::Type, Part::Initializer, Part::DotDotDotToken];
        others.iter().all(|part| one.child(*part).is_missing())
    };
    let names = all
        .filter(has_nothing_else)
        .map(|one| one.child(Part::Name));
    names.filter(|name| name.is_word()).collect()
}

/// The names that a pattern gives something to, or the only one that is no pattern.
fn targets(target: Node) -> impl Iterator<Item = Node> {
    let is_pattern = [
        Kind::ARRAY_LITERAL_EXPRESSION,
        Kind::OBJECT_LITERAL_EXPRESSION,
        Kind::ARRAY_BINDING_PATTERN,
        Kind::OBJECT_BINDING_PATTERN,
    ]
    .contains(&target.kind());
    let inside = target.below().filter(move |_| is_pattern);
    inside.chain((!is_pattern).then_some(target))
}

pub const ASSIGNING: [Kind; 4] = [
    Kind::EQUALS_TOKEN,
    Kind::AMPERSAND_AMPERSAND_EQUALS_TOKEN,
    Kind::BAR_BAR_EQUALS_TOKEN,
    Kind::QUESTION_QUESTION_EQUALS_TOKEN,
];

const COMPARING: [Kind; 4] = [
    Kind::EQUALS_EQUALS_TOKEN,
    Kind::EQUALS_EQUALS_EQUALS_TOKEN,
    Kind::EXCLAMATION_EQUALS_TOKEN,
    Kind::EXCLAMATION_EQUALS_EQUALS_TOKEN,
];

/// What stands in front of a test in one of these can run after it. In a `switch` that is so for `default`.
const COMING_BACK: [Kind; 6] = [
    Kind::CASE_BLOCK,
    Kind::DO_STATEMENT,
    Kind::FOR_IN_STATEMENT,
    Kind::FOR_OF_STATEMENT,
    Kind::FOR_STATEMENT,
    Kind::WHILE_STATEMENT,
];

/// What hands on the meaning of a condition.
pub const WHOLE: [Kind; 5] = [
    Kind::BINARY_EXPRESSION,
    Kind::NON_NULL_EXPRESSION,
    Kind::PARENTHESIZED_EXPRESSION,
    Kind::PREFIX_UNARY_EXPRESSION,
    Kind::SATISFIES_EXPRESSION,
];

/// `shape.constructor`
pub fn is_constructor(value: Node) -> bool {
    value.child(Part::Name).text() == "constructor"
}

/// The variable that has what a test says: `const isText = …`.
fn holder(test: Node) -> Node {
    let mut outer = test.parent();
    while WHOLE.contains(&outer.kind()) {
        outer = outer.parent();
    }
    match outer.kind() {
        Kind::VARIABLE_DECLARATION => outer,
        _ => outer.missing(),
    }
}

/// Does something depend on what a call or a value says, as in `if (…)`, `… && …` and `const isText = …`?
fn is_condition(value: Node) -> bool {
    let mut inner = value;
    while WHOLE.contains(&inner.parent().kind()) {
        let outer = inner.parent();
        let decides = [Kind::AMPERSAND_AMPERSAND_TOKEN, Kind::BAR_BAR_TOKEN];
        let decides = decides.contains(&outer.child(Part::OperatorToken).kind());
        if decides && outer.child(Part::Left) == inner {
            return true;
        }
        inner = outer;
    }
    let outer = inner.parent();
    match outer.kind() {
        Kind::IF_STATEMENT | Kind::WHILE_STATEMENT | Kind::DO_STATEMENT | Kind::CASE_CLAUSE => {
            outer.child(Part::Expression) == inner
        }
        Kind::FOR_STATEMENT | Kind::CONDITIONAL_EXPRESSION => outer.child(Part::Condition) == inner,
        Kind::VARIABLE_DECLARATION => outer.child(Part::Initializer) == inner,
        Kind::CALL_EXPRESSION => is_statement(outer),
        _ => false,
    }
}

/// `cart.items ?? cart.total`, `cart.items?.with(cart.total)`: does something depend on whether there is such a
/// value?
fn is_optional(value: Node) -> bool {
    let outer = value.parent();
    let operators = [
        Kind::QUESTION_QUESTION_TOKEN,
        Kind::QUESTION_QUESTION_EQUALS_TOKEN,
    ];
    let is_or = operators.contains(&outer.child(Part::OperatorToken).kind());
    is_or && outer.child(Part::Left) == value
        || !outer.child(Part::QuestionDotToken).is_missing()
            && outer.child(Part::Expression) == value
}

/// Is there a `?.` in it, as in `cart?.kind`?
fn is_chained(value: Node) -> bool {
    let mut inner = value;
    while !inner.is_missing() {
        if !inner.child(Part::QuestionDotToken).is_missing() {
            return true;
        }
        inner = plain(inner.child(Part::Expression));
    }
    false
}

/// `ok(shape);`, `process.exit();`: only a call that stands alone can say something about what follows.
fn is_statement(call: Node) -> bool {
    let outer = call.parent();
    let is_alone = match outer.kind() {
        Kind::EXPRESSION_STATEMENT => true,
        // `ok(shape), shape.total`
        _ => outer.child(Part::OperatorToken).kind() == Kind::COMMA_TOKEN,
    };
    let around = [
        Kind::PROPERTY_ACCESS_EXPRESSION,
        Kind::PARENTHESIZED_EXPRESSION,
    ];
    let mut function = call.child(Part::Expression);
    while around.contains(&function.kind()) {
        function = function.child(Part::Expression);
    }
    let words = [Kind::IDENTIFIER, Kind::THIS_KEYWORD, Kind::SUPER_KEYWORD];
    is_alone && words.contains(&function.kind())
}

/// `ok(shape instanceof Derived);`: the call that a test is given to.
pub fn asserting(test: Node) -> Option<Node> {
    let mut outer = test.parent();
    while WHOLE.contains(&outer.kind()) {
        outer = outer.parent();
    }
    (outer.kind() == Kind::CALL_EXPRESSION && is_statement(outer)).then_some(outer)
}

/// How a value is reached from a variable: `cart.items.0` for `cart!.items[0]`, `carts.[Kind:Full]` for
/// `carts[Kind.Full]`. Nothing for what a call returns.
pub fn way(value: Node) -> Option<String> {
    let value = plain(value);
    match value.kind() {
        Kind::IDENTIFIER => Some(value.text().into_owned()),
        Kind::THIS_KEYWORD => Some("this".to_owned()),
        _ => {
            let last = last(value)?;
            Some(format!("{}.{last}", way(owner(value))?))
        }
    }
}

/// The variable at the beginning of a way.
pub fn root(value: Node) -> Node {
    let mut root = plain(value);
    while !owner(root).is_missing() {
        root = plain(owner(root));
    }
    root
}

/// `cart` for `cart.total`, also for that in `typeof cart.total`.
pub fn owner(value: Node) -> Node {
    value.child(match value.kind() {
        Kind::QUALIFIED_NAME => Part::Left,
        _ => Part::Expression,
    })
}

/// `total` for `cart.total` and `cart["total"]`, and `[KEY]` for `cart[KEY]`.
fn last(value: Node) -> Option<String> {
    let name = member(value);
    match Role::of(name) {
        _ if name.is_missing() => None,
        Role::Property(_) => Some(name.text().into_owned()),
        _ => Some(format!("[{}]", way(name)?.replace('.', ":"))),
    }
}

/// What stands behind the point or in the brackets of `cart.total` and `cart["total"]`.
pub fn member(value: Node) -> Node {
    match value.kind() {
        Kind::PROPERTY_ACCESS_EXPRESSION => value.child(Part::Name),
        Kind::ELEMENT_ACCESS_EXPRESSION => value.child(Part::ArgumentExpression),
        // `typeof cart.total`
        Kind::QUALIFIED_NAME => value.child(Part::Right),
        _ => value.missing(),
    }
}

/// The longest such way that begins with this variable.
pub fn reference(variable: Node) -> String {
    let mut whole = way(variable).unwrap_or_default();
    let mut inner = variable;
    loop {
        let outer = inner.parent();
        if owner(outer) != inner {
            return whole;
        }
        match (outer.kind(), last(outer)) {
            (Kind::PARENTHESIZED_EXPRESSION | Kind::NON_NULL_EXPRESSION, _) => {}
            (_, Some(last)) => whole = format!("{whole}.{last}"),
            _ => return whole,
        }
        inner = outer;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::tree;

    /// The text of every test that counts at the `|`: those that say what the value is, or those that only pick a
    /// part of a union.
    fn tested(text: &str, only_picks: bool) -> Vec<String> {
        let (before, behind) = text.split_once('|').unwrap();
        let tree = tree("a.ts", &format!("{before}{behind}"));
        let variable = tree.name_at(u32::try_from(before.len()).unwrap());
        assert!(!variable.is_missing(), "{text}");
        let source = tree.root().text();
        let (guards, at) = (Guards::read(&tree), variable.end() - 1);
        let tests: Vec<_> = match only_picks {
            true => guards.picking(&way(variable).unwrap(), at).collect(),
            false => guards.about(&reference(variable), at).cloned().collect(),
        };
        let tests = tests.into_iter().map(|test| tree.node(test.node));
        let tests = tests.map(|test| source[test.begin() as usize..test.end() as usize].trim());
        tests.map(str::to_owned).collect()
    }

    #[test]
    fn tests_about_a_value() {
        for (text, wanted) in [
            ("if (a instanceof B) a|.total;", &["a instanceof B"][..]),
            (
                "if (!(a.b! instanceof B)) { return } a|.b.total;",
                &["a.b! instanceof B"],
            ),
            ("if (a.b instanceof B) a|.total;", &[]),
            ("if (a.b instanceof B) a|.bc.total;", &[]),
            (
                "if (a[\"b\"][0] instanceof B) a|.b[0].total;",
                &["a[\"b\"][0] instanceof B"],
            ),
            ("if (this.a instanceof B) c|.a.total;", &[]),
            (
                "if (a.constructor === B) a|.total;",
                &["a.constructor === B"],
            ),
            ("if (B == a.constructor) a|.total;", &["B == a.constructor"]),
            ("if (isB(a)) a|.total;", &["isB(a)"]),
            ("if ((isB(a) satisfies C)!) a|.total;", &["isB(a)"]),
            ("if (#b in a) a|.total;", &["#b in a"]),
            ("if (\"b\" in a) a|.total;", &[]),
            ("if (isB(a[B.c])) a|[B.c].total;", &["isB(a[B.c])"]),
            ("if (isB(a[B.c])) a|[B.d].total;", &[]),
            ("if (isB(a[B.c])) a|.d.total;", &["isB(a[B.c])"]),
            ("if (isB(a[b].c)) a|.d.total;", &[]),
            ("if (isB(a.b)) a|[c].total;", &["isB(a.b)"]),
            ("if (isB(a[b()])) a|[b()].total;", &[]),
            ("if (isB(a.b)) { let c: typeof a|.b; }", &["isB(a.b)"]),
            ("if (c && !is.b(1, a)) a|.total;", &["is.b(1, a)"]),
            ("if (a.isB()) a|.total;", &["a.isB()"]),
            ("while (isB(a)) a|.total;", &["isB(a)"]),
            ("isB(a) ? a|.total : 0;", &["isB(a)"]),
            ("while (isB(a = b)) a|.total;", &["isB(a = b)"]),
            ("while (isB(a = b)) b|.total;", &[]),
            ("(c, a = b).isB() && a|.total;", &["(c, a = b).isB()"]),
            ("isB(a) && a|.total;", &["isB(a)"]),
            ("switch (true) { case isB(a): a|.total }", &["isB(a)"]),
            ("const is = isB(a); if (is) a|.total;", &["isB(a)"]),
            ("const is = isB(a); if (c && !is) a|.total;", &["isB(a)"]),
            ("const is = isB(a), it = is; if (it) a|.total;", &["isB(a)"]),
            (
                "const is = a instanceof B; ok(is); a|.total;",
                &["a instanceof B"],
            ),
            ("const is = isB(a); load(is.b); a|.total;", &[]),
            ("const is = c && a instanceof B; a|.total;", &[]),
            ("const b = c ? isB(a) : 1; a|.total;", &[]),
            ("load(load(a)); a|.total;", &["load(a)"]),
            ("a.load(); a|.total;", &["a.load()"]),
            ("a.b.load(); a|.total;", &[]),
            ("a.b.load(); a|.b.total;", &["a.b.load()"]),
            ("await a.load(); a|.total;", &[]),
            ("ok(a); a|.total;", &["ok(a)"]),
            ("ok(a instanceof B); a|.total;", &["a instanceof B"]),
            ("(this.ok)(a); a|.total;", &["(this.ok)(a)"]),
            ("super.ok(a), a|.total;", &["super.ok(a)"]),
            ("load().ok(a); a|.total;", &[]),
            ("ok[0](a); a|.total;", &[]),
            ("ok!.ok(a); a|.total;", &[]),
            ("await ok(a); a|.total;", &[]),
            (
                "if (!isB(a)) { log(); process.exit(1); } a|.total;",
                &["isB(a)", "log()", "process.exit(1)"],
            ),
            ("if (c) { log(); } a|.total;", &[]),
            ("function f() { if (isB(a)) {} } a|.total;", &[]),
            ("if (isB(a)) { run(() => a|.total); }", &["isB(a)"]),
            ("if (isB(a|)) { a.total; }", &[]),
            ("if (B === a|.constructor) { a.total; }", &[]),
            // What comes later says nothing yet, except in a loop.
            ("a|.total; if (isB(a)) {}", &[]),
            ("a|.total; while (c) { ok(a); }", &[]),
            ("while (c) { a|.total; ok(a); }", &["ok(a)"]),
            ("do { a|.total; } while (isB(a));", &["isB(a)"]),
            (
                "for (const c of d) { for (;;) { a|.total; } if (isB(a)) {} }",
                &["isB(a)"],
            ),
            ("while (c) { (() => { a|.total; ok(a); })(); }", &[]),
            ("while (c) { run(() => a|.total); ok(a); }", &["ok(a)"]),
        ] {
            assert_eq!(tested(text, false), wanted, "{text}");
        }
    }

    #[test]
    fn tests_that_pick_a_part_of_a_union() {
        for (text, wanted) in [
            ("if (a.kind === \"b\") a|.total;", "a.kind === \"b\""),
            ("if (\"b\" !== a.kind) a|.total;", "\"b\" !== a.kind"),
            ("if (typeof a.b == \"c\") a|.total;", "typeof a.b == \"c\""),
            ("if (a === b) a|.total;", "a === b"),
            ("if ((a = b) === c) a|.total;", "(a = b) === c"),
            ("if ((a = b).c === 1) a|.total;", "(a = b).c === 1"),
            ("if (\"b\" in a) a|.total;", "\"b\" in a"),
            ("if (a.b) a|.total;", "a.b"),
            ("a.b && a|.total;", "a.b"),
            ("a.b ?? a|.total;", "a.b"),
            ("a.b?.c(a|.total);", "a.b"),
            ("a.b.c(a|.total);", ""),
            ("a[\"b\"] ? a|.total : 0;", "a[\"b\"]"),
            ("isB(a.b); a|.total;", "isB(a.b)"),
            ("if (isB(a.b)) a|.total;", ""),
            ("if (isB(a?.b)) a|.total;", "isB(a?.b)"),
            ("a = b; a|.total;", "a = b"),
            ("[a] = b; a|.total;", "[a] = b"),
            ("let a: B = c; a|.total;", "a: B = c"),
            ("let a = c; a|.total;", ""),
            ("for (a of b) a|.total;", "b"),
            // One name says something about the others.
            ("const { b, a } = c; if (b === 1) a|.total;", "b === 1"),
            ("const { b, a } = c; if (b) c|.total;", "b"),
            ("const [b, a] = c; b && a|.total;", "b"),
            ("const { b, ...a } = c; if (b) a|.total;", ""),
            ("const { b, a = 1 } = c; if (b) a|.total;", ""),
            ("const b = a.c; switch (b) { case 1: a|.total }", "1"),
            ("run((b, a) => b === 1 && a|.total);", "b === 1"),
            ("run((b: C, a) => b === 1 && a|.total);", ""),
            ("const { b, a } = c; if (isB(b)) a|.total;", ""),
            ("const { b, a } = c; isB(b); a|.total;", "isB(b)"),
            ("switch (a.kind) { case B.C: a|.total; }", "B.C"),
            ("switch (a.b) { default: a|.total; case 1: }", "1"),
            ("if (c.a === 1) a|.total;", ""),
            ("if (isB(a)) a|.total;", ""),
            ("a.b; a|.total;", ""),
        ] {
            // Parts of the test can come behind it.
            let found = tested(text, true).into_iter().next();
            assert_eq!(found.unwrap_or_default(), wanted, "{text}");
        }
    }

    #[test]
    fn values_that_are_assigned() {
        let text = "a = 1; b.c ??= 2; this.d = 3; e.push(4, 5); e[f()] = 6; [g, h] = 7; for (g of 8) {} \
                    ({ i: j } = 9); a === 10;";
        let tree = tree("a.ts", text);
        let guards = Guards::read(&tree);
        for (way, wanted) in [
            ("a", &["1"][..]),
            ("b.c", &["2"]),
            ("this.d", &["3"]),
            ("e", &["4", "5", "6"]),
            ("g", &["7", "8"]),
            ("h", &["7"]),
            ("j", &["9"]),
            ("b", &[]),
        ] {
            let values = guards.assigned(way).iter();
            let values = values.map(|value| tree.node(*value).text().into_owned());
            assert_eq!(values.collect::<Vec<_>>(), wanted, "{way}");
        }
    }
}
