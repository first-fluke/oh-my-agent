library dart.async;

abstract class FutureOr<T> {
  FutureOr._();
}

abstract interface class Future<T> {
  factory Future(FutureOr<T> computation()) => throw 0;
  factory Future.value([FutureOr<T>? value]) => throw 0;
  factory Future.delayed(Duration duration, [FutureOr<T> computation()?]) => throw 0;
  static Future<List<T>> wait<T>(Iterable<Future<T>> futures, {bool eagerError = false}) => throw 0;
  Future<R> then<R>(FutureOr<R> onValue(T value), {Function? onError});
  Future<T> catchError(Function onError, {bool test(Object error)?});
  Future<T> whenComplete(FutureOr<void> action());
}

extension FutureExtensions<T> on Future<T> {
  void ignore() {}
}

abstract mixin class Stream<T> {
  const Stream();
  StreamSubscription<T> listen(void onData(T event)?, {Function? onError, void onDone()?});
  Stream<S> map<S>(S convert(T event)) => throw 0;
  Stream<T> where(bool test(T event)) => throw 0;
  Future<T> get first => throw 0;
  Future<List<T>> toList() => throw 0;
}

abstract interface class StreamSubscription<T> {
  Future<void> cancel();
}

class Completer<T> {
  external factory Completer();
  Future<T> get future => throw 0;
  void complete([FutureOr<T>? value]) {}
}

void unawaited(Future<void>? future) {}

R runZoned<R>(R body(), {Map<Object?, Object?>? zoneValues}) => body();
