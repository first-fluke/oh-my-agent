//! The tree is compared as text: each node as `(kind children)`, with names and signs written out.

use super::*;
use crate::syntax::ast::Flags;

/// The tree of a node, short enough to read in a test.
fn show(node: N) -> String {
    let mut children = Vec::new();
    node.each_child(|child| children.push(show(child)));
    let own = match node.kind {
        Kind::Name(word) => return word.to_owned(),
        Kind::Literal(literal) => return format!("{literal:?}").to_lowercase(),
        Kind::This => return "this".to_owned(),
        Kind::Super => return "super".to_owned(),
        Kind::CascadeTarget => return "..".to_owned(),
        Kind::Text([]) => return "''".to_owned(),
        Kind::Binary { sign, .. } | Kind::Assignment { sign, .. } | Kind::Unary { sign, .. } => {
            sign.text().to_owned()
        }
        Kind::Postfix { sign, .. } => format!("post{}", sign.text()),
        Kind::LogicalPattern { sign, .. } => sign.text().to_owned(),
        Kind::Error => return "ERROR".to_owned(),
        _ => name_of(node),
    };
    children.insert(0, own);
    format!("({})", children.join(" "))
}

fn name_of(node: N) -> String {
    let name = match node.kind {
        Kind::Unit => "unit",
        Kind::Directive(_) => "directive",
        Kind::Combinator { hides: true, .. } => "hide",
        Kind::Combinator { .. } => "show",
        Kind::Class(_) => "class",
        Kind::Alias(_) => "typedef",
        Kind::Function(f) if f.flags.has(Flags::GETTER) => "get",
        Kind::Function(f) if f.flags.has(Flags::SETTER) => "set",
        Kind::Function(f) if f.flags.has(Flags::OPERATOR) => return format!("operator{}", f.word),
        Kind::Function(_) => "fn",
        Kind::Constructor(c) if c.flags.has(Flags::FACTORY) => "factory",
        Kind::Constructor(_) => "ctor",
        Kind::Primary(_) => "primary",
        Kind::Fields(_) => "fields",
        Kind::Locals(_) => "locals",
        Kind::Variable { .. } => "var",
        Kind::Parameter(p) if p.flags.has(Flags::NAMED) => "named",
        Kind::Parameter(p) if p.flags.has(Flags::OPTIONAL) => "optional",
        Kind::Parameter(_) => "param",
        Kind::TypeParameter { .. } => "typeparam",
        Kind::EnumConstant(_) => "constant",
        Kind::FieldInitializer { .. } => "init",
        Kind::ConstructorCall { of_super: true, .. } => "super",
        Kind::ConstructorCall { .. } => "this",
        Kind::Annotation { .. } => "@",
        Kind::NamedType { .. } => "type",
        Kind::FunctionType { .. } => "fntype",
        Kind::RecordType { .. } => "recordtype",
        Kind::RecordTypeField { named: true, .. } => "namedfield",
        Kind::RecordTypeField { .. } => "field",
        Kind::Block(_) => "block",
        Kind::PatternDeclaration { .. } => "patterns",
        Kind::PatternAssignment { .. } => "assign",
        Kind::Expression(_) => "do",
        Kind::If(_) | Kind::IfElement(_) => "if",
        Kind::For(f) | Kind::ForElement(f) if f.stream => "awaitfor",
        Kind::For(_) | Kind::ForElement(_) => "for",
        Kind::While { .. } => "while",
        Kind::Do { .. } => "dowhile",
        Kind::Switch { .. } | Kind::SwitchExpression { .. } => "switch",
        Kind::Case(c) if c.pattern.is_none() => "default",
        Kind::Case(_) => "case",
        Kind::Try { .. } => "try",
        Kind::Catch { .. } => "catch",
        Kind::Return(_) => "return",
        Kind::Jump { .. } => "jump",
        Kind::Assert(_) => "assert",
        Kind::Yield { all: true, .. } => "yield*",
        Kind::Yield { .. } => "yield",
        Kind::Labeled { .. } => "label",
        Kind::Empty => "empty",
        Kind::Member {
            null_aware: true, ..
        } => "?.",
        Kind::Member { .. } => ".",
        Kind::Call { .. } => "call",
        Kind::New { .. } => "new",
        Kind::Index {
            null_aware: true, ..
        } => "?[]",
        Kind::Index { .. } => "[]",
        Kind::Cascade { .. } => "cascade",
        Kind::Argument { .. } => "arg",
        Kind::Closure(_) => "closure",
        Kind::Conditional { .. } => "?:",
        Kind::Is { not: true, .. } => "is!",
        Kind::Is { .. } => "is",
        Kind::As { .. } => "as",
        Kind::Await(_) => "await",
        Kind::Throw(_) => "throw",
        Kind::Symbol(_) => "#",
        Kind::Text(_) => "text",
        Kind::ListLiteral { .. } => "list",
        Kind::SetOrMap { .. } => "braces",
        Kind::Entry { .. } => "entry",
        Kind::Spread(_) => "...",
        Kind::NullElement(_) => "?",
        Kind::Record(_) => "record",
        Kind::Shorthand { .. } => "shorthand",
        Kind::Instantiation { .. } => "instance",
        Kind::VariablePattern { assigns: true, .. } => "sets",
        Kind::VariablePattern { .. } => "binds",
        Kind::ConstantPattern(_) => "constant",
        Kind::ObjectPattern { .. } => "object",
        Kind::RecordPattern(_) => "record",
        Kind::FieldPattern {
            from_pattern: true, ..
        } => ":field",
        Kind::FieldPattern { .. } => "field",
        Kind::ListPattern { .. } => "list",
        Kind::MapPattern { .. } => "map",
        Kind::RestPattern(_) => "rest",
        Kind::CastPattern { .. } => "cast",
        Kind::NullPattern(_) => "nullable",
        Kind::RelationalPattern(_) => "compare",
        _ => "?",
    };
    name.to_owned()
}

