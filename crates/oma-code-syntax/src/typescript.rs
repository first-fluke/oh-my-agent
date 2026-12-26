//! What TypeScript and JavaScript declare, as the parser of the compiler reads them.
//!
//! That parser never gives up: it notes a mistake where it notices it and goes on. So a missing bracket or quote can show
//! many lines behind its place, and until there everything was read, but not always as what it is.

use std::ops::Range;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::thread;

use oma_code_core::{Flag, SymbolKind};
use tsrs_ast::{
    ExternalModuleIndicatorOptions, Kind, ModifierFlags, Node, NodeFlags, SourceFile,
    SourceFileParseOptions, unregister_source_text,
};
use tsrs_core::arena::Region;
use tsrs_core::text::TextPos;
use tsrs_core::tspath::Path;
use tsrs_core::{P, ScriptKind};
use tsrs_parser::parse_source_file;
use tsrs_scanner::skip_trivia;

use crate::collect::{Collector, Flags, Gap, Owner, with};
use crate::flow;
use crate::neutral::blank;

type At = P<Node>;

/// The stack that every thread of a question has at least.
const ROOM: usize = 64 * 1024 * 1024;

/// The parser calls itself for whatever lies inside of something else. It needs less stack than this for each sign or word
/// of a text; the most is about 820 bytes, for a bracket in a type.
const ROOM_FOR_EACH: usize = 1536;

/// Nobody has a text that needs more. Only what is used of a stack takes memory.
const MOST_ROOM: usize = 64 * 1024 * 1024 * 1024;

/// A text with more mistakes than this is no TypeScript, whatever its name says.
const MOST_MISTAKES: usize = 1000;

/// With types of Flow a text is read so often at most. Each time the parser finds those around the ones that it found before,
/// and nobody puts more of them inside of each other.
const MOST_READINGS: usize = 10;

/// Hands in what the text declares, and where the parser met a mistake.
pub(crate) fn read(out: &mut Collector) {
    let text = out.whole_text();
    let pieces = match text.len() {
        few if few * ROOM_FOR_EACH <= ROOM => few,
        _ => signs_and_words(text),
    };
    let is_read = match pieces.saturating_mul(ROOM_FOR_EACH) {
        ..=ROOM => catch_unwind(AssertUnwindSafe(|| here(out))).is_ok(),
        room if room <= MOST_ROOM => elsewhere(room, out),
        _ => false,
    };
    if !is_read {
        out.miss([Gap::new(0..text.len())], false);
    }
}

/// The same on a thread with so much stack. `false`: the system has no such thread, or the parser has failed.
fn elsewhere(room: usize, out: &mut Collector) -> bool {
    thread::scope(|scope| {
        let thread = thread::Builder::new().stack_size(room);
        let thread = thread.spawn_scoped(scope, || here(out));
        thread.is_ok_and(|thread| thread.join().is_ok())
    })
}

/// A text has at most so many pieces that can lie inside of each other.
fn signs_and_words(text: &str) -> usize {
    let (mut count, mut in_word) = (0, false);
    for byte in text.bytes() {
        let is_word = byte.is_ascii_alphanumeric() || !byte.is_ascii();
        count += usize::from(!byte.is_ascii_whitespace() && !(is_word && in_word));
        in_word = is_word;
    }
    count
}

/// What the parser met besides declarations.
struct Mistakes {
    count: usize,
    /// The types of Flow among them.
    types: Vec<Range<usize>>,
}

/// Reads the text. A mistake in JavaScript can be a type of Flow. Then the text is read again with those made neutral, and the
/// reading with the fewest mistakes counts.
fn here(out: &mut Collector) {
    let Mistakes {
        mut count,
        mut types,
    } = once(out);
    if count == 0 || !flow::can_be_in(out.path()) {
        return;
    }
    let mut text = flow::neutral(out.whole_text());
    if types.is_empty() && text == out.whole_text() {
        return;
    }
    for _ in 1..MOST_READINGS {
        for one in types {
            blank(&mut text, one);
        }
        let mut again = out.with_other(text.clone());
        let left = once(&mut again);
        if left.count < count {
            (*out, count) = (again, left.count);
        }
        types = left.types;
        if types.is_empty() {
            return;
        }
    }
}

fn once(out: &mut Collector) -> Mistakes {
    let text = out.parsed();
    // The nodes of a text take five to ten times as much as the text.
    let region = Region::new_scratch((8 * text.len() + 4096).min(64 << 20));
    let _inside = region.enter();
    let name = format!("/{}", out.path());
    // JavaScript is read like TSX, which has everything that it has. As JavaScript the parser would also make declarations
    // out of its comments.
    let kind = match out.path().extension() {
        Some("ts" | "mts" | "cts") => ScriptKind::TS,
        _ => ScriptKind::TSX,
    };
    let options = SourceFileParseOptions {
        path: Path::from(name.clone()),
        file_name: name,
        external_module_indicator_options: ExternalModuleIndicatorOptions::default(),
    };
    let file = parse_source_file(options, text, kind);
    let number = file.text_index.get();
    region.on_free(Box::new(move || unregister_source_text(number)));
    block(file.as_node(), None, &Flags::new(), out);
    mistakes(file, out)
}

