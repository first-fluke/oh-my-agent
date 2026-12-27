//! These questions stop at the list of files. They need no analysis server.

use std::sync::Arc;

use oma_code_core::testing::Project;
use oma_code_core::{Before, Engine};

use super::*;
use crate::Dart;

fn changed(path: &str, before: &str) -> Change {
    Change {
        path: ProjectPath::new(path).unwrap(),
        before: Before::Text(Arc::new(SourceText::new(before))),
    }
}

fn users(context: &Context, changes: &[Change]) -> Vec<String> {
    let answer = Dart.dependents(context, changes).unwrap();
    let Found::Complete(all) = answer else {
        panic!("{answer:?}");
    };
    let mut paths: Vec<_> = all.items().iter().map(ToString::to_string).collect();
    paths.sort();
    paths
}

fn reached(files: &[(&str, &str)], before: &str) -> Vec<String> {
    let project = Project::new(files);
    users(&project.context(), &[changed("cart.dart", before)])
}

#[test]
fn a_body_edit_needs_no_list_of_files() {
    let before = "
        class Cart {
          Cart({required int size}) : count = size;
          final int count;
          int total({int tax = 1}) { return count + tax; }
          String get title => 'Cart';
          int _local() => 1;
        }
        make() => Cart(size: 1);
        final callback = (int n) => n + 1;
    ";
    let after = before
        .replace("count + tax", "count * 2")
        .replace("'Cart'", "'Orders'")
        .replace("size: 1", "size: 2")
        .replace("n + 1", "n * 2")
        .replace("int _local()", "String _local(int n)");
    let project = Project::new(&[
        ("cart.dart", &after),
        ("page.dart", "import 'cart.dart'; final cart = make();"),
    ]);
    let context = project.context();
    assert!(users(&context, &[changed("cart.dart", before)]).is_empty());
    assert!(!context.is_listed());
}

#[test]
fn a_change_is_visible_through_a_signature_and_not_through_a_body() {
    let files = [
        (
            "cart.dart",
            "class Cart { final String price; Cart(this.price); }",
        ),
        (
            "shop.dart",
            "import 'cart.dart'; Cart make() => Cart('1'); int size() => Cart('1').price.length;",
        ),
        ("list.dart", "import 'shop.dart'; int count() => size();"),
        (
            "page.dart",
            "import 'shop.dart'; int price() => make().price;",
        ),
        (
            "only.dart",
            "import 'cart.dart'; // Cart\nfinal text = 'Cart';",
        ),
    ];
    assert_eq!(
        reached(&files, "class Cart { final int price; Cart(this.price); }"),
        ["page.dart", "shop.dart"]
    );
}

#[test]
fn prefixes_and_combinators_limit_the_names_a_file_sees() {
    let before = "int total() => 1; int count() => 2;";
    let files = [
        ("cart.dart", "int total(int tax) => 1; int count() => 2;"),
        ("all.dart", "export 'cart.dart' hide count;"),
        ("some.dart", "export 'cart.dart' show total;"),
        ("indirect.dart", "import 'all.dart'; final n = total();"),
        (
            "direct.dart",
            "import 'cart.dart' as c show total; final n = c.total();",
        ),
        (
            "prefix.dart",
            "import 'some.dart' as cart; final n = cart.total();",
        ),
        (
            "other.dart",
            "import 'cart.dart' as cart; final n = cart.count();",
        ),
        (
            "unrelated.dart",
            "import 'cart.dart' hide total; int total() => count();",
        ),
        ("just.dart", "import 'cart.dart' show total;"),
    ];
    assert_eq!(
        reached(&files, before),
        ["direct.dart", "indirect.dart", "prefix.dart"]
    );
}

#[test]
fn a_missing_file_reaches_even_an_unused_import_and_its_reexports() {
    let files = [
        ("lib/shop.dart", "export '../cart.dart';"),
        ("used.dart", "import 'lib/shop.dart'; Cart item = Cart();"),
        ("only.dart", "import 'cart.dart' as old;"),
        ("other.dart", "import 'other/cart.dart';"),
    ];
    assert_eq!(
        reached(&files, "class Cart {}"),
        ["lib/shop.dart", "only.dart", "used.dart"]
    );
}

#[test]
fn a_removed_name_alone_can_break_a_show_clause() {
    let files = [
        ("cart.dart", "class Order {}"),
        ("named.dart", "import 'cart.dart' show Cart;"),
        ("other.dart", "import 'cart.dart';"),
    ];
    assert_eq!(reached(&files, "class Cart {}"), ["named.dart"]);
}