/// All declarations of a text that is understood.
fn tree(text: &str) -> String {
    let arena = Arena::default();
    let text = arena.text(text);
    let parsed = file(&arena, 0, text, Need::All);
    assert_eq!(parsed.mistakes, [], "{text}");
    assert_eq!(parsed.lost, [], "{text}");
    let all: Vec<String> = parsed.declarations.iter().map(|n| show(n)).collect();
    all.join(" ")
}

/// The one statement of a function.
fn statement(text: &str) -> String {
    let all = tree(&format!("f() {{ {text} }}"));
    let inner = all.strip_prefix("(fn f (block ").expect("a function");
    inner.strip_suffix("))").expect("its end").to_owned()
}

/// An expression as a statement of its own.
fn expression(text: &str) -> String {
    let all = statement(&format!("x = {text};"));
    let inner = all.strip_prefix("(do (= x ").expect("an assignment");
    inner.strip_suffix("))").expect("its end").to_owned()
}

fn all(cases: &[(&str, &str)], read: fn(&str) -> String) {
    for (text, expected) in cases {
        assert_eq!(read(text), *expected, "{text}");
    }
}

#[test]
fn directives() {
    let text = "@A('x') library a.b;
        import 'a.dart' if (dart.library.io) 'b.dart' deferred as p show X, Y hide Z;";
    assert_eq!(
        tree(text),
        "(directive (@ A '') a b) (directive dart library io p (show X Y) (hide Z))"
    );
    let arena = Arena::default();
    let text = "import 'package:a/' \"b.dart\" if (x.y == 'z') r'c.dart';
        part of '''d.dart'''; part of e.f; export 'g';";
    let header = header(&arena, 0, text);
    let uris: Vec<_> = header
        .directives
        .iter()
        .map(|node| match node.kind {
            Kind::Directive(d) => (d.uri, d.others),
            _ => unreachable!("a header has only directives"),
        })
        .collect();
    let none: &[(&str, &str)] = &[];
    assert_eq!(uris[0], ("package:a/b.dart", &[("x.y == z", "c.dart")][..]));
    assert_eq!(uris[1..], [("d.dart", none), ("", none), ("g", none)]);
}

#[test]
fn a_header_ends_at_the_first_declaration() {
    let read = |text: &str| {
        let arena = Arena::default();
        let text = arena.text(text);
        let header = header(&arena, 0, text);
        let rest = text[header.end as usize..].to_owned();
        (header.directives.len(), rest, header.broken)
    };
    let end = |rest: &str| rest.to_owned();
    assert_eq!(
        read("import 'a';\n/// b\n@c class D {}"),
        (1, end("@c class D {}"), false)
    );
    assert_eq!(read(""), (0, end(""), false));
    // Without an address it is none. The word can also be the name of a function, or a prefix.
    for text in ["import b;", "export b.dart;", "part;", "part of;", "import"] {
        assert_eq!(read(text), (0, end(""), true), "{text}");
    }
    for text in ["import() {}", "export<T>() {}", "part.A b() => 0;"] {
        assert_eq!(read(text), (0, end(text), false), "{text}");
    }
    // What is not understood does not end it, and is told.
    assert_eq!(
        read("import 'a'; import 'b' as; import 'c'; f() {}"),
        (2, end("f() {}"), true)
    );
    assert_eq!(
        read("import 'a';\n<<<<<<< HEAD\nimport 'b';\n=======\nimport 'c'; f() {}"),
        (1, end("f() {}"), true)
    );
    // One behind a declaration is a mistake of the text, and counts. In a text it is none.
    let late = "class A {}\n// 'b.dart'\nimport 'c.dart'; part\n'd.dart';\nf() {}";
    assert_eq!(read(late), (2, end(late), false));
    let text = "const code = \"\"\"\nimport 'a.dart';\n\"\"\"; // import 'b.dart'";
    assert_eq!(read(text), (0, end(text), false));
    let open = "class A {\nimport 'b.dart';";
    assert_eq!(read(open), (0, end(open), true));
}

