import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { retireSerena } from "./serena-retirement.js";

const { calls, answers, steps } = vi.hoisted(() => {
  const calls: string[] = [];
  const answers: Record<string, unknown> = {};
  /** Every step notes that it ran, and gives the answer of the test. */
  const steps = (...names: string[]) =>
    Object.fromEntries(
      names.map((name) => [
        name,
        () => {
          calls.push(name);
          return answers[name];
        },
      ]),
    );
  return { calls, answers, steps };
});

vi.mock("../io/serena-daemon/registry.js", () => ({
  serenaRegistryDirectories: () => ({ canonical: answers.folder }),
}));
vi.mock("../io/serena-daemon.js", () =>
  steps("reclaimIdleDaemons", "hasLiveRegisteredDaemons"),
);
vi.mock("../io/serena-adapter.js", () => steps("removeSerenaAdapter"));
vi.mock("../io/serena.js", () => steps("removeSerenaTrustedProjectPatterns"));
vi.mock("./serena-reaper-service.js", () =>
  steps("getSerenaReaperServicePresence", "uninstallSerenaReaperService"),
);
vi.mock("./serena-daemon-gc-service.js", () => ({
  ...steps("removeSerenaDaemonGcService"),
  daemonGcServicePath: () => answers.timer,
}));

let root: string;
let folder: string;
let timer: string;

beforeEach(() => {
  root = mkdtempSync(join(tmpdir(), "oma-serena-retirement-"));
  folder = join(root, "serena");
  timer = join(root, "timer");
  mkdirSync(folder);
  calls.length = 0;
  Object.assign(answers, {
    folder,
    timer,
    hasLiveRegisteredDaemons: false,
    removeSerenaAdapter: true,
    removeSerenaTrustedProjectPatterns: true,
    getSerenaReaperServicePresence: { installed: true },
    removeSerenaDaemonGcService: true,
  });
});
afterEach(() => rmSync(root, { recursive: true, force: true }));

describe("retireSerena", () => {
  it("takes away what OMA set up, and the timer that can be the caller last", () => {
    expect(retireSerena()).toHaveLength(4);
    expect(existsSync(folder)).toBe(false);
    expect(calls).toEqual([
      "reclaimIdleDaemons",
      "hasLiveRegisteredDaemons",
      "removeSerenaAdapter",
      "removeSerenaTrustedProjectPatterns",
      "getSerenaReaperServicePresence",
      "uninstallSerenaReaperService",
      "removeSerenaDaemonGcService",
    ]);
  });

  it("waits while an open session uses one of the servers", () => {
    answers.hasLiveRegisteredDaemons = true;

    expect(retireSerena()).toEqual([]);
    expect(existsSync(folder)).toBe(true);
    expect(calls).toEqual(["reclaimIdleDaemons", "hasLiveRegisteredDaemons"]);
  });

  it("asks for servers also when only the timer is left", () => {
    rmSync(folder, { recursive: true });
    writeFileSync(timer, "");
    answers.hasLiveRegisteredDaemons = true;

    expect(retireSerena()).toEqual([]);
  });

  it("leaves the settings of a Serena that OMA has not changed", () => {
    answers.removeSerenaAdapter = false;
    answers.getSerenaReaperServicePresence = { installed: false };
    answers.removeSerenaDaemonGcService = false;

    expect(retireSerena()).toEqual([]);
    expect(calls).not.toContain("removeSerenaTrustedProjectPatterns");
    expect(calls).not.toContain("uninstallSerenaReaperService");
  });

  it("starts nothing where OMA never ran a server", () => {
    rmSync(folder, { recursive: true });

    retireSerena();

    expect(calls).not.toContain("reclaimIdleDaemons");
  });
});
