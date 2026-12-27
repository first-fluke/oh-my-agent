//! What a file says about its values apart from their declarations: which tests they go through, and what is
//! assigned to them.
//!
//! Behind `if (shape instanceof Derived)` the type of `shape` is another one than that of its declaration.
//! When the class is not loaded, the compiler leaves the type as it was and does not say so. Which test holds
//! at which place is for the compiler to say. Here each one counts for all that follows it in the function around
//! it, and for all of a loop.

use std::borrow::Cow;
use std::cmp::Reverse;
use std::iter::successors;
use std::ops::Range;

use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

use super::look::{FUNCTIONS, called, plain};
use crate::pinned::{Kind, Part};
use crate::role::{Role, key, spelled};
use crate::tree::{At, Node, Tree};

#[derive(Debug, Default)]
pub struct Guards {
    /// In the order of the text. The first one is the file itself.
    functions: Vec<Function>,
    /// The nodes of the calls that stand alone, in the order of the text: `stop();`. One that never comes back
    /// ends a branch.
    alone: Vec<At>,
    /// Names that get their values together, and what these are members of, as in `const { kind, price } = cart`:
    /// a test of the kind also says which price and which cart it is. For each the way and its node.
    together: Vec<Group>,
    /// Values, by the way to what they are assigned to.
    assigned: HashMap<String, Vec<At>>,
    /// The places of these in patterns that give them something, as in `({ cart: this.cart } = shop)`.
    placed: HashMap<String, Vec<At>>,
    /// For each test that a variable holds, as in `const is = isText(node)`, that variable.
    held: HashMap<At, At>,
    /// For each such variable the conditions that depend on it.
    depending: HashMap<At, Vec<At>>,
    /// By the function.
    finds: HashMap<At, Vec<Finds>>,
}

/// A function and what it says about values. Only what stands inside of it has to know that: in a built file
/// thousands of functions call their variables the same.
#[derive(Debug, Default)]
struct Function {
    place: Range<u32>,
    /// The number of the one around it.
    outer: Option<usize>,
    /// By the variable at the beginning of what they are about.
    tests: Tests,
    /// What only says which part of a union a value is, by the way to that: `cart.kind === "full"` for `cart`. An
    /// assignment says it, too.
    picking: Tests,
    /// Tests of a name that can stand for a member: `kind === "full"`.
    members: Tests,
    /// In which of [`Guards::together`] a value is.
    groups: HashMap<String, Vec<usize>>,
}

type Tests = HashMap<String, Vec<Test>>;

type Group = Vec<(String, At)>;

/// What a function finds out about something that it is given, as in `(node) => node instanceof Text`. When nobody
/// has written that, the compiler reads it from the result.
#[derive(Debug)]
pub struct Finds {
    pub parameter: At,
    pub test: Test,
    /// It only says which part of a union that is.
    pub is_pick: bool,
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
    /// `stop();` in a branch beside the test: when this call never comes back, only the other branches say what the
    /// value is from there on. See [`Guards::ends`].
    End,
}

#[derive(Debug, Clone)]
pub struct Test {
    /// The way to what is tested.
    pub way: String,
    /// The variable at its beginning. Another function can have one with the same name.
    pub root: At,
    /// Whichever was read first has the smaller one.
    number: usize,
    pub by: By,
    /// The node of the test. For `for (cart of carts)` it is that of the carts.
    pub node: At,
    /// Where that stands. It says nothing about what is inside of it.
    place: Range<u32>,
    /// The loop or the `switch` around it. Only there it also says something about what stands in front of it.
    around: Range<u32>,
    /// Outside of this it says nothing.
    within: Range<u32>,
}

impl Test {
    /// `place`: what it says nothing about. There is no way to what a call returns.
    fn new(number: usize, tested: Node, by: Node, place: Node) -> Option<Self> {
        let tested = handed(tested);
        let inside = by.above();
        let inside = inside.take_while(|outer| !FUNCTIONS.contains(&outer.kind()));
        let around = inside.filter(|outer| COMING_BACK.contains(&outer.kind()));
        let around = around.last().map(|outer| outer.begin()..outer.end());
        Some(Self {
            way: way(tested)?,
            root: root(tested).at(),
            number,
            by: By::Given,
            node: by.at(),
            place: place.begin()..place.end(),
            around: around.unwrap_or_default(),
            within: 0..u32::MAX,
        })
    }