#[test]
fn addresses_without_a_tree() {
    let text = "import 'a.dart'\npart \"b.g.dart;\nfinal c = 'c.dart'; // d.dart\nexport\n  'package:e/e.dart'; part\nf.dart;";
    let found = addresses(text).map(|one| (&text[one.at as usize..][..4], one.uri, one.is_part));
    let expected = [
        ("impo", "a.dart", false),
        ("part", "b.g.dart", true),
        ("expo", "package:e/e.dart", false),
    ];
    assert_eq!(found.collect::<Vec<_>>(), expected);
}

#[test]
fn classes() {
    all(
        &[
            (
                "abstract base class A<T extends B> extends C<T> with D, E implements p.F {}",
                "(class A (typeparam T (type B)) (type C (type T)) (type D) (type E) (type p F))",
            ),
            ("sealed class A; final class B {}", "(class A) (class B)"),
            ("mixin class A = B with C;", "(class A (type B) (type C))"),
            (
                "base mixin M<T> on A, B {}",
                "(class M (typeparam T) (type A) (type B))",
            ),
            (
                "extension on A {} extension on on B {}",
                "(class (type A)) (class on (type B))",
            ),
            (
                "extension<T> on List<T> {}",
                "(class (typeparam T) (type List (type T)))",
            ),
            ("extension type on A {}", "(class type (type A))"),
            (
                "extension type const Id._(int i) implements int {}",
                "(class Id (primary _ (param (type int) i)) (type int))",
            ),
            (
                "enum E with M implements I { a, @x b(1), c<int>.of(2); final int n; }",
                "(class E (type M) (type I) (constant a) (constant (@ x) b int) \
                 (constant c (type int) of int) (fields (type int) (var n)))",
            ),
            ("enum E { a, b, }", "(class E (constant a) (constant b))"),
            (
                "class const A.of(var int a, {required final b, int c = 1}) extends B { this : d = c; }",
                "(class A (primary of (param (type int) a) (named b) (named (type int) c int)) \
                 (type B) (ctor (init d c)))",
            ),
            (
                "typedef A<T> = B<T> Function(int, {T? t}); typedef void F(int a); typedef G();",
                "(typedef A (typeparam T) (fntype (type B (type T)) (param (type int)) \
                 (named (type T) t))) (typedef F (fntype (type void) (param (type int) a))) \
                 (typedef G (fntype))",
            ),
        ],
        tree,
    );
}

/// Members of a class that is called `A`.
fn member(text: &str) -> String {
    let all = tree(&format!("class A {{ {text} }}"));
    all["(class A ".len()..all.len() - 1].to_owned()
}

#[test]
fn fields_and_methods() {
    all(
        &[
            (
                "static late final int? a, b = 1;",
                "(fields (type int) (var a) (var b int))",
            ),
            (
                "final a = 1; covariant var b;",
                "(fields (var a int)) (fields (var b))",
            ),
            (
                "int get a => 1; set a(int b) {}",
                "(get (type int) a int) (set a (param (type int) b) (block))",
            ),
            (
                "A operator +(A b) => b;",
                "(operator+ (type A) (param (type A) b) b)",
            ),
            (
                "operator []=(a, b) {} operator >>>(a) => a;",
                "(operator[]= (param a) (param b) (block)) (operator>>> (param a) a)",
            ),
            (
                "operator <(a) => a; operator ==(a) => a;",
                "(operator< (param a) a) (operator== (param a) a)",
            ),
            (
                "(int, {A b}) f() async* {}",
                "(fn (recordtype (field (type int)) (namedfield (type A) b)) f (block))",
            ),
            (
                "static (int,) f<T extends A>() sync* {}",
                "(fn (recordtype (field (type int))) f (typeparam T (type A)) (block))",
            ),
            (
                "Function f; Function(int) g; void Function()? h;",
                "(fields (type Function) (var f)) (fields (fntype (param (type int))) (var g)) \
                 (fields (fntype (type void)) (var h))",
            ),
            (
                "external void f(); int g() native 'x';",
                "(fn (type void) f) (fn (type int) g)",
            ),
        ],
        member,
    );
}

#[test]
fn members_can_have_the_words_of_the_grammar_as_names() {
    all(
        &[
            (
                "get() {} set() {} int get = 1;",
                "(fn get (block)) (fn set (block)) (fields (type int) (var get int))",
            ),
            (
                "late() {} static int late = 1;",
                "(fn late (block)) (fields (type int) (var late int))",
            ),
            (
                "operator() {} int operator = 1;",
                "(fn operator (block)) (fields (type int) (var operator int))",
            ),
            (
                "operator<T>() {} int factory() => 1;",
                "(fn operator (typeparam T) (block)) (fn (type int) factory int)",
            ),
        ],
        member,
    );
}

