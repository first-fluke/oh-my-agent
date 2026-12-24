use crate::testing::Sources;

fn check(text: &str) {
    Sources::new(&[("lib/a.dart", text)]).check_references();
}

#[test]
fn symbols() {
    Sources::new(&[
        (
            "lib/a.dart",
            r"
class Cart { int /*total*/total = 0; static int /*tax*/tax = 0; }
extension More on Cart { int get /*more*/more => 1; }
void f({int /*count*/count = 0}) {
  int /*local*/local = 0;
  /*=local*/local; #local; #more;
}
final a = Function.apply(f, [], {#/*?count*/count: 1});
final b = [#/*?total*/total, #/*?tax*/tax, const Symbol(/*?total*/'total'), 'total'];
",
        ),
        (
            "lib/b.dart",
            r"
import 'a.dart';
class Fake implements Cart {
  noSuchMethod(Invocation call) => call.memberName == #/*?total,order,sum*/total ? 1 : 2;
}
class Mock implements Cart {
  int get /*=total*/total => super.noSuchMethod(Invocation.getter(#/*?total*/total));
}
class Order { int /*order*/total = 1; int same() => [#/*?total,order,sum*/total].length; }
class Sum { int get /*sum*/total => answer(#/*?sum*/total); }
",
        ),
        // Nobody can have a cart here.
        ("lib/c.dart", "final a = [#total, #tax, Symbol('total')];"),
    ])
    .check_references();
}

#[test]
fn constants_of_enums() {
    check(
        r"
enum Status { /*active*/active, /*done*/done }
enum Other { active }
enum Named { active('a'); const Named(this.name); final String name; }
class User { String name = ''; }
final a = Status.values.byName(/*=active*/'active');
final b = Status.values.asNameMap()[/*=done*/'done'];
final c = [Other.values.byName('active'), 'active', {'active': 1}['active']];
bool f(Status s, Other o, Named n, User u) =>
    s.name == /*=active*/'active' || 'active' != o.name || n.name == 'active' || u.name == 'active';
bool h(dynamic any, Enum one) =>
    any.name == /*?active*/'active' || one.name == /*?active*/'active';
int g(Status s, Other o) {
  switch (s.name) { case /*=active*/'active' || /*=done*/'done': return 1; }
  switch (o.name) { case 'active': return 1; }
  return switch (s.name) { /*=done*/'done' => 1, _ => 2 };
}
",
    );
}

#[test]
fn annotations() {
    check(
        r"
abstract class Api {
  @GET('/tasks/{/*?path*/id}/id2')
  void task(@Path() int /*path*/id);
  @GET('/tasks/{id}')
  void other(@Path('id') int /*number*/number);
}
class Task {
  @Key(name: 'total') final int /*total*/total;
  @Key(name: 'total sum') final int /*sum*/sum;
  @Index(also: [/*?total*/'total', /*?sum*/'sum']) final int day;
  @Deprecated('total') final int old;
  @Assert('/*?time*/hours > 0') factory Task({int /*time*/hours}) = Other;
}
@Key(name: 'total') class Other { int total; }
",
    );
}

#[test]
fn messages_that_name_themselves() {
    check(
        r"
class Intl { static String message(String text, {String? name}) => text; }
String get /*title*/title => Intl.message('title', name: /*=title*/'title');
String /*more*/more() => Intl.message('title', name: /*=more*/'more') + other(name: 'more');
String other({String? name}) => Intl.message('more', name: 'title');
",
    );
}

#[test]
fn members_that_the_language_calls() {
    check(
        r"
class Cart extends Iterable<int> {
  int /*call*//*?call*/call(int x) => x;
  String /*text*//*?text*/toString() => '';
  Iterator<int> get /*all*//*?all*/iterator => throw '';
  int get length => /*=length*/count;
  int /*length*/count = 0;
}
class Far extends Iterator<int> {
  bool /*next*//*?next*/moveNext() => false;
  dynamic /*rest*//*?rest*/noSuchMethod(Invocation call) => 1;
}
class Later implements Future<int>, Stream<int> {
  Future<R> /*then*//*?then*/then<R>(FutureOr<R> next(int value)) => throw '';
}
extension on int { int /*ask*//*?ask*/call(int x) => x; }
class Plain { int /*own*/iterator = 1; static int /*static*/call() => 1; }
int /*top*/call() => 1;
void f(Cart cart, Object any) {
  cart(1); cart./*=call*/call(2); [1].map(cart); 3(4); '$cart'; any./*=text*/toString();
  for (final one in cart) {}
}
",
    );
}
