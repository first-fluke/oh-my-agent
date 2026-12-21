import { inspect, isDeepStrictEqual } from "node:util";

// Runtime checks for the smoke CLIs. These are not test assertions: they guard
// real host output and throw a plain Error that names the failed expectation.

const show = (value: unknown) =>
  inspect(value, { depth: 6, breakLength: Number.POSITIVE_INFINITY });

export function invariant(
  condition: unknown,
  message: string,
): asserts condition {
  if (!condition) throw new Error(message);
}

export function invariantEqual<T>(
  actual: unknown,
  expected: T,
  message: string,
): asserts actual is T {
  if (!Object.is(actual, expected))
    throw new Error(
      `${message}: expected ${show(expected)}, got ${show(actual)}`,
    );
}

export function invariantDeepEqual<T>(
  actual: unknown,
  expected: T,
  message: string,
): asserts actual is T {
  if (!isDeepStrictEqual(actual, expected))
    throw new Error(
      `${message}: expected ${show(expected)}, got ${show(actual)}`,
    );
}
