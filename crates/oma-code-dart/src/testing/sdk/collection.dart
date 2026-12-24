library dart.collection;

abstract mixin class ListMixin<E> implements List<E> {}

abstract class ListBase<E> = Object with ListMixin<E>;

abstract interface class Queue<E> implements Iterable<E> {
  external factory Queue();
  void addFirst(E value);
}
