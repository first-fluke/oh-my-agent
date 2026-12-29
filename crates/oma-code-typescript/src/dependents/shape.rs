//! How a declaration of TypeScript looks to others, read from the syntax tree of its file alone.
//!
//! Most edits change the inside of a function, and nobody else notices. So a declaration is written down here as the
//! compiler sees it from other files: the types that somebody has written, and where nobody has, everything that the type
//! follows from. That can be other declarations, and these stand in [`Shape::uses`].
//!
//! What a function gives back without a written type follows from its body. Most components return nothing but elements, and
//! then it says nothing. Otherwise the body counts when the return type depends on it.

use std::collections::BTreeSet;

use oma_code_core::dependents::{Shape, Taken, Uses};
use rustc_hash::FxHashSet as HashSet;
use tsrs_ast::{Kind as K, ModifierFlags, NodeFlags};
use tsrs_core::P;

use super::uses::{loaded, module_name, taken_of};
use crate::tree::range;

pub type At = P<tsrs_ast::Node>;

/// Does the type of a literal say which one it is?
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Literal {
    /// `let full = 8` is a number.
    Wide,
    /// `const full = 8` is 8, but in `const cart = { full: 8 }` it is a number.
    Here,
    /// Everything inside is as it is written, too: with `as const`, or as an argument.
    All,
}

impl Literal {
    fn inside(self) -> Self {
        match self {
            Self::All => Self::All,
            Self::Wide | Self::Here => Self::Wide,
        }
    }
}

/// A shape on the way.
pub struct Drawing<'t> {
    /// The text of the file.
    source: &'t str,
    /// Is it JavaScript?
    is_script: bool,
    pub shape: Shape,
    /// Are the members of what it draws now those of the declaration itself?
    has_members: bool,
}

impl<'t> Drawing<'t> {
    pub fn new(source: &'t str, is_script: bool) -> Self {
        Self {
            source,
            is_script,
            shape: Shape::default(),
            has_members: true,
        }
    }

    /// Another one for a part of this.
    fn fresh(&self) -> Self {
        Self {
            has_members: false,
            ..Self::new(self.source, self.is_script)
        }
    }

    fn join(&mut self, part: Self) {
        self.shape.join(part.shape);
    }

    fn say(&mut self, word: &str) {
        self.shape.text.push(' ');
        self.shape.text += word;
    }

    /// Adds the words between two places that belong to no node of their own, like `extends`. How something is laid out
    /// does not count, and neither do comments.
    fn between(&mut self, from: u32, to: u32) {
        let mut rest = self.source.get(from as usize..to as usize).unwrap_or("");
        loop {
            rest = rest.trim_start_matches(|sign: char| {
                sign.is_whitespace() || matches!(sign, ',' | ';' | '\u{feff}')
            });
            let Some(first) = rest.chars().next() else {
                return;
            };
            if let Some(behind) = rest.strip_prefix("//") {
                rest = behind.split_once('\n').map_or("", |(_, behind)| behind);
            } else if let Some(behind) = rest.strip_prefix("/*") {
                rest = behind.split_once("*/").map_or("", |(_, behind)| behind);
            } else {
                let is_part =
                    |sign: char| sign.is_alphanumeric() || matches!(sign, '_' | '$' | '#');
                let length = rest.find(|sign| !is_part(sign)).unwrap_or(rest.len());
                let (word, behind) = rest.split_at(length.max(first.len_utf8()));
                self.say(word);
                rest = behind;
            }
        }
    }

    /// Adds the words of a node itself, and for each of its children what `add` makes of it.
    fn parts(&mut self, node: At, mut add: impl FnMut(&mut Self, At)) {
        let (mut at, end) = range(node);
        node.for_each_child(&mut |child| {
            // The compiler makes types from the comments of JavaScript. These stand somewhere else.
            if !child.flags().intersects(NodeFlags::Reparsed) {
                let (from, to) = range(child);
                self.between(at, from.max(at));
                at = at.max(to);
            }
            add(self, child);
            false
        });
        self.between(at, end.max(at));
    }

    /// A name that stands for something else.
    fn name(&mut self, node: At) {
        let name = node.text();
        self.say(name);
        // These have no declaration, and nobody changes them.
        if !["undefined", "NaN", "Infinity"].contains(&name) {
            self.shape.uses.add(name, Taken::All);
        }
    }

