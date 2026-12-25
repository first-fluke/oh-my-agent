import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { placeOmaCode } from "../../__tests__/fake-oma-code.js";

const probe = vi.hoisted(() => ({
  checkCLI: vi.fn(async () => ({ name: "oma-code", installed: true })),
}));
vi.mock("./environment-checks.js", () => probe);

import { collectProviderCheck } from "./providers.js";

let root: string;

beforeEach(() => {
  root = mkdtempSync(join(tmpdir(), "oma-doctor-code-"));
  mkdirSync(join(root, ".agents"));
  writeFileSync(
    join(root, ".agents", "oma-config.yaml"),
    "providers:\n  code_intelligence: oma-code\n",
  );
  vi.stubEnv("OMA_HOME", join(root, "home"));
});
afterEach(() => {
  vi.unstubAllEnvs();
  vi.clearAllMocks();
  rmSync(root, { recursive: true, force: true });
});

const check = () =>
  collectProviderCheck(root, { provider: "agentmemory", reachable: true });

it("reports an installed oma-code without issues", async () => {
  const program = placeOmaCode(join(root, "home"));

  const report = await check();

  expect(probe.checkCLI).toHaveBeenCalledWith(
    "oma-code",
    program,
    expect.any(String),
  );
  expect(report.codeIntelligence).toMatchObject({
    provider: "oma-code",
    experimental: false,
    binaryAvailable: true,
  });
  expect(report.issues).toEqual([]);
});

it("reports one that is not installed, without starting anything", async () => {
  const report = await check();

  expect(probe.checkCLI).not.toHaveBeenCalled();
  expect(report.codeIntelligence.binaryAvailable).toBe(false);
  expect(report.issues).toEqual([expect.stringContaining("not installed")]);
});

it("reports a program that does not run", async () => {
  const program = placeOmaCode(join(root, "home"));
  probe.checkCLI.mockResolvedValueOnce({ name: "oma-code", installed: false });

  const report = await check();

  expect(report.codeIntelligence.binaryAvailable).toBe(false);
  expect(report.issues).toEqual([expect.stringContaining(program)]);
});
