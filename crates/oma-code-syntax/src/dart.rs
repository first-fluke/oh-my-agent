//! What Dart declares, in a tree of tree-sitter.

use std::ops::Range;

use oma_code_core::{Flag, SymbolKind};
use tree_sitter::Node;

use crate::collect::{Collector, Flags, Owner, with};
use crate::parse::{self, children, has, named, walk};

/// Hands in what the text declares, and what the parser did not understand.
pub(crate) fn read(out: &mut Collector) {
    parse::read(unit, out);
}

fn unit(root: Node, out: &mut Collector) {
    for node in named(root) {
        match node.kind() {
            "class_declaration" => class(node, SymbolKind::Class, out),
            "mixin_declaration" => class(node, SymbolKind::Mixin, out),
            "extension_declaration" => class(node, SymbolKind::Extension, out),
            "extension_type_declaration" => class(node, SymbolKind::ExtensionType, out),
            "enum_declaration" => class(node, SymbolKind::Enum, out),
            "type_alias" => {
                let name = named(node)
                    .into_iter()
                    .find(|child| child.kind() == "type_identifier");
                if let Some(name) = name {
                    out.add(name, SymbolKind::Type, None, node.byte_range(), of(node));
                }
            }
            _ => {
                declared(node, None, &node.byte_range(), &of(node), out);
            }
        }
    }
}

/// What the words in front of a declaration say.
fn of(node: Node) -> Flags {
    let mut flags = Flags::new();
    for child in children(node) {
        flags.extend(match child.kind() {
            "annotation" => Some(Flag::Decorated),
            "static" => Some(Flag::Static),
            "abstract" => Some(Flag::Abstract),
            _ => None,
        });
    }
    flags
}

/// A class, or something else that has members.
fn class(node: Node, kind: SymbolKind, out: &mut Collector) {
    let parts = named(node);
    let part = |kind: &str| parts.iter().copied().find(|part| part.kind() == kind);
    // class Name = Base with Mixin;
    let alias = part("mixin_application_class");
    let name = node.child_by_field_name("name").or(alias);
    // extension type Name.constructor(int value)
    let name = name.map(|name| match name.kind() {
        "identifier" => name,
        _ => name.named_child(0).unwrap_or(name),
    });
    let whole = node.byte_range();
    let owner = match (name, node.child_by_field_name("class")) {
        (Some(name), _) => out.add(name, kind, None, whole, of(node)),
        // extension on int: without a name of its own it is called by what it extends
        (None, Some(on)) => {
            let name = format!("extension on {}", out.text(on));
            out.add_as(&name, node, kind, None, whole, of(node))
        }
        (None, None) => return,
    };
    let mut flags = Flags::new();
    // `on` names what a mixin builds upon. What an extension names there does not get these members.
    let relatives = ["superclass", "interfaces", "mixins", "on"];
    if kind != SymbolKind::Extension && (alias.is_some() || has(node, &relatives)) {
        flags.insert(Flag::Heritage);
    }
    // class Point(final int x, var int y, int plain): final and var declare fields
    if let Some(header) = part("primary_constructor")
        && let Some(list) = header.child_by_field_name("parameters")
    {
        parameters(list, owner, &flags, false, out);
    }
    if let Some(value) = node.child_by_field_name("representation") {
        match value.child_by_field_name("name") {
            Some(name) => {
                let (whole, flags) = (value.byte_range(), with(&flags, [Flag::Parameter]));
                out.add(name, SymbolKind::Field, Some(owner), whole, flags);
            }
            None => parameters(value, owner, &flags, true, out),
        }
    }
    if let Some(body) = node.child_by_field_name("body") {
        for member in named(body) {
            let flags = with(&flags, of(member));
            if member.kind() == "enum_entry" {
                if let Some(name) = member.child_by_field_name("name") {
                    let whole = member.byte_range();
                    let value = out.add(name, SymbolKind::EnumMember, Some(owner), whole, flags);
                    inside(member, Some(value), out);
                }
            } else {
                declared(member, Some(owner), &member.byte_range(), &flags, out);
            }
        }
    }
}