#[test]
fn constructors() {
    all(
        &[
            (
                "A(); A.b(); const A.new(); new(); new c();",
                "(ctor A) (ctor A b) (ctor A new) (ctor new) (ctor new c)",
            ),
            (
                "A(this.a, super.b, [this.c = 1]) : d = 1, this.e = 2, assert(true), super.f(3);",
                "(ctor A (param a) (param b) (optional c int) (init d int) (init e int) \
                 (assert bool) (super f int))",
            ),
            (
                "A.b(a) : this.c(a); A.d() : e = (a) { }",
                "(ctor A b (param a) (this c a)) (ctor A d (init e a) (block))",
            ),
            (
                "factory A.b() = p.C<int>.d; factory b() => A(); factory() {}",
                "(factory A b (type p C (type int) d)) (factory b (call A)) (factory (block))",
            ),
        ],
        member,
    );
}

#[test]
fn parameters() {
    all(
        &[
            (
                "a, int b, final c, covariant A d",
                "(param a) (param (type int) b) (param c) (param (type A) d)",
            ),
            (
                "[int? a = 1, b]",
                "(optional (type int) a int) (optional b)",
            ),
            (
                "{required A<B> a, @x b}",
                "(named (type A (type B)) a) (named (@ x) b)",
            ),
            (
                "void a(int b), int c<T>(T d)?",
                "(param (fntype (type void) (param (type int) b)) a) \
                 (param (fntype (type int) (typeparam T) (param (type T) d)) c)",
            ),
            (
                "Function a, Function() b, required",
                "(param (type Function) a) (param (fntype) b) (param required)",
            ),
            (
                "(int, A) a, {required (int,) b}",
                "(param (recordtype (field (type int)) (field (type A))) a) \
                 (named (recordtype (field (type int))) b)",
            ),
        ],
        |text| {
            let all = tree(&format!("f({text}) {{}}"));
            all["(fn f ".len()..all.len() - " (block))".len()].to_owned()
        },
    );
}

#[test]
fn declarations_in_a_body() {
    all(
        &[
            (
                "late final int a = 1, b;",
                "(locals (type int) (var a int) (var b))",
            ),
            (
                "A<B>? a; const b = 1; @x var c;",
                "(locals (type A (type B)) (var a)) (locals (var b int)) (locals (@ x) (var c))",
            ),
            (
                "late = 1; yield = late;",
                "(do (= late int)) (do (= yield late))",
            ),
            (
                "int g<T>(a) => 1; h() async {}",
                "(fn (type int) g (typeparam T) (param a) int) (fn h (block))",
            ),
            (
                "var (a, b: c) = d; final A(:b) = c;",
                "(patterns (record (field (binds a)) (field b (binds c))) d) \
                 (patterns (object (type A) (:field (binds b))) c)",
            ),
            (
                "(a, c) = d; [a] = b; A(b: d) = c;",
                "(do (assign (record (field (sets a)) (field (sets c))) d)) \
                 (do (assign (list (sets a)) b)) \
                 (do (assign (object (type A) (field b (sets d))) c))",
            ),
            (
                "(a, b)? c; a ? b = c : d = e;",
                "(locals (recordtype (field (type a)) (field (type b))) (var c)) \
                 (do (?: a (= b c) (= d e)))",
            ),
        ],
        statement,
    );
}

#[test]
fn statements() {
    all(
        &[
            (
                "if (a case B(:final c) when c > 1) {} else d;",
                "(if a (object (type B) (:field (binds c))) (> c int) (block) (do d))",
            ),
            (
                "for (var a = 0, b; a < 1; a++, b) c;",
                "(for (locals (var a int) (var b)) (< a int) (post++ a) b (do c))",
            ),
            (
                "for (final A a in b) {} for (a in b) {}",
                "(for (locals (type A) (var a)) b (block)) (for a b (block))",
            ),
            (
                "for (final (a, b) in c) {} for (;;) {}",
                "(for (patterns (record (field (binds a)) (field (binds b)))) c (block)) \
                 (for (block))",
            ),
            (
                "while (a) b; do { } while (c);",
                "(while a (do b)) (dowhile (block) c)",
            ),
            (
                "switch (a) { x: case 1: case B b: return; default: break x; }",
                "(switch a (case x (constant int)) (case (binds (type B) b) (return)) \
                 (default (jump x)))",
            ),
            (
                "switch (a) { 1 => b, _ => c }.d;",
                "(do (. (switch a (case (constant int) b) (case (binds _) c)) d))",
            ),
            (
                "try {} on A catch (a, b) {} catch (c) {} finally {}",
                "(try (block) (catch (type A) (param a) (param b) (block)) \
                 (catch (param c) (block)) (block))",
            ),
            (
                "a: while (b) { continue a; }",
                "(label a (while b (block (jump a))))",
            ),
            ("assert(a, ''); rethrow;;", "(assert a '') (jump) (empty)"),
        ],
        statement,
    );
}

