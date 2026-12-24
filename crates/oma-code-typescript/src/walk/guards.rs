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
use crate::tree::{Node, Tree};

#[derive(Debug, Default)]
pub struct Guards {
    tests: Vec<Test>,
    /// Values, by the way to what they are assigned to.
    assigned: HashMap<String, Vec<u32>>,
}

#[derive(Debug)]
pub struct Test {
    /// The way to what is tested.
    pub way: String,
    /// The number of the variable at its beginning. Another function can have one with the same name.
    pub root: u32,
    /// The number of the node of the test, or of a call that depends on it.
    pub node: u32,
    /// Where that stands. It says nothing about what is inside of it.
    place: Range<u32>,
    /// The function around it. No other one knows what it says.
    inside: Range<u32>,
    /// The loop or the `switch` around it. Only there it also says something about what stands in front of it.
    around: Range<u32>,
    /// It only says which part of a union the value is, like `cart.kind === "full"`.
    only_picks: bool,
}

impl Guards {
    pub fn read(tree: &Tree) -> Self {
        let mut out = Self::default();
        // What is tested, by which test, and whether that only picks.
        let mut tests = Vec::new();
        let mut statements = Vec::new();
        let mut conditions = HashSet::new();
        for node in tree.root().below() {
            match node.kind() {
                Kind::IDENTIFIER if is_condition(node) => {
                    conditions.insert(node.text());
                }
                Kind::BINARY_EXPRESSION => {
                    let sides = [Part::Left, Part::Right].map(|side| plain(node.child(side)));
                    match node.child(Part::OperatorToken).kind() {
                        Kind::INSTANCE_OF_KEYWORD => tests.push((sides[0], node, false)),
                        // `"price" in cart`
                        Kind::IN_KEYWORD => tests.push((sides[1], node, true)),
                        kind if ASSIGNING.contains(&kind) => out.assign(sides[0], sides[1]),
                        kind if COMPARING.contains(&kind) => {
                            for side in sides {
                                let of = side.child(Part::Expression);
                                // `shape.constructor === Derived`
                                tests.push((of, node, !is_constructor(side)));
                                // `cart === empty`, `typeof cart.kind === "string"`
                                tests.push((side, node, true));
                                tests.push((of.child(Part::Expression), node, true));
                            }
                        }
                        _ => {}
                    }
                }
                Kind::CASE_CLAUSE => {
                    // `switch (cart.kind) { case Kind.Full: … }`
                    let by = node.child(Part::Expression);
                    let of = plain(node.parent().parent().child(Part::Expression));
                    tests.push((of, by, true));
                    tests.push((of.child(Part::Expression), by, true));
                }
                Kind::PROPERTY_ACCESS_EXPRESSION if is_condition(node) => {
                    // `if (cart.error)`
                    tests.push((node.child(Part::Expression), node, true));
                }
                Kind::CALL_EXPRESSION => {
                    let function = called(node);
                    let of = function.child(Part::Expression);
                    let (is_condition, is_statement) = (is_condition(node), is_statement(node));
                    let given = || node.child(Part::Arguments).children();
                    if is_condition || is_statement {
                        tests.extend(given().map(|value| (value, node, false)));
                    }
                    if is_condition {
                        // `node.isText()`
                        tests.push((of, node, false));
                    }
                    if is_statement {
                        statements.push(node);
                    }
                    if ["push", "unshift"].contains(&function.child(Part::Name).text().as_ref()) {
                        given().for_each(|value| out.assign(of, value));
                    }
                }
                Kind::FOR_OF_STATEMENT | Kind::FOR_IN_STATEMENT => {
                    // `for (cart of carts)`
                    let from = node.child(Part::Expression);
                    out.assign(node.child(Part::Initializer), from);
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
                later.extend(inside.map(|(tested, _, only_picks)| (*tested, call, *only_picks)));
            }
        }
        tests.extend(later);
        let tests = tests.into_iter().filter_map(|(tested, test, only_picks)| {
            // `const is = isText(node)`: it says something where `is` is a condition.
            let holder = holder(test);
            if !holder.is_missing() && !conditions.contains(&holder.child(Part::Name).text()) {
                return None;
            }
            let (mut inside, mut around) = (0..u32::MAX, 0..0);
            for node in test.above() {
                let place = node.begin()..node.end();
                if FUNCTIONS.contains(&node.kind()) {
                    inside = place;
                    break;
                }
                if COMING_BACK.contains(&node.kind()) {
                    around = place;
                }
            }
            Some(Test {
                way: way(tested)?,
                root: root(tested).index(),
                node: test.index(),
                place: test.begin()..test.end(),
                inside,
                around,
                only_picks,
            })
        });
        out.tests = tests.collect();
        out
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
        self.all_about(value, at, false)
    }

    /// Those that only say which part of a union it is.
    pub fn picking(&self, value: &str, at: u32) -> impl Iterator<Item = &Test> {
        self.all_about(value, at, true)
    }

    fn all_about(&self, value: &str, at: u32, only_picks: bool) -> impl Iterator<Item = &Test> {
        self.tests.iter().filter(move |test| {
            let is_before = test.place.end <= at || test.around.contains(&at);
            let is_here = test.inside.contains(&at) && !test.place.contains(&at) && is_before;
            // Files can have thousands of tests, and only a few are about this place.
            is_here && test.only_picks == only_picks && {
                let rest = value.strip_prefix(&test.way);
                rest.is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
            }
        })
    }

    /// The nodes of all values that the file assigns to a variable or a field, and of those that it puts into
    /// a list.
    pub fn assigned(&self, way: &str) -> &[u32] {
        self.assigned.get(way).map_or(&[], Vec::as_slice)
    }
}

const ASSIGNING: [Kind; 4] = [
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
pub const WHOLE: [Kind; 3] = [
    Kind::BINARY_EXPRESSION,
    Kind::PARENTHESIZED_EXPRESSION,
    Kind::PREFIX_UNARY_EXPRESSION,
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

/// How a value is reached from a variable: `cart.items.0` for `cart!.items[0]`. Nothing for what a call
/// returns.
pub fn way(value: Node) -> Option<String> {
    let value = plain(value);
    match value.kind() {
        Kind::IDENTIFIER => Some(value.text().into_owned()),
        Kind::THIS_KEYWORD => Some("this".to_owned()),
        _ => {
            let last = last(value)?;
            Some(format!("{}.{last}", way(value.child(Part::Expression))?))
        }
    }
}

/// The variable at the beginning of a way.
pub fn root(value: Node) -> Node {
    let mut root = plain(value);
    while !root.child(Part::Expression).is_missing() {
        root = plain(root.child(Part::Expression));
    }
    root
}

/// `total` for `cart.total` and `cart["total"]`.
fn last(value: Node) -> Option<String> {
    let name = match value.kind() {
        Kind::PROPERTY_ACCESS_EXPRESSION => value.child(Part::Name),
        Kind::ELEMENT_ACCESS_EXPRESSION => value.child(Part::ArgumentExpression),
        _ => return None,
    };
    (name.is_word() || name.is_quoted()).then(|| name.text().into_owned())
}

/// The longest such way that begins with this variable.
pub fn reference(variable: Node) -> String {
    let mut whole = way(variable).unwrap_or_default();
    let mut inner = variable;
    loop {
        let outer = inner.parent();
        if outer.child(Part::Expression) != inner {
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
        let (guards, value) = (Guards::read(&tree), reference(variable));
        let tests = guards.all_about(&value, variable.end() - 1, only_picks);
        let tests = tests.map(|test| tree.node(test.node));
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
            ("if (c && !is.b(1, a)) a|.total;", &["is.b(1, a)"]),
            ("if (a.isB()) a|.total;", &["a.isB()"]),
            ("while (isB(a)) a|.total;", &["isB(a)"]),
            ("isB(a) ? a|.total : 0;", &["isB(a)"]),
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
            ("a.load(); a|.total;", &[]),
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
            ("if (\"b\" in a) a|.total;", "\"b\" in a"),
            ("if (a.b) a|.total;", "a.b"),
            ("a.b && a|.total;", "a.b"),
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