/// Hands in where the parser met a mistake.
fn mistakes(file: P<SourceFile>, out: &mut Collector) -> Mistakes {
    let text = out.whole_text();
    let at = |place: Option<u32>| place.map_or(0, |place| place as usize);
    let mut mistakes: Vec<_> = file.diagnostics().iter().collect();
    mistakes.sort_by_key(|mistake| at(mistake.pos()));
    let types = mistakes.iter().take(MOST_MISTAKES).flat_map(|one| {
        let (code, args) = (one.code(), one.message_args());
        flow::at_mistake(out.parsed(), at(one.pos()), code, args)
    });
    let met = Mistakes {
        count: mistakes.len(),
        types: types.collect(),
    };
    let Some(first) = mistakes.first() else {
        return met;
    };
    if mistakes.len() > MOST_MISTAKES || text[..behind_trivia(0, out)].contains("@flow") {
        // Something of Flow that is not known here. What stands behind it can be anything.
        let from = at(first.pos());
        let begin = around(file.as_node(), from, out);
        let range = from..text.len();
        out.miss([Gap { range, begin }], false);
        return met;
    }
    let mut is_balanced = true;
    let mut gaps: Vec<Gap> = Vec::new();
    for mistake in mistakes {
        let range = at(mistake.pos())..at(mistake.end());
        let written = out.text(range.clone());
        let (code, args) = (mistake.code(), mistake.message_args());
        is_balanced &= !is_about_a_block(code, args, written, range.end >= text.len());
        // Where the bracket stands that has no partner.
        let open = mistake.related_information().iter();
        let open = open.filter_map(|one| one.pos().map(|open| open as usize));
        let begin = around(file.as_node(), range.start, out);
        let begin = open.fold(begin, usize::min);
        match gaps.last_mut() {
            // The next mistakes in the same statement are only what comes of the first one.
            Some(last) if begin <= last.range.end => {
                last.range.end = last.range.end.max(range.end);
                last.begin = last.begin.min(begin);
            }
            _ => gaps.push(Gap { range, begin }),
        }
    }
    out.miss(gaps, is_balanced);
    met
}

/// Does a mistake say that a curly bracket has no partner? Then what stands in front of it can have been read as something else.
/// When another bracket is missing, the parser notices that in the same statement.
fn is_about_a_block(code: i32, args: &[String], text: &str, is_at_end: bool) -> bool {
    // A string, a comment, a template or a regular expression that has no end takes brackets with it. The parser has only one
    // mistake for a place, and at the end of the text it does not say any more that they are missing.
    let has_no_end = matches!(code, 1002 | 1010 | 1160 | 1161);
    let is_curly = |text: &str| matches!(text, "{" | "}");
    text == "}" || args.iter().any(|arg| is_curly(arg)) || has_no_end && is_at_end
}

/// Where the statement or the member begins that stands around this place, or in front of it.
fn around(file: At, at: usize, out: &Collector) -> usize {
    let is_before = |node: &At| is_written(*node) && place(*node, out).start < at;
    let (mut begin, mut node) = (0, file);
    loop {
        let last = if matches!(
            node.kind(),
            Kind::SourceFile | Kind::Block | Kind::ModuleBlock
        ) {
            // There can be thousands of them, and as many mistakes.
            let all = node.statements();
            let before = all.partition_point(is_before);
            before.checked_sub(1).map(|last| all[last])
        } else {
            let mut last = None;
            node.for_each_child(&mut |child| {
                last = Some(child).filter(is_before).or(last);
                false
            });
            last
        };
        let Some(child) = last else { return begin };
        if is_element(child) {
            begin = place(child, out).start;
        }
        if number(child.end()) < at {
            return begin;
        }
        node = child;
    }
}

/// Does it stand in a list of statements or members?
fn is_element(node: At) -> bool {
    let above = node.parent().map(|above| above.kind());
    above.is_some_and(|above| {
        matches!(
            above,
            Kind::SourceFile
                | Kind::Block
                | Kind::ModuleBlock
                | Kind::CaseClause
                | Kind::DefaultClause
                | Kind::ClassDeclaration
                | Kind::ClassExpression
                | Kind::InterfaceDeclaration
                | Kind::TypeLiteral
                | Kind::EnumDeclaration
        )
    })
}

fn number(place: TextPos) -> usize {
    place.source_offset().map_or(0, |place| place as usize)
}

/// Behind the space and the comments that begin here.
fn behind_trivia(at: usize, out: &Collector) -> usize {
    skip_trivia(out.parsed(), at as u32) as usize
}

/// Where a node stands, without the space and the comments in front of it.
fn place(node: At, out: &Collector) -> Range<usize> {
    let (from, to) = (number(node.pos()), number(node.end()));
    if from == to {
        // The parser has made it up.
        return from..to;
    }
    behind_trivia(from, out)..to
}

/// Does somebody write this, or has the compiler made it from something else?
fn is_written(node: At) -> bool {
    !node.flags().intersects(NodeFlags::Reparsed)
}

/// The statements of a file, a namespace or a function.
fn block(node: At, owner: Option<Owner>, flags: &Flags, out: &mut Collector) {
    let range = number(node.pos())..number(node.end());
    out.enter(range, |out| {
        for one in node.statements() {
            statement(*one, owner, flags, out);
        }
    });
}

fn statement(node: At, owner: Option<Owner>, flags: &Flags, out: &mut Collector) {
    if !is_written(node) {
        return;
    }
    match node.kind() {
        Kind::FunctionDeclaration => {
            let mut flags = modified(node, flags);
            let is_bodiless = node.body().is_none() && !flags.contains(&Flag::Ambient);
            flags.extend(is_bodiless.then_some(Flag::Signature));
            let function = declare(node, SymbolKind::Function, owner, flags, out);
            inside(node, function, out);
        }
        Kind::ClassDeclaration => {
            let mut flags = modified(node, flags);
            flags.extend(is_decorated(node).then_some(Flag::Decorated));
            flags.extend(has(node, ModifierFlags::Abstract).then_some(Flag::Abstract));
            if let Some(class) = declare(node, SymbolKind::Class, owner, flags, out) {
                members(node, class, out);
            }
        }
        Kind::InterfaceDeclaration => {
            if let Some(shape) = declare(
                node,
                SymbolKind::Interface,
                owner,
                modified(node, flags),
                out,
            ) {
                members(node, shape, out);
            }
        }
        Kind::EnumDeclaration => {
            if let Some(values) = declare(node, SymbolKind::Enum, owner, modified(node, flags), out)
            {
                members(node, values, out);
            }
        }
        Kind::TypeAliasDeclaration => {
            let alias = declare(node, SymbolKind::Type, owner, modified(node, flags), out);
            let shape = node
                .type_node()
                .filter(|shape| shape.kind() == Kind::TypeLiteral);
            if let (Some(alias), Some(shape)) = (alias, shape) {
                each_member(shape, alias, &Flags::new(), out);
            }
        }
        Kind::ModuleDeclaration => module(node, owner, flags, out),
        Kind::VariableStatement => {
            let list = node.as_variable_statement().declaration_list;
            let whole = place(node, out);
            variables(list, whole, owner, &modified(node, flags), out);
        }
        Kind::ExportAssignment => export(node, owner, flags, out),
        kind if is_compound(kind) => compound(node, owner, flags, out),
        _ => inside(node, owner, out),
    }
}

