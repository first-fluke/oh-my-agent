import {
  mkdirSync,
  mkdtempSync,
  readFileSync,
  realpathSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { parse as parseToml } from "smol-toml";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { CliVendor } from "../types/index.js";
import { hostTrustSteps } from "./host-trust.js";

const fixture = vi.hoisted(() => ({ home: "" }));
vi.mock("node:os", async (original) => ({
  ...(await original<typeof import("node:os")>()),
  homedir: () => fixture.home,
}));

const HOOKS = JSON.stringify({
  hooks: {
    Stop: [
      { hooks: [{ type: "command", command: "'/x/oma-hook.sh' --vendor" }] },
    ],
  },
});

describe("hostTrustSteps", () => {
  let dir: string;
  let standard: string;
  let named: string;

  beforeEach(() => {
    dir = realpathSync(mkdtempSync(join(tmpdir(), "oma-host-trust-")));
    fixture.home = join(dir, "home");
    standard = join(fixture.home, ".codex");
    named = join(dir, "an other folder");
  });

  afterEach(() => {
    vi.unstubAllEnvs();
    rmSync(dir, { recursive: true, force: true });
  });

  const steps = (vendor: CliVendor, project: boolean) =>
    hostTrustSteps({
      root: dir,
      nativeRoot: project ? dir : fixture.home,
      project,
    }).filter((step) => step.vendor === vendor);
  const targets = (vendor: CliVendor, project: boolean) =>
    steps(vendor, project).map((step) => step.target);

  /** An account's folder whose skills are the ones of the standard folder. */
  function mirror(): void {
    mkdirSync(join(standard, "skills"), { recursive: true });
    mkdirSync(named);
    symlinkSync(join(standard, "skills"), join(named, "skills"), "junction");
    vi.stubEnv("CODEX_HOME", named);
  }

  const records = (folder: string): string[] => {
    const config = parseToml(
      readFileSync(join(folder, "config.toml"), "utf8"),
    ) as { hooks: { state: Record<string, unknown> } };
    return Object.keys(config.hooks.state);
  };

  it.each([true, false])(
    "writes one record for Codex, into the folder it reads (project: %s)",
    (project) => {
      expect(targets("codex", project)).toEqual([
        join(standard, "config.toml"),
      ]);
      vi.stubEnv("CODEX_HOME", named);
      expect(targets("codex", project)).toEqual([join(named, "config.toml")]);
    },
  );

  it("records the hooks.json of a mirror and the standard one, each beside it", () => {
    mirror();
    for (const folder of [standard, named])
      writeFileSync(join(folder, "hooks.json"), HOOKS);

    for (const step of steps("codex", false)) step.apply();

    for (const folder of [standard, named])
      expect(records(folder)).toEqual([
        `${join(folder, "hooks.json")}:stop:0:0`,
      ]);
  });

  it("records the hooks of a project in the config of the mirror", () => {
    mirror();
    const hooks = join(dir, ".codex", "hooks.json");
    mkdirSync(join(dir, ".codex"));
    writeFileSync(hooks, HOOKS);

    for (const step of steps("codex", true)) step.apply();

    expect(records(named)).toEqual([`${hooks}:stop:0:0`]);
    expect(targets("codex", true)).toEqual([join(named, "config.toml")]);
  });

  it.each([
    ["copilot", "COPILOT_HOME", "config.json"],
    ["grok", "GROK_HOME", "trusted_folders.toml"],
    ["kiro", "KIRO_HOME", "workspace-roots"],
    ["pi", "PI_CODING_AGENT_DIR", "trust.json"],
    ["qwen", "QWEN_HOME", "trustedFolders.json"],
  ] as const)("trusts a project where %s reads it", (vendor, name, file) => {
    vi.stubEnv(name, named);
    expect(targets(vendor, true)).toEqual([join(named, file)]);
    expect(targets(vendor, false)).toEqual([]);
  });
});