#[test]
fn patterns() {
    all(
        &[
            (
                "1 || -2 && 'a'",
                "(|| (constant int) (&& (constant (- int)) (constant '')))",
            ),
            ("a.b || (c)", "(|| (constant (. a b)) (constant c))"),
            ("> 1 && != null", "(&& (compare int) (compare null))"),
            (">= 1", "(compare int)"),
            ("int? a", "(binds (type int) a)"),
            (
                "var a? && final B b",
                "(&& (nullable (binds a)) (binds (type B) b))",
            ),
            ("a! as B", "(cast (nullable (constant a)) (type B))"),
            (
                "(a: 1, :var b, 2)",
                "(record (field a (constant int)) (:field (binds b)) (field (constant int)))",
            ),
            ("(1,)", "(record (field (constant int)))"),
            (
                "[1, ...var a, _]",
                "(list (constant int) (rest (binds a)) (binds _))",
            ),
            ("<int>[...]", "(list (type int) (rest))"),
            ("{'a': 1, ...}", "(map (entry '' (constant int)) (rest))"),
            ("const (1, A())", "(constant (record int (call A)))"),
            ("const A()", "(constant (new (type A)))"),
            (
                "p.A<B>(c: _)",
                "(object (type p A (type B)) (field c (binds _)))",
            ),
            (
                ".a || .b()",
                "(|| (constant (shorthand a)) (constant (call (shorthand b))))",
            ),
            ("A a when b is C?", "(binds (type A) a) (is b (type C))"),
            ("a as B? when c", "(cast (constant a) (type B)) c"),
        ],
        |text| {
            let all = statement(&format!("if (x case {text}) {{}}"));
            all["(if x ".len()..all.len() - " (block))".len()].to_owned()
        },
    );
}

#[test]
fn operators() {
    all(
        &[
            ("a + b * c - d", "(- (+ a (* b c)) d)"),
            ("a ?? b || c && d == e", "(?? a (|| b (&& c (== d e))))"),
            ("a >> b >= c >>> 1", "(>= (>> a b) (>>> c int))"),
            ("a | b ^ c & ~d", "(| a (^ b (& c (~ d))))"),
            ("-a.b++ ~/ !c!", "(~/ (- (post++ (. a b))) (! (post! c)))"),
            ("a = b ??= c", "(= a (??= b c))"),
            ("a >>= b", "(>>= a b)"),
            (
                "a is! B && c as D? == e",
                "(&& (is! a (type B)) (== (as c (type D)) e))",
            ),
            ("a ? b : c ? d : e", "(?: a b (?: c d e))"),
            ("throw a", "(throw a)"),
            ("a ?? throw b", "(?? a (throw b))"),
        ],
        expression,
    );
}

/// `?`, `<` and `(` mean different things, and only what follows tells which.
#[test]
fn signs_with_several_meanings() {
    all(
        &[
            ("a is B ? c : d", "(?: (is a (type B)) c d)"),
            ("a is B? ? c : d", "(?: (is a (type B)) c d)"),
            ("a is B ? {1} : d", "(?: (is a (type B)) (braces int) d)"),
            ("a as B? ?? c", "(?? (as a (type B)) c)"),
            (
                "[a is B?, a as B?]",
                "(list (is a (type B)) (as a (type B)))",
            ),
            (
                "a is B ? b is C ? 1 : 2 : 3",
                "(?: (is a (type B)) (?: (is b (type C)) int int) int)",
            ),
            ("a?[b]", "(?[] a b)"),
            ("a ? [b] : c", "(?: a (list b) c)"),
            ("a ?[b].c : d", "(?: a (. (list b) c) d)"),
            ("a ? .5 : 1", "(?: a double int)"),
            ("a < b", "(< a b)"),
            ("f(a < b, c > d)", "(call f (< a b) (> c d))"),
            ("f(a<b, c>(d))", "(call f (call a (type b) (type c) d))"),
            ("a<b>.c()", "(call (. (instance a (type b)) c))"),
            (
                "[a<b>, a<b> == c]",
                "(list (instance a (type b)) (== (instance a (type b)) c))",
            ),
            ("a<b<c<d>>>()", "(call a (type b (type c (type d))))"),
            ("(a) => b", "(closure (param a) b)"),
            (
                "<T>(a, {b}) async {}",
                "(closure (typeparam T) (param a) (named b) (block))",
            ),
            ("(a)", "a"),
            ("(a,)", "(record a)"),
            ("(a: 1, b)", "(record (arg a int) b)"),
            ("()", "(record)"),
        ],
        expression,
    );
}