/// These flags and what the words in front of a declaration say.
fn modified(node: At, flags: &Flags) -> Flags {
    let words = [
        (ModifierFlags::Export, Flag::Exported),
        (ModifierFlags::Default, Flag::Default),
        (ModifierFlags::Ambient, Flag::Ambient),
    ];
    let words = words.into_iter().filter(|(word, _)| has(node, *word));
    with(flags, words.map(|(_, flag)| flag))
}

fn has(node: At, word: ModifierFlags) -> bool {
    node.modifier_flags().intersects(word)
}

fn is_decorated(node: At) -> bool {
    has(node, ModifierFlags::Decorator)
}

/// `namespace Shapes.Round {}`, `declare module "shapes" {}` and `declare global {}`
fn module(node: At, owner: Option<Owner>, flags: &Flags, out: &mut Collector) {
    let mut flags = modified(node, flags);
    let first = node.as_module_declaration();
    if first.keyword == Kind::GlobalKeyword {
        flags.extend([Flag::Ambient, Flag::Global]);
        if let Some(body) = node.body() {
            block(body, owner, &flags, out);
        }
        return;
    }
    let (mut name, mut body) = (place(first.name(), out), node.body());
    let is_text = first.name().kind() == Kind::StringLiteral;
    while let Some(deeper) = body.filter(|body| body.kind() == Kind::ModuleDeclaration) {
        name.end = number(deeper.as_module_declaration().name().end());
        body = deeper.body();
    }
    let ambient = flags.contains(&Flag::Ambient).then_some(Flag::Ambient);
    let whole = place(node, out);
    let module = add(
        name,
        is_text,
        SymbolKind::Namespace,
        owner,
        whole,
        flags,
        out,
    );
    if let Some(body) = body {
        block(body, Some(module), &with(&Flags::new(), ambient), out);
    }
}

/// Statements that hold other statements, and their parts.
fn is_compound(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::IfStatement
            | Kind::ForStatement
            | Kind::ForInStatement
            | Kind::ForOfStatement
            | Kind::WhileStatement
            | Kind::DoStatement
            | Kind::TryStatement
            | Kind::CatchClause
            | Kind::SwitchStatement
            | Kind::CaseBlock
            | Kind::CaseClause
            | Kind::DefaultClause
            | Kind::LabeledStatement
            | Kind::Block
    )
}

fn compound(node: At, owner: Option<Owner>, flags: &Flags, out: &mut Collector) {
    let local = with(flags, [Flag::Local]);
    // `var` does not care about the block it stands in, only about the function.
    let of_file = with(flags, [Flag::Conditional]);
    let in_function = flags.contains(&Flag::Local);
    let of_var = if in_function { &local } else { &of_file };
    let is_var = |list: At| !list.flags().intersects(NodeFlags::BlockScoped);
    // Each `else if` lies inside of the one before it, and there can be thousands.
    let mut left = vec![node];
    while let Some(node) = left.pop() {
        node.for_each_child(&mut |child| {
            match child.kind() {
                kind if is_compound(kind) => left.push(child),
                Kind::VariableStatement
                    if is_var(child.as_variable_statement().declaration_list) =>
                {
                    statement(child, owner, of_var, out);
                }
                // `for (let at = 0; …)`. The names of other loops do not count.
                Kind::VariableDeclarationList if node.kind() == Kind::ForStatement => {
                    let flags = if is_var(child) { of_var } else { &local };
                    let whole = place(child, out);
                    variables(child, whole, owner, flags, out);
                }
                _ => statement(child, owner, &local, out),
            }
            false
        });
    }
}

/// Looks inside of a node for the bodies of functions, whether these have a name or not, and for classes
/// in expressions. What they declare belongs to `owner`: the callback in `const a = memo(() => {…})` is
/// what `a` is about.
fn inside(node: At, owner: Option<Owner>, out: &mut Collector) {
    let mut left = vec![node];
    while let Some(node) = left.pop() {
        node.for_each_child(&mut |child| {
            each_inside(child, owner, &mut left, out);
            false
        });
    }
}

fn each_inside(node: At, owner: Option<Owner>, left: &mut Vec<At>, out: &mut Collector) {
    match node.kind() {
        Kind::Block => block(node, owner, &Flags::from([Flag::Local]), out),
        Kind::ClassExpression => {
            let whole = place(node, out);
            // Without a name it is called by the word it begins with.
            let name = node
                .name()
                .map_or_else(|| class_word(node, out), |name| place(name, out));
            let flags = Flags::from([Flag::Local]);
            let class = add(name, false, SymbolKind::Class, owner, whole, flags, out);
            members(node, class, out);
        }
        // No type has a body in it.
        kind if (Kind::TypePredicate as u32..=Kind::ImportType as u32).contains(&(kind as u32)) => {
        }
        _ => left.push(node),
    }
}

/// The word `class` in a class.
fn class_word(node: At, out: &Collector) -> Range<usize> {
    let from = node
        .modifier_nodes()
        .last()
        .map_or(number(node.pos()), |last| number(last.end()));
    let from = behind_trivia(from, out);
    from..from + "class".len()
}

