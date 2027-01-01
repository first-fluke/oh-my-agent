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
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { parse } from "yaml";
import { migrateJudgeRole } from "./048-judge-role.js";
import { REGISTERED_MIGRATIONS } from "./index.js";

const CONFIG = ".agents/oma-config.yaml";
const LOCAL = ".agents/oma-config.local.yaml";

let root: string;

function write(path: string, text: string): void {
  const file = join(root, path);
  mkdirSync(dirname(file), { recursive: true });
  writeFileSync(file, text);
}
const read = (path = CONFIG) => readFileSync(join(root, path), "utf8");

beforeEach(() => {
  root = mkdtempSync(join(tmpdir(), "oma-judge-role-"));
});
afterEach(() => rmSync(root, { recursive: true, force: true }));

describe("048-judge-role", () => {
  it("is registered", () => {
    expect(REGISTERED_MIGRATIONS).toContain(migrateJudgeRole);
  });

  it("gives the judge the settings of agents.qa, in both config files", () => {
    // Longer than the 80 columns at which the YAML writer folds by default.
    const longLine =
      "review_note: Ask the security team before a change to the login, the payments or the export of user data.";
    write(
      CONFIG,
      [
        "# my project",
        "model_preset: auto",
        longLine,
        "agents:",
        "  qa:",
        "    model: openai/gpt-6.1-terra",
        "    effort: high",
        "",
      ].join("\n"),
    );
    write(LOCAL, "agents:\n  qa: { effort: medium }\n");

    expect(migrateJudgeRole.up(root)).toHaveLength(2);

    expect(read()).toContain("# my project");
    expect(read().split("\n")).toContain(longLine);
    expect(parse(read()).agents).toEqual({
      qa: { model: "openai/gpt-6.1-terra", effort: "high" },
      judge: { model: "openai/gpt-6.1-terra", effort: "high" },
    });
    expect(parse(read(LOCAL)).agents.judge).toEqual({ effort: "medium" });
    expect(migrateJudgeRole.up(root)).toEqual([]);
  });

  it("keeps an entry that the user set for the judge", () => {
    const config =
      "agents:\n  qa: { effort: low }\n  judge: { effort: high }\n";
    write(CONFIG, config);

    expect(migrateJudgeRole.up(root)).toEqual([]);
    expect(read()).toBe(config);
  });

  it("does nothing once the role is installed", () => {
    const config = "agents:\n  qa: { effort: low }\n";
    write(CONFIG, config);
    write(".agents/agents/judge.md", "---\nname: judge\n---\n");

    expect(migrateJudgeRole.up(root)).toEqual([]);
    expect(read()).toBe(config);
  });

  it("leaves a config without agents.qa as it is, and writes none", () => {
    const config = "model_preset: auto\nagents:\n  eval:\n    model: x/y\n";
    write(CONFIG, config);

    expect(migrateJudgeRole.up(root)).toEqual([]);
    expect(read()).toBe(config);
    expect(existsSync(join(root, LOCAL))).toBe(false);
  });
});