    /// The value that is reached in this way, where the test has it: `shop.cart` in `shop.cart.kind === "full"`.
    pub fn value<'t>(&self, tree: &'t Tree, value: &str) -> Node<'t> {
        let root = tree.node(self.root);
        let mut all = std::iter::once(root).chain(root.above());
        let found = all.find(|one| way(*one).is_some_and(|way| way == value));
        found.unwrap_or(root)
    }

    /// What is left of the way to a value behind that which is tested. Nothing when this is about another value.
    pub fn rest<'v>(&self, value: &'v str) -> Option<&'v str> {
        let mut rest = Some(value);
        for own in self.way.split('.') {
            let (part, behind) = match rest?.split_once('.') {
                Some((part, behind)) => (part, Some(behind)),
                None => (rest?, None),
            };
            // Nobody knows which one `cart[KEY]` is. Also `cart[OTHER]` can be the same.
            let can_be = own.starts_with('[') || part.starts_with('[');
            if own != part && !can_be {
                return None;
            }
            rest = behind;
        }
        Some(rest.unwrap_or_default())
    }

    /// Can it say something about a value with a sign at this place in its function?
    fn holds_at(&self, at: u32) -> bool {
        let is_before = self.place.end <= at || self.around.contains(&at);
        !self.place.contains(&at) && is_before && self.within.contains(&at)
    }
}

impl Function {
    /// The file, and what it has of them.
    fn all(mut functions: Vec<Node>) -> Vec<Self> {
        // What the compiler makes of a comment comes before the function that has the comment, and begins behind it.
        functions.sort_by_key(|one| one.order());
        let places = functions.iter().map(|one| one.begin()..one.end());
        let mut all = Vec::new();
        for place in std::iter::once(0..u32::MAX).chain(places) {
            let outer = Self::around(&all, place.start).next();
            all.push(Self {
                place,
                outer,
                ..Self::default()
            });
        }
        all
    }

    /// The numbers of those around a place, the innermost one first.
    fn around(all: &[Self], at: u32) -> impl Iterator<Item = usize> {
        let behind = all.partition_point(|one| one.place.start <= at);
        let numbers = successors(behind.checked_sub(1), |number| all[*number].outer);
        numbers.filter(move |number| all[*number].place.contains(&at))
    }

    fn order(&self) -> (u32, Reverse<u32>) {
        (self.place.start, Reverse(self.place.end))
    }
}

impl Guards {
    pub fn read(tree: &Tree) -> Self {
        let mut out = Self::default();
        // What is tested, by which test, and what that says.
        let mut tests = Vec::new();
        // What gets a value, and from what.
        let mut given = Vec::new();
        let mut together = Vec::new();
        let mut functions = Vec::new();
        let mut conditions: HashMap<_, Vec<_>> = HashMap::default();
        for node in tree.root().code() {
            match node.kind() {
                Kind::IDENTIFIER
                | Kind::PROPERTY_ACCESS_EXPRESSION
                | Kind::ELEMENT_ACCESS_EXPRESSION => {
                    let is_condition = is_condition(node) || is_result(node);
                    if is_condition || is_optional(node) {
                        // `if (cart.error)`, `cart.items ?? cart.total`
                        tests.push((node, node, Says::Whole));
                    }
                    if is_condition && node.is_word() {
                        conditions.entry(node.text()).or_default().push(node);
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
                    let is_condition = is_condition(node) || is_result(node);
                    let is_statement = is_statement(node);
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
                        out.alone.push(node.at());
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
                        together.push(vec![name, plain(value).child(Part::Expression)]);
                    }
                }
                Kind::OBJECT_BINDING_PATTERN | Kind::ARRAY_BINDING_PATTERN => {
                    let mut names = taken(node.children());
                    if node.parent().kind() == Kind::VARIABLE_DECLARATION {
                        names.push(node.parent().child(Part::Initializer));
                    }
                    together.push(names);
                }
                kind if FUNCTIONS.contains(&kind) => {
                    functions.push(node);
                    // `(kind, price) => …` for a `(...cart: Full | Empty) => void`
                    let parameters = node.children();
                    together.push(taken(
                        parameters.filter(|one| one.kind() == Kind::PARAMETER),
                    ));
                }
                _ => {}
            }
        }
        out.functions = Function::all(functions);
        together.iter().for_each(|names| out.join(names));
        let count = tests.len();
        for (number, (tested, test, says)) in tests.into_iter().enumerate() {
            let variable = holder(test);
            if !variable.is_missing() {
                out.held.insert(test.at(), variable.at());
                let known = out.depending.entry(variable.at());
                known.or_insert_with(|| depending(variable, &conditions));
            }
            let conditions = out.conditions(tree, test);
            let (by, about) = match says {
                Says::Own => (By::Itself, tested),
                Says::Whole => (By::Given, tested.child(Part::Expression)),
                _ => (By::Given, tested),
            };
            // Behind `return isText(node);` nothing stands for which it counts.
            let is_followed =
                |one: &Node| !is_result(*one) || is_condition(*one) || is_optional(*one);
            let within = match conditions.iter().any(is_followed) {
                true => Some(0..u32::MAX),
                false => deciding(test).map(|outer| outer.begin()..outer.end()),
            };
            let new = |tested| {
                Some(Test {
                    by,
                    within: within.clone().unwrap_or_default(),
                    ..Test::new(number, tested, test, test)?
                })
            };
            let function = function_around(test);
            let is_found = |one: &Node| is_result(*one) && function_around(*one) == function;
            if conditions.iter().any(is_found) {
                let about = match says {
                    Says::Whole if tested.is_word() => out.owners(tree, tested),
                    _ => vec![about],
                };
                for about in about {
                    let Some(parameter) = parameter(function, about) else {
                        continue;
                    };
                    let finds = out.finds.entry(function.at()).or_default();
                    finds.extend(new(about).map(|test| Finds {
                        parameter: parameter.at(),
                        test,
                        is_pick: matches!(says, Says::Part | Says::Whole),
                    }));
                }
            }
            if within.is_some() {
                let inside = out.inside(test);
                match says {
                    Says::Type | Says::Own => {
                        if let Some(test) = new(about) {
                            let first = first(&test.way).to_owned();
                            inside.tests.entry(first).or_default().push(test);
                        }
                    }
                    Says::Part => keep(&mut inside.picking, new(about)),
                    Says::Whole if tested.is_word() => keep(&mut inside.members, new(tested)),
                    Says::Whole => keep(&mut inside.picking, new(about)),
                }
            }
        }
        // `cart = next(cart)` in a loop also says something about the second cart.
        for (number, (target, by)) in (count..).zip(given) {
            let test = Test::new(number, target, by, target);
            keep(&mut out.inside(by).picking, test);
        }
        out
    }

