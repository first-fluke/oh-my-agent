import 'tools.dart' as tools;

part 'shapes_part.dart';

/// A shape. See [Circle.radius] and [area].
sealed class Shape {
  const Shape(this.name, {this.tag});
  const Shape.plain() : this('plain');
  factory Shape.round(double radius) = Circle;
  final String name;
  final String? tag;
  double get size;
  String describe() => 'shape $name ${size.toStringAsFixed(1)} ${this.tag}';
}

class Circle extends Shape {
  const Circle(this.radius, {super.tag}) : super('circle');
  final double radius;
  @override
  double get size => radius * radius * 3;
  Circle copyWith({double? radius}) => Circle(radius ?? this.radius, tag: tag);
}

class Square extends Shape with Marked implements Comparable<Square> {
  Square(double side)
      : _side = side,
        super('square');
  double _side;
  double get side => _side;
  set side(double value) => _side = value;
  @override
  double get size => _side * _side;
  @override
  int compareTo(Square other) => size.compareTo(other.size);
  Square operator +(Square other) => Square(side + other.side);
  static int made = 0;
  static Square unit() {
    made++;
    return Square(1)..side = 2..mark();
  }
}

mixin Marked on Shape {
  int marks = 0;
  void mark() {
    marks += 1;
    this.marks++;
  }
}

double area(Shape shape) => switch (shape) {
      Circle(radius: final r) when r > 1 => r,
      Circle(:final radius) => radius,
      Square(side: 1 || 2) => tools.twice(1),
      Square s => s.side,
      _ => 0,
    };

const corner = Corner(1, y: 2);
