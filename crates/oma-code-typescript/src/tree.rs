//! The syntax tree of a file. It is the one that the compiler has, read where it lies.
//!
//! Places are UTF-16 units from the beginning of the file.

use std::borrow::Cow;
use std::cmp::Reverse;
use std::ops::Range;
use std::sync::Arc;

use tsrs_ast::{Kind as K, NodeFlags, SourceFile};
use tsrs_core::P;
use tsrs_core::text::TextPos;

use crate::engine::Parsed;
use crate::pinned::{Kind, Part};

/// A list of nodes is no node of the language, but it can be the child of one.
const LIST: Kind = Kind(u32::MAX);

/// Lists that are longer are not read from the beginning to find a place.
const LONG: usize = 16;

/// A node as the compiler knows it, or nothing.
pub type At = Option<P<tsrs_ast::Node>>;

pub struct Tree {
    /// The file with everything that its nodes point to.
    parsed: Arc<Parsed>,
}

/// A node, or nothing: what a missing node is asked for is missing, too. So a way through the tree needs no
/// check at every step.
#[derive(Clone, Copy)]
pub struct Node<'t> {
    tree: &'t Tree,
    at: At,
    /// It is this list of the node, not the node itself.
    list: Option<Part>,
}

impl Tree {
    pub fn new(parsed: Arc<Parsed>) -> Self {
        Self { parsed }
    }

    pub fn parsed(&self) -> &Arc<Parsed> {
        &self.parsed
    }

    fn file(&self) -> P<SourceFile> {
        self.parsed.file
    }

    /// The whole file.
    pub fn root(&self) -> Node<'_> {
        self.node(Some(self.file().as_node()))
    }

    pub fn node(&self, at: At) -> Node<'_> {
        let (tree, list) = (self, None);
        Node { tree, at, list }
    }

    /// Is the file an ES module? Then only those who import it know what it declares.
    pub fn is_module(&self) -> bool {
        self.file().external_module_indicator().is_some()
    }

    /// Could the compiler not read a statement that begins in this part or reaches into it? It reads from the front to
    /// the back, so a mistake behind a place changes nothing about it.
    pub fn has_mistake_in(&self, part: Range<u32>) -> bool {
        let is_in = |one: Node| one.begin() < part.end && part.start < one.end();
        let mut statements = self.root().children();
        self.root().has_mistake() && statements.any(|one| is_in(one) && one.has_mistake())
    }

    /// The smallest node that covers this place, with the space and the comments in front of it.
    pub fn around(&self, at: u32) -> Node<'_> {
        let behind = self.bytes(at) + 1;
        let mut found = None;
        let mut next = self.root().at.filter(|root| covers(*root, behind));
        while let Some(node) = next {
            found = next;
            let mut comments = self.comments(node).iter().rev();
            let comment = comments.find(|comment| covers(**comment, behind));
            next = comment.copied().or_else(|| towards(node, behind));
        }
        self.node(found)
    }

    /// The name that ends at this place, or the string whose text does. Nothing inside of comments and text.
    pub fn name_at(&self, end: u32) -> Node<'_> {
        let end = self.bytes(end);
        // The end of a string lies behind the quote.
        let ends = |name: &Node| {
            let own = name.at.map_or(0, end_of);
            name.is_word() && own == end || name.is_quoted() && own == end + 1
        };
        let mut above = Vec::new();
        let mut next = self.root();
        while !next.is_missing() {
            if ends(&next) {
                return next;
            }
            above.extend(next.at);
            next = self.node(next.at.and_then(|node| towards(node, end)));
        }
        // The comments that belong to a node stand in the space in front of it.
        let comments = above.iter().rev().flat_map(|node| self.comments(*node));
        let mut comments = comments.filter(|comment| covers(**comment, end));
        let comment = self.node(comments.next().copied());
        comment.below().find(ends).unwrap_or(self.node(None))
    }

    /// The text, or the piece of one, in which this place stands. Nothing for a place in a comment.
    pub fn text_at(&self, at: u32) -> Node<'_> {
        let found = tsrs_astnav::get_touching_token(self.file(), self.bytes(at));
        let is_text = matches!(
            found.kind(),
            K::StringLiteral
                | K::RegularExpressionLiteral
                | K::NoSubstitutionTemplateLiteral
                | K::TemplateHead
                | K::TemplateMiddle
                | K::TemplateTail
                | K::JsxText
        );
        self.node(is_text.then_some(found))
    }

    /// The node of this tree that stands where that one does in another tree of the same text.
    ///
    /// The way from the file down to it says which one it is. Its place would not: the compiler makes types of the tree from
    /// those in the comments of JavaScript, and they have the places of the comments.
    pub fn like(&self, other: Node<'_>) -> Node<'_> {
        let all = |node: Node<'_>| {
            let mut pile = Vec::new();
            node.pile(&mut pile, true);
            pile
        };
        let mut way = Vec::new();
        let mut next = other;
        while !next.parent().is_missing() {
            let mut beside = all(next.parent()).into_iter();
            way.push(beside.position(|one| Some(one) == next.at));
            next = next.parent();
        }
        let mut own = self.root();
        for step in way.into_iter().rev() {
            let next = step.and_then(|step| all(own).get(step).copied());
            own = self.node(next);
        }
        let is_same = own.kind() == other.kind() && own.at.map(range) == other.at.map(range);
        if is_same { own } else { own.missing() }
    }

    fn comments(&self, node: P<tsrs_ast::Node>) -> &'static [P<tsrs_ast::Node>] {
        node.jsdoc(Some(self.file().get()))
    }

    fn bytes(&self, units: u32) -> u32 {
        self.file().get_position_map().utf16_to_utf8(units)
    }

    fn units(&self, bytes: u32) -> u32 {
        self.file().get_position_map().utf8_to_utf16(bytes)
    }
}

