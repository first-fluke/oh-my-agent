import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { migrateAskBeforeScripts } from "./047-ask-before-scripts.js";

const state = vi.hoisted(() => ({ mode: "project", home: "" }));

vi.mock("../../platform/install-context.js", () => ({
  safeGetInstallMode: () => state.mode,
}));
vi.mock("node:os", async (importOriginal) => ({
  ...(await importOriginal<typeof import("node:os")>()),
  homedir: () => state.home,
}));

const SETTINGS = ".claude/settings.json";
const WRITTEN_BY_OMA = [
  "Bash(bun run:*)",
  "Bash(bunx tsx:*)",
  "Bash(git add:*)",
  "Bash(ls *)",
  "Bash(oma *)",
  "mcp__serena__*",
];

let root: string;

function write(path: string, text: string): void {
  const file = join(root, path);
  mkdirSync(dirname(file), { recursive: true });
  writeFileSync(file, text);
}
const allow = (rules: string[], path = SETTINGS) =>
  write(path, JSON.stringify({ permissions: { allow: rules } }));
const read = (path = SETTINGS) => readFileSync(join(root, path), "utf8");
const allowed = (path?: string) => JSON.parse(read(path)).permissions.allow;

beforeEach(() => {
  root = mkdtempSync(join(tmpdir(), "oma-ask-before-scripts-"));
  Object.assign(state, { mode: "project", home: join(root, "home") });
});
afterEach(() => rmSync(root, { recursive: true, force: true }));

describe("047-ask-before-scripts", () => {
  it("takes back the two entries that let any script run", () => {
    write(
      SETTINGS,
      JSON.stringify({
        model: "opus",
        permissions: {
          allow: ["Bash(npm test)", ...WRITTEN_BY_OMA],
          deny: ["Bash(rm *)"],
        },
      }),
    );

    expect(migrateAskBeforeScripts.up(root)).toHaveLength(1);

    expect(JSON.parse(read())).toEqual({
      model: "opus",
      permissions: {
        allow: ["Bash(npm test)", ...WRITTEN_BY_OMA.slice(2)],
        deny: ["Bash(rm *)"],
      },
    });
    expect(migrateAskBeforeScripts.up(root)).toEqual([]);
  });

  it("keeps one that the user allowed", () => {
    const own = ["Bash(git add:*)", "Bash(bun run:*)"];
    allow(own);

    expect(migrateAskBeforeScripts.up(root)).toEqual([]);
    expect(allowed()).toEqual(own);
  });

  it("changes nothing when OMA may not write for Claude Code", () => {
    allow(WRITTEN_BY_OMA);

    expect(migrateAskBeforeScripts.up(root, { vendors: ["codex"] })).toEqual(
      [],
    );
    expect(allowed()).toEqual(WRITTEN_BY_OMA);
  });

  it("leaves a missing and a broken settings file alone", () => {
    expect(migrateAskBeforeScripts.up(root)).toEqual([]);
    expect(existsSync(join(root, SETTINGS))).toBe(false);

    write(SETTINGS, "{ broken");
    expect(migrateAskBeforeScripts.up(root)).toEqual([]);
    expect(read()).toBe("{ broken");
  });

  it("looks into the home folder for an installation for all projects", () => {
    state.mode = "global";
    allow(WRITTEN_BY_OMA);
    allow(WRITTEN_BY_OMA, `home/${SETTINGS}`);

    expect(migrateAskBeforeScripts.up(root)).toHaveLength(1);
    expect(allowed(`home/${SETTINGS}`)).toEqual(WRITTEN_BY_OMA.slice(2));
    expect(allowed()).toEqual(WRITTEN_BY_OMA);
  });
});
