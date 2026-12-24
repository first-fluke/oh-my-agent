library;

int hidden = 0;
double twice(num value, {int times = 2}) => value * times * 1.0;
T pick<T extends Object>(T a, [T? b]) => b ?? a;

extension Doubled on double {
  double get doubled => twice(this);
  double by(int times) => twice(this, times: times);
}

extension type Id(int value) {
  Id.zero() : value = 0;
  Id next() => Id(value + 1);
  bool get isZero => value == 0;
}

class Box<T> {
  Box(this.content);
  Box.empty() : content = null;
  T? content;
  Box<R> map<R>(R Function(T value) change) => Box(change(content as T));
  void call() {}
}

class Label {
  const Label(this.text, {this.size = 1});
  final String text;
  final int size;
}

abstract interface class Store {
  Future<int> load(String key);
}

typedef Point = ({int x, int y});