/// `export default …` of something that is no declaration, and `export = …`
fn export(node: At, owner: Option<Owner>, flags: &Flags, out: &mut Collector) {
    let export = node.as_export_assignment();
    let value = export.expression();
    let kind = match value.kind() {
        Kind::ClassExpression => SymbolKind::Class,
        Kind::FunctionExpression | Kind::ArrowFunction => SymbolKind::Function,
        _ => return inside(node, owner, out),
    };
    let whole = place(node, out);
    // What has no name of its own is called `default`, as for whoever imports it.
    let name = match value.name() {
        Some(name) => place(name, out),
        None if export.is_export_equals => return,
        None => {
            let behind = whole.start + "export".len();
            let from = behind_trivia(behind, out);
            from..from + "default".len()
        }
    };
    let mut flags = with(flags, [Flag::Exported]);
    flags.extend((!export.is_export_equals).then_some(Flag::Default));
    let symbol = add(name, false, kind, owner, whole, flags, out);
    if kind == SymbolKind::Class {
        members(value, symbol, out);
    } else {
        inside(value, Some(symbol), out);
    }
}

/// Adds what the name of a declaration says. `export default class {}` is called `default`; else nothing is declared
/// without a name.
fn declare(
    node: At,
    kind: SymbolKind,
    owner: Option<Owner>,
    flags: Flags,
    out: &mut Collector,
) -> Option<Owner> {
    let mut words = node.modifier_nodes().iter();
    let default = words
        .find(|word| word.kind() == Kind::DefaultKeyword)
        .copied();
    let name = place(node.name().or(default)?, out);
    let whole = place(node, out);
    Some(add(name, false, kind, owner, whole, flags, out))
}

/// Adds a name. One that is written as text is called by what stands between the quotes.
fn add(
    name: Range<usize>,
    is_text: bool,
    kind: SymbolKind,
    owner: Option<Owner>,
    whole: Range<usize>,
    flags: Flags,
    out: &mut Collector,
) -> Owner {
    let mut text = out.text(name.clone());
    if is_text {
        let mut signs = text.chars();
        let quote = signs.next();
        // In broken code the second quote can be missing.
        text = signs.as_str();
        text = text
            .strip_suffix(|last| Some(last) == quote)
            .unwrap_or(text);
    }
    out.add_as(text, name, kind, owner, whole, flags)
}

/// `const a = 1, { b, c: [d] } = e`
fn variables(
    list: At,
    whole: Range<usize>,
    owner: Option<Owner>,
    flags: &Flags,
    out: &mut Collector,
) {
    for item in list.as_variable_declaration_list().declarations().nodes() {
        let Some(name) = item.name() else { continue };
        let value = item.initializer();
        if name.kind() != Kind::Identifier {
            let flags = with(flags, [Flag::Destructured]);
            pattern(name, &whole, owner, &flags, out);
            inside(*item, owner, out);
            continue;
        }
        let kind = value.map_or(SymbolKind::Variable, |value| match value.kind() {
            Kind::ArrowFunction | Kind::FunctionExpression => SymbolKind::Function,
            Kind::ClassExpression => SymbolKind::Class,
            _ => SymbolKind::Variable,
        });
        let symbol = add(
            place(name, out),
            false,
            kind,
            owner,
            whole.clone(),
            flags.clone(),
            out,
        );
        match (kind, value) {
            (SymbolKind::Class, Some(value)) => members(value, symbol, out),
            (_, Some(value)) => inside(value, Some(symbol), out),
            _ => {}
        }
    }
}

/// The names that a pattern binds.
fn pattern(
    node: At,
    whole: &Range<usize>,
    owner: Option<Owner>,
    flags: &Flags,
    out: &mut Collector,
) {
    let mut left = vec![node];
    while let Some(node) = left.pop() {
        let is_object = node.kind() == Kind::ObjectBindingPattern;
        for element in node
            .elements()
            .iter()
            .filter(|one| one.kind() == Kind::BindingElement)
        {
            let Some(name) = element.name() else { continue };
            if name.kind() != Kind::Identifier {
                left.push(name);
                continue;
            }
            let element = element.as_binding_element();
            let is_short = is_object
                && element.property_name().is_none()
                && element.dot_dot_dot_token().is_none();
            let flags = with(flags, is_short.then_some(Flag::Shorthand));
            add(
                place(name, out),
                false,
                SymbolKind::Variable,
                owner,
                whole.clone(),
                flags,
                out,
            );
        }
    }
}

/// The members of a class, an interface or an enum.
fn members(node: At, owner: Owner, out: &mut Collector) {
    let mut has_relatives = false;
    // `class Cart extends mixin(class { … })`, and what a decorator gets
    node.for_each_child(&mut |part| {
        let is_relative = part.kind() == Kind::HeritageClause;
        if is_relative || part.kind() == Kind::Decorator {
            inside(part, Some(owner), out);
        }
        has_relatives |= is_relative;
        false
    });
    let flags = Flags::from_iter(has_relatives.then_some(Flag::Heritage));
    each_member(node, owner, &flags, out);
}

/// The members of what lies inside of a function lie there, too.
fn local(owner: Owner, out: &Collector) -> Option<Flag> {
    out.get(owner)
        .flags
        .contains(&Flag::Local)
        .then_some(Flag::Local)
}

fn each_member(node: At, owner: Owner, flags: &Flags, out: &mut Collector) {
    let flags = with(flags, local(owner, out));
    let range = number(node.pos())..number(node.end());
    out.enter(range, |out| {
        for one in node.members().iter().filter(|one| is_written(**one)) {
            member(*one, owner, flags.clone(), out);
        }
    });
}

