// Names of the real library that a conditional type or a choice between declarations can ask about. An
// unknown name fits everything, and the compiler takes the wrong way without a word.

interface Date {
  getTime(): number;
  toISOString(): string;
  toJSON(key?: any): string;
  getFullYear(): number;
  setTime(time: number): number;
}
interface DateConstructor {
  new (): Date;
  new (value: number | string): Date;
  new (value: number | string | Date): Date;
  (): string;
  now(): number;
  parse(s: string): number;
}
declare var Date: DateConstructor;

interface Error {
  name: string;
  message: string;
  stack?: string;
}
interface ErrorConstructor {
  new (message?: string): Error;
  (message?: string): Error;
}
declare var Error: ErrorConstructor;

interface Map<K, V> {
  clear(): void;
  delete(key: K): boolean;
  get(key: K): V | undefined;
  has(key: K): boolean;
  set(key: K, value: V): this;
  readonly size: number;
}
interface ReadonlyMap<K, V> {
  get(key: K): V | undefined;
  has(key: K): boolean;
  readonly size: number;
}
interface WeakMap<K extends WeakKey, V> {
  delete(key: K): boolean;
  get(key: K): V | undefined;
  has(key: K): boolean;
  set(key: K, value: V): this;
}
interface Set<T> {
  add(value: T): this;
  clear(): void;
  delete(value: T): boolean;
  has(value: T): boolean;
  readonly size: number;
}
interface ReadonlySet<T> {
  has(value: T): boolean;
  readonly size: number;
}
interface WeakSet<T extends WeakKey> {
  add(value: T): this;
  delete(value: T): boolean;
  has(value: T): boolean;
}
type WeakKey = object;

interface ArrayLike<T> {
  readonly length: number;
  readonly [n: number]: T;
}
interface ArrayBuffer {
  readonly byteLength: number;
  slice(begin?: number, end?: number): ArrayBuffer;
}
interface Uint8Array {
  readonly BYTES_PER_ELEMENT: number;
  readonly byteLength: number;
  readonly byteOffset: number;
  readonly length: number;
  [index: number]: number;
}
