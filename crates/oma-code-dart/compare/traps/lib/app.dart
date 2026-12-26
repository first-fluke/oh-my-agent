import 'dart:async';

import 'package:traps/traps.dart';
import 'package:traps/src/shapes.dart' as shapes hide Corner;
import 'src/tools.dart' as tools show Box, Id, pick, Point, hidden;
import 'src/tools.dart' deferred as later hide Doubled, Id;

@Label('app', size: 3)
class App implements Store {
  App({required this.shape, int? count}) : count = count ?? 0;
  final Shape shape;
  int count;
  late final Circle circle = Circle(2, tag: 'x');

  @override
  Future<int> load(String key) async {
    await later.loadLibrary();
    later.twice(2, times: 3);
    return count;
  }

  void run() {
    final make = Circle.new, unit = Square.unit, fold = circle.copyWith;
    final Shape round = Shape.round(2);
    print('$shape ${round.name} ${make(1).radius} ${unit().side} ${fold(radius: 3).radius}');
    if (round is Circle && round.radius > 1) print(round.radius);
    if (round case Circle(:var radius, tag: var t?)) print('$radius $t');
    final Square square = Square(2)
      ..side = 3
      ..side += 1
      ..mark();
    square.side++;
    (square + square).side;
    final (:x, y: other) = (x: 1, y: 2);
    tools.Point point = (x: x, y: other);
    print(point.x + point.y);
    final list = [Square(1), square]..sort((a, b) => a.compareTo(b));
    list.map((s) => s.side).map((d) => d.doubled.by(2)).toList();
    for (final Square(:side) in list) print(side);
    for (var s in list) {
      s.marks;
    }
    final box = tools.Box(circle), empty = tools.Box<Circle>.empty();
    box();
    box.call();
    box.content?.radius;
    empty.content!.radius;
    box.map((c) => c.radius).content;
    tools.pick<Shape>(circle, square).describe();
    tools.hidden = 1;
    final id = tools.Id(3).next();
    if (!id.isZero && id.value > 2) tools.Id.zero();
    shapes.Side.parse('left').other.weight;
    shapes.corner.x + shapes.corner.y;
    const Corner(1, y: 2).y;
    shapes.measure(circle);
    switch (shapes.Side.left) {
      case shapes.Side.left:
      case shapes.Side.right:
    }
    Square.made = 0;
    dynamic any = circle;
    any.radius;
    runZoned(run);
    Function.apply(area, [circle]);
    #radius;
    assert(area(circle) > 1, 'too small ${circle.radius}');
  }
}

class Dot extends Circle {
  const Dot({super.tag}) : super(1);
}

final dots = [const Dot(tag: 'a'), Dot(tag: 'b')];

class Wide extends Square {
  Wide(super.side, {required this.extra});
  final int extra;
  @override
  double get side => super.side + extra;
  @override
  set side(double value) => super.side = value;
}

double sideOf(Square square, {double? side}) {
  Square(:side) = square;
  (:side, y: _) = (side: side + 1, y: 2);
  return side;
}