fn member(node: At, owner: Owner, mut flags: Flags, out: &mut Collector) {
    let words = [
        (ModifierFlags::Static, Flag::Static),
        (ModifierFlags::Readonly, Flag::Readonly),
        (ModifierFlags::Abstract, Flag::Abstract),
        (ModifierFlags::Override, Flag::Override),
        (ModifierFlags::Private, Flag::Private),
        (ModifierFlags::Decorator, Flag::Decorated),
    ];
    let words = words.into_iter().filter(|(word, _)| has(node, *word));
    flags.extend(words.map(|(_, flag)| flag));
    let name = node.name();
    let is_private = name.is_some_and(|name| name.kind() == Kind::PrivateIdentifier);
    flags.extend(is_private.then_some(Flag::Private));
    let is_class = out.get(owner).kind == SymbolKind::Class;
    let kind = match node.kind() {
        Kind::EnumMember => SymbolKind::EnumMember,
        Kind::PropertyDeclaration | Kind::PropertySignature => SymbolKind::Field,
        Kind::GetAccessor => SymbolKind::Getter,
        Kind::SetAccessor => SymbolKind::Setter,
        Kind::Constructor => SymbolKind::Constructor,
        Kind::MethodDeclaration | Kind::MethodSignature => SymbolKind::Method,
        _ => return inside(node, Some(owner), out),
    };
    let is_function = !matches!(kind, SymbolKind::EnumMember | SymbolKind::Field);
    flags.extend((is_function && node.body().is_none()).then_some(Flag::Signature));
    let whole = place(node, out);
    let at = match name {
        Some(name) => place(name, out),
        // The word `constructor`.
        None => {
            let from = node
                .modifier_nodes()
                .last()
                .map_or(number(node.pos()), |last| number(last.end()));
            let from = behind_trivia(from, out);
            from..from + "constructor".len()
        }
    };
    let is_text = name.is_some_and(|name| name.kind() == Kind::StringLiteral);
    let symbol = add(at, is_text, kind, Some(owner), whole, flags, out);
    if kind == SymbolKind::Constructor && is_class {
        parameters(node, owner, out);
    }
    if !is_function {
        return inside(node, Some(symbol), out);
    }
    // A decorator stands in front of the method, so what it declares belongs to the class.
    node.for_each_child(&mut |part| {
        let owner = if part.kind() == Kind::Decorator {
            owner
        } else {
            symbol
        };
        let mut left = Vec::new();
        each_inside(part, Some(owner), &mut left, out);
        for part in left {
            inside(part, Some(owner), out);
        }
        false
    });
}

/// `constructor(private readonly size: number)` declares a field.
fn parameters(constructor: At, class: Owner, out: &mut Collector) {
    let fields = ModifierFlags::ParameterPropertyModifier;
    for parameter in constructor.parameters().iter().copied() {
        let Some(name) = parameter.name() else {
            continue;
        };
        if name.kind() != Kind::Identifier || !has(parameter, fields) {
            continue;
        }
        let mut flags = Flags::from([Flag::Parameter]);
        flags.extend(has(parameter, ModifierFlags::Private).then_some(Flag::Private));
        flags.extend(has(parameter, ModifierFlags::Readonly).then_some(Flag::Readonly));
        flags.extend(has(parameter, ModifierFlags::Override).then_some(Flag::Override));
        flags.extend(local(class, out));
        let whole = place(parameter, out);
        add(
            place(name, out),
            false,
            SymbolKind::Field,
            Some(class),
            whole,
            flags,
            out,
        );
    }
}

#[cfg(test)]
mod tests {
    use std::thread;

    use oma_code_core::{ProjectPath, SourceText};

    use super::{ROOM, ROOM_FOR_EACH};
    use crate::outline::Outline;
    use crate::testing::{check, outline};

    #[test]
    fn statements() {
        let text = r#"
import first, { second as third } from "./x";
import fourth = require("d");
export { third };
export * from "./z";
export type * from "./y";
export const one = 1, two = () => {};  //: Variable one Exported; Function two Exported
export function five(): void {}  //: Function five Exported
export async function* six() {}  //: Function six Exported
function over(a: string): void;  //: Function over Signature
function over(a: unknown) {}  //: Function over
export default class Seven {}  //: Class Seven Exported Default
export abstract class Eight {}  //: Class Eight Exported Abstract
@sealed class Nine {}  //: Class Nine Decorated
@sealed export class Ten {}  //: Class Ten Exported Decorated
export type Eleven<T> = T[] | { inUnion: T };  //: Type Eleven Exported
export type Twelve = {  //: Type Twelve Exported
  member: string;  //: Field Twelve/member
  method(): void;  //: Method Twelve/method Signature
  [key: string]: unknown;
};
enum Thirteen {  //: Enum Thirteen
  Plain,  //: EnumMember Thirteen/Plain
  Valued = 1 << 2,  //: EnumMember Thirteen/Valued
  "quoted-name",  //: EnumMember Thirteen/quoted-name
  ["computed"] = 3,  //: EnumMember Thirteen/["computed"]
}
export const enum Fourteen { One }  //: Enum Fourteen Exported; EnumMember Fourteen/One
namespace Fifteen {  //: Namespace Fifteen
  export const inner = 1;  //: Variable Fifteen/inner Exported
  export namespace Deeper {  //: Namespace Fifteen/Deeper Exported
    type Alias = 1;  //: Type Fifteen/Deeper/Alias
  }
}
declare function seventeen(): void;  //: Function seventeen Ambient
declare const eighteen: number;  //: Variable eighteen Ambient
declare class Nineteen {  //: Class Nineteen Ambient
  method(): void;  //: Method Nineteen/method Signature
}
declare module "twenty" {  //: Namespace twenty Ambient
  export function there(): void;  //: Function twenty/there Exported Ambient
  const hidden: 1;  //: Variable twenty/hidden Ambient
}
declare global {
  interface Window { extra: string }  //: Interface Window Ambient Global; Field Window/extra
  var everywhere: 1;  //: Variable everywhere Ambient Global
}
var [a, { b, c: d }, e = 2, ...f] = value;  //: Variable a Destructured; Variable b Destructured Shorthand; Variable d Destructured; Variable e Destructured; Variable f Destructured
using file = open();  //: Variable file
await using other = open();  //: Variable other
try {
  var inTry = 1;  //: Variable inTry Conditional
  let onlyThere = 1;  //: Variable onlyThere Local
} catch (error) {}
for (const item of items) {}
"#;
        check("a.ts", text);
    }