#[test]
fn members_calls_and_cascades() {
    all(
        &[
            (
                "a..b()..c = 1..[d] = e",
                "(cascade a (call (. .. b)) (= (. .. c) int) (= ([] .. d) e))",
            ),
            ("a?..b.c", "(cascade a (. (. .. b) c))"),
            ("a?.b?.c()!.d", "(. (post! (call (?. (?. a b) c))) d)"),
            (
                "f(a: 1, b, c: (d) {})",
                "(call f (arg a int) b (arg c (closure (param d) (block))))",
            ),
            ("new A<B>.c(1)", "(new (type A (type B) c) int)"),
            ("const p.A.b()", "(new (type p A b))"),
            ("const .a(1)", "(call (shorthand a) int)"),
            (
                "[.a, .new()]",
                "(list (shorthand a) (call (shorthand new)))",
            ),
            ("A.new", "(. A new)"),
            ("super.a + this", "(+ (. super a) this)"),
            (
                "() => (a, b) = c",
                "(closure (assign (record (field (sets a)) (field (sets b))) c))",
            ),
        ],
        expression,
    );
}

#[test]
fn values() {
    all(
        &[
            ("const <int>[1]", "(list (type int) int)"),
            (
                "<int, B>{1: b, ?c: ?d}",
                "(braces (type int) (type B) (entry int b) (entry (? c) (? d)))",
            ),
            (
                "[...a, ...?b, if (c) d else ...e]",
                "(list (... a) (... b) (if c d (... e)))",
            ),
            (
                "{if (a case final b) b: 1, for (var c in d) c}",
                "(braces (if a (binds b) (entry b int)) (for (locals (var c)) d c))",
            ),
            (
                "[await for (final a in b) a]",
                "(list (awaitfor (locals (var a)) b a))",
            ),
            (
                "switch (a) { > 1 when b => c, _ => () => d }",
                "(switch a (case (compare int) b c) (case (binds _) (closure d)))",
            ),
            (
                "switch (a) { _ when (b) => c }",
                "(switch a (case (binds _) b c))",
            ),
            ("'a' \"b$c${d + '$e'}\" r'$f'", "(text c (+ d (text e)))"),
            ("'$this ${this}'", "(text this this)"),
            ("#a.b", "(# a b)"),
            ("[#+, #[]=, #void]", "(list (#) (#) (# void))"),
            (
                "[0xE, 1e3, 1.5, true, null]",
                "(list int double double bool null)",
            ),
        ],
        expression,
    );
}

#[test]
fn await_and_yield_can_be_names() {
    all(
        &[
            (
                "f() async => await a.b + await .c(); g() => await + 1;",
                "(fn f (+ (await (. a b)) (await (call (shorthand c))))) (fn g (+ await int))",
            ),
            (
                "f() async* { yield (a); yield* b; await for (a in b) {} }",
                "(fn f (block (yield a) (yield* b) (awaitfor a b (block))))",
            ),
            ("g() { yield(a); }", "(fn g (block (do (call yield a))))"),
        ],
        tree,
    );
}

#[test]
fn annotations() {
    assert_eq!(
        tree("@a @b.c(1) @p.D.e() @F<int>.g(2) (int,) h = i;"),
        "(fields (@ a) (@ (. b c) int) (@ (. (. p D) e)) \
         (@ (. (instance F (type int)) g) int) (recordtype (field (type int))) (var h i))"
    );
}

// ---- what is not understood

fn read<'a>(arena: &'a Arena, text: &str, names: &[&str]) -> Parsed<'a> {
    let text = arena.text(text);
    let mut places: Vec<u32> = names
        .iter()
        .flat_map(|name| text.match_indices(name).map(|(at, _)| at as u32))
        .collect();
    places.sort_unstable();
    let need = Need::Names {
        names,
        places: &places,
    };
    file(arena, 0, text, need)
}

fn members_in<'a>(arena: &'a Arena, text: &str, node: N<'a>) -> &'a Members<'a> {
    let Kind::Class(class) = node.kind else {
        panic!("no class");
    };
    members_of(arena, arena.text(text), node, class)
}

/// The members of a class with a name.
fn named<'a>(arena: &'a Arena, text: &str, node: N<'a>, name: &str) -> Vec<String> {
    let (Kind::Class(class), text) = (node.kind, arena.text(text)) else {
        panic!("no class");
    };
    let members = members_of(arena, text, node, class);
    let trees = members.named(arena, name, |member| {
        member_of(arena, text, node, class, member)
    });
    for tree in trees {
        let around = tree.parent().expect("what is around it");
        let around = match around.kind {
            Kind::Fields(_) => around.parent().expect("its class"),
            _ => around,
        };
        assert!(std::ptr::eq(around, node));
    }
    trees.iter().map(|tree| show(tree)).collect()
}