fn number(place: TextPos) -> u32 {
    place.source_offset().unwrap_or(u32::MAX)
}

fn end_of(node: P<tsrs_ast::Node>) -> u32 {
    number(node.end())
}

/// Where a node begins and ends, in bytes.
pub fn range(node: P<tsrs_ast::Node>) -> (u32, u32) {
    (number(node.pos()), end_of(node))
}

/// Does this place stand inside of the node or at its end?
fn covers(node: P<tsrs_ast::Node>, end: u32) -> bool {
    number(node.pos()) < end && end <= end_of(node)
}

/// The child that covers a place.
fn towards(node: P<tsrs_ast::Node>, end: u32) -> At {
    // The compiler makes types of the tree from those in a comment of JavaScript. They have the places of the comment.
    let is_code = |node: P<tsrs_ast::Node>| !node.flags().intersects(NodeFlags::Reparsed);
    let many: &[_] = match node.kind() {
        K::SourceFile | K::Block | K::ModuleBlock => node.statements(),
        K::ClassDeclaration | K::ClassExpression | K::InterfaceDeclaration => node.members(),
        K::EnumDeclaration | K::TypeLiteral => node.members(),
        K::ObjectLiteralExpression => node.properties(),
        K::ArrayLiteralExpression => node.elements(),
        _ => &[],
    };
    if many.len() > LONG {
        let first = many.partition_point(|one| end_of(*one) < end);
        let found = many[first..].iter().copied().find(|one| is_code(*one));
        if found.is_some_and(|one| covers(one, end)) {
            return found;
        }
    }
    let mut found = None;
    node.for_each_child(&mut |child| {
        if covers(child, end) && is_code(child) {
            found = Some(child);
        }
        false
    });
    found
}

impl PartialEq for Node<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.at == other.at && self.list == other.list
    }
}

impl std::fmt::Debug for Node<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}[{}]", self.kind(), self.end())
    }
}

impl<'t> Node<'t> {
    pub fn is_missing(self) -> bool {
        self.at.is_none()
    }

    /// See [`Tree::node`].
    pub fn at(self) -> At {
        self.at
    }

    /// Whoever comes first in a file is less.
    pub fn order(self) -> (u32, Reverse<u32>) {
        (self.begin(), Reverse(self.end()))
    }

    fn with(self, at: At) -> Self {
        self.tree.node(at)
    }

    /// `Kind::UNKNOWN` for a missing node.
    pub fn kind(self) -> Kind {
        match self.list {
            None => self.at.map_or(Kind::UNKNOWN, |at| Kind(at.kind() as u32)),
            Some(_) => LIST,
        }
    }

    /// Where it begins, with the space and the comments in front of it.
    pub fn begin(self) -> u32 {
        let first = match self.list {
            None => self.at,
            Some(_) => self.listed().first().copied(),
        };
        first.map_or(0, |at| self.tree.units(number(at.pos())))
    }

    pub fn end(self) -> u32 {
        let last = match self.list {
            None => self.at,
            Some(_) => self.listed().last().copied(),
        };
        last.map_or(0, |at| self.tree.units(end_of(at)))
    }

    /// Where a name or a word like `this` stands, without the space in front of it, and a text without its
    /// quotes.
    pub fn word(self) -> Range<u32> {
        let end = self.end() - u32::from(self.is_quoted());
        let length = match self.kind() {
            Kind::THIS_KEYWORD | Kind::THIS_TYPE => 4,
            Kind::SUPER_KEYWORD => 5,
            _ if self.is_word() || self.is_quoted() => {
                let length = self.text().encode_utf16().count();
                u32::try_from(length).unwrap_or(u32::MAX)
            }
            _ => end - self.begin(),
        };
        end.saturating_sub(length)..end
    }