    #[test]
    fn members() {
        let text = r#"
export class Cart<T> extends Base<T> implements Priced {  //: Class Cart Exported
  static #count = 0;  //: Field Cart/#count Private Static Heritage
  private readonly items: T[] = [];  //: Field Cart/items Private Readonly Heritage
  protected size?: number;  //: Field Cart/size Heritage
  declare ambient: string;  //: Field Cart/ambient Heritage
  @Input() decorated = 1;  //: Field Cart/decorated Decorated Heritage
  static accessor stored = 1;  //: Field Cart/stored Static Heritage
  "quoted-name" = 1;  //: Field Cart/quoted-name Heritage
  42 = 1;  //: Field Cart/42 Heritage
  [Symbol.iterator]() {}  //: Method Cart/[Symbol.iterator] Heritage
  handler = () => {};  //: Field Cart/handler Heritage
  constructor(a: string);  //: Constructor Cart/constructor Signature Heritage
  constructor(private one: number, readonly two = 2, three?: string) { super(); }  //: Constructor Cart/constructor Heritage; Field Cart/one Private Parameter; Field Cart/two Readonly Parameter
  get total(): number { return 1; }  //: Getter Cart/total Heritage
  set total(value) {}  //: Setter Cart/total Heritage
  @Log()
  @Cached({ ttl: 1 })
  async *many() {}  //: Method Cart/many Decorated Heritage
  run(a: string): void;  //: Method Cart/run Signature Heritage
  run(a: unknown) {}  //: Method Cart/run Heritage
  override toString() { return ""; }  //: Method Cart/toString Override Heritage
  static { }
  [key: string]: unknown;
}
abstract class Shape {  //: Class Shape Abstract
  abstract readonly name: string;  //: Field Shape/name Readonly Abstract
  abstract area(): number;  //: Method Shape/area Abstract Signature
}
interface Priced extends Named {  //: Interface Priced
  readonly price: number;  //: Field Priced/price Readonly Heritage
  optional?(): void;  //: Method Priced/optional Signature Heritage
  get value(): string;  //: Getter Priced/value Signature Heritage
  (call: string): void;
  new (call: string): Priced;
  [key: string]: unknown;
}
"#;
        check("a.ts", text);
    }

    /// Functions without a name declare things, too.
    #[test]
    fn inside_of_functions() {
        let text = r#"
describe("cart", () => {
  function helper() { return 1; }  //: Function helper Local
  const setup = useMemo(() => { const inner = 1; }, []);  //: Variable setup Local; Variable setup/inner Local
  it("adds", async function () { let sum = 1; });  //: Variable sum Local
});
export const View = memo(({ a }: Props) => {  //: Variable View Exported
  const [open, setOpen] = useState(false);  //: Variable View/open Destructured Local; Variable View/setOpen Destructured Local
  return <button onClick={() => { const event = 1; }}>{a}</button>;  //: Variable View/event Local
});
export default defineConfig(() => { const plugins = []; });  //: Variable plugins Local
function mixin(Base) {  //: Function mixin
  return class extends Base {  //: Class mixin/class Local
    stamp = 1;  //: Field mixin/class/stamp Heritage Local
  };
}
register(class Named { run() { var state; } });  //: Class Named Local; Method Named/run Local; Variable Named/run/state Local
using view = open(() => { const opened = 1; });  //: Variable view; Variable view/opened Local
const api = { load() { const cached = 1; }, save: () => { class Job {} } };  //: Variable api; Variable api/cached Local; Class api/Job Local
class Page {  //: Class Page
  static { const once = 1; }  //: Variable Page/once Local
  handler = debounce(() => { const late = 1; });  //: Field Page/handler; Variable Page/handler/late Local
  @Watch(() => { const watched = 1; }) run(done = () => { const fallback = 1; }) {}  //: Variable Page/watched Local; Method Page/run Decorated; Variable Page/run/fallback Local
}
const { part = (() => { const missing = 1; })() } = api;  //: Variable part Destructured Shorthand; Variable missing Local
if (api) {
} else if (list(() => { const asked = 1; })) {  //: Variable asked Local
  const second = 1;  //: Variable second Local
  function inBlock() {}  //: Function inBlock Local
} else {
  each((it) => { const last = 1; });  //: Variable last Local
}
"#;
        check("a.tsx", text);
    }