fn starts(nodes: Ns) -> Vec<u32> {
    nodes.iter().map(|node| node.start).collect()
}

fn lost(parsed: &Parsed) -> Vec<u32> {
    parsed.lost.iter().map(|&(place, _)| place).collect()
}

#[test]
fn a_mistake_hides_one_member() {
    let arena = Arena::default();
    let text = "class A { int x = 1; f() { x + ; x; } g() => x; } h() => x;";
    let parsed = read(&arena, text, &["x"]);
    assert_eq!(starts(parsed.hits), [14, 45, 57]);
    assert_eq!(lost(&parsed), [27, 33]);
    let expected = Mistake {
        start: 21,
        end: 37,
        at: 31,
        expected: "an expression",
    };
    assert_eq!(parsed.mistakes, [expected]);
    let class = parsed.declarations[0];
    assert_eq!(members_in(&arena, text, class).broken, [(21, 37)]);
    assert_eq!(named(&arena, text, class, "x"), ["(var x)"]);
    assert!(named(&arena, text, class, "f").is_empty());
}

#[test]
fn braces_that_do_not_match_hide_what_is_around_them() {
    let arena = Arena::default();
    // One too few: whatever follows may belong into the class.
    let text = "x() {} class A { f() { x; g() { x; } } h() => x;";
    let parsed = read(&arena, text, &["x"]);
    assert_eq!(starts(parsed.hits), [0]);
    assert_eq!(lost(&parsed), [23, 32, 46]);
    // One too many: what stands in front of it may have ended too early.
    let parsed = read(&arena, "class A { f() { x; } } } g() => x;", &["x"]);
    assert_eq!(starts(parsed.hits), [32]);
    assert_eq!(lost(&parsed), [16]);
}

#[test]
fn a_string_without_an_end_hides_its_words() {
    let arena = Arena::default();
    let parsed = read(&arena, "f() { g('x); }\nh() => x;", &["x"]);
    assert_eq!(lost(&parsed)[0], 9);
    // In a string that ends they are no names.
    let parsed = read(&arena, "f() => 'x' + /* x */ '$x'; // x", &["x"]);
    assert_eq!((starts(parsed.hits), lost(&parsed)), (vec![23], vec![]));
}

#[test]
fn a_word_of_the_grammar_is_no_name() {
    let arena = Arena::default();
    let text = "import 'a' show show; class A { get get => 1; static set set(x) {} }";
    let parsed = read(&arena, text, &["show", "get", "set", "static"]);
    assert_eq!(starts(parsed.hits), [16, 36, 57]);
    assert!(lost(&parsed).is_empty());
}

#[test]
fn only_bodies_with_an_asked_name_are_read() {
    let arena = Arena::default();
    let text = "class A { f() { x; } g() { y; } int h = y; } class B { y() {} } i() => y;";
    let parsed = read(&arena, text, &["x"]);
    assert_eq!(parsed.mistakes, []);
    let [a, b, i] = parsed.declarations else {
        panic!("three declarations");
    };
    assert_eq!(show(a), "(class A (fn f (block (do x))))");
    assert_eq!((show(b), show(i)), ("(class B)".into(), "(fn i)".into()));
    // Somebody needs them later.
    assert_eq!(named(&arena, text, b, "y"), ["(fn y)"]);
    assert_eq!(show(b), "(class B (fn y))");
    assert_eq!(named(&arena, text, a, "h"), ["(var h)"]);
    let whole = "(class A (fn f (block (do x))) (fields (type int) (var h)))";
    assert_eq!(show(a), whole);
}

/// The tree of a member is the same, whether it was read with its class, because of a name in it, or for somebody who
/// needs this one only.
#[test]
fn members_that_somebody_needs() {
    let arena = Arena::default();
    let text = "class A extends B { @c A(this.a); A.b() : a = 1; final int a, d; int get e => a; \
        set e(int f) { a; } g<T>(T a) => a; @c static h() async {} operator +(int i) => a; \
        external int j(); late final k = a; this : a = 1; }
        enum E { l(1), @c m.n(2), o; const E(this.a); final int a; p() => l; } \
        mixin M { a() {} } extension type X(int a) { X.b(this.a); a() {} }";
    let all = file(&arena, 0, arena.text(text), Need::All);
    let shape = file(&arena, 0, arena.text(text), Need::Shape);
    let some = read(&arena, text, &["a", "j"]);
    assert_eq!((all.mistakes, some.mistakes), (&[][..], &[][..]));
    let names = "A B E M X a b c d e f g h i j k l m n o p";
    let mut found = 0;
    for (number, node) in all.declarations.iter().enumerate() {
        for name in names.split(' ') {
            let whole = named(&arena, text, node, name);
            // Without what stands in the bodies.
            let without = named(&arena, text, shape.declarations[number], name);
            assert_eq!(whole.len(), without.len(), "{name}");
            let begins =
                |whole: &str, without: &str| whole.starts_with(without.trim_end_matches(')'));
            assert!(
                whole.iter().zip(&without).all(|(a, b)| begins(a, b)),
                "{whole:?} {without:?}"
            );
            let some = named(&arena, text, some.declarations[number], name);
            assert!(some == whole || some == without, "{some:?} {whole:?}");
            found += whole.len();
        }
    }
    assert_eq!(found, 15);
}