/// The parameters that are fields at the same time: those with `final` or `var`, or `all`.
fn parameters(list: Node, class: Owner, flags: &Flags, all: bool, out: &mut Collector) {
    for parameter in named(list) {
        if parameter.kind() == "optional_formal_parameters" {
            parameters(parameter, class, flags, all, out);
        } else if parameter.kind() == "formal_parameter"
            && (all || has(parameter, &["final", "var"]))
            && let Some(name) = parameter.child_by_field_name("name")
        {
            let (whole, flags) = (parameter.byte_range(), with(flags, [Flag::Parameter]));
            out.add(name, SymbolKind::Field, Some(class), whole, flags);
        }
    }
}

/// Functions, accessors, constructors, fields and variables of a file or a class. Returns the last one,
/// which the body behind it belongs to.
fn declared(
    node: Node,
    owner: Option<Owner>,
    whole: &Range<usize>,
    flags: &Flags,
    out: &mut Collector,
) -> Option<Owner> {
    let kind = match node.kind() {
        "function_signature" if owner.is_none() => SymbolKind::Function,
        "function_signature" | "operator_signature" => SymbolKind::Method,
        "getter_signature" => SymbolKind::Getter,
        "setter_signature" => SymbolKind::Setter,
        "constructor_signature"
        | "constant_constructor_signature"
        | "factory_constructor_signature"
        | "redirecting_factory_constructor_signature" => {
            return constructor(node, owner, whole.clone(), flags, out);
        }
        "initialized_identifier" | "static_final_declaration" => {
            return variable(node, owner, whole, flags, out);
        }
        "identifier_list" => {
            let kind = owner.map_or(SymbolKind::Variable, |_| SymbolKind::Field);
            for name in named(node) {
                out.add(name, kind, owner, whole.clone(), flags.clone());
            }
            return None;
        }
        // Everything that only holds a declaration.
        "member_declaration"
        | "method_declaration"
        | "method_signature"
        | "declaration"
        | "function_declaration"
        | "getter_declaration"
        | "setter_declaration"
        | "external_function_declaration"
        | "external_getter_declaration"
        | "external_setter_declaration"
        | "external_variable_declaration"
        | "top_level_variable_declaration"
        | "initialized_identifier_list"
        | "static_final_declaration_list" => {
            let flags = with(flags, of(node));
            let mut last = None;
            for child in named(node) {
                match declared(child, owner, whole, &flags, out) {
                    Some(symbol) => last = Some(symbol),
                    None => inside(child, last.or(owner), out),
                }
            }
            return last;
        }
        _ => return None,
    };
    if let Some(name) = node.child_by_field_name("name") {
        return Some(out.add(name, kind, owner, whole.clone(), flags.clone()));
    }
    let sign = node.child_by_field_name("operator")?;
    let name = format!("operator {}", out.text(sign));
    Some(out.add_as(&name, sign, kind, owner, whole.clone(), flags.clone()))
}

/// `name = value`, in a file, a class or a function.
fn variable(
    node: Node,
    owner: Option<Owner>,
    whole: &Range<usize>,
    flags: &Flags,
    out: &mut Collector,
) -> Option<Owner> {
    let kind = match owner {
        Some(_) if !flags.contains(&Flag::Local) => SymbolKind::Field,
        _ => SymbolKind::Variable,
    };
    let name = node.child_by_field_name("name")?;
    let symbol = out.add(name, kind, owner, whole.clone(), flags.clone());
    if let Some(value) = node.child_by_field_name("value") {
        out.enter(value, |out| inside(value, Some(symbol), out));
    }
    Some(symbol)
}