    /// The name of what is declared here, or of a part of something.
    fn own(&mut self, node: At) {
        match plain(node) {
            "" => self.all(node),
            name => self.say(name),
        }
    }

    /// Adds everything that stands in a node. In a type every word counts.
    pub fn all(&mut self, node: At) {
        match node.kind() {
            K::Identifier => self.name(node),
            K::ThisKeyword => {
                self.say("this");
                self.shape.uses.add("this", Taken::All);
            }
            // The quotation marks do not matter.
            K::StringLiteral | K::NoSubstitutionTemplateLiteral => {
                self.say("'");
                self.shape.text += node.text();
                self.shape.text.push('\'');
            }
            K::TemplateHead | K::TemplateMiddle | K::TemplateTail | K::RegularExpressionLiteral => {
                self.say("`");
                self.shape.text += node.text();
                self.shape.text.push('`');
            }
            K::PropertyAccessExpression | K::QualifiedName => self.part(node, Self::all),
            K::ParenthesizedType | K::ParenthesizedExpression => self.children(node),
            // A long one can begin with a `|`.
            K::UnionType | K::IntersectionType => {
                self.say(if node.kind() == K::UnionType {
                    "|("
                } else {
                    "&("
                });
                self.children(node);
                self.say(")");
            }
            K::ImportType => self.import_type(node),
            K::Parameter => self.parameter(node),
            K::ShorthandPropertyAssignment => self.children(node),
            K::ClassDeclaration | K::ClassExpression => self.class(node),
            K::CallExpression if loaded(node).is_some() => self.load(node),
            _ if is_function(node) && node.body().is_some() => self.function(node, Literal::Wide),
            _ => {
                let names = [node.name(), property_name(node)];
                self.parts(node, |this, child| match names.contains(&Some(child)) {
                    true => this.own(child),
                    false => this.all(child),
                });
            }
        }
    }

    fn children(&mut self, node: At) {
        node.for_each_child(&mut |child| {
            self.all(child);
            false
        });
    }

    /// `cart.total`, where only `total` counts of `cart`.
    fn part(&mut self, node: At, add: impl FnOnce(&mut Self, At)) {
        let (whole, part) = access(node);
        match root_of(whole) {
            Some(root) => {
                self.say(root);
                self.shape.uses.add(root, Taken::part(part.text()));
            }
            None => add(self, whole),
        }
        let can_be_missing =
            node.kind() == K::PropertyAccessExpression && node.question_dot_token().is_some();
        self.say(if can_be_missing { "?." } else { "." });
        self.say(part.text());
    }

    /// `import("./cart").Cart` and `typeof import("./cart")`
    fn import_type(&mut self, node: At) {
        let type_ = node.as_import_type_node();
        let Some(path) = path_of(type_.argument) else {
            return self.parts(node, Self::all);
        };
        if type_.is_type_of {
            self.say("typeof");
        }
        let taken = type_.qualifier.map(first_of);
        self.module(path, taken.map_or(Taken::All, Taken::part));
        if let Some(qualifier) = type_.qualifier {
            // Of what it is a part stands above.
            let mut names = self.fresh();
            names.all(qualifier);
            self.shape.text += &names.shape.text;
        }
        for argument in node.type_arguments() {
            self.all(*argument);
        }
    }

    /// A module that is loaded where something uses it.
    fn module(&mut self, path: &str, taken: Taken) {
        let name = module_name(path);
        self.say(&name);
        self.shape.uses.add(&name, taken);
    }

    fn load(&mut self, node: At) {
        if let Some(path) = loaded(node) {
            self.module(path, taken_of(node));
        }
    }

