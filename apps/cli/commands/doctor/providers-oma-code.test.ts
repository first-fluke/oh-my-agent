import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  answeringOmaCode,
  placeOmaCode,
} from "../../__tests__/fake-oma-code.js";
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
  rmSync(root, { recursive: true, force: true });
});

const check = () =>
  collectProviderCheck(root, { provider: "agentmemory", reachable: true });

// Windows starts no script by its first line.
describe.skipIf(process.platform === "win32")("a program that answers", () => {
  it("is reported with its languages, and one it cannot check is no issue", async () => {
    const engines = [
      { language: "python", engine: "ty", version: "0.0.40", ready: true },
      { language: "dart", engine: "dart", ready: false, message: "no SDK" },
    ];
    const asked = answeringOmaCode(root, {
      status: { status: "complete", result: { version: "0.1.0", engines } },
    });

    const report = await check();

    expect(asked()).toMatchObject([
      { args: ["ask", "--project", root], question: { operation: "status" } },
    ]);
    expect(report.codeIntelligence).toMatchObject({
      provider: "oma-code",
      experimental: false,
      binaryAvailable: true,
      languages: engines,
    });
    expect(report.issues).toEqual([]);
  });

  it("is reported with the reason of a refusal", async () => {
    answeringOmaCode(root, {
      status: { status: "refused", message: "too little memory" },
    });

    const report = await check();

    expect(report.codeIntelligence.binaryAvailable).toBe(false);
    expect(report.issues).toEqual([
      expect.stringContaining("too little memory"),
    ]);
  });
});

it("reports one that is not installed", async () => {
  const report = await check();

  expect(report.codeIntelligence.binaryAvailable).toBe(false);
  expect(report.issues).toEqual([expect.stringContaining("not installed")]);
});

it("reports a program that does not run", async () => {
  const program = placeOmaCode(join(root, "home"));

  const report = await check();

  expect(report.codeIntelligence.binaryAvailable).toBe(false);
  expect(report.issues).toEqual([expect.stringContaining(program)]);
});
