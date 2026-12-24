part of 'shapes.dart';

class Corner {
  const Corner(this.x, {required this.y});
  final int x;
  final int y;
}

typedef Measure = double Function(Shape shape);
final Measure measure = area;
enum Side {
  left(1),
  right(2);

  const Side(this.weight);
  final int weight;
  Side get other => this == left ? Side.right : Side.left;
  static Side parse(String text) => values.byName(text);
}