    /// Adds what the type of a value follows from.
    pub fn value(&mut self, node: At, literal: Literal) {
        let is_wide = literal == Literal::Wide;
        match node.kind() {
            K::ParenthesizedExpression => {
                self.value(node.as_parenthesized_expression().expression.get(), literal);
            }
            K::NumericLiteral if is_wide => self.say("number"),
            K::BigIntLiteral if is_wide => self.say("bigint"),
            K::StringLiteral | K::NoSubstitutionTemplateLiteral if is_wide => self.say("string"),
            K::TrueKeyword | K::FalseKeyword if is_wide => self.say("boolean"),
            K::TemplateExpression if literal != Literal::All => self.say("string"),
            K::RegularExpressionLiteral => self.say("RegExp"),
            K::JsxElement | K::JsxSelfClosingElement | K::JsxFragment => self.say("JSX"),
            K::TypeOfExpression => self.say("typeof"),
            K::VoidExpression => self.say("undefined"),
            K::DeleteExpression => self.say("boolean"),
            K::AsExpression | K::TypeAssertionExpression => self.told(node),
            K::SatisfiesExpression => {
                let satisfies = node.as_satisfies_expression();
                self.value(satisfies.expression, Literal::All);
                self.say("satisfies");
                self.all(satisfies.type_);
            }
            K::NonNullExpression => {
                if let Some(value) = node.expression() {
                    self.value(value, literal);
                }
                self.say("!");
            }
            K::PrefixUnaryExpression => {
                let unary = node.as_prefix_unary_expression();
                match unary.operator {
                    K::ExclamationToken => return self.say("boolean"),
                    K::MinusToken if !is_wide => self.say("-"),
                    _ => {}
                }
                self.value(unary.operand, literal);
            }
            K::PostfixUnaryExpression => {
                self.value(node.as_postfix_unary_expression().operand, Literal::Wide);
            }
            K::BinaryExpression => self.binary(node, literal),
            K::ConditionalExpression => self.conditional(node, literal),
            K::CallExpression if loaded(node).is_some() => self.load(node),
            K::CallExpression => {
                self.value(node.as_call_expression().expression, Literal::All);
                if node.question_dot_token().is_some() {
                    self.say("?.");
                }
                self.arguments(node);
            }
            K::NewExpression => {
                self.say("new");
                self.value(node.as_new_expression().expression, Literal::All);
                self.arguments(node);
            }
            K::PropertyAccessExpression => {
                self.part(node, |this, whole| this.value(whole, Literal::All));
            }
            K::ElementAccessExpression => {
                let access = node.as_element_access_expression();
                self.value(access.expression, Literal::All);
                self.say("[");
                self.value(access.argument_expression, Literal::All);
                self.say("]");
            }
            K::ObjectLiteralExpression => self.object(node, literal.inside()),
            K::ArrayLiteralExpression => {
                self.say("[");
                for one in node.elements() {
                    self.value(*one, literal.inside());
                }
                self.say("]");
            }
            K::SpreadElement => {
                self.say("...");
                self.value(node.as_spread_element().expression, literal);
            }
            K::AwaitExpression => {
                self.say("await");
                self.value(node.as_await_expression().expression, literal);
            }
            K::ArrowFunction | K::FunctionExpression => self.function(node, literal),
            _ => self.all(node),
        }
    }

    /// `cart as Cart` says all there is, but `as const` only that everything stays as it is written.
    fn told(&mut self, node: At) {
        let (Some(value), Some(type_)) = (node.expression(), node.type_node()) else {
            return;
        };
        let is_const = type_.kind() == K::TypeReference
            && plain(type_.as_type_reference_node().type_name) == "const";
        if is_const {
            self.say("const");
            self.value(value, Literal::All);
        } else {
            self.all(type_);
        }
    }

    fn arguments(&mut self, node: At) {
        self.say("(");
        node.type_arguments().iter().for_each(|one| self.all(*one));
        self.say("|");
        for argument in node.arguments() {
            self.value(*argument, Literal::All);
        }
        self.say(")");
    }

    fn binary(&mut self, node: At, literal: Literal) {
        let binary = node.as_binary_expression();
        let (left, right) = (binary.left, binary.right.get());
        let operator = binary.operator_token.kind();
        match operator {
            _ if is_comparison(operator) => self.say("boolean"),
            K::EqualsToken | K::CommaToken => self.value(right, literal),
            K::AmpersandAmpersandToken | K::BarBarToken | K::QuestionQuestionToken => {
                self.say(match operator {
                    K::AmpersandAmpersandToken => "&&",
                    K::BarBarToken => "||",
                    _ => "??",
                });
                self.value(left, literal);
                self.value(right, literal);
            }
            K::PlusToken if is_text(left) || is_text(right) => self.say("string"),
            // A number, unless one of them is a text or a `bigint`.
            _ => {
                self.value(left, Literal::Wide);
                self.value(right, Literal::Wide);
            }
        }
    }

