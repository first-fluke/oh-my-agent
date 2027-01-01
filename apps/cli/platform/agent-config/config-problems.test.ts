import {
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, describe, expect, it } from "vitest";
import { parse } from "yaml";
import { collectConfigProblems } from "./config-problems.js";
import { findConfigProblems } from "./schemas.js";

const template = readFileSync(
  fileURLToPath(
    new URL("../../../../.agents/oma-config.yaml", import.meta.url),
  ),
  "utf-8",
);

describe("findConfigProblems", () => {
  it("accepts the shipped template", () => {
    expect(findConfigProblems(parse(template))).toEqual([]);
  });

  it("knows every key the template documents in a comment", () => {
    const keys = [...template.matchAll(/^# ([a-z_]+):(?: |$)/gm)].map(
      (match) => match[1],
    );
    expect(keys).toContain("timezone");
    const unknown = keys.filter((key) =>
      findConfigProblems({ [String(key)]: "" }).some((problem) =>
        problem.includes("not a setting"),
      ),
    );
    expect(unknown).toEqual([]);
  });

  it.each([
    [{ langauge: "ko" }, "langauge is not a setting of oma"],
    [{ docs: { auto_verfy: true } }, "docs.auto_verfy is not a setting of oma"],
    [{ telemetry: "no" }, "telemetry: "],
    [{ vendors: ["claude", "cluade"] }, 'oma has no host named "cluade"'],
    [{ agents: { backend: { effort: "hgih" } } }, "agents.backend.effort: "],
  ])("names the problem in %j", (config, problem) => {
    expect(findConfigProblems(config)).toEqual([
      expect.stringContaining(problem),
    ]);
  });

  it.each([
    { agents: { backend: { effort: "high" } } },
    { agents: { "my-agent": { model: "openai/gpt-5.4" } } },
    { custom_presets: { mine: {} }, diagram: {}, default_cli: "claude" },
    { docs: null, vendors: { pi: { command: "pi" } } },
    { serena: { mode: "stdio" }, serena_reaper: null },
    {},
    null,
  ])("accepts %j", (config) => {
    expect(findConfigProblems(config)).toEqual([]);
  });
});

describe("collectConfigProblems", () => {
  let root = "";
  afterEach(() => rmSync(root, { recursive: true, force: true }));

  it("names the file that holds the typo", () => {
    root = mkdtempSync(join(tmpdir(), "oma-config-problems-"));
    mkdirSync(join(root, ".agents"));
    writeFileSync(
      join(root, ".agents", "oma-config.yaml"),
      "language: en\nmodel_preset: auto\n",
    );
    writeFileSync(
      join(root, ".agents", "oma-config.local.yaml"),
      "modle_preset: claude\n",
    );

    expect(
      collectConfigProblems(root, { OMA_HOME: join(root, "home") }),
    ).toEqual(["oma-config.local.yaml: modle_preset is not a setting of oma"]);
  });
});
