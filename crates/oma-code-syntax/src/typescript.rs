//! What TypeScript and JavaScript declare.

use std::ops::Range;

use oma_code_core::{Flag, SymbolKind};
use tree_sitter::Node;

use crate::collect::{Collector, Flags, Owner, with};
use crate::parse::{children, has, named, walk};

pub(crate) fn program(root: Node, out: &mut Collector) {
    block(root, None, &Flags::new(), out);
}

/// The statements of a file, a namespace or a function.
fn block(node: Node, owner: Option<Owner>, flags: &Flags, out: &mut Collector) {
    out.enter(node, |out| {
        for child in named(node) {
            statement(child, child, owner, flags, out);
        }
    });
}

/// `whole` is the statement with what belongs in front of it, like `export`.
fn statement(node: Node, whole: Node, owner: Option<Owner>, flags: &Flags, out: &mut Collector) {
    match node.kind() {
        "export_statement" => export(node, owner, flags, out),
        "ambient_declaration" => {
            for child in named(node) {
                if child.kind() == "statement_block" {
                    let flags = with(flags, [Flag::Ambient, Flag::Global]);
                    block(child, owner, &flags, out);
                } else {
                    statement(child, whole, owner, &with(flags, [Flag::Ambient]), out);
                }
            }
        }
        // For the grammar `namespace a {}` and `using a = b()` are expressions.
        "expression_statement" => match node.named_child(0) {
            Some(module) if module.kind() == "internal_module" => {
                statement(module, whole, owner, flags, out);
            }
            Some(value) => {
                let value = match value.kind() {
                    "await_expression" => value.named_child(0).unwrap_or(value),
                    _ => value,
                };
                if value.kind() == "assignment_expression"
                    && has(value, &["using"])
                    && let Some(name) = value.child_by_field_name("left")
                {
                    let whole = whole.byte_range();
                    out.add(name, SymbolKind::Variable, owner, whole, flags.clone());
                }
                inside(node, owner, out);
            }
            None => {}
        },
        "function_declaration" | "generator_function_declaration" | "function_signature" => {
            let bodiless = node.kind() == "function_signature" && !flags.contains(&Flag::Ambient);
            let flags = with(flags, bodiless.then_some(Flag::Signature));
            let function = declare(node, whole, SymbolKind::Function, owner, flags, out);
            inside(node, function, out);
        }
        "class_declaration" | "abstract_class_declaration" => {
            let mut flags = with(flags, has(node, &["decorator"]).then_some(Flag::Decorated));
            flags.extend(has(node, &["abstract"]).then_some(Flag::Abstract));
            if let Some(class) = declare(node, whole, SymbolKind::Class, owner, flags, out) {
                members(node, class, out);
            }
        }
        "interface_declaration" => {
            let flags = flags.clone();
            if let Some(shape) = declare(node, whole, SymbolKind::Interface, owner, flags, out) {
                members(node, shape, out);
            }
        }
        "enum_declaration" => {
            let flags = flags.clone();
            if let Some(values) = declare(node, whole, SymbolKind::Enum, owner, flags, out) {
                members(node, values, out);
            }
        }
        "type_alias_declaration" => {
            let alias = declare(node, whole, SymbolKind::Type, owner, flags.clone(), out);
            let shape = node.child_by_field_name("value");
            if let (Some(alias), Some(shape)) = (alias, shape)
                && shape.kind() == "object_type"
            {
                each_member(shape, alias, &Flags::new(), out);
            }
        }
        "internal_module" | "module" => {
            let module = declare(
                node,
                whole,
                SymbolKind::Namespace,
                owner,
                flags.clone(),
                out,
            );
            if let (Some(module), Some(body)) = (module, node.child_by_field_name("body")) {
                let ambient = flags.contains(&Flag::Ambient).then_some(Flag::Ambient);
                block(body, Some(module), &with(&Flags::new(), ambient), out);
            }
        }
        "lexical_declaration" | "variable_declaration" => {
            variables(node, whole, owner, flags, out);
        }
        kind if is_compound(kind) => {
            let local = with(flags, [Flag::Local]);
            // `var` does not care about the block it stands in, only about the function.
            let of_file = with(flags, [Flag::Conditional]);
            let in_function = flags.contains(&Flag::Local);
            let of_var = if in_function { &local } else { &of_file };
            // Each `else if` lies inside of the one before it, and there can be thousands.
            let mut left = vec![node];
            while let Some(node) = left.pop() {
                for child in named(node) {
                    match child.kind() {
                        kind if is_compound(kind) => left.push(child),
                        "variable_declaration" => statement(child, child, owner, of_var, out),
                        _ => statement(child, child, owner, &local, out),
                    }
                }
            }
        }
        _ => inside(node, owner, out),
    }
}