/// What functions declare inside of themselves, those without a name too.
fn inside(node: Node, owner: Option<Owner>, out: &mut Collector) {
    walk(node, |node| {
        let whole = node.byte_range();
        let flags = with(&of(node), [Flag::Local]);
        match node.kind() {
            "local_function_declaration" => {
                let signature = named(node)
                    .into_iter()
                    .find(|part| part.kind() == "function_signature");
                if let Some(name) = signature.and_then(|it| it.child_by_field_name("name")) {
                    let function = out.add(name, SymbolKind::Function, owner, whole, flags);
                    out.enter(node, |out| inside(node, Some(function), out));
                }
                false
            }
            // int one = 1, two = 2: the second lies inside of the first
            "initialized_variable_declaration" => {
                variable(node, owner, &whole, &flags, out);
                for other in named(node) {
                    if other.kind() == "initialized_identifier" {
                        variable(other, owner, &whole, &flags, out);
                    }
                }
                false
            }
            "pattern_variable_declaration" => {
                let flags = with(&flags, [Flag::Destructured]);
                walk(node, |part| {
                    if part.kind() == "variable_pattern"
                        && let Some(name) = part.child_by_field_name("name")
                    {
                        let whole = node.byte_range();
                        out.add(name, SymbolKind::Variable, owner, whole, flags.clone());
                    }
                    true
                });
                true
            }
            _ => true,
        }
    });
}

/// `Point.origin` is called `origin`, and a constructor without a name like its class. In the short form
/// of Dart 3.13, `new()` and `factory()`, the word itself stands for the missing name.
fn constructor(
    node: Node,
    owner: Option<Owner>,
    whole: Range<usize>,
    flags: &Flags,
    out: &mut Collector,
) -> Option<Owner> {
    let last = node
        .children_by_field_name("name", &mut node.walk())
        .filter(|name| name.kind() != ".")
        .last();
    let word = || {
        let mut words = children(node).into_iter();
        words.find(|child| matches!(child.kind(), "new" | "factory"))
    };
    let named = last.is_some_and(|name| {
        let class = owner.map(|owner| out.get(owner).own_name.as_str());
        class != Some(out.text(name))
    });
    let flags = with(flags, named.then_some(Flag::Named));
    let name = last.or_else(word)?;
    Some(out.add(name, SymbolKind::Constructor, owner, whole, flags))
}

#[cfg(test)]
mod tests {
    use crate::testing::check;

    #[test]
    fn statements() {
        let text = r#"
library shop;
import 'a.dart' as a;
export 'b.dart';
part 'c.g.dart';
const one = 1, two = 2;  //: Variable one; Variable two
final List<int> three = [];  //: Variable three
late String four, five;  //: Variable four; Variable five
int? six;  //: Variable six
external int get seven;  //: Getter seven
int get eight => 1;  //: Getter eight
set eight(int value) {}  //: Setter eight
void nine(int a, {required int b}) {}  //: Function nine
Future<void> ten() async {}  //: Function ten
external void eleven();  //: Function eleven
typedef Compare<T> = int Function(T a, T b);  //: Type Compare
typedef int Old(int a);  //: Type Old
@deprecated
int twelve = 1;  //: Variable twelve Decorated
"#;
        check("a.dart", text);
    }

