// The command reference has one table with every command. It is written by hand,
// so this compares it with `oma describe`.
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { runDescribe } from "../scripts/generate-cli-reference.mjs";

interface DescribedCommand {
  name: string;
  path: string;
  subcommands?: DescribedCommand[];
}

const page = fileURLToPath(
  new URL("../../../apps/web/docs/cli-interfaces/commands.md", import.meta.url),
);

/** Family (first column) to the command paths that its row lists. */
function tableRows(): Map<string, string[]> {
  const section = readFileSync(page, "utf8")
    .split("## Current command surface")[1]
    ?.split("\n## ")[0];
  const rows = new Map<string, string[]>();
  for (const line of (section ?? "").split(/\r?\n/)) {
    const row = /^\| `([^`]+)` \| (.*) \|$/.exec(line);
    if (!row?.[1] || !row[2]) continue;
    rows.set(
      row[1],
      Array.from(row[2].matchAll(/`([^`]+)`/g), (match) => match[1] ?? ""),
    );
  }
  return rows;
}

function paths(command: DescribedCommand): string[] {
  return (command.subcommands ?? []).flatMap((child) => [
    child.path,
    ...paths(child),
  ]);
}

describe("command table of the CLI reference", () => {
  it("lists every command and no other", () => {
    const root: DescribedCommand = runDescribe().command;
    const rows = tableRows();

    expect([...rows.keys()].sort()).toEqual(
      (root.subcommands ?? []).map((command) => command.name).sort(),
    );
    expect([...rows.values()].flat().sort()).toEqual(paths(root).sort());
  }, 60_000);
});