    #[test]
    fn javascript() {
        let text = r#"
export default function () { const inside = 1; }  //: Function default Exported Default; Variable default/inside Local
module.exports = { run() { var result; } };  //: Variable result Local
class Point { static x = 1; #y; move() {} }  //: Class Point; Field Point/x Static; Field Point/#y Private; Method Point/move
var one = 1, two;  //: Variable one; Variable two
let view = <Point><b>text</b></Point>;  //: Variable view
"#;
        check("a.js", text);
        for (path, text) in [
            (
                "a.mjs",
                "export default class { a() {} } //: Class default Exported Default; Method default/a",
            ),
            (
                "a.cjs",
                "exports.a = function named() { const b = 1; }; //: Variable b Local",
            ),
            (
                "a.jsx",
                "export default () => { let b = <a/>; }; //: Function default Exported Default; Variable default/b Local",
            ),
        ] {
            check(path, text);
        }
    }

    /// `<Cart>one` is a type in front of a value, or it begins a tag.
    #[test]
    fn the_ending_decides() {
        for (paths, understood, other) in [
            (
                ["a.ts", "a.mts", "a.cts", "a.test.ts"],
                "let two = <Cart>one;",
                "let two = <Cart/>;",
            ),
            (
                ["a.tsx", "a.js", "a.jsx", "a.cjs"],
                "let two = <Cart/>;",
                "let two = <Cart>one;",
            ),
        ] {
            for path in paths {
                assert_eq!(outline(path, understood).open(), [], "{path}");
                assert_ne!(outline(path, other).open(), [], "{path}");
            }
        }
    }

    #[test]
    fn declarations_in_a_type_file() {
        let text = r#"
export declare class Point { x: number; constructor(x: number); }  //: Class Point Exported Ambient; Field Point/x; Constructor Point/constructor Signature
export default function make(): Point;  //: Function make Exported Default Signature
declare const _default: { a: 1 };  //: Variable _default Ambient
export default _default;
export as namespace Points;
declare namespace Shapes { function area(): number; let unit: 1; }  //: Namespace Shapes Ambient; Function Shapes/area Ambient; Variable Shapes/unit Ambient
"#;
        check("a.d.ts", text);
    }

    /// Forms that parsers without the compiler behind them do not know, all of them valid.
    #[test]
    fn known_forms_leave_no_gap() {
        for text in [
            r#"const a = await load<typeof import("./x")>();"#,
            r#"type A = { b?: import("./x").B["c"]; d: import('./y').D[] };"#,
            r#"export type * from "./x";"#,
            r#"export type * as x from "./x";"#,
            r#"import defer * as x from "./x";"#,
            "type A<in out T, in U, out V> = T;",
            "class A { static accessor x = 1; private static accessor #y = 2; }",
            "interface A { abstract: boolean; b(): void }",
            "class A { abstract: boolean; accessor?: string }",
            "interface A { abstract(): void }",
            "type A<\n  /** @ts-ignore: * and **\n   */\n  out T,\n  // and in\n  in U = T,\n> = T;",
            "const a = b<{ c?: string; d: E }>`x`;",
            "const a = await b.c<{ d: string }[]>`x`.e(1);",
            "const a = b<string[]>`x` + c<'d'[] | undefined[]>`x` + (b)<(string | null)[]>`x`;",
            "const a = b<C<{ d: (e: string) => { f?: G<H> } }>[]>`x`;",
            "const a = b<\n  | C[]\n  | { d: { e: { f: 1 } } }\n>`x`;",
            "type A<B extends string> = `\\`${B}\\` is \\\\ or \\n`;",
            "interface A {\n  (): B\n  <C>(c: C): B\n  // d\n  /** e */\n  <\n    const C extends B,\n  >(c: C): D[]\n}",
            "const a = <B>(b: B) =>\n  <C>(c: C): D<C> => c; type E<in F> = F;",
            "type A = [symbol: string, ...type: C[]]; type D = [b: Map<E, F>, any?: G];",
            "interface A {\n  b: string\n  // d\n  in?: 'c'\n}",
            "class A { abstract = false; accessor; }",
            "const a = b<[C?]>(d), e = b<[C?, D?]>(d);",
            "function a(...b: (typeof undefined | string)[]) {}",
            "function a() { using b: C = d(); }",
            "async function a() { await using b: C = d(); }",
            "type A = { b(using: C): D; e(f: G, using?: C): void }",
            "const a = { b(c, using) { return [...using, using.d, { using }]; } };",
        ] {
            assert_eq!(outline("a.ts", text).open(), [], "{text}");
        }
    }

    #[test]
    fn what_is_broken_stays_a_gap() {
        for (path, text) in [
            ("a.ts", "class A { one() { if (x { } two() {} }"),
            ("a.ts", "export type * from \"./x\"; const = 1;"),
            ("a.ts", "const = 1; if (accessor in b) {}"),
            ("a.tsx", "const a = <div>;"),
        ] {
            assert_eq!(outline(path, text).open().len(), 1, "{text}");
        }
    }

    /// What stands between `<` and `>` is not always a type.
    #[test]
    fn a_comparison_hides_no_declaration() {
        for text in [
            "a<b; function total() {} c>`x`;",
            "a<b\nfunction total() {}\nc>`x`;",
            "if (a<b) { let total; } c>`x`;",
            "for (let a = 0; a<b; a++) { class total {} } c>`x`;",
            "a<b(() => { let total; }) && c>`x`;",
            "a < b\nlet total\nc > `x`;",
            "a<b\nlet total\nc>`x`;",
            "a<b\n{ let total }\nc>`x`;",
        ] {
            let outline = outline("a.ts", text);
            assert!(
                outline
                    .all()
                    .iter()
                    .any(|symbol| symbol.own_name == "total"),
                "{text}"
            );
            assert_eq!(outline.open(), [], "{text}");
        }
    }

    /// Forms that the declarations of packages are full of.
    #[test]
    fn packages() {
        let text = r#"
declare module "kit" {  //: Namespace kit Ambient
  global {
    interface Shared { one: number }  //: Interface kit/Shared Ambient Global; Field kit/Shared/one
  }
  export default function(folder?: string, options?: { quiet: boolean }): void;  //: Function kit/default Exported Default Ambient
  export const two: 2;  //: Variable kit/two Exported Ambient
}
type Kinds = { a: 1; b: 2 };  //: Type Kinds; Field Kinds/a; Field Kinds/b
export type Visitors = {  //: Type Visitors Exported
  [type in keyof Kinds]?: (node: Kinds[type]) => void;
};
interface Marks {  //: Interface Marks
  readonly [Symbol.unscopables]: { [K in keyof readonly any[]]?: boolean };  //: Field Marks/[Symbol.unscopables] Readonly
}
export declare const builder: ({ type }?: { type?: string }) => () => Marks;  //: Variable builder Exported Ambient
export type First<T extends string> = T extends `{${infer L}}${infer R}` ? [L, ...First<R>] : T extends `${infer L}\${${infer R}` ? [L, R] : [];  //: Type First Exported
export type Message<char extends string> = `\\${char} must be followed by a property`;  //: Type Message Exported
export type Loaded<Eager extends boolean, T> = {  //: Type Loaded Exported
  <As extends string>(glob: As): Eager extends true
    ? Record<string, T>
    : Record<string, () => Promise<T>>
  /** Another one. */
  <M>(glob: string | string[], options?: { eager: true }): Record<string, M>
};
export type Pair = { a: [first: Loaded<true, 1>, symbol: string] };  //: Type Pair Exported; Field Pair/a
interface Key {  //: Interface Key
  name: string  //: Field Key/name
  /** Where it stands. */
  in: "header" | "query"  //: Field Key/in
  (): ReadonlyArray<string>
  <const T extends string>(one: T): T
}
"#;
        check("a.d.ts", text);
    }

    /// A file has other ends of lines, a line for the shell, characters of two or more bytes, a byte order mark, or UTF-16.
    #[test]
    fn whatever_a_text_is_written_with() {
        let lines = [
            "#!/usr/bin/env node",
            "const größe = \"🚀 }\"; // 한글",
            "export function /* { */ ändern() {",
            "  const 안 = `}${größe}`;",
            "}",
            "class Ōsaka { straße = 1 }",
        ];
        for end in ["\n", "\r\n", "\r", "\u{2028}"] {
            let text = lines.join(end);
            let marked = format!("\u{feff}{text}");
            let wide = |bytes: fn(u16) -> [u8; 2]| marked.encode_utf16().flat_map(bytes).collect();
            let files: [Vec<u8>; 4] = [
                text.into(),
                marked.clone().into(),
                wide(u16::to_le_bytes),
                wide(u16::to_be_bytes),
            ];
            let line = |line: u32| if end == "\u{2028}" { 1 } else { line };
            for bytes in files {
                let begin = bytes[..2].to_vec();
                let path = ProjectPath::new("a.js").unwrap();
                let outline = Outline::read(&path, &SourceText::from_bytes(bytes)).unwrap();
                let found = outline.all().iter();
                let found = found.map(|symbol| (&*symbol.name, symbol.place.at.line()));
                assert_eq!(
                    found.collect::<Vec<_>>(),
                    [
                        ("größe", line(2)),
                        ("ändern", line(3)),
                        ("ändern/안", line(4)),
                        ("Ōsaka", line(6)),
                        ("Ōsaka/straße", line(6)),
                    ],
                    "{end:?} {begin:x?}"
                );
                assert_eq!(outline.open(), [], "{end:?} {begin:x?}");
            }
        }
    }

    /// The parser calls itself for each level, and a stack that is full ends the program. Nobody writes such a text, but a
    /// program can.
    #[test]
    fn a_text_as_deep_as_it_is_long() {
        let forms = [
            ("a.ts", "type A = ", "["),
            ("a.ts", "type A = ", "("),
            ("a.ts", "type A = ", "{a:"),
            ("a.ts", "type A = ", "`${"),
            ("a.ts", "type A = ", "A<"),
            ("a.ts", "type A = ", "keyof "),
            ("a.ts", "type A = ", "a extends a ? a : "),
            ("a.ts", "let a = ", "["),
            ("a.ts", "let a = ", "("),
            ("a.ts", "let a = ", "{a:"),
            ("a.ts", "let a = ", "`${"),
            ("a.ts", "let a = ", "a("),
            ("a.ts", "let a = ", "()=>"),
            ("a.ts", "let a = ", "()=>{"),
            ("a.ts", "let a = ", "-"),
            ("a.ts", "let a = ", "a ? a : "),
            ("a.ts", "let a = ", "class{a="),
            ("a.ts", "", "{"),
            ("a.ts", "", "if(a)"),
            ("a.ts", "", "a:"),
            ("a.ts", "", "function a(){"),
            ("a.ts", "", "namespace a{"),
            ("a.ts", "", "class A{a(){"),
            ("a.ts", "", "switch(a){case a:"),
            ("a.tsx", "let a = ", "<a>"),
            ("a.tsx", "let a = ", "<a b={"),
        ];
        // On the smallest stack that a question has: the longest text that is read there without a look at it, and one that
        // can need more.
        for length in [ROOM / ROOM_FOR_EACH, 2 * ROOM / ROOM_FOR_EACH] {
            let read = || {
                for (path, front, form) in forms {
                    let text = front.to_owned() + &form.repeat((length - front.len()) / form.len());
                    let (path, text) = (ProjectPath::new(path).unwrap(), SourceText::new(text));
                    let outline = Outline::read(&path, &text).unwrap();
                    assert!(outline.all().len() < 500, "{form}");
                    assert!(!outline.open().is_empty(), "{form}");
                }
            };
            thread::scope(|scope| {
                let thread = thread::Builder::new().stack_size(ROOM);
                let thread = thread.spawn_scoped(scope, read).unwrap();
                thread.join().unwrap();
            });
        }
    }

    /// Without its second quote a name ends with its line.
    #[test]
    fn a_name_without_its_second_quote() {
        for (text, name) in [
            ("declare module \"käse\nlet total;", "käse"),
            ("enum Cart {\n  'tür\n}\nlet total;", "Cart/tür"),
            ("class Cart {\n  \"é\n}\nlet total;", "Cart/é"),
            ("declare module \"\nlet total;", ""),
        ] {
            let outline = outline("a.ts", text);
            let found = outline.all().iter().map(|symbol| &*symbol.name);
            let found: Vec<_> = found.filter(|name| *name != "Cart").collect();
            let names = [name, "total"].into_iter().filter(|name| !name.is_empty());
            assert_eq!(found, names.collect::<Vec<_>>(), "{text}");
            assert!(!outline.open().is_empty(), "{text}");
        }
    }

    /// `export = function` wants a body, also in a file with declarations only. What stands behind it is found.
    #[test]
    fn an_export_that_the_compiler_does_not_take() {
        for (text, names) in [
            (
                "export =\n  function build(input: string, loader: () => void): number;",
                &["build"][..],
            ),
            (
                "export = function build(url: string | null): (path: string) => string;\nexport { Loader };\ntype Loader = () => void;",
                &["build", "Loader"],
            ),
        ] {
            let outline = outline("a.d.cts", text);
            let found: Vec<_> = outline.all().iter().map(|symbol| &*symbol.name).collect();
            assert_eq!(found, names);
            assert_eq!(outline.open().len(), 1);
        }
    }
}
