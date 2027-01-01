import { describe, expect, it } from "vitest";
import {
  readCommandLine,
  type ShellCall,
} from "../../../.agents/hooks/core/shell-command.ts";

/** Only the words of each call, by pipeline. A group is a list in their place. */
function words(pipelines: ShellCall[][]): unknown[] {
  return pipelines.map((calls) =>
    calls.map((call) => (call.group ? words(call.group) : call.words)),
  );
}

/** The first call of a command. */
function first(command: string): ShellCall {
  const call = readCommandLine(command)[0]?.[0];
  if (!call) throw new Error(`No call in ${command}`);
  return call;
}

describe("readCommandLine", () => {
  it.each<[string, unknown[]]>([
    ["", []],
    ["a b", [[["a", "b"]]]],
    [
      "a; b && c || d & e\nf",
      [[["a"]], [["b"]], [["c"]], [["d"]], [["e"]], [["f"]]],
    ],
    ["a | b |& c", [[["a"], ["b"], ["c"]]]],
    ["a \\\n  b\r\nc", [[["a", "b"]], [["c"]]]],
    // Quotes keep a word together, and separators in it are text.
    ["a 'b; c' \"d | $e\" f\\ g", [[["a", "b; c", "d | $e", "f g"]]]],
    ['a "b \\"c\\"; d"', [[["a", 'b "c"; d']]]],
    ["a 'it'\\''s'", [[["a", "it's"]]]],
    ['a "b\\|c"', [[["a", "b\\|c"]]]],
    // A comment starts only where a word could.
    ["a # don't; b\nc d#e", [[["a"]], [["c", "d#e"]]]],
    // A command inside of a word stays as it is written.
    ['a "$(b "c d" | e)" f', [[["a", '$(b "c d" | e)', "f"]]]],
    ["a `b; c` d", [[["a", "`b; c`", "d"]]]],
    ["a <(b | c) $((1 + 2))", [[["a", "<(b | c)", "$((1 + 2))"]]]],
    // This is no block, and nothing is written into a file.
    ["a $((1 << (2 > 1)))\nb", [[["a", "$((1 << (2 > 1)))"]], [["b"]]]],
    ["x=(a b) c", [[["x=(a b)", "c"]]]],
    // Groups and the words of the shell.
    ["(a; b | c) | d", [[[[["a"]], [["b"], ["c"]]], ["d"]]]],
    [
      "for x in a b; do c $x; done",
      [[["for", "x", "in", "a", "b"]], [["do", "c", "$x"]], [["done"]]],
    ],
    [
      "case x in a) b;; c|d) e;; *) f;; esac",
      [[["case", "x", "in"]], [["b"]], [["c"]], [["e"]], [["f"]], [["esac"]]],
    ],
    // Nothing of this has an end, and reading it ends all the same.
    ["a 'b; c", [[["a", "b; c"]]]],
    ['a "b; c', [[["a", "b; c"]]]],
    ["a $(b; c", [[["a", "$(b; c"]]]],
    ["(a; b", [[[[["a"]], [["b"]]]]]],
    ["a\u00a0b", [[["a\u00a0b"]]]],
  ])("splits %j", (command, expected) => {
    expect(words(readCommandLine(command))).toEqual(expected);
  });

  it.each<[string, Partial<ShellCall>]>([
    ["a > f 2>&1", { words: ["a"], writes: true, reads: false }],
    ["a >> f", { writes: true }],
    ["a &> f", { writes: true }],
    ["> f", { words: [], writes: true }],
    ["a 2>/dev/null >&2 b", { words: ["a", "b"], writes: false }],
    ["a 2> errors.txt", { writes: false, writesErrors: true }],
    ["a < f", { words: ["a"], writes: false, reads: true }],
    ["a <> f", { writes: true, reads: true }],
    ["a <<< 'b c'", { words: ["a"], reads: true }],
    ["(a; b) > f", { writes: true }],
    ["2> f", { words: [], writes: false, writesErrors: true }],
  ])("reads the redirections of %j", (command, expected) => {
    expect(first(command)).toMatchObject(expected);
  });

  it.each([
    ["a $'it\\'s'", true],
    ["a *(e:'b':)", true],
    ["x=(b c)", true],
    ["a 'b", true],
    ['a "b\\"', true],
    ["a \"$'\" 'b(c)' \\(d $x", undefined],
  ])("knows whether shells differ on %j", (command, expected) => {
    expect(first(command).unclear).toBe(expected);
  });

  it("gives a block to the call that reads it", () => {
    const command = "a <<'A' | b <<-B > f\nit's; one\nA\n\ttwo\n\tB\nc";
    const [pipeline = [], after] = readCommandLine(command);
    expect(pipeline).toEqual([
      { words: ["a"], reads: true, writes: false, block: "it's; one" },
      { words: ["b"], reads: true, writes: true, block: "\ttwo" },
    ]);
    expect(after?.[0]?.words).toEqual(["c"]);
    expect(first("a <<E\nno end").block).toBe("no end");
    expect(first("a <<E\nE").block).toBe("");
  });

  it.each<[string, unknown[] | undefined]>([
    ["a $(b; c | d) e", [[["b"]], [["c"], ["d"]]]],
    ['X="1 $(b "c d")"', [[["b", "c d"]]]],
    ["a `b c`", [[["b", "c"]]]],
    ["a `b", [[["b"]]]],
    ["a <(b) $(c) >(d)", [[["b"]], [["c"]], [["d"]]]],
    ['a > "$(b)"', [[["b"]]]],
    // A sum and a list call only what stands in there. A function calls nothing.
    ["a $((1 + $(b | c) * (2 + `d`)))", [[["b"], ["c"]], [["d"]]]],
    ['a "$(($(b) + $((1 + $(c)))))"', [[["b"]], [["c"]]]],
    ["a $((1 + $(b)", [[["b"]]]],
    ["x=(b $(c) $(d))", [[["c"]], [["d"]]]],
    ["a $((1 + 2))", undefined],
    ["x=(b c)", undefined],
    ["f() { b; }", undefined],
  ])("finds the commands inside of the words of %j", (command, expected) => {
    const { inner } = first(command);
    expect(inner && words(inner)).toEqual(expected);
  });

  it("keeps a command inside of a word with its own call", () => {
    const [outer] = first("a $(b $(c))").inner?.[0] ?? [];
    expect(outer?.words).toEqual(["b", "$(c)"]);
    expect(words(outer?.inner ?? [])).toEqual([[["c"]]]);
  });

  it("finds the end of a block inside of a word", () => {
    const message = "$(cat <<'E'\nrg; it's \"text\"\nE\n)";
    expect(words(readCommandLine(`a -m "${message}" && b`))).toEqual([
      [["a", "-m", message]],
      [["b"]],
    ]);
  });
});
