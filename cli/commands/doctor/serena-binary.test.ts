import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
  probeSerenaBinary,
  SERENA_INSTALL_HINT,
  SERENA_UPGRADE_HINT,
} from "../../io/serena/binary.js";
import type { CLICheck } from "../../types/index.js";
import { checkSerenaBinary } from "./serena-binary.js";

const failedProbe = async (): Promise<CLICheck> => ({
  name: "serena",
  installed: false,
  installCmd: SERENA_INSTALL_HINT,
});

const probeReturning = (version: string) => async (): Promise<CLICheck> => ({
  name: "serena",
  installed: true,
  version,
  installCmd: SERENA_INSTALL_HINT,
});

describe("checkSerenaBinary", () => {
  it("reports serena on PATH as installed when the version probe does not finish", async () => {
    const check = await checkSerenaBinary({
      probe: failedProbe,
      find: () => "/Users/someone/.local/bin/serena",
    });

    expect(check.installed).toBe(true);
    expect(check.version).toBeUndefined();
    expect(check.replCompatible).toBeNull();
  });

  it.each(["", "unrecognized"])(
    "keeps an unparseable version unknown: %s",
    async (version) => {
      const check = await checkSerenaBinary({ probe: probeReturning(version) });
      expect(check.installed).toBe(true);
      expect(check.replCompatible).toBeNull();
      expect(check.installCmd).toBe(SERENA_INSTALL_HINT);
    },
  );

  it("reports serena missing when the probe fails and it is not on PATH", async () => {
    const check = await checkSerenaBinary({
      probe: failedProbe,
      find: () => undefined,
    });

    expect(check.installed).toBe(false);
    expect(check.replCompatible).toBe(false);
    expect(check.installCmd).toBe(SERENA_INSTALL_HINT);
  });

  it("keeps the probed version and accepts Serena v2", async () => {
    const check = await checkSerenaBinary({
      probe: probeReturning("Serena 2.1.0"),
      find: () => undefined,
    });

    expect(check).toMatchObject({
      installed: true,
      version: "Serena 2.1.0",
      replCompatible: true,
      installCmd: SERENA_INSTALL_HINT,
    });
  });

  it("points a pre-v2 Serena at the upgrade command", async () => {
    const check = await checkSerenaBinary({
      probe: probeReturning("serena-agent 1.5.3"),
      find: () => "/usr/local/bin/serena",
    });

    expect(check.installed).toBe(true);
    expect(check.replCompatible).toBe(false);
    expect(check.installCmd).toBe(SERENA_UPGRADE_HINT);
  });
});

// `oma update` called a Serena missing that `oma doctor` found.
describe.skipIf(process.platform === "win32")(
  "doctor and the check of install and update",
  () => {
    const dirs: string[] = [];

    /** Make PATH hold a `serena` with this script, or none at all. */
    function putOnPath(script?: string): string {
      const dir = mkdtempSync(join(tmpdir(), "oma-serena-path-"));
      dirs.push(dir);
      const path = join(dir, "serena");
      if (script !== undefined)
        writeFileSync(path, `#!/bin/sh\n${script}\n`, { mode: 0o755 });
      vi.stubEnv("PATH", dir);
      return path;
    }

    afterEach(() => {
      vi.unstubAllEnvs();
      for (const dir of dirs.splice(0))
        rmSync(dir, { recursive: true, force: true });
    });

    it("both read the version", async () => {
      putOnPath("echo 'Serena 2.1.0'");
      expect(probeSerenaBinary()).toEqual({
        status: "read",
        version: "Serena 2.1.0",
      });
      expect(await checkSerenaBinary()).toMatchObject({
        installed: true,
        version: "Serena 2.1.0",
        replCompatible: true,
      });
    });

    it("both find a Serena whose version check fails", async () => {
      const path = putOnPath("exit 1");
      expect(probeSerenaBinary()).toMatchObject({
        status: "unchecked",
        message: expect.stringContaining(`Serena is installed (${path})`),
      });
      expect(await checkSerenaBinary()).toMatchObject({
        installed: true,
        replCompatible: null,
      });
    });

    it("both miss a Serena that is not on PATH", async () => {
      putOnPath();
      expect(probeSerenaBinary()).toEqual({ status: "missing" });
      expect(await checkSerenaBinary()).toMatchObject({ installed: false });
    });
  },
);
