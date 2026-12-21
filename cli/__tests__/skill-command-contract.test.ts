import { spawnSync } from "node:child_process";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { Command } from "commander";
import { describe, expect, it } from "vitest";
import { registerEmitCommand } from "../commands/emit/command.js";
import { registerImageCommand } from "../commands/image/index.js";
import { registerSlideCommand } from "../commands/slide/index.js";
import { registerVerify } from "../commands/verify/command.js";
import { registerVideoCommand } from "../commands/video/index.js";
import { createCommandSurface } from "../utils/command-surface.js";

const skillsRoot = fileURLToPath(new URL("../../skills/", import.meta.url));

function fixture() {
  const program = new Command("oma").exitOverride();
  for (const register of [
    registerEmitCommand,
    registerImageCommand,
    registerSlideCommand,
    registerVerify,
    registerVideoCommand,
  ]) {
    register(program);
  }
  return createCommandSurface(program);
}

function markdownFiles(dir: string): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    return entry.isDirectory()
      ? markdownFiles(path)
      : entry.name.endsWith(".md")
        ? [path]
        : [];
  });
}

function commandsFromMarkdown(path: string): string[] {
  const commands: string[] = [];
  const lines = readFileSync(path, "utf8").split("\n");
  for (let i = 0; i < lines.length; i++) {
    let line = (lines[i] ?? "").trim();
    if (!/^oma (image|video|slide|verify|emit)\b/.test(line)) continue;
    while (line.endsWith("\\") && i + 1 < lines.length) {
      line = `${line.slice(0, -1)} ${(lines[++i] ?? "").trim()}`;
    }
    // Usage notation marks an optional flag; check the included variant.
    commands.push(line.replace(/\[(--[^\]]+)\]/g, "$1"));
  }
  return commands;
}

// Windows usually has no real python3 (only the Store alias, exit 9009), so
// the shlex-based cases run there only when one is installed.
const canTokenize =
  process.platform !== "win32" ||
  spawnSync("python3", ["-c", "import shlex"]).status === 0;

// Tokenize examples as data. No shell, CLI action, generation, or scan runs.
function tokenize(commands: string[]) {
  return spawnSync(
    "python3",
    [
      "-c",
      "import json, shlex, sys; print(json.dumps([shlex.split(s, comments=True) for s in json.load(sys.stdin)]))",
    ],
    { input: JSON.stringify(commands), encoding: "utf8" },
  );
}

/** Option tokens in `tokens` that the public command surface does not define. */
function unknownPublicFlags(help: Command, tokens: string[]): string[] {
  let leaf = help;
  let offset = 0;
  for (; offset < tokens.length; offset++) {
    const child = leaf.commands.find((c) => c.name() === tokens[offset]);
    if (!child) break;
    leaf = child;
  }
  const options = [];
  for (let node: Command | null = leaf; node; node = node.parent) {
    options.push(...node.options);
  }
  const unknown: string[] = [];
  for (let i = offset; i < tokens.length; i++) {
    const token = tokens[i];
    if (token === undefined) continue;
    if (token === "--") break;
    if (!token.startsWith("-")) continue;
    const name = token.split("=")[0];
    const option = options.find((o) => o.long === name || o.short === name);
    if (!option) unknown.push(name ?? token);
    if (option?.required && !token.includes("=")) i++;
  }
  return unknown;
}

describe("published skill CLI examples", () => {
  const surface = fixture();

  it("uses the public command paths and option spellings without running actions", {
    skip: !canTokenize,
  }, () => {
    const files = [
      "oma-image",
      "oma-video",
      "oma-slide",
      "oma-orchestration",
    ].flatMap((skill) => markdownFiles(join(skillsRoot, skill)));
    const examples = files.flatMap((file) =>
      commandsFromMarkdown(file).map((command) => ({ file, command })),
    );
    expect(examples.length).toBeGreaterThan(0);
    const tokenized = tokenize(examples.map((e) => e.command));
    expect(tokenized.status, tokenized.stderr).toBe(0);
    const tokens: string[][] = JSON.parse(tokenized.stdout);
    expect(tokens).toHaveLength(examples.length);
    for (const [i, command] of tokens.entries()) {
      const example = examples[i];
      if (!example) throw new Error("Missing example for tokenized command");
      const end = command.findIndex((word) => /^[>|;&]/.test(word));
      const args = command.slice(1, end === -1 ? undefined : end);
      expect(
        () => surface.normalize(args),
        `${example.file}: ${example.command}`,
      ).not.toThrow();
      expect(
        unknownPublicFlags(surface.help, args),
        `Unknown public options for ${example.file}: ${example.command}`,
      ).toEqual([]);
    }
  });

  it.each([
    [
      ["image", "generate", "example", "--format", "json"],
      "Removed option --format. Use --output.",
    ],
    [
      ["image", "list-vendors"],
      "Unexpected argument for oma image. Use oma image vendor list.",
    ],
    [
      ["slide", "new", "--dir", "example"],
      "Unexpected argument for oma slide. Use oma slide create.",
    ],
    [
      ["verify", "qa"],
      "Unexpected argument for oma verify. Use oma verify agent <agent-type>.",
    ],
    [["emit", "--out", "example"], "Removed option --out. Use --output-dir."],
  ])(
    "rejects the internal registration %j that the public surface removed",
    (args, message) => {
      expect(() => surface.normalize(args)).toThrow(message);
    },
  );

  it("dispatches the verification wrapper through the public agent action", {
    skip: !canTokenize,
  }, () => {
    const wrapper = readFileSync(
      join(skillsRoot, "oma-orchestration/scripts/verify.sh"),
      "utf8",
    );
    const line = wrapper
      .split("\n")
      .find((text) => text.startsWith("exec oma "));
    expect(line).toBeDefined();
    const tokenized = tokenize([line?.replace(/^exec /, "") ?? ""]);
    expect(tokenized.status, tokenized.stderr).toBe(0);
    const [command]: string[][] = JSON.parse(tokenized.stdout);
    if (!command) throw new Error("Missing tokenized wrapper command");
    const args = command.slice(1);
    const populated = args.map((arg) =>
      arg === "$AGENT_TYPE" ? "qa" : arg === "$WORKSPACE" ? "example" : arg,
    );
    expect(() => surface.normalize(populated)).not.toThrow();
    expect(
      unknownPublicFlags(surface.help, populated),
      `Unknown public options for ${populated.join(" ")}`,
    ).toEqual([]);
  });
});
