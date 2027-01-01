// An agent runs what a text tells it to run. When a command gets another name,
// nothing but that agent fails, so this compares the texts with `oma describe`.
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { runDescribe } from "../scripts/generate-cli-reference.mjs";

interface DescribedCommand {
  name: string;
  path: string;
  arguments: unknown[];
  options: { long?: string }[];
  subcommands?: DescribedCommand[];
}

const repo = fileURLToPath(new URL("../../../", import.meta.url));
/** Skills, roles, rules and hooks, and the code that writes the task of a run. */
const TEXTS = [
  ".agents/agents",
  ".agents/hooks/core",
  ".agents/rules",
  ".agents/skills",
  "apps/cli/commands/agent",
  "apps/cli/state",
];
/** The engine that this command starts has more options than OMA knows. */
const PASSES_OPTIONS_ON = "market run";

/** Each `oma …` of a file, up to the end of the command. */
function calls(file: string): string[] {
  const text = readFileSync(join(repo, file), "utf8");
  const parts = file.endsWith(".md")
    ? text.match(/```[\s\S]*?```|`[^`\n]+`/g)
    : text.split("\n").filter((line) => !/^\s*(\/\/|\/?\*)/.test(line));
  return (parts ?? []).flatMap((part) =>
    Array.from(
      part.matchAll(/(?<![\w./@[-])oma ([a-z][^`\n|;&#\\]*)/g),
      ([, call]) => (call ?? "").replace(/ -- .*/, ""),
    ),
  );
}

/** The command or option in a call that OMA does not have, or null. */
function unknownIn(call: string, root: DescribedCommand): string | null {
  const words = call.split(/[\s"'()[\]=.,:]+/).filter(Boolean);
  let command = root;
  const options = ["--help"];
  for (;;) {
    options.push(...command.options.map(({ long }) => long ?? ""));
    const next = command.subcommands?.find(({ name }) => name === words[0]);
    if (!next) break;
    command = next;
    words.shift();
  }
  // "oma needs" in a message of the program is prose, and names no command.
  if (command === root) return null;
  const { path, subcommands = [], arguments: operands } = command;
  const [first = ""] = words;
  if (subcommands.length > 0 && operands.length === 0 && /^[a-z]/.test(first))
    return `${path} ${first}`;
  const unknown = words.find(
    (word) => /^--[a-z]/.test(word) && !options.includes(word),
  );
  return unknown && path !== PASSES_OPTIONS_ON ? `${path} ${unknown}` : null;
}

describe("commands in the texts for agents", () => {
  it("all exist, with their options", () => {
    const root: DescribedCommand = runDescribe().command;
    const files = TEXTS.flatMap((dir) =>
      readdirSync(join(repo, dir), { recursive: true, encoding: "utf8" })
        .filter((name) => /(?<!\.test)\.(md|ts|toml|ya?ml)$/.test(name))
        .map((name) => `${dir}/${name.replaceAll("\\", "/")}`),
    );
    const found = files.flatMap((file) =>
      calls(file).map((call) => ({ file, call })),
    );

    expect(found.length).toBeGreaterThan(400);
    expect(
      found.flatMap(({ file, call }) => {
        const unknown = unknownIn(call, root);
        return unknown ? [`${file}: oma ${unknown}`] : [];
      }),
    ).toEqual([]);
  }, 60_000);
});