    fn conditional(&mut self, node: At, literal: Literal) {
        let conditional = node.as_conditional_expression();
        let mut both = self.fresh();
        both.value(conditional.when_true, literal);
        both.say(":");
        both.value(conditional.when_false, literal);
        self.say("?");
        if mentions(conditional.condition, &both.shape.uses) {
            self.all(conditional.condition);
        }
        self.join(both);
    }

    fn object(&mut self, node: At, literal: Literal) {
        self.say("{");
        for property in node.properties() {
            let from = self.shape.text.len();
            match property.kind() {
                K::PropertyAssignment => {
                    let assignment = property.as_property_assignment();
                    if let Some(name) = property.name() {
                        self.own(name);
                    }
                    self.say(":");
                    match property.type_node() {
                        Some(type_) => self.all(type_),
                        None => self.value(assignment.initializer.get(), literal),
                    }
                }
                K::SpreadAssignment => {
                    self.say("...");
                    self.value(property.as_spread_assignment().expression, literal);
                }
                K::MethodDeclaration | K::GetAccessor | K::SetAccessor => {
                    self.method(*property, literal);
                }
                _ => self.all(*property),
            }
            self.note(*property, from);
        }
        self.say("}");
    }

    /// Remembers what has been said since then as that of a member.
    fn note(&mut self, member: At, from: usize) {
        let name = member.name().map_or("", plain);
        if self.has_members && !name.is_empty() {
            let text = self.shape.text[from..].to_owned();
            *self.shape.members.entry(name.to_owned()).or_default() += &text;
        }
    }

    fn modifiers(&mut self, node: At) {
        for modifier in node.modifier_nodes() {
            let is_left_out = matches!(
                modifier.kind(),
                K::Decorator
                    | K::ExportKeyword
                    | K::DefaultKeyword
                    | K::DeclareKeyword
                    | K::OverrideKeyword
            );
            if !is_left_out {
                let (from, to) = range(*modifier);
                self.between(from, to);
            }
        }
    }

    fn method(&mut self, node: At, literal: Literal) {
        self.modifiers(node);
        self.say(match node.kind() {
            K::GetAccessor => "get",
            K::SetAccessor => "set",
            _ => "method",
        });
        for part in [node.name(), node.postfix_token()].into_iter().flatten() {
            self.own(part);
        }
        self.function(node, literal);
    }

    /// A parameter without its name: no call says it.
    fn parameter(&mut self, node: At) {
        let parameter = node.as_parameter_declaration();
        let name = parameter.name;
        // `constructor(private cart: Cart)` declares a property, too.
        if !node.modifier_nodes().is_empty() {
            self.modifiers(node);
            self.own(name);
        }
        if plain(name) == "this" {
            self.say("this");
        }
        if parameter.dot_dot_dot_token().is_some() {
            self.say("...");
        }
        let default = parameter.initializer();
        if parameter.question_token().is_some() || default.is_some() {
            self.say("?");
        }
        match (node.type_node(), default) {
            (Some(type_), _) => self.all(type_),
            (None, Some(default)) => self.value(default, Literal::Wide),
            (None, None) if name.kind() == K::Identifier => self.say("any"),
            (None, None) => self.all(name),
        }
        self.say(";");
    }

    /// A function, a method or an accessor: what it takes, and what it gives back.
    pub fn function(&mut self, node: At, literal: Literal) {
        if node.modifier_flags().intersects(ModifierFlags::Async) {
            self.say("async");
        }
        self.say(if is_generator(node) { "*(" } else { "(" });
        let mut inner = self.fresh();
        let mut own = Vec::new();
        for one in node.type_parameters() {
            inner.all(*one);
            inner.say(";");
            own.extend(one.name().map(|name| name.text()));
        }
        inner.say("(");
        let type_ = node.type_node();
        // `(cart: unknown): cart is Cart` calls a parameter by its name.
        let is_told = type_.is_some_and(|type_| type_.kind() == K::TypePredicate);
        for parameter in node.parameters() {
            let name = parameter.as_parameter_declaration().name;
            let first = own.len();
            bound(name, &mut own);
            if is_told {
                own[first..].iter().for_each(|name| inner.say(name));
            }
            inner.parameter(*parameter);
        }
        inner.say(")");
        match (type_, node.body()) {
            (Some(type_), _) => inner.all(type_),
            (None, Some(body)) if is_generator(node) => inner.all(body),
            (None, Some(body)) => inner.results(body, literal),
            (None, None) => {}
        }
        // What `this` is says whoever is around it.
        for name in own.into_iter().filter(|name| *name != "this") {
            inner.shape.uses.remove(name);
        }
        self.join(inner);
        self.say(")");
    }

