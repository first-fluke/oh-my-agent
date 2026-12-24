library dart.core;

import "dart:async";

export "dart:async" show Future, Stream, FutureOr;

external void print(Object? object);
external bool identical(Object? a, Object? b);

const Object override = _Override();

class _Override {
  const _Override();
}

class Deprecated {
  final String message;
  const Deprecated(this.message);
}

class Object {
  const Object();
  external bool operator ==(Object other);
  external int get hashCode;
  external String toString();
  external dynamic noSuchMethod(Invocation invocation);
  external Type get runtimeType;
}

abstract class Invocation {
  Symbol get memberName;
}

abstract interface class Type {
  String toString();
}

abstract final class Function {
  external static apply(Function function, List<dynamic>? positionalArguments);
  bool operator ==(Object other);
}

abstract final class Record {}

abstract interface class Symbol {
  const factory Symbol(String name) = _Symbol;
}

class _Symbol implements Symbol {
  const _Symbol(String name);
}

final class Null {
  external factory Null._();
  external int get hashCode;
  external String toString();
}

abstract interface class Comparable<T> {
  int compareTo(T other);
  static int compare(Comparable a, Comparable b) => a.compareTo(b);
}

abstract class Enum {
  int get index;
  String toString();
}

extension EnumName on Enum {
  external String get name;
}

extension EnumByName<T extends Enum> on Iterable<T> {
  external T byName(String name);
  external Map<String, T> asNameMap();
}

final class bool {
  external bool operator &(bool other);
  external String toString();
}

sealed class num implements Comparable<num> {
  int compareTo(num other);
  num operator +(num other);
  num operator -(num other);
  num operator *(num other);
  num operator %(num other);
  double operator /(num other);
  int operator ~/(num other);
  num operator -();
  bool operator <(num other);
  bool operator >(num other);
  num remainder(num other);
  num abs();
  bool get isNaN;
  int round();
  int toInt();
  double toDouble();
  num clamp(num lowerLimit, num upperLimit);
  String toStringAsFixed(int fractionDigits);
  static num parse(String input) => 0;
}

abstract final class int extends num {
  external const factory int.fromEnvironment(String name, {int defaultValue = 0});
  int operator &(int other);
  int operator <<(int shiftAmount);
  bool get isEven;
  int abs();
  external static int parse(String source, {int? radix});
}

abstract final class double extends num {
  static const double infinity = 1.0 / 0.0;
  double abs();
}

abstract interface class Pattern {
  Iterable<Match> allMatches(String string, [int start = 0]);
}

abstract interface class Match {
  String? group(int group);
}

abstract final class String implements Comparable<String>, Pattern {
  external factory String.fromCharCode(int charCode);
  String operator [](int index);
  String operator +(String other);
  String operator *(int times);
  int get length;
  bool get isEmpty;
  bool get isNotEmpty;
  String trim();
  String toUpperCase();
  bool contains(Pattern other, [int startIndex = 0]);
  List<String> split(Pattern pattern);
}

abstract interface class Iterator<E> {
  bool moveNext();
  E get current;
}

abstract mixin class Iterable<E> {
  const Iterable();
  factory Iterable.generate(int count, [E generator(int index)?]) = _Generated<E>;
  Iterator<E> get iterator;
  Iterable<R> cast<R>();
  Iterable<T> map<T>(T toElement(E e)) => throw 0;
  Iterable<E> where(bool test(E element)) => throw 0;
  Iterable<T> whereType<T>() => throw 0;
  Iterable<T> expand<T>(Iterable<T> toElements(E element)) => throw 0;
  void forEach(void action(E element)) {}
  E reduce(E combine(E value, E element)) => throw 0;
  T fold<T>(T initialValue, T combine(T previousValue, E element)) => throw 0;
  bool any(bool test(E element)) => false;
  List<E> toList({bool growable = true}) => throw 0;
  Set<E> toSet() => throw 0;
  int get length => 0;
  bool get isEmpty => true;
  E get first => throw 0;
  E get last => throw 0;
  E firstWhere(bool test(E element), {E orElse()?}) => throw 0;
}

class _Generated<E> extends Iterable<E> {
  _Generated(int count, [E generator(int index)?]);
}

abstract interface class List<E> implements Iterable<E> {
  external factory List.filled(int length, E fill, {bool growable = false});
  external factory List.of(Iterable<E> elements, {bool growable = true});
  E operator [](int index);
  void operator []=(int index, E value);
  void set first(E value);
  void set last(E value);
  void add(E value);
  void addAll(Iterable<E> iterable);
  void sort([int compare(E a, E b)?]);
  List<E> operator +(List<E> other);
  Map<int, E> asMap();
}

abstract interface class Set<E> extends Iterable<E> {
  bool add(E value);
  Set<E> union(Set<E> other);
}

abstract interface class Map<K, V> {
  external factory Map();
  factory Map.of(Map<K, V> other) = _Map<K, V>;
  V? operator [](Object? key);
  void operator []=(K key, V value);
  Iterable<MapEntry<K, V>> get entries;
  Map<K2, V2> map<K2, V2>(MapEntry<K2, V2> convert(K key, V value));
  V putIfAbsent(K key, V ifAbsent());
  void forEach(void action(K key, V value));
  Iterable<K> get keys;
  Iterable<V> get values;
  bool containsKey(Object? key);
}

abstract class _Map<K, V> implements Map<K, V> {
  _Map(Map<K, V> other);
}

final class MapEntry<K, V> {
  final K key;
  final V value;
  const factory MapEntry(K key, V value) = MapEntry<K, V>._;
  const MapEntry._(this.key, this.value);
}

abstract interface class StackTrace {
  external static StackTrace get current;
}

class Duration implements Comparable<Duration> {
  static const Duration zero = Duration(seconds: 0);
  const Duration({int days = 0, int seconds = 0, int milliseconds = 0});
  int get inSeconds => 0;
  Duration operator +(Duration other) => this;
  int compareTo(Duration other) => 0;
}

class StringBuffer {
  external StringBuffer([Object content = ""]);
  external void write(Object? object);
  external String toString();
}

class Exception {
  factory Exception([var message]) => throw 0;
}

class Error {
  external StackTrace? get stackTrace;
}

class StateError extends Error {
  final String message;
  StateError(this.message);
}