    /// The node that this one is part of. A list is none.
    pub fn parent(self) -> Self {
        match self.list {
            None => self.with(self.at.and_then(|at| at.parent())),
            Some(_) => self.with(self.at),
        }
    }

    /// A missing node of the same tree.
    pub fn missing(self) -> Self {
        self.with(None)
    }

    /// All nodes that this one is part of, the nearest first.
    pub fn above(self) -> impl Iterator<Item = Self> + use<'t> {
        let next = |node: &Self| Some(node.parent());
        let all = std::iter::successors(Some(self), next).skip(1);
        all.take_while(|node| !node.is_missing())
    }

    /// Is it a `declare module "kit"`?
    pub fn is_named_module(self) -> bool {
        self.kind() == Kind::MODULE_DECLARATION && self.child(Part::Name).is_quoted()
    }

    /// The `declare module "kit"` around it.
    pub fn named_module(self) -> Option<Self> {
        self.above().find(|at| at.is_named_module())
    }

    /// Is it a name, or a number that stands for one?
    pub fn is_word(self) -> bool {
        let words = [
            Kind::IDENTIFIER,
            Kind::PRIVATE_IDENTIFIER,
            Kind::NUMERIC_LITERAL,
        ];
        words.contains(&self.kind())
    }

    /// Is it a text in quotation marks?
    pub fn is_quoted(self) -> bool {
        let texts = [Kind::STRING_LITERAL, Kind::NO_SUBSTITUTION_TEMPLATE_LITERAL];
        texts.contains(&self.kind())
    }

    /// Does this part of a class begin with `implements`? Else it begins with `extends`.
    pub fn implements(self) -> bool {
        let part = self.at.filter(|at| at.kind() == K::HeritageClause);
        part.is_some_and(|at| at.as_heritage_clause().token == K::ImplementsKeyword)
    }

    /// Does this type begin with `typeof`, as in `typeof import("./cart").total`?
    pub fn is_typeof(self) -> bool {
        let type_ = self.at.filter(|at| at.kind() == K::ImportType);
        type_.is_some_and(|at| at.as_import_type_node().is_type_of)
    }

    /// Is it `export = cart`, and not `export default cart`?
    pub fn is_export_equals(self) -> bool {
        let export = self.at.filter(|at| at.kind() == K::ExportAssignment);
        export.is_some_and(|at| at.as_export_assignment().is_export_equals)
    }

    /// Does this value get another one: `total = 1`, `total++`, `[total] = list`, `for (cart.total of list) {}`?
    pub fn is_assigned(self) -> bool {
        self.at.is_some_and(tsrs_ast::is_assignment_target)
    }

    /// Could the compiler not read a part of this node?
    pub fn has_mistake(self) -> bool {
        let sign = NodeFlags::ThisNodeOrAnySubNodesHasError;
        self.at.is_some_and(|at| at.flags().intersects(sign))
    }

    /// What a tag gets of all that stands in it. The compiler leaves out the space between two lines, and `{}`.
    pub fn in_tag(self) -> impl ExactSizeIterator<Item = Self> + use<'t> {
        let whole = self.at.filter(|at| at.kind() == K::JsxElement);
        let all = whole.map(|at| tsrs_ast::get_semantic_jsx_children(at.children().nodes()));
        let all = all.unwrap_or_default().into_iter();
        all.map(move |at| self.with(Some(at)))
    }

    /// What stands in this list.
    fn listed(self) -> &'static [P<tsrs_ast::Node>] {
        let Some((at, part)) = self.at.zip(self.list) else {
            return &[];
        };
        list(at, part).unwrap_or_default()
    }

    /// Puts what stands directly in this node on a pile, the last one at the bottom.
    fn pile(self, pile: &mut Vec<P<tsrs_ast::Node>>, has_comments: bool) {
        let begin = pile.len();
        if self.list.is_some() {
            pile.extend(self.listed());
        } else if let Some(at) = self.at {
            at.for_each_child_static(&mut |child| {
                pile.push(child);
                false
            });
            if has_comments {
                pile.extend(self.tree.comments(at));
            }
        }
        pile[begin..].reverse();
    }

    /// The nodes that are part of this one, in the order of the text; the comment that documents it is none.
    pub fn children(self) -> impl Iterator<Item = Self> + use<'t> {
        let mut pile = Vec::new();
        self.pile(&mut pile, false);
        let nodes = pile.into_iter().rev();
        nodes.map(move |at| self.with(Some(at)))
    }

    /// The child that is this to the node, like the initializer of a variable.
    pub fn child(self, part: Part) -> Self {
        let Some(at) = self.at.filter(|_| self.list.is_none()) else {
            return self.missing();
        };
        match part {
            Part::Modifiers | Part::Arguments | Part::TypeArguments => Self {
                at: list(at, part).map(|_| at),
                list: Some(part),
                ..self
            },
            _ => self.with(child(at, part)),
        }
    }

    /// Every node inside of this one, in the order of the text.
    pub fn below(self) -> impl Iterator<Item = Self> + use<'t> {
        let mut pile = Vec::new();
        self.pile(&mut pile, true);
        std::iter::from_fn(move || {
            let next = self.with(Some(pile.pop()?));
            next.pile(&mut pile, true);
            Some(next)
        })
    }

    /// Those of them that are code. Nothing inside of comments and types is, and nothing there has a value.
    pub fn code(self) -> impl Iterator<Item = Self> + use<'t> {
        let mut pile = Vec::new();
        self.pile(&mut pile, false);
        std::iter::from_fn(move || {
            loop {
                let next = self.with(Some(pile.pop()?));
                if !next.is_type() {
                    next.pile(&mut pile, false);
                    return Some(next);
                }
            }
        })
    }

    /// Is it a type, like `Cart` in `let cart: Cart`? That in `class Order extends Cart` is a value.
    fn is_type(self) -> bool {
        let types = K::TypePredicate as u32..=K::ImportType as u32;
        self.at
            .is_some_and(|at| types.contains(&(at.kind() as u32)))
    }

    /// Goes over this node and all inside of it, in the order of the text. Where `enter` says no it passes
    /// over what is inside.
    pub fn visit(self, mut enter: impl FnMut(Self) -> bool) {
        let mut pile = Vec::new();
        match self.list {
            Some(_) => self.pile(&mut pile, true),
            None => pile.extend(self.at),
        }
        while let Some(next) = pile.pop() {
            let next = self.with(Some(next));
            if enter(next) {
                next.pile(&mut pile, true);
            }
        }
    }

    /// Is this the other node, or does that one stand somewhere inside of it?
    pub fn covers(self, other: Self) -> bool {
        !self.is_missing() && (self == other || other.above().any(|above| above == self))
    }

    /// What a name, a string or a piece of text says, without quotes; and the text of the whole file.
    pub fn text(self) -> Cow<'t, str> {
        let text = self
            .at
            .filter(|_| self.list.is_none())
            .map(|at| match at.kind() {
                K::SourceFile => at.as_source_file().text(),
                K::Identifier
                | K::PrivateIdentifier
                | K::StringLiteral
                | K::NumericLiteral
                | K::BigIntLiteral
                | K::RegularExpressionLiteral
                | K::NoSubstitutionTemplateLiteral
                | K::TemplateHead
                | K::TemplateMiddle
                | K::TemplateTail => at.text(),
                K::JsxText => at.as_jsx_text().text(),
                _ => "",
            });
        Cow::Borrowed(text.unwrap_or_default())
    }

    /// How this one node stands in the file, without the space in front of it.
    pub fn source(self) -> &'t str {
        let place = self.at.filter(|_| self.list.is_none()).map(range);
        let (from, to) = place.unwrap_or_default();
        let text = self.tree.file().get().text();
        let part = text.get(from as usize..to as usize);
        part.unwrap_or_default().trim_start()
    }
}