    /// For inferred results, only JSX elements and literals tell us their type
    /// independently of the statements around them. Keep the whole body otherwise.
    fn results(&mut self, body: At, literal: Literal) {
        fn returns(node: At, results: &mut Vec<Option<At>>) {
            if node.kind() == K::ReturnStatement {
                results.push(node.expression());
            } else if !is_function(node) {
                node.for_each_child(&mut |child| {
                    returns(child, results);
                    false
                });
            }
        }
        fn simple(node: At) -> bool {
            match node.kind() {
                K::ParenthesizedExpression => node.expression().is_some_and(simple),
                K::JsxElement | K::JsxSelfClosingElement | K::JsxFragment | K::NullKeyword => true,
                _ => is_literal(node),
            }
        }
        let mut results = Vec::new();
        let block = body.kind() == K::Block;
        if block {
            returns(body, &mut results);
        } else {
            results.push(Some(body));
        }
        if results.iter().flatten().any(|value| !simple(*value)) {
            return self.all(body);
        }
        self.say("=>");
        let mut types = BTreeSet::new();
        for value in results.iter().flatten() {
            let mut part = self.fresh();
            part.value(*value, Literal::Here);
            types.insert(part.shape.text);
        }
        if let ([Some(first), ..], 1, Literal::Here | Literal::Wide) =
            (&results[..], types.len(), literal)
            && is_literal(*first)
        {
            self.value(*first, Literal::Wide);
        } else {
            self.shape.text.extend(types);
        }
        if block && !leaves(body) || results.contains(&None) {
            self.say("end");
        }
    }

    pub fn variable(&mut self, node: At) {
        let variable = node.as_variable_declaration();
        if variable.name.kind() != K::Identifier {
            self.all(variable.name);
        }
        let list = node.parent();
        let is_const = list.is_some_and(|list| list.flags().intersects(NodeFlags::Const));
        self.say(if is_const { "const" } else { "let" });
        let literal = if is_const {
            Literal::Here
        } else {
            Literal::Wide
        };
        match (node.type_node(), node.initializer()) {
            (Some(type_), _) => self.all(type_),
            (None, Some(value)) => self.value(value, literal),
            (None, None) => {
                let loop_ = list.and_then(|list| list.parent());
                let is_loop =
                    |one: &At| matches!(one.kind(), K::ForOfStatement | K::ForInStatement);
                if let Some(loop_) = loop_.filter(is_loop) {
                    self.say("of");
                    self.value(loop_.as_for_in_or_of_statement().expression, Literal::Wide);
                }
            }
        }
    }

    pub fn class(&mut self, node: At) {
        let mut inner = self.fresh();
        inner.has_members = self.has_members;
        inner.type_parameters(node);
        inner.modifiers(node);
        for clause in heritage(node) {
            let clause = clause.as_heritage_clause();
            // The compiler only compares a class with what it implements. The class has nothing from there that others see.
            if clause.token != K::ExtendsKeyword {
                continue;
            }
            inner.say("extends");
            for type_ in clause.types.get().nodes() {
                inner.value(
                    type_.as_expression_with_type_arguments().expression,
                    Literal::All,
                );
                type_
                    .type_arguments()
                    .iter()
                    .for_each(|one| inner.all(*one));
            }
        }
        inner.say("{");
        // Of a method with several forms nobody sees the one with the body.
        let forms = node.members().iter();
        let forms = forms.filter(|one| is_function(**one) && one.body().is_none());
        let forms: HashSet<_> = forms.filter_map(|one| one.name().map(plain)).collect();
        let mut hidden = Vec::new();
        for member in node.members() {
            let name = member.name().map_or("", plain);
            if forms.contains(name) && is_function(*member) && member.body().is_some() {
                continue;
            }
            if is_private(*member) {
                hidden.push(*member);
                // Nobody can use it, but two classes with one are never the same.
                inner.say("private");
                if !name.starts_with('#') {
                    inner.say(name);
                }
                continue;
            }
            let from = inner.shape.text.len();
            inner.member(*member, node);
            inner.note(*member, from);
        }
        // What a visible member gives back can follow from hidden ones.
        while let Some(at) = hidden.iter().position(|member| {
            let name = member.name().map_or("", plain);
            takes(&inner.shape.uses, "this", name)
        }) {
            let member = hidden.swap_remove(at);
            inner.member(member, node);
        }
        inner.say("}");
        inner.shape.uses.remove("this");
        inner.forget_types(node);
        self.join(inner);
    }