    /// The function around a node, or the file.
    fn inside(&mut self, node: Node) -> &mut Function {
        let order = function_around(node).order();
        let found = self.functions.binary_search_by_key(&order, Function::order);
        &mut self.functions[found.unwrap_or_default()]
    }

    /// Takes names that get their values together. The function that declares the first one has them.
    fn join(&mut self, names: &[Node]) {
        let all = names
            .iter()
            .filter_map(|one| Some((way(*one)?, root(*one).at())));
        let all: Vec<_> = all.collect();
        if all.len() > 1 {
            let number = self.together.len();
            let groups = &mut self.inside(names[0]).groups;
            for (way, _) in &all {
                groups.entry(way.clone()).or_default().push(number);
            }
            self.together.push(all);
        }
    }

    /// The names that get their values together with this one, as far as that counts at this place.
    fn groups<'g>(&'g self, value: &str, at: u32) -> impl Iterator<Item = &'g Group> + use<'g> {
        let around = Function::around(&self.functions, at);
        let numbers = around.filter_map(|one| self.functions[one].groups.get(value));
        let mut numbers: Vec<_> = numbers.flatten().collect();
        numbers.sort();
        numbers.into_iter().map(|number| &self.together[*number])
    }

    /// The tests in the functions around a place that can say something there, in the order in which they were read.
    fn holding(&self, at: u32, tests: impl Fn(&Function) -> Option<&Vec<Test>>) -> Vec<&Test> {
        let around = Function::around(&self.functions, at);
        let all = around.filter_map(|one| tests(&self.functions[one]));
        let mut all: Vec<_> = all.flatten().filter(|test| test.holds_at(at)).collect();
        all.sort_by_key(|test| test.number);
        all
    }

    /// What this name is a member of: the cart behind `const { kind } = cart` and `const kind = cart.kind`.
    fn owners<'t>(&self, tree: &'t Tree, name: Node) -> Vec<Node<'t>> {
        let all = self.groups(&name.text(), name.begin()).flatten();
        let owners = all.filter_map(|(way, root)| {
            let root = tree.node(*root);
            // Not `total` in `const { kind, total } = cart`, and nothing for `cart.held.kind`.
            let is_name = root.parent().child(Part::Name) == root;
            (!is_name && root.text() == *way).then_some(root)
        });
        owners.collect()
    }

    fn assign(&mut self, target: Node, value: Node) {
        let target = plain(target);
        let patterns = [
            Kind::ARRAY_LITERAL_EXPRESSION,
            Kind::OBJECT_LITERAL_EXPRESSION,
        ];
        let ways: Vec<_> = match patterns.contains(&target.kind()) {
            // `[cart] = carts`
            true => {
                let all = target.below();
                let all: Vec<_> = all.filter_map(|one| Some((way(one)?, one))).collect();
                for (way, one) in &all {
                    let entry = one.parent();
                    if entry.kind() != Kind::PROPERTY_ASSIGNMENT || key(entry) != *one {
                        self.placed.entry(way.clone()).or_default().push(one.at());
                    }
                }
                all.into_iter().map(|(way, _)| way).collect()
            }
            // The list in `carts[0] = cart` and `carts[next()] = cart` gets its type from that, too.
            false => {
                let is_list = target.kind() == Kind::ELEMENT_ACCESS_EXPRESSION;
                let is_list = is_list && !member(target).is_quoted();
                let list = way(target.child(Part::Expression)).filter(|_| is_list);
                way(target).into_iter().chain(list).collect()
            }
        };
        for way in ways {
            self.assigned.entry(way).or_default().push(value.at());
        }
    }

    /// The tests that can say something about a value with a sign at this place.
    pub fn about(&self, value: &str, at: u32) -> impl Iterator<Item = &Test> {
        let tests = self.holding(at, |function| function.tests.get(first(value)));
        let tests = tests.into_iter();
        tests.filter(move |test| test.rest(value).is_some())
    }

    /// Those that only say which part of a union it is, and what is assigned to it. None is about a part of it.
    pub fn picking(&self, value: &str, at: u32) -> impl Iterator<Item = Test> {
        let own = self.holding(at, |function| function.picking.get(value));
        let groups = self.groups(value, at);
        let others = groups.flat_map(move |group| {
            let (own, others): (Vec<_>, Vec<_>) = group.iter().partition(|(way, _)| way == value);
            let tests = others
                .into_iter()
                .flat_map(move |(way, _)| self.holding(at, |function| function.members.get(way)));
            let root = own[0].1;
            // It is about the other one, but here it counts for this value.
            tests.map(move |test| Test {
                root,
                ..test.clone()
            })
        });
        own.into_iter().cloned().chain(others)
    }

    /// Does something in front of this test say of which type a value is? `isCase(cart) && cart.kind === "full"`
    pub fn is_told(&self, tree: &Tree, test: &Test, value: &str) -> bool {
        let at = tree.node(test.node).begin();
        self.about(value, at).next().is_some()
    }

    /// The calls that stand alone in the branches around a test: `if (isText(node)) { … } else { stop(); }`. `at`: the
    /// place behind it for which that matters. `declared`: the variable at the beginning of what is tested.
    pub fn ends<'t>(&self, test: &Test, tree: &'t Tree, at: u32, declared: Node) -> Vec<Node<'t>> {
        let has = |outer: &Node| (outer.begin()..outer.end()).contains(&at);
        let mut found = Vec::new();
        for condition in self.conditions(tree, tree.node(test.node)) {
            let above = condition.above();
            let above = above.take_while(|outer| !FUNCTIONS.contains(&outer.kind()));
            // A loop that declares the variable has another one each time.
            let comes_back = |outer: &Node| {
                COMING_BACK.contains(&outer.kind()) && has(outer) && !outer.covers(declared)
            };
            let branches = above.filter(|outer| BRANCHING.contains(&outer.kind()));
            let branches = branches.filter(|outer| outer.end() <= at || comes_back(outer));
            let Some(outermost) = branches.last() else {
                continue;
            };
            let first = self
                .alone
                .partition_point(|call| tree.node(*call).order() < outermost.order());
            let calls = self.alone[first..].iter().map(|call| tree.node(*call));
            let calls = calls.take_while(|call| outermost.covers(*call));
            found.extend(calls.filter(|call| {
                let around = call.above();
                let around = around.take_while(|outer| outermost.covers(*outer));
                let around: Vec<_> = around.collect();
                let is_inside = around.iter().any(|one| FUNCTIONS.contains(&one.kind()));
                // What stands behind such a call in its own branch never runs.
                let is_beside = |one: &Node| BRANCHING.contains(&one.kind()) && !has(one);
                !is_inside && around.iter().any(is_beside)
            }));
        }
        found
    }

    /// The conditions that depend on a test: itself, or each `is` behind `const is = isText(node)`.
    pub fn conditions<'t>(&self, tree: &'t Tree, test: Node<'t>) -> Vec<Node<'t>> {
        match self.held.get(&test.at()) {
            Some(variable) => {
                let depending = self.depending[variable].iter();
                depending.map(|one| tree.node(*one)).collect()
            }
            None => vec![test],
        }
    }

    /// What a function finds out when it returns what a test says.
    pub fn finds(&self, function: Node) -> &[Finds] {
        let finds = self.finds.get(&function.at());
        finds.map_or(&[], Vec::as_slice)
    }

    /// The nodes of all values that the file assigns to a variable or a field, and of those that it puts into
    /// a list.
    pub fn assigned(&self, way: &str) -> &[At] {
        self.assigned.get(way).map_or(&[], Vec::as_slice)
    }

    /// Where patterns give something to a variable or a field. What a key in front of it means, or its place in a list, says
    /// what that is.
    pub fn placed(&self, way: &str) -> &[At] {
        self.placed.get(way).map_or(&[], Vec::as_slice)
    }
}