/// Statements that hold other statements, and their parts.
fn is_compound(kind: &str) -> bool {
    matches!(
        kind,
        "if_statement"
            | "else_clause"
            | "for_statement"
            | "for_in_statement"
            | "while_statement"
            | "do_statement"
            | "try_statement"
            | "catch_clause"
            | "finally_clause"
            | "switch_statement"
            | "switch_body"
            | "switch_case"
            | "switch_default"
            | "labeled_statement"
            | "statement_block"
    )
}

/// Looks inside of a node for the bodies of functions, whether these have a name or not, and for classes
/// in expressions. What they declare belongs to `owner`: the callback in `const a = memo(() => {…})` is
/// what `a` is about.
fn inside(node: Node, owner: Option<Owner>, out: &mut Collector) {
    let local = Flags::from([Flag::Local]);
    walk(node, |node| {
        match node.kind() {
            "statement_block" => block(node, owner, &local, out),
            "class" if node.is_named() => {
                // Without a name it is called by the word it begins with.
                let word = children(node)
                    .into_iter()
                    .find(|part| part.kind() == "class");
                if let Some(name) = node.child_by_field_name("name").or(word) {
                    let (kind, whole) = (SymbolKind::Class, node.byte_range());
                    let class = out.add(name, kind, owner, whole, local.clone());
                    members(node, class, out);
                }
            }
            _ => return true,
        }
        false
    });
}

fn export(node: Node, owner: Option<Owner>, flags: &Flags, out: &mut Collector) {
    let default = children(node)
        .into_iter()
        .find(|child| child.kind() == "default");
    let mut flags = with(flags, [Flag::Exported]);
    flags.extend(default.map(|_| Flag::Default));
    flags.extend(has(node, &["decorator"]).then_some(Flag::Decorated));
    for part in named(node) {
        if Some(part) == node.child_by_field_name("declaration") {
            statement(part, node, owner, &flags, out);
            continue;
        }
        let kind = match part.kind() {
            "class" => SymbolKind::Class,
            "function_expression" | "generator_function" | "arrow_function" => SymbolKind::Function,
            _ => {
                inside(part, owner, out);
                continue;
            }
        };
        // What has no name of its own is called `default`, as for whoever imports it.
        let Some(name) = part.child_by_field_name("name").or(default) else {
            continue;
        };
        let symbol = out.add(name, kind, owner, node.byte_range(), flags.clone());
        if kind == SymbolKind::Class {
            members(part, symbol, out);
        } else {
            inside(part, Some(symbol), out);
        }
    }
}

/// Adds what the field `name` of a declaration says. Without a name nothing is declared.
fn declare(
    node: Node,
    whole: Node,
    kind: SymbolKind,
    owner: Option<Owner>,
    flags: Flags,
    out: &mut Collector,
) -> Option<Owner> {
    let name = node.child_by_field_name("name")?;
    Some(add(name, kind, owner, whole.byte_range(), flags, out))
}

/// Adds a name. One that is written as text is called by what stands between the quotes.
fn add(
    name: Node,
    kind: SymbolKind,
    owner: Option<Owner>,
    whole: Range<usize>,
    flags: Flags,
    out: &mut Collector,
) -> Owner {
    let mut text = out.text(name);
    if name.kind() == "string" && text.len() >= 2 {
        text = &text[1..text.len() - 1];
    }
    out.add_as(text, name, kind, owner, whole, flags)
}

/// `const a = 1, { b, c: [d] } = e`
fn variables(node: Node, whole: Node, owner: Option<Owner>, flags: &Flags, out: &mut Collector) {
    for item in named(node) {
        let (Some(name), value) = (
            item.child_by_field_name("name"),
            item.child_by_field_name("value"),
        ) else {
            continue;
        };
        if name.kind() != "identifier" {
            let flags = with(flags, [Flag::Destructured]);
            pattern(name, whole, owner, &flags, out);
            inside(item, owner, out);
            continue;
        }
        let kind = value.map_or(SymbolKind::Variable, |value| match value.kind() {
            "arrow_function" | "function_expression" | "generator_function" => SymbolKind::Function,
            "class" => SymbolKind::Class,
            _ => SymbolKind::Variable,
        });
        let symbol = out.add(name, kind, owner, whole.byte_range(), flags.clone());
        match (kind, value) {
            (SymbolKind::Class, Some(value)) => members(value, symbol, out),
            (_, Some(value)) => inside(value, Some(symbol), out),
            _ => {}
        }
    }
}

/// The names that a pattern binds.
fn pattern(node: Node, whole: Node, owner: Option<Owner>, flags: &Flags, out: &mut Collector) {
    let kind = SymbolKind::Variable;
    let mut left = vec![node];
    while let Some(node) = left.pop() {
        match node.kind() {
            "identifier" => {
                out.add(node, kind, owner, whole.byte_range(), flags.clone());
            }
            "shorthand_property_identifier_pattern" => {
                let flags = with(flags, [Flag::Shorthand]);
                out.add(node, kind, owner, whole.byte_range(), flags);
            }
            "pair_pattern" => left.extend(node.child_by_field_name("value")),
            "object_assignment_pattern" | "assignment_pattern" => {
                left.extend(node.child_by_field_name("left"));
            }
            "object_pattern" | "array_pattern" | "rest_pattern" => left.extend(named(node)),
            _ => {}
        }
    }
}