    fn member(&mut self, node: At, class: At) {
        match node.kind() {
            K::PropertyDeclaration => {
                self.modifiers(node);
                for part in [node.name(), node.postfix_token()].into_iter().flatten() {
                    self.own(part);
                }
                let is_fixed = node.modifier_flags().intersects(ModifierFlags::Readonly);
                match (node.type_node(), node.initializer()) {
                    (Some(type_), _) => self.all(type_),
                    (None, Some(value)) => {
                        self.value(
                            value,
                            if is_fixed {
                                Literal::Here
                            } else {
                                Literal::Wide
                            },
                        );
                    }
                    // The compiler looks at what the class gives it.
                    (None, None) => self.taken_by(class, node.name().map(plain)),
                }
                self.say(";");
            }
            K::MethodDeclaration | K::GetAccessor | K::SetAccessor => {
                self.method(node, Literal::Wide);
            }
            K::Constructor => {
                self.modifiers(node);
                self.say("constructor(");
                node.parameters()
                    .iter()
                    .for_each(|one| self.parameter(*one));
                self.say(")");
                if self.is_script {
                    self.taken_by(class, None);
                }
            }
            K::ClassStaticBlockDeclaration | K::SemicolonClassElement => {}
            _ => self.all(node),
        }
    }

    /// What a class gives to its members with `this.total = 8`, or to this one.
    fn taken_by(&mut self, class: At, member: Option<&str>) {
        let mut found = Vec::new();
        let functions = class.members().iter().filter(|one| is_function(**one));
        for body in functions.filter_map(|one| one.body()) {
            given_to_this(body, &mut found);
        }
        for (name, value) in found {
            if member.is_none_or(|member| member == name) {
                self.say(name);
                self.say("=");
                self.value(value, Literal::Wide);
            }
        }
    }

    /// An interface, a type with a name, or an `enum`.
    pub fn type_(&mut self, node: At) {
        self.modifiers(node);
        if node.kind() != K::EnumDeclaration {
            self.type_parameters(node);
        }
        heritage(node).into_iter().for_each(|one| self.all(one));
        let type_ = node.type_node();
        let list = type_.unwrap_or(node);
        match list.kind() {
            K::TypeLiteral | K::InterfaceDeclaration | K::EnumDeclaration => {
                self.say("{");
                for member in list.members() {
                    let from = self.shape.text.len();
                    self.all(*member);
                    self.say(";");
                    self.note(*member, from);
                }
                self.say("}");
            }
            _ => type_.into_iter().for_each(|type_| self.all(type_)),
        }
        if node.kind() != K::EnumDeclaration {
            self.forget_types(node);
        }
    }

    fn type_parameters(&mut self, node: At) {
        for one in node.type_parameters() {
            self.all(*one);
            self.say(";");
        }
    }

    fn forget_types(&mut self, node: At) {
        for name in node.type_parameters().iter().filter_map(|one| one.name()) {
            self.shape.uses.remove(name.text());
        }
    }
}

fn has(uses: &Uses, name: &str) -> bool {
    uses.get(name).is_some()
}

/// Does something use this part of it?
fn takes(uses: &Uses, name: &str, part: &str) -> bool {
    match uses.get(name) {
        Some(Taken::Parts(parts)) => parts.contains(part),
        Some(Taken::All) => true,
        None => false,
    }
}

