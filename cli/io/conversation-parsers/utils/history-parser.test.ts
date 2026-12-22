import { describe, expect, it } from "vitest";
import {
  contentText,
  inWindow,
  pairEntries,
  pathToProjectName,
  preview,
  RESPONSE_PREVIEW,
} from "./history-parser.js";

describe("preview", () => {
  it("returns short text unchanged", () => {
    expect(preview("hello")).toBe("hello");
  });

  it("truncates to RESPONSE_PREVIEW by default", () => {
    const long = "x".repeat(RESPONSE_PREVIEW + 50);
    expect(preview(long)).toHaveLength(RESPONSE_PREVIEW);
  });

  it("respects an explicit max", () => {
    expect(preview("abcdef", 3)).toBe("abc");
  });
});

describe("pathToProjectName", () => {
  it("returns the last segment", () => {
    expect(pathToProjectName("/Users/me/workspace/my-proj")).toBe("my-proj");
  });

  it("ignores trailing slashes", () => {
    expect(pathToProjectName("/Users/me/my-proj/")).toBe("my-proj");
  });

  it("returns undefined for empty or missing input", () => {
    expect(pathToProjectName(undefined)).toBeUndefined();
    expect(pathToProjectName("")).toBeUndefined();
    expect(pathToProjectName("/")).toBeUndefined();
  });
});

describe("inWindow", () => {
  it("is half-open [start, end)", () => {
    expect(inWindow(10, 10, 20)).toBe(true);
    expect(inWindow(19, 10, 20)).toBe(true);
    expect(inWindow(20, 10, 20)).toBe(false);
    expect(inWindow(9, 10, 20)).toBe(false);
  });

  it("rejects NaN and Infinity", () => {
    expect(inWindow(Number.NaN, 0, 100)).toBe(false);
    expect(inWindow(Number.POSITIVE_INFINITY, 0, 100)).toBe(false);
  });
});

describe("contentText", () => {
  it("returns plain string content", () => {
    expect(contentText("hello")).toBe("hello");
  });

  it("joins the text parts of an array", () => {
    const parts = [
      { type: "text", text: "a" },
      { type: "image", data: "x" },
      { type: "text", text: "b" },
    ];
    expect(contentText(parts)).toBe("a\nb");
    expect(contentText(parts, " ")).toBe("a b");
  });

  it("is empty for unsupported shapes", () => {
    expect(contentText(null)).toBe("");
    expect(contentText([{ type: "image", data: "abc" }])).toBe("");
  });
});

describe("pairEntries", () => {
  const message = (role: "user" | "assistant", text: string) => ({
    role,
    text,
    timestamp: 1,
  });
  const messages = [
    message("user", "q1"),
    message("assistant", ""),
    message("assistant", "first answer"),
    message("assistant", "final answer"),
    message("user", "q2"),
    message("user", "q3"),
    message("assistant", "x".repeat(RESPONSE_PREVIEW + 1)),
  ];
  const responses = (answer?: "first" | "last") =>
    pairEntries("qwen", messages, answer).map((entry) => entry.response);

  it("takes the first non-empty answer before the next prompt", () => {
    expect(responses()).toEqual([
      "first answer",
      undefined,
      "x".repeat(RESPONSE_PREVIEW),
    ]);
  });

  it("takes the last one on request", () => {
    expect(responses("last")[0]).toBe("final answer");
  });
});
