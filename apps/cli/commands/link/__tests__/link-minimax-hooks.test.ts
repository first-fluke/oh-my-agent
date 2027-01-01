import {
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { stripVTControlCharacters } from "node:util";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { setInstallContext } from "../../../platform/install-context.js";
import { link } from "../run.js";

const fixture = vi.hoisted(() => ({ home: "/unused-fixture-home" }));
vi.mock("node:os", async (original) => ({
  ...(await original<typeof import("node:os")>()),
  homedir: () => fixture.home,
}));

describe("link for MiniMax Code", () => {
  let scratch: string;
  let root: string;

  beforeEach(() => {
    scratch = mkdtempSync(join(tmpdir(), "oma-link-minimax-"));
    fixture.home = join(scratch, "home");
    root = join(scratch, "project");
    mkdirSync(fixture.home);
    mkdirSync(join(root, ".agents"), { recursive: true });
    writeFileSync(
      join(root, ".agents", "oma-config.yaml"),
      "language: en\nvendors: [minimax]\n",
    );
    setInstallContext({ mode: "project", installRoot: root });
  });

  afterEach(() => {
    vi.restoreAllMocks();
    rmSync(scratch, { recursive: true, force: true });
  });

  /** What it prints about MiniMax Code for `oma install` and `oma update`. */
  function quietRun(): string[] {
    const log = vi.spyOn(console, "log").mockImplementation(() => {});
    log.mockClear();
    link({ root, quiet: true });
    return log.mock.calls
      .map(([line]) => stripVTControlCharacters(String(line)))
      .filter((line) => line.includes("minimax"));
  }

  it("says also in a quiet run that changed project hooks are off", () => {
    const hooks = join(root, ".minimax", "hooks.json");
    const hint = `⚠ minimax: hooks written to ${hooks} — project hooks stay disabled until you activate them in mcode's hook settings`;

    expect(quietRun()).toEqual([hint]);
    expect(quietRun()).toEqual([]);

    // The command of an earlier release.
    const text = readFileSync(hooks, "utf-8");
    writeFileSync(
      hooks,
      text.replaceAll("$MINIMAX", () => "$$MINIMAX"),
    );
    expect(quietRun()).toEqual([hint]);
    expect(readFileSync(hooks, "utf-8")).toBe(text);
  });
});
