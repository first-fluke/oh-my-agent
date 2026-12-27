// What `await import("./x")`, `.then(({ x }) => ...)` and lists need. A question that is answered from a few
// files gets this in place of the real library, which takes much longer to read. Whatever is declared here
// has as many forms as there, and its guards (`value is S`): a test compares both.

interface Array<T> {
  readonly length: number;
  [n: number]: T;
  map<U>(f: (value: T, index: number, all: T[]) => U): U[];
  forEach(f: (value: T, index: number, all: T[]) => void): void;
  filter<S extends T>(
    f: (value: T, index: number, all: T[]) => value is S,
    self?: any,
  ): S[];
  filter(f: (value: T, index: number, all: T[]) => unknown, self?: any): T[];
  find<S extends T>(
    f: (value: T, index: number, all: T[]) => value is S,
    self?: any,
  ): S | undefined;
  find(
    f: (value: T, index: number, all: T[]) => unknown,
    self?: any,
  ): T | undefined;
  concat(...more: ConcatArray<T>[]): T[];
  concat(...more: (T | ConcatArray<T>)[]): T[];
  slice(from?: number, to?: number): T[];
  at(n: number): T | undefined;
}
interface ReadonlyArray<T> {
  readonly length: number;
  readonly [n: number]: T;
  map<U>(f: (value: T, index: number, all: readonly T[]) => U): U[];
  forEach(f: (value: T, index: number, all: readonly T[]) => void): void;
  filter<S extends T>(
    f: (value: T, index: number, all: readonly T[]) => value is S,
    self?: any,
  ): S[];
  filter(
    f: (value: T, index: number, all: readonly T[]) => unknown,
    self?: any,
  ): T[];
  find<S extends T>(
    f: (value: T, index: number, all: readonly T[]) => value is S,
    self?: any,
  ): S | undefined;
  find(
    f: (value: T, index: number, all: readonly T[]) => unknown,
    self?: any,
  ): T | undefined;
}
interface ConcatArray<T> {
  readonly length: number;
  readonly [n: number]: T;
  slice(from?: number, to?: number): T[];
}

interface Boolean {
  valueOf(): boolean;
}
interface CallableFunction extends Function {
  apply<T, R>(this: (this: T) => R, thisArg: T): R;
  apply<T, A extends any[], R>(
    this: (this: T, ...args: A) => R,
    thisArg: T,
    args: A,
  ): R;
  call<T, A extends any[], R>(
    this: (this: T, ...args: A) => R,
    thisArg: T,
    ...args: A
  ): R;
  bind<T>(this: T, thisArg: ThisParameterType<T>): OmitThisParameter<T>;
  bind<T, A extends any[], B extends any[], R>(
    this: (this: T, ...args: [...A, ...B]) => R,
    thisArg: T,
    ...args: A
  ): (...args: B) => R;
}
interface NewableFunction extends Function {
  apply<T>(this: new () => T, thisArg: T): void;
  apply<T, A extends any[]>(
    this: new (...args: A) => T,
    thisArg: T,
    args: A,
  ): void;
  call<T, A extends any[]>(
    this: new (...args: A) => T,
    thisArg: T,
    ...args: A
  ): void;
  bind<T>(this: T, thisArg: any): T;
  bind<A extends any[], B extends any[], R>(
    this: new (...args: [...A, ...B]) => R,
    thisArg: any,
    ...args: A
  ): new (...args: B) => R;
}
interface IArguments {
  [index: number]: any;
  length: number;
  callee: Function;
}
interface Object {}
interface Function {
  apply(this: Function, thisArg: any, argArray?: any): any;
  call(this: Function, thisArg: any, ...argArray: any[]): any;
  bind(this: Function, thisArg: any, ...argArray: any[]): any;
  prototype: any;
  readonly length: number;
  readonly name: string;
}
interface Number {
  toFixed(digits?: number): string;
  toPrecision(precision?: number): string;
}
interface RegExp {
  exec(string: string): any;
  test(string: string): boolean;
  readonly source: string;
}
interface String {
  charAt(pos: number): string;
  readonly length: number;
}
interface Symbol {
  readonly description: string | undefined;
  toString(): string;
}

interface PromiseLike<T> {
  then<A = T, B = never>(
    ok?: ((value: T) => A | PromiseLike<A>) | null,
    no?: ((reason: any) => B | PromiseLike<B>) | null,
  ): PromiseLike<A | B>;
}
interface Promise<T> {
  then<A = T, B = never>(
    ok?: ((value: T) => A | PromiseLike<A>) | null,
    no?: ((reason: any) => B | PromiseLike<B>) | null,
  ): Promise<A | B>;
  catch<B = never>(
    no?: ((reason: any) => B | PromiseLike<B>) | null,
  ): Promise<T | B>;
  finally(f?: (() => void) | null): Promise<T>;
}
interface PromiseConstructor {
  new <T>(
    f: (
      ok: (value: T | PromiseLike<T>) => void,
      no: (reason?: any) => void,
    ) => void,
  ): Promise<T>;
  all<T extends readonly unknown[] | []>(
    values: T,
  ): Promise<{ -readonly [P in keyof T]: Awaited<T[P]> }>;
  resolve(): Promise<void>;
  resolve<T>(value: T): Promise<Awaited<T>>;
  resolve<T>(value: T | PromiseLike<T>): Promise<Awaited<T>>;
}
declare var Promise: PromiseConstructor;

type Awaited<T> = T extends null | undefined
  ? T
  : T extends object & { then(ok: infer F, ...rest: infer _): any }
    ? F extends (value: infer V, ...rest: infer _) => any
      ? Awaited<V>
      : never
    : T;
type Partial<T> = { [P in keyof T]?: T[P] };
type Required<T> = { [P in keyof T]-?: T[P] };
type Readonly<T> = { readonly [P in keyof T]: T[P] };
type Pick<T, K extends keyof T> = { [P in K]: T[P] };
type Record<K extends keyof any, T> = { [P in K]: T };
type Exclude<T, U> = T extends U ? never : T;
type Extract<T, U> = T extends U ? T : never;
type Omit<T, K extends keyof any> = Pick<T, Exclude<keyof T, K>>;
type NonNullable<T> = T & {};
type Parameters<T extends (...rest: any) => any> = T extends (
  ...rest: infer P
) => any
  ? P
  : never;
type ReturnType<T extends (...rest: any) => any> = T extends (
  ...rest: any
) => infer R
  ? R
  : any;
type InstanceType<T extends abstract new (...rest: any) => any> =
  T extends abstract new (...rest: any) => infer R ? R : any;
type ThisParameterType<T> = T extends (this: infer U, ...rest: never) => any
  ? U
  : unknown;
type OmitThisParameter<T> =
  unknown extends ThisParameterType<T>
    ? T
    : T extends (...rest: infer P) => infer R
      ? (...rest: P) => R
      : T;