/// One of the children of a node that are lists.
fn list(at: P<tsrs_ast::Node>, part: Part) -> Option<&'static [P<tsrs_ast::Node>]> {
    let list = match (part, at.kind()) {
        (Part::Modifiers, _) => {
            let words = at.modifiers()?.nodes();
            return (!words.is_empty()).then_some(words);
        }
        (Part::Arguments, K::CallExpression | K::NewExpression) => at.argument_list(),
        (
            Part::TypeArguments,
            K::CallExpression
            | K::NewExpression
            | K::TaggedTemplateExpression
            | K::TypeReference
            | K::ExpressionWithTypeArguments
            | K::ImportType
            | K::TypeQuery
            | K::JsxOpeningElement
            | K::JsxSelfClosingElement,
        ) => at.type_argument_list(),
        _ => None,
    };
    list.map(|list| list.nodes())
}

/// A child of a node by what it is to it. No node has one that nodes of its kind never have.
fn child(at: P<tsrs_ast::Node>, part: Part) -> At {
    let kind = at.kind();
    match (part, kind) {
        (Part::Name, _) => at.name(),
        // The type of a parameter in a comment belongs to the comment.
        (Part::Type, K::JSDocParameterTag | K::JSDocPropertyTag) => None,
        (Part::Type, K::JSDocVariadicType) => Some(at.as_jsdoc_variadic_type().type_),
        (Part::Type, _) => at.type_node(),
        (Part::Body, K::ClassStaticBlockDeclaration) => {
            Some(at.as_class_static_block_declaration().body)
        }
        (Part::Body, _) => at.body(),
        (
            Part::Initializer,
            K::VariableDeclaration
            | K::Parameter
            | K::BindingElement
            | K::PropertyDeclaration
            | K::PropertySignature
            | K::PropertyAssignment
            | K::EnumMember
            | K::ForStatement
            | K::ForInStatement
            | K::ForOfStatement
            | K::JsxAttribute,
        ) => at.initializer(),
        (
            Part::Expression,
            K::PropertyAccessExpression
            | K::ElementAccessExpression
            | K::ParenthesizedExpression
            | K::CallExpression
            | K::NewExpression
            | K::ExpressionWithTypeArguments
            | K::ComputedPropertyName
            | K::NonNullExpression
            | K::TypeAssertionExpression
            | K::AsExpression
            | K::SatisfiesExpression
            | K::TypeOfExpression
            | K::SpreadAssignment
            | K::SpreadElement
            | K::TemplateSpan
            | K::DeleteExpression
            | K::VoidExpression
            | K::AwaitExpression
            | K::YieldExpression
            | K::IfStatement
            | K::DoStatement
            | K::WhileStatement
            | K::WithStatement
            | K::ForInStatement
            | K::ForOfStatement
            | K::SwitchStatement
            | K::CaseClause
            | K::ExpressionStatement
            | K::ReturnStatement
            | K::ThrowStatement
            | K::ExternalModuleReference
            | K::ExportAssignment
            | K::Decorator
            | K::JsxExpression
            | K::JsxSpreadAttribute,
        ) => at.expression(),
        (Part::Left, K::BinaryExpression) => Some(at.as_binary_expression().left),
        (Part::OperatorToken, K::BinaryExpression) => {
            Some(at.as_binary_expression().operator_token)
        }
        (Part::Right, K::BinaryExpression) => Some(at.as_binary_expression().right.get()),
        (Part::Left, K::QualifiedName) => Some(at.as_qualified_name().left),
        (Part::Right, K::QualifiedName) => Some(at.as_qualified_name().right),
        (Part::ArgumentExpression, K::ElementAccessExpression) => {
            Some(at.as_element_access_expression().argument_expression)
        }
        (Part::ObjectType, K::IndexedAccessType) => {
            Some(at.as_indexed_access_type_node().object_type)
        }
        (Part::IndexType, K::IndexedAccessType) => {
            Some(at.as_indexed_access_type_node().index_type)
        }
        (Part::PropertyName, _) => at.property_name(),
        (Part::ParameterName, K::TypePredicate) => Some(at.as_type_predicate_node().parameter_name),
        (
            Part::ModuleSpecifier,
            K::ImportDeclaration
            | K::JSImportDeclaration
            | K::ExportDeclaration
            | K::JSDocImportTag,
        ) => at.module_specifier(),
        (Part::ModuleReference, K::ImportEqualsDeclaration) => {
            Some(at.as_import_equals_declaration().module_reference)
        }
        (Part::Attributes, K::JsxOpeningElement | K::JsxSelfClosingElement) => at.attributes(),
        (Part::OpeningElement, K::JsxElement) => Some(at.as_jsx_element().opening_element),
        (Part::TagName, K::JsxOpeningElement | K::JsxClosingElement | K::JsxSelfClosingElement) => {
            Some(at.tag_name())
        }
        (Part::Tag, K::TaggedTemplateExpression) => Some(at.as_tagged_template_expression().tag),
        (Part::Condition, K::ConditionalExpression) => {
            Some(at.as_conditional_expression().condition)
        }
        (Part::Condition, K::ForStatement) => at.as_for_statement().condition,
        (Part::DotDotDotToken, K::Parameter) => at.as_parameter_declaration().dot_dot_dot_token(),
        (Part::DotDotDotToken, K::BindingElement) => at.as_binding_element().dot_dot_dot_token(),
        (Part::DotDotDotToken, K::NamedTupleMember) => at.as_named_tuple_member().dot_dot_dot_token,
        (Part::DotDotDotToken, K::JsxExpression) => at.as_jsx_expression().dot_dot_dot_token,
        (Part::QuestionToken, K::Parameter) => at.as_parameter_declaration().question_token(),
        (
            Part::QuestionDotToken,
            K::PropertyAccessExpression
            | K::ElementAccessExpression
            | K::CallExpression
            | K::TaggedTemplateExpression,
        ) => at.question_dot_token(),
        (Part::Label, K::LabeledStatement | K::BreakStatement | K::ContinueStatement) => at.label(),
        (Part::AsteriskToken, K::YieldExpression) => at.as_yield_expression().asterisk_token,
        (Part::AsteriskToken, _) => at.body_data().and_then(|body| body.asterisk_token),
        (Part::Constraint, K::TypeParameter) => at.as_type_parameter_declaration().constraint,
        (Part::DefaultType, K::TypeParameter) => at.as_type_parameter_declaration().default_type,
        (Part::NameType, K::MappedType) => at.as_mapped_type_node().name_type,
        (Part::TrueType, K::ConditionalType) => Some(at.as_conditional_type_node().true_type),
        (Part::FalseType, K::ConditionalType) => Some(at.as_conditional_type_node().false_type),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::tree;

    /// The first node with a name that says this.
    fn named<'t>(tree: &'t Tree, name: &str) -> Node<'t> {
        let mut all = tree.root().below();
        all.find(|node| node.child(Part::Name).text() == name)
            .unwrap_or(tree.node(None))
    }

    #[test]
    fn a_name_by_its_end() {
        let text = "/* é🚀 a */ let a = \"b\", c = `d`; // a";
        let tree = tree("a.ts", text);
        assert_eq!(tree.root().text(), text);
        let units = |text: &str| u32::try_from(text.encode_utf16().count()).unwrap();
        let end = |before: &str| units(&text[..text.find(before).unwrap() + before.len()]);
        assert_eq!(tree.name_at(end("let a")).text(), "a");
        assert_eq!(tree.name_at(end("\"b")).kind(), Kind::STRING_LITERAL);
        assert_eq!(tree.name_at(end("\"b")).text(), "b");
        assert_eq!(tree.name_at(end("`d")).text(), "d");
        assert!(tree.name_at(end("🚀 a")).is_missing(), "in a comment");
        assert!(tree.name_at(units(text)).is_missing(), "in a comment");
        assert!(tree.name_at(end("let")).is_missing(), "a keyword");
    }

    #[test]
    fn how_a_node_stands_in_the_file() {
        let tree = tree(
            "a.ts",
            "type A = /* é🚀 */ { [K in  keyof Cart]: 1 | \"b\" };",
        );
        let source = |kind| {
            let mut all = tree.root().below();
            all.find(|node| node.kind() == kind).unwrap().source()
        };
        assert_eq!(source(Kind::TYPE_OPERATOR), "keyof Cart");
        assert_eq!(source(Kind::UNION_TYPE), "1 | \"b\"");
        assert_eq!(source(Kind::STRING_LITERAL), "\"b\"");
        assert_eq!(tree.node(None).source(), "");
    }

    #[test]
    fn where_a_word_stands() {
        let text = "class A { /* é🚀 */ total = 1; \"b c\" = `d`; e(): this { return this; } }";
        let tree = tree("a.ts", text);
        let units: Vec<_> = text.encode_utf16().collect();
        let words = tree.root().below().map(|node| (node.kind(), node.word()));
        let words = words.map(|(kind, word)| {
            let word = &units[word.start as usize..word.end as usize];
            (kind, String::from_utf16(word).unwrap())
        });
        let kinds = [
            Kind::IDENTIFIER,
            Kind::STRING_LITERAL,
            Kind::NO_SUBSTITUTION_TEMPLATE_LITERAL,
            Kind::THIS_TYPE,
            Kind::THIS_KEYWORD,
        ];
        let words = words.filter(|(kind, _)| kinds.contains(kind));
        let words: Vec<_> = words.map(|(_, word)| word).collect();
        assert_eq!(words, ["A", "total", "b c", "d", "e", "this", "this"]);
    }

    #[test]
    fn a_place_in_a_text() {
        let text = "/* é */ f(/* a1 */ \"a2 a3\", `a4 ${a5 /* a6 */} a7 ${1} a8`, /a9/, <b c=\"b1\">b2 // b3</b>);";
        let tree = tree("a.tsx", text);
        for (word, wanted) in [
            ("a1", ""),
            ("a2", "a2 a3"),
            ("a3", "a2 a3"),
            ("a4", "a4 "),
            ("a5", ""),
            ("a6", ""),
            ("a7", " a7 "),
            ("a8", " a8"),
            ("a9", "/a9/"),
            ("b1", "b1"),
            ("b2", "b2 // b3"),
            ("b3", "b2 // b3"),
        ] {
            let at = text[..text.find(word).unwrap()].encode_utf16().count();
            let found = tree.text_at(u32::try_from(at).unwrap());
            assert_eq!(found.text(), wanted, "{word}");
            assert_eq!(found.is_missing(), wanted.is_empty(), "{word}");
        }
    }

    #[test]
    fn what_covers_a_place() {
        let text = "const cart = { total: 1 };";
        let tree = tree("a.ts", text);
        let around = |word: &str| tree.around(u32::try_from(text.find(word).unwrap()).unwrap());
        assert_eq!(around("total").text(), "total");
        assert_eq!(around("1").kind(), Kind::NUMERIC_LITERAL);
        assert_eq!(
            tree.name_at(u32::try_from(text.find(" }").unwrap()).unwrap())
                .text(),
            "1"
        );
        assert_eq!(around("};").kind(), Kind::OBJECT_LITERAL_EXPRESSION);
        assert!(tree.around(1000).is_missing());
    }

    #[test]
    fn what_makes_a_module() {
        for (name, text, module) in [
            ("a.ts", "export const a = 1;", true),
            ("a.ts", "import \"./b\";", true),
            ("a.ts", "const a = 1;", false),
            (
                "a.d.ts",
                "declare module \"a\" { export const b: 1 }",
                false,
            ),
            ("a.js", "exports.a = 1;", false),
        ] {
            assert_eq!(tree(name, text).is_module(), module, "{text}");
        }
    }

    #[test]
    fn two_ways_to_export_a_value() {
        for (text, is_equal) in [
            ("export = cart;", true),
            ("export default cart;", false),
            ("export default (class {});", false),
            ("export { cart };", false),
        ] {
            let tree = tree("a.ts", text);
            let export = tree.root().children().next().unwrap();
            assert_eq!(export.is_export_equals(), is_equal, "{text}");
        }
    }

    #[test]
    fn a_child_by_what_it_is() {
        let text = "/** says it */
            const list: number[] = [1, 2], none = () => 1;
            class Cart { /** says it */ total?: number; #open = 1; add(item: string, count = 1) {} }
            abstract class Shop { abstract close(): void }";
        let tree = tree("a.ts", text);
        let list = named(&tree, "list");
        assert_eq!(list.child(Part::Initializer).children().count(), 2);
        let end = text.find("[] =").unwrap() + 2;
        assert_eq!(list.child(Part::Type).end() as usize, end);
        assert!(named(&tree, "none").child(Part::Type).is_missing());
        assert!(named(&tree, "#open").child(Part::Type).is_missing());
        // The comment that says what `total` is comes last in the tree, but it is no initializer.
        let total = named(&tree, "total");
        assert!(total.child(Part::Initializer).is_missing());
        assert!(!total.child(Part::Type).is_missing());
        assert_eq!(total.children().last(), Some(total.child(Part::Type)));
        let add = named(&tree, "add");
        assert_eq!(add.child(Part::Body).end(), add.end());
        assert_eq!(add.children().count(), 4, "a name, two parameters, a body");
        assert!(named(&tree, "close").child(Part::Body).is_missing());
        // A node has no child that nodes of its kind never have.
        assert!(tree.root().child(Part::Name).is_missing());
    }

    #[test]
    fn a_way_up_and_down() {
        let tree = tree("a.ts", "function f(a, b) { return a }\nlet c");
        let f = named(&tree, "f");
        assert_eq!(f.parent(), tree.root());
        let names = |node: Node<'_>| -> Vec<String> {
            let names = node.below().filter(|node| node.kind() == Kind::IDENTIFIER);
            names.map(|name| name.text().into_owned()).collect()
        };
        assert_eq!(names(f), ["f", "a", "b", "a"]);
        assert_eq!(names(f.child(Part::Body)), ["a"]);
        assert_eq!(names(tree.root()), ["f", "a", "b", "a", "c"]);
        assert_eq!(names(tree.node(None)), [""; 0]);
        let mut seen = Vec::new();
        tree.root().visit(|node| {
            seen.push(node.text().into_owned());
            node.kind() != Kind::BLOCK && node.kind() != Kind::PARAMETER
        });
        seen.retain(|text| !text.is_empty() && !text.contains(' '));
        assert_eq!(seen, ["f", "c"]);
        tree.node(None).visit(|node| panic!("{node:?}"));
        let inside = tree.root().below().filter(|node| f.covers(*node));
        assert_eq!(inside.count(), 1 + f.below().count());
        assert!(!tree.node(None).covers(tree.root()));
        let a = f.children().nth(1).unwrap();
        assert_eq!((a.parent(), a.child(Part::Name).text().as_ref()), (f, "a"));
        assert!(tree.root().parent().is_missing());
        assert!(tree.node(None).parent().is_missing());
    }

    #[test]
    fn only_the_code() {
        let text = "/** {@link docs} */ function f(a: typeof b, c = d as e) { type g = h; return i<j>(k); }
            /** @type {l} */ let m = /** @type {n} */ (o); class p extends q<r> { [s]: t; }
            const u: { [v.w]: x } = y;";
        for (path, wanted) in [
            ("a.ts", "f a c d g i k m o p q s u y"),
            // There `i<j>(k)` compares three values.
            ("a.js", "f a c d g i j k m o p q s u y"),
        ] {
            let tree = tree(path, text);
            let names = tree.root().code();
            let names = names.filter(|node| node.kind() == Kind::IDENTIFIER);
            let names: Vec<_> = names.map(|name| name.text().into_owned()).collect();
            assert_eq!(names.join(" "), wanted, "{path}");
        }
    }

    #[test]
    fn what_a_node_says_beside_its_children() {
        let text = "let a: typeof import(\"b\").c, d: import(\"b\").C, e; class F extends G implements H {}";
        let tree = tree("a.ts", text);
        for (name, is_typeof) in [("a", true), ("d", false), ("e", false)] {
            let variable = named(&tree, name);
            assert_eq!(variable.child(Part::Type).is_typeof(), is_typeof, "{name}");
            assert!(!variable.is_typeof(), "{name}");
        }
        let parts = tree.root().below();
        let parts = parts.filter(|node| node.kind() == Kind::HERITAGE_CLAUSE);
        let parts: Vec<_> = parts
            .map(|part| (part.implements(), part.is_typeof()))
            .collect();
        assert_eq!(parts, [(false, false), (true, false)]);
    }

    #[test]
    fn a_mistake() {
        for (text, has_mistake) in [
            ("f(a, b); let c", false),
            ("f(a b); let c", true),
            ("const a = ; let c", true),
            ("(a in b, d); let c", false),
            ("{ a: ) } let c", true),
        ] {
            let tree = tree("a.ts", text);
            assert_eq!(tree.root().has_mistake(), has_mistake, "{text}");
            assert!(!named(&tree, "c").has_mistake(), "{text}");
        }
        let text = "let a; f(b c); let d; g(e f); let h";
        let tree = tree("a.ts", text);
        let at = |word| u32::try_from(text.find(word).unwrap()).unwrap();
        for (part, has_mistake) in [
            (0..at(" f(b"), false),
            (0..at("b c"), true),
            (at("c)")..at("d;"), true),
            (at("let d")..at("d;"), false),
            (at("let d")..at("h"), true),
            (at("let h")..at("h"), false),
        ] {
            assert_eq!(tree.has_mistake_in(part.clone()), has_mistake, "{part:?}");
        }
    }

    /// The types in the comments of a JavaScript file are types of the tree.
    #[test]
    fn a_type_in_a_comment() {
        let tree = tree("a.js", "/** @type {Cart} */ let a = 1;");
        let a = named(&tree, "a");
        assert_eq!(a.child(Part::Type).end(), 15);
        assert_eq!(a.child(Part::Initializer).end(), 29);
    }

    #[test]
    fn the_same_node_in_another_tree() {
        let text = "/** @typedef {{ total: number }} Cart */
            /** @type {Cart} */ let cart = { total: 1 };
            /**
             * @this {Cart}
             * @param {object} of
             * @param {Cart[]} of.carts all of them
             * @param {number} [of.count=1] how many
             * @param {...Cart} more
             * @returns {Cart}
             */
            function first(of, ...more) { return of.carts[0]; }
            class Shop { /** @type {Cart} */ cart; }
            let = ; f(";
        let (one, other) = (tree("a.js", text), tree("a.js", text));
        let all = |tree: &Tree| -> Vec<_> { tree.root().below().map(Node::at).collect() };
        // `total`, `carts` and `count`, which the compiler takes from the comments.
        let is_made = |node: Node<'_>| node.at().unwrap().flags().intersects(NodeFlags::Reparsed);
        let properties = one.root().below();
        let properties = properties.filter(|node| node.kind() == Kind::PROPERTY_SIGNATURE);
        let made = properties.filter(|node| is_made(*node) || node.above().any(is_made));
        assert_eq!(made.count(), 3);
        for (node, same) in all(&one).into_iter().zip(all(&other)) {
            let node = one.node(node);
            assert_eq!(other.like(node).at(), same, "{node:?} {:?}", node.text());
        }
        assert_eq!(other.like(one.root()), other.root());
        assert!(other.like(one.node(None)).is_missing());
        let shorter = tree("a.js", "let cart");
        assert!(shorter.like(named(&one, "first")).is_missing());
    }
}
