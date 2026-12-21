import { describe, expect, it } from "vitest";
import { invariant, invariantDeepEqual, invariantEqual } from "./invariant.js";

describe("invariant", () => {
  it("passes a truthy condition", () => {
    expect(() => invariant(1, "unused")).not.toThrow();
  });

  it("throws an Error carrying the message for a falsy condition", () => {
    expect(() => invariant("", "Host returned no JSON")).toThrow(
      new Error("Host returned no JSON"),
    );
  });
});

describe("invariantEqual", () => {
  it("passes strictly equal values", () => {
    expect(() => invariantEqual("a", "a", "unused")).not.toThrow();
  });

  it("names the expected and actual values", () => {
    expect(() => invariantEqual(2, 3, "Plugin count differs")).toThrow(
      new Error("Plugin count differs: expected 3, got 2"),
    );
  });

  it("compares like Object.is", () => {
    expect(() => invariantEqual("1", 1, "Type differs")).toThrow(
      "Type differs: expected 1, got '1'",
    );
  });
});

describe("invariantDeepEqual", () => {
  it("passes structurally equal values", () => {
    expect(() =>
      invariantDeepEqual(["a", "b"], ["a", "b"], "unused"),
    ).not.toThrow();
  });

  it("names the expected and actual values", () => {
    expect(() =>
      invariantDeepEqual(["a"], ["a", "b"], "Scope changed"),
    ).toThrow(new Error("Scope changed: expected [ 'a', 'b' ], got [ 'a' ]"));
  });
});