#[test]
fn package_and_conditional_uris_work_without_an_sdk() {
    let project = Project::new(&[
        ("pubspec.yaml", "name: shop\n"),
        ("lib/src/cart.dart", "typedef Cart = String;"),
        ("lib/src/empty.dart", ""),
        (
            "lib/main.dart",
            "import 'src/empty.dart' if (dart.library.io) 'package:shop/src/cart.dart'; Cart item = 1;",
        ),
        (
            "test/buy.dart",
            "import 'package:shop/src/cart.dart' as c; c.Cart item = 1;",
        ),
    ]);
    let change = changed("lib/src/cart.dart", "typedef Cart = int;");
    assert_eq!(
        users(&project.context(), &[change]),
        ["lib/main.dart", "test/buy.dart"]
    );
}

#[test]
fn a_part_shares_names_with_the_library_and_its_siblings() {
    let files = [
        (
            "cart.dart",
            "part of 'shop.dart'; class Cart { Cart(int n); }",
        ),
        (
            "shop.dart",
            "library shop; part 'cart.dart'; part 'other.dart';",
        ),
        ("other.dart", "part of shop; Cart make() => Cart();"),
        ("page.dart", "import 'shop.dart'; final item = Cart();"),
        ("far.dart", "import 'shop.dart'; final item = make();"),
    ];
    assert_eq!(
        reached(&files, "part of 'shop.dart'; class Cart { Cart(); }"),
        ["far.dart", "other.dart", "page.dart"]
    );
}

#[test]
fn parts_inherit_imports_but_not_exports() {
    let files = [
        ("cart.dart", "class Cart { Cart(int n); }"),
        (
            "shop.dart",
            "library shop; import 'cart.dart' as c; part 'other.dart';",
        ),
        ("other.dart", "part of shop; c.Cart make() => c.Cart();"),
        ("sell.dart", "export 'cart.dart'; part 'more.dart';"),
        ("more.dart", "part of 'sell.dart'; int Cart = 1;"),
        ("page.dart", "import 'shop.dart'; final item = make();"),
    ];
    assert_eq!(
        reached(&files, "class Cart { Cart(); }"),
        ["other.dart", "page.dart"]
    );
}

#[test]
fn an_extension_can_be_used_without_its_name() {
    let files = [
        (
            "cart.dart",
            "extension Prices on int { int total(int n) => this + n; }",
        ),
        ("page.dart", "import 'cart.dart'; final price = 1.total();"),
        ("other.dart", "import 'cart.dart'; final price = 1.abs();"),
    ];
    assert_eq!(
        reached(&files, "extension Prices on int { int total() => this; }"),
        ["page.dart"]
    );
}

#[test]
fn a_constructor_can_take_the_type_of_a_private_field() {
    let files = [
        (
            "cart.dart",
            "class Cart { final String _size; Cart(this._size); }",
        ),
        ("page.dart", "import 'cart.dart'; final item = Cart(1);"),
    ];
    assert_eq!(
        reached(&files, "class Cart { final int _size; Cart(this._size); }"),
        ["page.dart"]
    );
}

#[test]
fn only_one_of_two_changed_files_has_a_new_signature() {
    let files = [
        ("cart.dart", "class Cart { Cart(int n); }"),
        (
            "factory.dart",
            "import 'cart.dart'; Cart make() => Cart(1);",
        ),
        ("page.dart", "import 'factory.dart'; final item = make();"),
    ];
    let project = Project::new(&files);
    let changes = [
        changed("cart.dart", "class Cart { Cart(); }"),
        changed("factory.dart", "import 'cart.dart'; Cart make() => Cart();"),
    ];
    assert_eq!(users(&project.context(), &changes), ["page.dart"]);
}

#[test]
fn a_new_export_can_clash_with_another_library() {
    let files = [
        ("cart.dart", "int total() => 1;"),
        ("order.dart", "int total() => 2;"),
        ("shop.dart", "export 'cart.dart'; export 'order.dart';"),
    ];
    assert_eq!(reached(&files, ""), ["shop.dart"]);
}

#[test]
fn a_rename_checks_both_paths() {
    let project = Project::new(&[
        ("basket.dart", "class Cart {}"),
        ("old.dart", "import 'cart.dart';"),
        ("new.dart", "import 'basket.dart'; Cart item = Cart();"),
    ]);
    let changes = [
        changed("cart.dart", "class Cart {}"),
        Change {
            path: ProjectPath::new("basket.dart").unwrap(),
            before: Before::Nothing,
        },
    ];
    assert_eq!(
        users(&project.context(), &changes),
        ["new.dart", "old.dart"]
    );
}

#[test]
fn a_settings_change_stays_open() {
    let project = Project::new(&[("pubspec.yaml", "name: new_name\n")]);
    let change = changed("pubspec.yaml", "name: old_name\n");
    let answer = Dart.dependents(&project.context(), &[change]).unwrap();
    let Found::Incomplete(some) = answer else {
        panic!("{answer:?}")
    };
    assert_eq!(some.open().len(), 1);
    assert_eq!(some.open()[0].why, Why::Undecided);
}