/// The members of a class, an interface or an enum.
fn members(node: Node, owner: Owner, out: &mut Collector) {
    const RELATIVES: [&str; 4] = [
        "class_heritage",
        "extends_type_clause",
        "extends_clause",
        "implements_clause",
    ];
    let body = node.child_by_field_name("body");
    let is_enum = out.get(owner).kind == SymbolKind::Enum;
    let relatives = !is_enum && has(node, &RELATIVES);
    let flags = Flags::from_iter(relatives.then_some(Flag::Heritage));
    for part in named(node) {
        if Some(part) == body {
            each_member(part, owner, &flags, out);
        } else {
            inside(part, Some(owner), out);
        }
    }
}

/// The members of what lies inside of a function lie there, too.
fn local(owner: Owner, out: &Collector) -> Option<Flag> {
    out.get(owner)
        .flags
        .contains(&Flag::Local)
        .then_some(Flag::Local)
}

fn each_member(body: Node, owner: Owner, flags: &Flags, out: &mut Collector) {
    let mut flags = flags.clone();
    flags.extend(local(owner, out));
    out.enter(body, |out| {
        // Decorators of a method stand in front of it, those of a field are a part of it.
        let mut decorators: Option<usize> = None;
        for item in named(body) {
            match item.kind() {
                "comment" => {}
                "decorator" => {
                    decorators.get_or_insert(item.start_byte());
                    inside(item, Some(owner), out);
                }
                _ => {
                    let from = decorators.take();
                    let whole = from.unwrap_or(item.start_byte())..item.end_byte();
                    let flags = with(&flags, from.map(|_| Flag::Decorated));
                    member(item, owner, whole, flags, out);
                }
            }
        }
    });
}

fn member(node: Node, owner: Owner, whole: Range<usize>, mut flags: Flags, out: &mut Collector) {
    let mut accessor = None;
    for child in children(node) {
        flags.extend(match child.kind() {
            "static" => Some(Flag::Static),
            "readonly" => Some(Flag::Readonly),
            "abstract" => Some(Flag::Abstract),
            "override_modifier" => Some(Flag::Override),
            "decorator" => Some(Flag::Decorated),
            "private_property_identifier" => Some(Flag::Private),
            "accessibility_modifier" => (out.text(child) == "private").then_some(Flag::Private),
            _ => None,
        });
        accessor = accessor.or(match child.kind() {
            "get" => Some(SymbolKind::Getter),
            "set" => Some(SymbolKind::Setter),
            _ => None,
        });
    }
    let name = node.child_by_field_name("name");
    let owned = Some(owner);
    match (node.kind(), name) {
        (
            "property_identifier"
            | "string"
            | "number"
            | "computed_property_name"
            | "private_property_identifier",
            _,
        ) => {
            add(node, SymbolKind::EnumMember, owned, whole, flags, out);
        }
        ("enum_assignment", Some(name)) => {
            add(name, SymbolKind::EnumMember, owned, whole, flags, out);
        }
        ("method_definition" | "method_signature" | "abstract_method_signature", Some(name)) => {
            flags.extend((node.kind() != "method_definition").then_some(Flag::Signature));
            let constructor =
                out.text(name) == "constructor" && out.get(owner).kind == SymbolKind::Class;
            let kind = match accessor {
                Some(kind) => kind,
                None if constructor => SymbolKind::Constructor,
                None => SymbolKind::Method,
            };
            let method = add(name, kind, owned, whole, flags, out);
            if constructor {
                parameters(node, owner, out);
            }
            inside(node, Some(method), out);
        }
        ("public_field_definition" | "property_signature", Some(name)) => {
            let field = add(name, SymbolKind::Field, owned, whole, flags, out);
            inside(node, Some(field), out);
        }
        _ => inside(node, owned, out),
    }
}

/// `constructor(private readonly size: number)` declares a field.
fn parameters(constructor: Node, class: Owner, out: &mut Collector) {
    let Some(list) = constructor.child_by_field_name("parameters") else {
        return;
    };
    for parameter in named(list) {
        let modifiers = ["accessibility_modifier", "readonly", "override_modifier"];
        let Some(name) = parameter.child_by_field_name("pattern") else {
            continue;
        };
        if name.kind() != "identifier" || !has(parameter, &modifiers) {
            continue;
        }
        let private = children(parameter)
            .into_iter()
            .any(|child| out.text(child) == "private");
        let mut flags = with(&Flags::new(), [Flag::Parameter]);
        flags.extend(private.then_some(Flag::Private));
        flags.extend(has(parameter, &["readonly"]).then_some(Flag::Readonly));
        flags.extend(has(parameter, &["override_modifier"]).then_some(Flag::Override));
        flags.extend(local(class, out));
        let whole = parameter.byte_range();
        out.add(name, SymbolKind::Field, Some(class), whole, flags);
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::check;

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
}
