use oma_code_core::Why;

use crate::testing::Sources;

fn check(files: &[(&str, &str)]) {
    Sources::new(files).check_references();
}

#[test]
fn files_that_git_ignores() {
    check(&[
        (".gitignore", "*.g.dart\n*.config.dart\nbuild/\n"),
        (
            "lib/cart.dart",
            r"part 'cart.g.dart';
class /*Cart*/Cart {
  int /*total*/total = 0;
  /*=Cart*/Cart();
  factory /*=Cart*/Cart./*from*/from(Map m) => _$CartFrom(m);
  static int /*parse*/_parse(Object o) => 1;
}",
        ),
        (
            "lib/cart.g.dart",
            "part of 'cart.dart';\n/*=Cart*/Cart _$CartFrom(Map m) => /*=Cart*/Cart()../*=total*/total = /*=Cart*/Cart./*=parse*/_parse(m);",
        ),
        // The name of the class stands in no file that the project lists and that leads here.
        (
            "lib/order.dart",
            "export 'cart.dart';\npart 'order.g.dart';\nclass Order {}",
        ),
        (
            "lib/order.g.dart",
            "part of 'order.dart';\nimport 'cart.dart';\nfinal all = [/*=Cart*/Cart./*=from*/from({})];",
        ),
        (
            "lib/main.dart",
            "import 'package:shop/main.config.dart';\nvoid main() => start();",
        ),
        ("pubspec.yaml", "name: shop"),
        // One file that Git ignores leads to the next.
        ("lib/main.config.dart", "export 'src/start.config.dart';"),
        (
            "lib/src/start.config.dart",
            "import '../cart.dart';\nvoid start() => print(/*=Cart*/Cart()./*=total*/total);",
        ),
        // Nobody uses it.
        (
            "build/copy.dart",
            "import '../lib/cart.dart';\nfinal c = Cart();",
        ),
    ]);
}

#[test]
fn a_label_in_generated_files() {
    check(&[
        (".gitignore", "*.config.dart\n"),
        (
            "lib/cart.dart",
            "class Cart { final int /*size*/_size; Cart({required this./*=size*/_size}); }",
        ),
        (
            "lib/main.dart",
            "import 'main.config.dart';\nvoid main() => start();",
        ),
        (
            "lib/main.config.dart",
            "import 'cart.dart';\nvoid start() => Cart(/*=size*/size: 1);",
        ),
        // What is not there can have the label as well.
        (
            "lib/other.dart",
            "import 'cart.dart';\n/*?size*/import 'other.config.dart';",
        ),
    ]);
}

#[cfg(unix)]
#[test]
fn a_file_that_nobody_can_read() {
    use std::os::unix::fs::PermissionsExt;

    let text = "part 'a.g.dart';\nclass A {}";
    let sources = [
        (".gitignore", "*.g.dart\n"),
        ("lib/a.dart", text),
        ("lib/a.g.dart", "part of 'a.dart';\nfinal a = A();"),
    ];
    let sources = Sources::new(&sources);
    let closed = std::fs::Permissions::from_mode(0o0);
    std::fs::set_permissions(sources.absolute("app/lib/a.g.dart"), closed).unwrap();
    let (uses, open) = sources.references("lib/a.dart", text.find("A {").unwrap());
    // Whoever is allowed everything, like root in a container, reads it all the same.
    if uses.is_empty() {
        let [open] = open.as_slice() else {
            panic!("{open:?}");
        };
        assert_eq!(
            (open.path.as_str(), open.why),
            ("lib/a.g.dart", Why::Unread)
        );
    }
}

#[test]
fn files_that_are_not_there() {
    check(&[
        // Its own part can have everything.
        (
            "lib/a.dart",
            "/*?A,x,s,f*/part 'a.g.dart';\nclass /*A*/A { int /*x*/x = 1; static int /*s*/_s(int /*y*/y) => /*=y*/y; }\nint /*f*/_f() => 1;",
        ),
        // The part of another library sees what this library sees.
        (
            "lib/b.dart",
            "import 'c.dart' show /*=C*/C;\n/*?C,z*/part 'b.g.dart';",
        ),
        (
            "lib/c.dart",
            "class /*C*/C { int /*z*/z = 1, /*_z*/_z = 1; }\nclass /*D*/D {}",
        ),
        // Nobody generates it.
        (
            "lib/d.dart",
            "import 'e.dart';\nimport 'package:far/f.g.dart';",
        ),
    ]);
}

#[test]
fn a_library_that_is_not_there() {
    // It has imports of its own, so it can use everything but private names.
    check(&[
        (
            "lib/main.dart",
            "/*?A,x*/import 'main.config.dart';\nvoid main() => start();",
        ),
        (
            "lib/a.dart",
            "class /*A*/A { int /*x*/x = 1, /*y*/_y = 1; }\nclass /*B*/_B { int /*z*/z = 1; }",
        ),
    ]);
}

#[test]
fn a_library_that_is_not_there_in_another_package() {
    check(&[
        (
            "app/pubspec.yaml",
            "name: app\ndependencies:\n  shop:\ndev_dependencies:\n  tools:\n",
        ),
        (
            "app/lib/main.dart",
            "/*?Main,Cart,Money,Tool*/import 'main.config.dart';\nclass /*Main*/Main {}",
        ),
        ("shop/pubspec.yaml", "name: shop\ndependencies:\n  money:\n"),
        ("shop/lib/cart.dart", "class /*Cart*/Cart {}"),
        // Nobody sees the tests of another package, and nobody needs this one.
        ("shop/test/cart_test.dart", "class /*Test*/Test {}"),
        ("money/pubspec.yaml", "name: money"),
        ("money/lib/money.dart", "class /*Money*/Money {}"),
        ("tools/pubspec.yaml", "name: tools"),
        ("tools/lib/tool.dart", "class /*Tool*/Tool {}"),
        ("other/pubspec.yaml", "name: other\ndependencies:\n  app:\n"),
        ("other/lib/other.dart", "class /*Other*/Other {}"),
    ]);
}

#[test]
fn one_place_for_all_that_is_not_there() {
    let files = [
        ("lib/a.dart", "class A {}"),
        (
            "lib/b.dart",
            "import 'a.dart';\npart 'b.g.dart';\npart 'src/b.freezed.dart';",
        ),
        ("lib/c.dart", "part 'c.g.dart';"),
    ];
    let (uses, open) = Sources::new(&files).references("lib/a.dart", 6);
    assert_eq!(uses, []);
    let [one] = open.as_slice() else {
        panic!("one place and not {open:?}");
    };
    assert_eq!((one.why, one.path.as_str()), (Why::Missing, "lib/b.dart"));
    assert_eq!(
        one.message,
        "b.g.dart is not there, like 2 other files, so uses in them are missing here: has the generator run?"
    );
}