#[test]
fn one_declaration_alone() {
    let arena = Arena::default();
    let text = "class A<T> extends B { broken here } int f(C c) { ( } const d = e; g h";
    let at = |place: &str| {
        let from = text.find(place).expect("the place") as u32;
        match declaration_at(&arena, 0, text, from) {
            Ok(node) => show(node),
            Err(mistake) => mistake.expected.to_owned(),
        }
    };
    assert_eq!(at("class"), "(class A (typeparam T) (type B))");
    assert_eq!(at("int f"), "(fn (type int) f (param (type C) c))");
    assert_eq!(at("const d"), "(fields (var d e))");
    assert_eq!(at("here }"), "a name");
}

/// Which bodies are stepped over is decided before anybody reads them. If that is ever wrong, the count finds it.
#[test]
fn a_place_in_a_body_that_was_stepped_over_is_lost() {
    let arena = Arena::default();
    let text = "f() { x; } g() { /* x */ }";
    let need = Need::Names {
        names: &["x"],
        places: &[6, 20],
    };
    let mut parser = Parser::new(&arena, 0, text, 0, need);
    while !parser.eat(T::LBrace) {
        parser.at += 1;
    }
    parser.lexer.step_over(parser.at - 1, 10);
    while !parser.is(T::End) {
        parser.at += 1;
    }
    let lost: Vec<u32> = parser.account().iter().map(|&(place, _)| place).collect();
    assert_eq!(lost, [6]);
}

/// As deep as it goes, and then a mistake: never a crash. Questions have a stack like this one, and where several threads
/// read the shapes of files, each has at least twice as much as here.
#[test]
fn nesting_has_a_limit() {
    /// What stands in front and behind; what is repeated in between, around the middle.
    const FORMS: [(&str, &str, &str, &str, &str); 22] = [
        ("f([d = ", "]) {}", "(", "x", ")"),
        ("f([d = ", "]) {}", "[", "x", "]"),
        ("f([d = ", "]) {}", "[if (1) for (;;) ", "x", "]"),
        ("f([d = ", "]) {}", "{1: ", "x", "}"),
        ("f([d = ", "]) {}", "g(a: ", "x", ")"),
        ("f([d = ", "]) {}", "a..b[", "x", "]"),
        ("f([d = ", "]) {}", "a = ", "x", ""),
        ("f([d = ", "]) {}", "!", "x", ""),
        ("f([d = ", "]) {}", "() => ", "x", ""),
        ("f([d = ", "]) {}", "'${", "x", "}'"),
        ("f([d = ", "]) {}", "a is b ? c : ", "x", ""),
        ("f([d = ", "]) {}", "switch (1) { _ => ", "x", "}"),
        ("@A(", ") f() {}", "const A(", "x", ")"),
        ("f(", ") {}", "int g(", "int x", ")"),
        ("f(", ") {}", "int g([int h(", "int x", ")])"),
        ("class C<T extends ", "> {}", "A<", "x", ">"),
        ("class C extends A<", "> {}", "A<", "x", ">"),
        ("", " f() {}", "(", "x", ",)"),
        ("", " f() {}", "Function(", "x", ")"),
        ("f() ", "", "{ if (1) ", "x;", "}"),
        ("f() { switch (1) { case ", ": } }", "A(b: ", "x", ")"),
        ("f() { switch (1) { case ", ": } }", "[1, ", "x", "]"),
    ];
    let understands = |form: usize, times: usize, need: Need| {
        let (before, behind, open, middle, close) = FORMS[form];
        let (open, close) = (open.repeat(times), close.repeat(times));
        let text = format!("{before}{open}{middle}{close}{behind}");
        let arena = Arena::default();
        file(&arena, 0, &text, need).mistakes.is_empty()
    };
    for (stack, need, fits) in [(1 << 20, Need::Shape, 20), (crate::STACK, Need::All, 90)] {
        let check = move || {
            for (form, (before, _, open, ..)) in FORMS.iter().enumerate() {
                assert!(understands(form, fits, need), "{before}{open}");
                let is_stepped_over = matches!(need, Need::Shape) && before.starts_with("f() ");
                let deeper = understands(form, 5_000, need);
                assert_eq!(deeper, is_stepped_over, "{before}{open}");
            }
        };
        let thread = std::thread::Builder::new().stack_size(stack).spawn(check);
        thread.expect("a thread").join().expect("no crash");
    }
}