/// The text of a name or a key; empty for one that is computed, and for everything else.
pub fn plain(node: At) -> &'static str {
    match node.kind() {
        K::Identifier
        | K::PrivateIdentifier
        | K::StringLiteral
        | K::NumericLiteral
        | K::NoSubstitutionTemplateLiteral => node.text(),
        _ => "",
    }
}

/// The names in a node that mean no variable: of the property that a pattern takes, and of the parameter in `cart is Cart`.
pub fn property_name(node: At) -> Option<At> {
    match node.kind() {
        K::BindingElement => node.property_name(),
        K::TypePredicate => Some(node.as_type_predicate_node().parameter_name),
        _ => None,
    }
}

/// `cart` and `total` of `cart.total`.
pub fn access(node: At) -> (At, At) {
    if node.kind() == K::QualifiedName {
        let name = node.as_qualified_name();
        (name.left, name.right)
    } else {
        let access = node.as_property_access_expression();
        (access.expression, access.name)
    }
}

/// The path in `import("./cart")` when that is a type.
pub fn path_of(argument: At) -> Option<&'static str> {
    let text = match argument.kind() {
        K::LiteralType => argument.as_literal_type_node().literal,
        _ => argument,
    };
    (text.kind() == K::StringLiteral).then(|| text.text())
}

/// `cart` for `cart`, `(cart)` and `cart!`, and `this` for `this`.
pub fn root_of(node: At) -> Option<&'static str> {
    match node.kind() {
        K::Identifier => Some(node.text()),
        K::ThisKeyword => Some("this"),
        K::ParenthesizedExpression | K::NonNullExpression => node.expression().and_then(root_of),
        _ => None,
    }
}

/// `cart` and `total` of `cart.total.sum`.
fn part_of(node: At) -> Option<(&'static str, &'static str)> {
    match node.kind() {
        K::PropertyAccessExpression => {
            let (whole, part) = access(node);
            let root = root_of(whole).map(|root| (root, part.text()));
            root.or_else(|| part_of(whole))
        }
        K::NonNullExpression => node.expression().and_then(part_of),
        _ => None,
    }
}

/// `Shop` of `Shop.Cart`.
pub fn first_of(name: At) -> &'static str {
    match name.kind() {
        K::QualifiedName => first_of(name.as_qualified_name().left),
        _ => plain(name),
    }
}

/// The names that a variable or a pattern declares.
pub fn bound(name: At, names: &mut Vec<&'static str>) {
    match name.kind() {
        K::Identifier => names.push(name.text()),
        K::ObjectBindingPattern | K::ArrayBindingPattern => {
            let elements = name.elements().iter();
            let elements = elements.filter(|one| one.kind() == K::BindingElement);
            for name in elements.filter_map(|one| one.name()) {
                bound(name, names);
            }
        }
        _ => {}
    }
}

