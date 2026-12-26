import { describe, expect, it } from "vitest";
import {
  readCommandLine,
  type ShellCall,
} from "../../.agents/hooks/core/shell-command.ts";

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
    ["x=(a b) c", [[["x=(a b)", "c"]]]],
    // Groups and the words of the shell.
    ["(a; b | c) | d", [[[[["a"]], [["b"], ["c"]]], ["d"]]]],
    [
      "for x in a b; do c $x; done",
      [[["for", "x", "in", "a", "b"]], [["do", "c", "$x"]], [["done"]]],
    ],
    [
      "case x in a|b) c;; *) d;; esac",
      [[["case", "x", "in", "a"]], [["c"]], [["d"]], [["esac"]]],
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
    ["a 2> errors.txt", { writes: false }],
    ["a < f", { words: ["a"], writes: false, reads: true }],
    ["a <<< 'b c'", { words: ["a"], reads: true }],
    ["(a; b) > f", { writes: true }],
  ])("reads the redirections of %j", (command, expected) => {
    expect(first(command)).toMatchObject(expected);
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

  it("finds the end of a block inside of a word", () => {
    const message = "$(cat <<'E'\nrg; it's \"text\"\nE\n)";
    expect(words(readCommandLine(`a -m "${message}" && b`))).toEqual([
      [["a", "-m", message]],
      [["b"]],
    ]);
  });
});
