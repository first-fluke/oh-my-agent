import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { setInstallContext } from "../platform/install-context.js";
import { installCommand, settingsFile } from "./install-mode-text.js";

const fixture = vi.hoisted(() => ({ home: "/unused-fixture-home" }));
vi.mock("node:os", async (original) => ({
  ...(await original<typeof import("node:os")>()),
  homedir: () => fixture.home,
}));

describe("the texts of an installation", () => {
  let home: string;

  beforeEach(() => {
    home = mkdtempSync(join(tmpdir(), "oma-mode-text-"));
    fixture.home = home;
    vi.stubEnv("OMA_HOME", join(home, ".oma"));
  });

  afterEach(() => {
    vi.unstubAllEnvs();
    rmSync(home, { recursive: true, force: true });
  });

  it("stays as it is in a project", () => {
    expect(settingsFile()).toBe(".agents/oma-config.yaml");
    expect(installCommand("oma link")).toBe("oma link");
  });

  it("names the settings of the OMA home and adds --global in a global one", () => {
    setInstallContext({ mode: "global", installRoot: join(home, ".oma") });

    expect(settingsFile()).toBe(
      join("~", ".oma", ".agents", "oma-config.yaml"),
    );
    expect(installCommand("oma link")).toBe("oma link --global");
  });
});
