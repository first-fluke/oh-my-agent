import { describe, expect, it } from "vitest";
import {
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