/// The values that something gives to members of `this`.
fn given_to_this(node: At, found: &mut Vec<(&'static str, At)>) {
    if node.kind() == K::BinaryExpression {
        let binary = node.as_binary_expression();
        if binary.operator_token.kind() == K::EqualsToken
            && let Some(("this", part)) = part_of(binary.left)
        {
            found.push((part, binary.right.get()));
        }
    }
    node.for_each_child(&mut |child| {
        given_to_this(child, found);
        false
    });
}

/// Does a node use one of these names? What a function in it does later is another matter.
fn mentions(node: At, names: &Uses) -> bool {
    match node.kind() {
        K::Identifier => has(names, node.text()),
        K::ThisKeyword => has(names, "this"),
        K::PropertyAccessExpression => {
            let (whole, part) = access(node);
            match whole.kind() {
                K::ThisKeyword => takes(names, "this", part.text()),
                _ => mentions(whole, names),
            }
        }
        _ if is_function(node) => false,
        _ => node.for_each_child(&mut |child| mentions(child, names)),
    }
}

/// Does nobody get past this statement?
fn leaves(node: At) -> bool {
    match node.kind() {
        K::ReturnStatement | K::ThrowStatement | K::ContinueStatement | K::BreakStatement => true,
        K::Block => node.statements().iter().any(|one| leaves(*one)),
        K::IfStatement => {
            let branch = node.as_if_statement();
            leaves(branch.then_statement) && branch.else_statement.is_some_and(leaves)
        }
        K::TryStatement => {
            let try_ = node.as_try_statement();
            let catch = try_.catch_clause.map(|one| one.as_catch_clause().block);
            try_.finally_block.is_some_and(leaves)
                || leaves(try_.try_block) && catch.is_none_or(leaves)
        }
        K::SwitchStatement => {
            let block = node.as_switch_statement().case_block;
            let clauses = block.as_case_block().clauses.nodes();
            let has_all = clauses.iter().any(|one| one.kind() == K::DefaultClause);
            let last = clauses.last().is_some_and(|last| {
                let mut statements = last.statements().iter();
                statements.any(|one| leaves(*one))
            });
            has_all && last && !clauses.iter().any(|one| has_break(*one))
        }
        K::LabeledStatement => leaves(node.as_labeled_statement().statement),
        K::WhileStatement => {
            let while_ = node.as_while_statement();
            while_.expression.kind() == K::TrueKeyword && !has_break(while_.statement())
        }
        K::ForStatement => {
            let for_ = node.as_for_statement();
            for_.condition.is_none() && !has_break(for_.statement())
        }
        _ => false,
    }
}

/// Does something in it end the loop or the `switch` around it?
fn has_break(node: At) -> bool {
    match node.kind() {
        K::BreakStatement => true,
        K::WhileStatement
        | K::DoStatement
        | K::ForStatement
        | K::ForInStatement
        | K::ForOfStatement
        | K::SwitchStatement => false,
        _ => !is_function(node) && node.for_each_child(&mut |child| has_break(child)),
    }
}

pub fn is_function(node: At) -> bool {
    matches!(
        node.kind(),
        K::FunctionDeclaration
            | K::FunctionExpression
            | K::ArrowFunction
            | K::MethodDeclaration
            | K::Constructor
            | K::GetAccessor
            | K::SetAccessor
    )
}

fn is_generator(node: At) -> bool {
    match node.kind() {
        K::FunctionDeclaration => node.as_function_declaration().asterisk_token().is_some(),
        K::FunctionExpression => node.as_function_expression().asterisk_token().is_some(),
        K::MethodDeclaration => node.as_method_declaration().asterisk_token().is_some(),
        _ => false,
    }
}

fn is_private(member: At) -> bool {
    let name = member.name().map(|name| name.kind());
    name == Some(K::PrivateIdentifier) || member.modifier_flags().intersects(ModifierFlags::Private)
}

fn heritage(node: At) -> Vec<At> {
    let clauses = match node.kind() {
        K::ClassDeclaration => node.as_class_declaration().heritage_clauses(),
        K::ClassExpression => node.as_class_expression().heritage_clauses(),
        K::InterfaceDeclaration => node.as_interface_declaration().heritage_clauses,
        _ => None,
    };
    clauses.map_or(Vec::new(), |list| list.nodes().to_vec())
}

fn is_comparison(operator: K) -> bool {
    matches!(
        operator,
        K::EqualsEqualsToken
            | K::ExclamationEqualsToken
            | K::EqualsEqualsEqualsToken
            | K::ExclamationEqualsEqualsToken
            | K::LessThanToken
            | K::GreaterThanToken
            | K::LessThanEqualsToken
            | K::GreaterThanEqualsToken
            | K::InKeyword
            | K::InstanceOfKeyword
    )
}

/// Is it certainly a text?
fn is_text(node: At) -> bool {
    match node.kind() {
        K::StringLiteral | K::NoSubstitutionTemplateLiteral | K::TemplateExpression => true,
        K::ParenthesizedExpression => node.expression().is_some_and(is_text),
        K::BinaryExpression => {
            let binary = node.as_binary_expression();
            let is_sum = binary.operator_token.kind() == K::PlusToken;
            is_sum && (is_text(binary.left) || is_text(binary.right.get()))
        }
        _ => false,
    }
}

fn is_literal(node: At) -> bool {
    match node.kind() {
        K::ParenthesizedExpression => node.expression().is_some_and(is_literal),
        K::PrefixUnaryExpression => is_literal(node.as_prefix_unary_expression().operand),
        kind => matches!(
            kind,
            K::NumericLiteral
                | K::BigIntLiteral
                | K::StringLiteral
                | K::NoSubstitutionTemplateLiteral
                | K::TrueKeyword
                | K::FalseKeyword
        ),
    }
}