fn keep(tests: &mut Tests, test: Option<Test>) {
    if let Some(test) = test {
        tests.entry(test.way.clone()).or_default().push(test);
    }
}

/// The variable at the beginning of a way. No other sign that [`Test::rest`] knows can stand there.
fn first(way: &str) -> &str {
    way.split_once('.').map_or(way, |(first, _)| first)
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

/// Does a value get something here? `cart = load()`, `for (cart of carts)`
pub fn is_assigning(by: Node) -> bool {
    let outer = by.parent();
    let is_loop = [Kind::FOR_OF_STATEMENT, Kind::FOR_IN_STATEMENT].contains(&outer.kind());
    ASSIGNING.contains(&by.child(Part::OperatorToken).kind())
        || by.kind() == Kind::VARIABLE_DECLARATION
        || is_loop && outer.child(Part::Expression) == by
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

/// What has more than one way through it.
const BRANCHING: [Kind; 11] = [
    Kind::CASE_BLOCK,
    Kind::CASE_CLAUSE,
    Kind::DEFAULT_CLAUSE,
    Kind::DO_STATEMENT,
    Kind::FOR_IN_STATEMENT,
    Kind::FOR_OF_STATEMENT,
    Kind::FOR_STATEMENT,
    Kind::IF_STATEMENT,
    Kind::LABELED_STATEMENT,
    Kind::TRY_STATEMENT,
    Kind::WHILE_STATEMENT,
];

/// What hands on the meaning of a condition.
const WHOLE: [Kind; 5] = [
    Kind::BINARY_EXPRESSION,
    Kind::NON_NULL_EXPRESSION,
    Kind::PARENTHESIZED_EXPRESSION,
    Kind::PREFIX_UNARY_EXPRESSION,
    Kind::SATISFIES_EXPRESSION,
];

/// What stands behind one of these runs after what stands in front of it, or only when that says so.
const DECIDING: [Kind; 4] = [
    Kind::AMPERSAND_AMPERSAND_TOKEN,
    Kind::BAR_BAR_TOKEN,
    Kind::COMMA_TOKEN,
    Kind::QUESTION_QUESTION_TOKEN,
];

/// `shape.constructor`, `shape["constructor"]`
pub fn is_constructor(value: Node) -> bool {
    let name = member(value);
    let is_name = value.kind() == Kind::PROPERTY_ACCESS_EXPRESSION || name.is_quoted();
    is_name && name.text() == "constructor"
}

/// What gets the meaning of a test.
fn taker(test: Node) -> Node {
    let mut outer = test.parent();
    while WHOLE.contains(&outer.kind()) {
        outer = outer.parent();
    }
    outer
}

/// The variable that has what a test says: `const isText = …`.
fn holder(test: Node) -> Node {
    let taker = taker(test);
    match taker.kind() {
        Kind::VARIABLE_DECLARATION => taker,
        _ => taker.missing(),
    }
}

fn function_around(node: Node) -> Node {
    let mut functions = node
        .above()
        .filter(|outer| FUNCTIONS.contains(&outer.kind()));
    functions.next().unwrap_or(node.missing())
}

/// `(node) => isText(node)`: is this what a function returns, and nobody has written what that is?
fn is_result(test: Node) -> bool {
    let taker = taker(test);
    let function = match taker.kind() {
        Kind::RETURN_STATEMENT => function_around(taker),
        kind if FUNCTIONS.contains(&kind) && taker.child(Part::Body).covers(test) => taker,
        _ => return false,
    };
    function.child(Part::Type).is_missing()
}

/// The parameter with the name of this value.
fn parameter<'t>(function: Node<'t>, value: Node<'t>) -> Option<Node<'t>> {
    let value = plain(value);
    let mut all = function.children().filter(|one| {
        let is_one = one.kind() == Kind::PARAMETER && one.child(Part::Name).is_word();
        is_one && one.child(Part::DotDotDotToken).is_missing()
    });
    all.find(|one| value.is_word() && one.child(Part::Name).text() == value.text())
}

/// The conditions that depend on a variable, also those that another one holds: `is` and `it` in
/// `const it = is && a; if (it) …`. `conditions`: all of a file, by name, in the order of the text.
fn depending<'t>(variable: Node<'t>, conditions: &HashMap<Cow<'t, str>, Vec<Node<'t>>>) -> Vec<At> {
    let (mut found, mut known) = (Vec::new(), HashSet::default());
    let mut variables = vec![variable];
    while let Some(variable) = variables.pop() {
        let all = conditions.get(&variable.child(Part::Name).text());
        let all = all.map_or(&[][..], Vec::as_slice);
        // Outside of this function a variable with the same name is another one. In a bundle there are thousands of them.
        let function = function_around(variable);
        let end = match function.is_missing() {
            true => u32::MAX,
            false => function.end(),
        };
        let first = all.partition_point(|one| one.begin() < function.begin());
        for one in all[first..].iter().take_while(|one| one.begin() < end) {
            if known.insert(one.at()) {
                found.push(one.at());
                let next = holder(*one);
                variables.extend((!next.is_missing()).then_some(next));
            }
        }
    }
    found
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

/// The largest expression in which something behind a test depends on it: `isFull(cart) && cart.total` in
/// `const total = isFull(cart) && cart.total;`, and `ok(cart), cart.total`.
pub fn deciding(test: Node) -> Option<Node> {
    let all = successors(Some(test), |inner| Some(inner.parent()));
    let all = all.take_while(|inner| WHOLE.contains(&inner.parent().kind()));
    let first = all.filter(|inner| {
        let outer = inner.parent();
        let operator = outer.child(Part::OperatorToken).kind();
        DECIDING.contains(&operator) && outer.child(Part::Left) == *inner
    });
    first.last().map(|inner| inner.parent())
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
    let taker = taker(test);
    (taker.kind() == Kind::CALL_EXPRESSION && is_statement(taker)).then_some(taker)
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

/// The way to a field for its own class: `this.total`. For `[KEY]` without a type the compiler looks at no value.
pub fn field(declared: Node) -> Option<String> {
    let name = spelled(declared);
    (!name.is_empty()).then(|| format!("this.{name}"))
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
    use std::collections::BTreeMap;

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
            ("if (isB(a[B.c])) a|[B.d].total;", &["isB(a[B.c])"]),
            ("if (isB(a[\"c\"])) a|[\"d\"].total;", &[]),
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
            (
                "const is = isB(a); function f() { if (is) a|.total; }",
                &["isB(a)"],
            ),
            // The other one is another variable.
            (
                "function f() { const is = isB(a); a|.total; } function g(is) { if (is) {} }",
                &[],
            ),
            ("const is = c && a instanceof B; a|.total;", &[]),
            // What a variable holds counts for the rest of the expression, and for nothing behind that.
            ("const b = isB(a) && a|.total;", &["isB(a)"]),
            ("const b = c && !(isB(a) && d) && a|.total;", &["isB(a)"]),
            ("const b = isB(a) && a.total; a|.total;", &[]),
            ("const b = isB(a) && a.total; if (b) a|.total;", &["isB(a)"]),
            ("while (c) { a|.total; const b = isB(a) && a.total; }", &[]),
            ("while (c) { const b = a|.total && isB(a); }", &[]),
            ("const b = (ok(a), a|.total);", &["ok(a)"]),
            ("function f() { return ok(a), a|.total; }", &["ok(a)"]),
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
            ("if (!isB(a)) { log(); } a|.total;", &["isB(a)"]),
            ("function f() { if (isB(a)) {} } a|.total;", &[]),
            // Nothing follows behind a result.
            ("function f() { if (c) { return isB(a); } a|.total; }", &[]),
            (
                "function f() { if (c) { const is = isB(a); return is; } a|.total; }",
                &[],
            ),
            (
                "function f() { return a instanceof B && a|.total; }",
                &["a instanceof B"],
            ),
            ("function f() { return isB(a) ?? a|.total; }", &["isB(a)"]),
            ("if (isB(a)) { run(() => a|.total); }", &["isB(a)"]),
            (
                "function f() { if (isB(a)) { run(() => { c(); a|.total; }); } }",
                &["isB(a)"],
            ),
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

    /// In a built file nearly everything has one of a few names. What a place looks at is what the functions around it
    /// have, however many others there are.
    #[test]
    fn thousands_of_functions_with_the_same_names() {
        const MANY: usize = 5000;
        let one =
            "function a(b) { const c = b && b.d, { e, f } = b; return e === 1 && c ? f : b.g; }\n";
        let tree = tree("a.js", &one.repeat(MANY));
        let guards = Guards::read(&tree);
        assert_eq!(guards.functions.len(), MANY + 1);
        assert!(guards.depending.values().all(|all| all.len() <= 1));
        let last = one.len() * (MANY - 1) + one.find("b.g").unwrap();
        let at = u32::try_from(last).unwrap();
        let around: Vec<_> = Function::around(&guards.functions, at).collect();
        assert_eq!(around, [MANY, 0]);
        let around = around.iter().map(|number| &guards.functions[*number]);
        let tests = around.flat_map(|one| [&one.tests, &one.picking, &one.members]);
        let tests = tests.flat_map(HashMap::values).flatten();
        assert_eq!(tests.count(), 6);
        assert_eq!(guards.groups("b", at).count(), 1);
        // `b.d`, and `e` and `e === 1` for the `b` that has this `e`.
        assert_eq!(guards.picking("b", at).count(), 3);
    }

    /// The compiler makes functions of some comments in JavaScript. They stand inside of what the comment is about.
    #[test]
    fn functions_in_a_comment() {
        let text = "/** @overload @param {string} b */\n\
                    /** @overload @param {number} b */\n\
                    /** @param {unknown} b */\n\
                    function a(b) { if (isC(b)) return b.d; }\n\
                    function e(b) { return b.d; }";
        let tree = tree("a.js", text);
        let guards = Guards::read(&tree);
        assert_eq!(guards.functions.len(), 5);
        for (function, wanted) in [("function a", 1), ("function e", 0)] {
            let at = text.find(function).unwrap();
            let at = at + text[at..].find("b.d").unwrap();
            let tests = guards.about("b.d", u32::try_from(at).unwrap());
            assert_eq!(tests.count(), wanted, "{function}");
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
            ("if ((a.b = c) === 1) a|.total;", "(a.b = c) === 1"),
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
            // A variable holds what the whole expression says.
            (
                "const b = a.kind === \"b\" && a|.total;",
                "a.kind === \"b\"",
            ),
            ("const b = a.kind === \"b\" && a.total; a|.total;", ""),
            ("const b = a.c ?? a|.total;", "a.c"),
            // One name says something about the others.
            ("const { b, a } = c; if (b === 1) a|.total;", "b === 1"),
            ("const { b, a } = c, d = b && a|.total;", "b"),
            ("const { b, a } = c; if (b) c|.total;", "b"),
            ("const [b, a] = c; b && a|.total;", "b"),
            ("const { b, ...a } = c; if (b) a|.total;", ""),
            ("const { b, a = 1 } = c; if (b) a|.total;", ""),
            ("const b = a.c; switch (b) { case 1: a|.total }", "1"),
            ("run((b, a) => b === 1 && a|.total);", "b === 1"),
            ("run((b: C, a) => b === 1 && a|.total);", ""),
            ("const { b, a } = c; if (isB(b)) a|.total;", ""),
            (
                "const { b, a } = c; function f() { if (b === 1) a|.total; }",
                "b === 1",
            ),
            // The other one is another variable.
            (
                "function f() { const { b } = a; } function g(b) { if (b === 1) a|.total; }",
                "",
            ),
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

    /// What only picks a part of a union has a `?` behind it.
    #[test]
    fn what_a_function_finds_out() {
        for (text, wanted) in [
            ("(a) => isB(a);", &["a isB(a)"][..]),
            ("(a) => a instanceof B;", &["a a instanceof B"]),
            ("(a) => !((a).isB()!);", &["a (a).isB()"]),
            ("(a) => a.b === 1;", &["a a.b === 1?", "a a.b?"]),
            ("(a) => typeof a.b === c;", &["a typeof a.b === c?"]),
            ("(a) => \"b\" in a;", &["a \"b\" in a?"]),
            ("(a) => !a.b;", &["a a.b?"]),
            (
                "(a) => { const b = a.c; return b === 1; }",
                &["a a.c?", "a b === 1?", "a b?"],
            ),
            ("(a) => { const { b } = a; return !b; }", &["a b?"]),
            // This says nothing about the other one.
            ("(a, b) => b === 1;", &["b b === 1?"]),
            (
                "(a, b) => b === 1; (a) => { const { b } = a; };",
                &["b b === 1?"],
            ),
            ("(a) => { const b = a.c.d; return b === 1; }", &[]),
            ("(a, b) => c && isB(b);", &["b isB(b)"]),
            ("function f(a) { return isB(a); }", &["a isB(a)"]),
            ("(a) => { const is = isB(a); return is; }", &["a isB(a)"]),
            (
                "(a) => { const is = isB(a), it = is; return !it; }",
                &["a isB(a)"],
            ),
            // Somebody has written what comes back.
            ("(a): boolean => isB(a);", &[]),
            // The test is about something else, or not what comes back.
            ("(a) => isB(b);", &[]),
            ("(a) => isB(a.b);", &[]),
            ("(a) => a.b.c;", &[]),
            ("(...a) => isB(a);", &[]),
            ("({ a }) => isB(a);", &[]),
            ("(a) => () => isB(a);", &[]),
            ("(a) => { const is = isB(a); return () => is; }", &[]),
            ("(a) => isB(a) ? 1 : 2;", &[]),
            ("(a) => { if (isB(a)) {} };", &[]),
        ] {
            let tree = tree("a.ts", text);
            let guards = Guards::read(&tree);
            let source = tree.root().text();
            let mut below = tree.root().below();
            let function = below.find(|node| FUNCTIONS.contains(&node.kind())).unwrap();
            let finds = guards.finds(function).iter().map(|one| {
                let test = tree.node(one.test.node);
                let test = source[test.begin() as usize..test.end() as usize].trim();
                let name = tree.node(one.parameter).child(Part::Name).text();
                format!("{name} {test}{}", if one.is_pick { "?" } else { "" })
            });
            let finds: Vec<_> = finds.collect();
            assert_eq!(finds, wanted, "{text}");
        }
    }

    #[test]
    fn calls_that_may_never_come_back() {
        for (text, wanted) in [
            (
                "if (!isB(a)) { log(); process.exit(1); } a|.total;",
                &["log()", "process.exit(1)"][..],
            ),
            ("if (isB(a)) {} else { stop(); } a|.total;", &["stop()"]),
            (
                "if (c) { ok(a); } else { stop(); } a|.total;",
                &["ok(a)", "stop()"],
            ),
            ("if (c) { a = b; } else { d = stop(); } a|.total;", &[]),
            (
                "if (c) { if (d) { a = b; } } else { stop(); } a|.total;",
                &["stop()"],
            ),
            (
                "switch (c) { case 1: a = b; break; default: stop(); } a|.total;",
                &["stop()"],
            ),
            (
                "switch (c) { case 1: a = b; stop(); case 2: a|.total; }",
                &["stop()"],
            ),
            (
                "switch (c) { default: a = b; stop(); case 2: a|.total; }",
                &["stop()"],
            ),
            ("try { a = b; } catch { stop(); } a|.total;", &["stop()"]),
            (
                "c: { if (isB(a)) { break c; } stop(); } a|.total;",
                &["stop()"],
            ),
            ("while (!isB(a)) { stop(); } a|.total;", &["stop()"]),
            (
                "const is = isB(a); if (!is) { stop(); } a|.total;",
                &["stop()"],
            ),
            (
                "const is = isB(a), it = !is; if (it) { stop(); } a|.total;",
                &["stop()"],
            ),
            // The test holds on all ways to this place, or on none.
            ("if (isB(a)) { if (c) { stop(); } a|.total; }", &[]),
            ("if (isB(a)) { a|.total; } else { stop(); }", &[]),
            ("ok(a); if (c) { stop(); } a|.total;", &[]),
            ("if (c) { stop(); } a|.total; ok(a);", &[]),
            ("if (isB(a)) { b = () => { stop(); }; } a|.total;", &[]),
            // In a loop it also counts for what stands in front of it.
            (
                "let a; for (;;) { a|.total; if (isB(a)) { stop(); } log(); }",
                &["stop()"],
            ),
            (
                "for (const a of b) { a|.total; if (isB(a)) { stop(); } }",
                &[],
            ),
        ] {
            let (before, behind) = text.split_once('|').unwrap();
            let tree = tree("a.ts", &format!("{before}{behind}"));
            let variable = tree.name_at(u32::try_from(before.len()).unwrap());
            let (guards, at) = (Guards::read(&tree), variable.end() - 1);
            let is_declared = |node: &Node| {
                let name = node.child(Part::Name);
                node.kind() == Kind::VARIABLE_DECLARATION && name.text() == "a"
            };
            let mut below = tree.root().below();
            let declared = below.find(is_declared).unwrap_or(variable.missing());
            let way = reference(variable);
            let tests = guards.about(&way, at).cloned();
            let tests = tests.chain(guards.picking("a", at));
            let ends = tests.flat_map(|test| guards.ends(&test, &tree, at, declared));
            let ends: BTreeMap<_, _> = ends.map(|call| (call.order(), call)).collect();
            let source = tree.root().text();
            let ends = ends.into_values();
            let ends = ends.map(|call| source[call.begin() as usize..call.end() as usize].trim());
            assert_eq!(ends.collect::<Vec<_>>(), wanted, "{text}");
        }
    }

    #[test]
    fn values_that_are_assigned() {
        let text = "a = 1; b.c ??= 2; this.d = 3; e.push(4, 5); e[f()] = 6; [g, h] = 7; for (g of 8) {} \
                    ({ i: j } = 9); a === 10; k[0] = 11; k[\"l\"] = 12; ({ m, n: [this.o] } = 13);";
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
            ("k", &["11"]),
            ("k.0", &["11"]),
            ("k.l", &["12"]),
            ("m", &["13"]),
            ("this.o", &["13"]),
        ] {
            let values = guards.assigned(way).iter();
            let values = values.map(|value| tree.node(*value).text().into_owned());
            assert_eq!(values.collect::<Vec<_>>(), wanted, "{way}");
        }
        // Only patterns give something by a key or by a place in a list.
        for (way, wanted) in [
            ("g", &["g"][..]),
            ("j", &["j"]),
            ("m", &["m"]),
            ("this.o", &["this.o"]),
            ("a", &[]),
            ("i", &[]),
            ("n", &[]),
        ] {
            let places = guards.placed(way).iter();
            let places = places.map(|place| tree.node(*place).source());
            assert_eq!(places.collect::<Vec<_>>(), wanted, "{way}");
        }
    }

    #[test]
    fn fields_of_a_class() {
        let tree = tree("a.ts", "class A { b; [\"c\"]; 0; [D]; #e; }");
        let fields = tree.root().below();
        let fields = fields.filter(|node| node.kind() == Kind::PROPERTY_DECLARATION);
        let fields: Vec<_> = fields.map(|node| field(node).unwrap_or_default()).collect();
        assert_eq!(fields, ["this.b", "this.c", "this.0", "", "this.#e"]);
    }
}