    #[test]
    fn members() {
        let text = r#"
@immutable
abstract class Cart<T> extends Base with Priced implements Named {  //: Class Cart Abstract Decorated
  static const int limit = 1, other = 2;  //: Field Cart/limit Static Heritage; Field Cart/other Static Heritage
  final T first;  //: Field Cart/first Heritage
  late final int? second;  //: Field Cart/second Heritage
  var third = 1;  //: Field Cart/third Heritage
  static final shared = Cart();  //: Field Cart/shared Static Heritage
  Cart(this.first, {int a = 1}) : second = 1, super(a);  //: Constructor Cart/Cart Heritage
  const Cart.empty() : first = 1;  //: Constructor Cart/empty Heritage Named
  factory Cart.from(int a) => Cart(a);  //: Constructor Cart/from Heritage Named
  const factory Cart.other() = Other;  //: Constructor Cart/other Heritage Named
  int get total => 1;  //: Getter Cart/total Heritage
  set total(int value) {}  //: Setter Cart/total Heritage
  @override
  void run() {}  //: Method Cart/run Decorated Heritage
  static int count() => 1;  //: Method Cart/count Static Heritage
  abstract int missing;  //: Field Cart/missing Abstract Heritage
  int area();  //: Method Cart/area Heritage
  external int outside();  //: Method Cart/outside Heritage
  bool operator ==(Object other) => true;  //: Method Cart/operator == Heritage
  int operator [](int index) => 1;  //: Method Cart/operator [] Heritage
}
mixin Priced on Base { int price = 1; }  //: Mixin Priced; Field Priced/price Heritage
mixin class Both { void a() {} }  //: Class Both; Method Both/a
sealed class Shape {}  //: Class Shape
base class Closed {}  //: Class Closed
class Alias = Base with Priced;  //: Class Alias
extension Doubled on int { int get twice => 1; static int zero = 0; }  //: Extension Doubled; Getter Doubled/twice; Field Doubled/zero Static
extension on String { void shout() {} }  //: Extension extension on String; Method extension on String/shout
extension type Id(int value) { int get next => 1; Id.zero() : this(0); }  //: ExtensionType Id; Field Id/value Parameter; Getter Id/next; Constructor Id/zero Named
enum Level implements Named {  //: Enum Level
  low(1),  //: EnumMember Level/low Heritage
  @deprecated high(2);  //: EnumMember Level/high Decorated Heritage
  const Level(this.size);  //: Constructor Level/Level Heritage
  final int size;  //: Field Level/size Heritage
  static Level of(int a) => low;  //: Method Level/of Static Heritage
}
"#;
        check("a.dart", text);
    }

    /// Dart 3.13.
    #[test]
    fn primary_constructors() {
        let text = r#"
class Point(final int x, var int y, int plain, {final int z = 1});  //: Class Point; Field Point/x Parameter; Field Point/y Parameter; Field Point/z Parameter
class Named.of(final int a) { new() : this.of(1); new two() : this.of(2); factory other() => Named.of(1); }  //: Class Named; Field Named/a Parameter; Constructor Named/new; Constructor Named/two Named; Constructor Named/other Named
"#;
        check("a.dart", text);
    }

    #[test]
    fn inside_of_functions() {
        let text = r#"
int outer(int a) {  //: Function outer
  int one = 1, two = 2;  //: Variable outer/one Local; Variable outer/two Local
  final typed = () { var inClosure = 1; };  //: Variable outer/typed Local; Variable outer/typed/inClosure Local
  var (left, right: other) = pair();  //: Variable outer/left Destructured Local; Variable outer/other Destructured Local
  int helper(int b) { final deep = a; return deep; }  //: Function outer/helper Local; Variable outer/helper/deep Local
  for (var i = 0; i < 3; i++) { final inLoop = i; }  //: Variable outer/i Local; Variable outer/inLoop Local
  for (final item in items) {}
  items.forEach((it) { void inner() {} });  //: Function outer/inner Local
  try {} catch (error) { final caught = error; }  //: Variable outer/caught Local
  return one;
}
class Page {  //: Class Page
  final build = () { int inField = 1; };  //: Field Page/build; Variable Page/build/inField Local
  Page() : first = (() { var inInit = 1; })() { final inBody = 1; }  //: Constructor Page/Page; Variable Page/Page/inInit Local; Variable Page/Page/inBody Local
  int get size { final inGetter = 1; return 1; }  //: Getter Page/size; Variable Page/size/inGetter Local
  void run() async { await for (final e in s) { late int each; } }  //: Method Page/run; Variable Page/run/each Local
}
final top = () { int inTop() => 1; };  //: Variable top; Function top/inTop Local
"#;
        check("a.dart", text);
    }
}
