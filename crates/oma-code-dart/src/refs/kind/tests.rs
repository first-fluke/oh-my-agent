use crate::testing::Sources;

/// `/*target*/` stands in front of what is asked about, and in front of each use what happens there.
fn check(text: &str) {
    let files = [("lib/a.dart", text), ("lib/b.dart", "class Other {}")];
    let at = text.find("/*target*/").expect("a target") + "/*target*/".len();
    let (uses, open) = Sources::new(&files).references("lib/a.dart", at);
    let mut wrong = Vec::new();
    for one in &uses {
        let at = one.place.at;
        let line = text
            .split('\n')
            .nth(at.line() as usize - 1)
            .expect("a line");
        let before = line[..at.column() as usize - 1].trim_end_matches(['\'', '"']);
        let kind = format!("{:?}", one.kind).to_lowercase();
        if !before.ends_with(&format!("/*{kind}*/")) {
            wrong.push(format!("{at} is {kind}: {line}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    let marks = text.matches("/*").count() - 1;
    let places: Vec<String> = uses.iter().map(|one| one.place.to_string()).collect();
    assert_eq!((uses.len(), open.len()), (marks, 0), "{places:?}{text}");
}

#[test]
fn a_field() {
    check(
        r"
class Cart {
  int /*target*/total = 0;
  Cart(this./*parameter*/total);
  Cart.empty() : /*write*/total = 0;
  Cart.of({required this./*parameter*/total});
  void add(int more) { /*write*/total += more; /*write*/total++; --/*write*/total; }
  void last(List<int> all) { for (/*write*/total in all) {} }
  bool get isBig => /*read*/total > 9 && '${/*read*/total}'.length > 1;
}
class Order extends Cart {
  Order(super./*parameter*/total);
  int get /*declaration*/total => super./*read*/total;
}
void f(Cart cart, Object any) {
  cart./*write*/total = cart./*read*/total;
  cart../*write*/total = 1../*write*/total = 2;
  print(cart./*read*/total);
  var total = Cart.of(/*label*/total: 1)./*read*/total;
  if (any case Cart(/*read*/total: 1) || Cart(:var /*read*/total)) print(total);
  Cart(:/*read*/total) = cart;
}
",
    );
}

#[test]
fn a_variable() {
    check(
        r"
class Cart { final int total = 0; }
void f(Cart cart, List<int> all) {
  var /*target*/total = 1;
  Cart(:/*write*/total) = cart;
  (/*write*/total, _) = (1, 2);
  for (/*write*/total in all) print(-/*read*/total);
  for (final one in [/*read*/total]) print(all[/*read*/total]);
  all[/*read*/total] = /*read*/total;
  int next([int more = 1]) => /*read*/total;
}
",
    );
}

#[test]
fn a_function_in_a_variable() {
    check(
        r"
void Function()? /*target*/later;
void Function() get now => /*read*/later!;
void f(void run()) {
  /*call*/later!();
  /*call*/later?.call();
  /*read*/later?.hashCode;
  f(/*read*/later!);
  [1].map((_) => /*call*/later!());
}
",
    );
}

#[test]
fn a_class() {
    check(
        r"
import 'b.dart' as b;
class /*target*/Cart<T> {
  const /*declaration*/Cart();
  /*declaration*/Cart.empty() : this();
  factory /*declaration*/Cart.again() = /*call*/Cart;
  static /*type*/Cart? last;
}
class Order extends /*type*/Cart<int> implements b.Other {
  final List</*type*/Cart> all = [/*call*/Cart(), new /*call*/Cart(), const /*call*/Cart<int>()];
}
@/*call*/Cart()
void f(Object any) {
  /*call*/Cart.empty(); /*call*/Cart<int>.again(); new /*call*/Cart.empty();
  if (any is /*type*/Cart || any case /*type*/Cart()) print(/*read*/Cart.last);
  final make = [/*read*/Cart, /*read*/Cart.new, /*read*/Cart<int>.new, /*read*/Cart.empty];
}
",
    );
}

#[test]
fn a_constructor() {
    check(
        r"
class Cart {
  const Cart./*target*/empty();
  factory Cart.of() = Cart./*call*/empty;
  Cart.again() : this./*call*/empty();
}
class Order extends Cart { Order() : super./*call*/empty(); }
@Cart./*call*/empty()
final all = [Cart./*call*/empty(), new Cart./*call*/empty(), Cart./*read*/empty];
Cart cart = ./*call*/empty();
",
    );
}

#[test]
fn a_constant() {
    check(
        r"
enum Color { /*target*/red, blue }
final a = Color.values.byName(/*text*/'red') == Color./*read*/red;
@Color./*read*/red
int f(Color color) => switch (color) { Color./*read*/red => 1, _ => 2 };
",
    );
}
