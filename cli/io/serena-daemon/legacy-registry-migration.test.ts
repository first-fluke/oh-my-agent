import { createHash } from "node:crypto";
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  utimesSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { afterEach, beforeEach, expect, it } from "vitest";
import { reclaimIdleDaemons } from "../serena-daemon.js";
import { _setLegacySerenaMigrationDirsForTests } from "./legacy-registry-migration.js";
import { _setOmaStateDirForTests } from "./registry.js";

/** Above any real PID ceiling, so `process.kill(pid, 0)` reports ESRCH. */
const DEAD_PID = 2_147_483_646;

let home: string;
let legacy: string;
let destination: string;
let canonical: string;

function record(overrides: Record<string, unknown> = {}) {
  return {
    root: "/repo",
    context: "oma",
    port: 12_345,
    pid: DEAD_PID,
    startedAt: new Date().toISOString(),
    clients: [],
    ...overrides,
  };
}

function writeLegacyRegistry(records: Record<string, unknown>): void {
  writeFileSync(
    join(legacy, "serena-daemons.json"),
    `${JSON.stringify(records, null, 2)}\n`,
  );
}

/** The receipt the existing global service migration writes for this home. */
function receiptPath(): string {
  const key = createHash("sha256")
    .update(resolve(home))
    .digest("hex")
    .slice(0, 16);
  return join(
    destination,
    "state",
    "migrations",
    `services-${key}-serena.json`,
  );
}

/** One sweep with no process scan and no signalling. */
function sweep(): void {
  reclaimIdleDaemons(
    Date.now(),
    () => {},
    () => [],
  );
}

beforeEach(() => {
  home = mkdtempSync(join(tmpdir(), "oma-legacy-serena-"));
  legacy = join(home, ".config", "oma");
  destination = join(home, ".oma");
  canonical = join(destination, "state", "serena");
  mkdirSync(legacy, { recursive: true });
  mkdirSync(canonical, { recursive: true });
  _setOmaStateDirForTests(canonical, legacy);
  _setLegacySerenaMigrationDirsForTests({ legacy, canonical });
});

afterEach(() => {
  _setLegacySerenaMigrationDirsForTests(null);
  _setOmaStateDirForTests(null);
  rmSync(home, { recursive: true, force: true });
});

it("moves the legacy registry once nothing in it is alive", () => {
  writeLegacyRegistry({ "/repo::oma": record() });

  sweep();

  const copied = JSON.parse(
    readFileSync(join(canonical, "serena-daemons.json"), "utf8"),
  );
  expect(Object.keys(copied)).toEqual(["/repo::oma"]);
  // The legacy source is preserved, never moved out from under a reader.
  expect(existsSync(join(legacy, "serena-daemons.json"))).toBe(true);
  expect(JSON.parse(readFileSync(receiptPath(), "utf8"))).toMatchObject({
    version: 1,
    area: "serena",
    sourceHome: resolve(home),
    destinationHome: resolve(destination),
  });
});

it("defers the move while a legacy daemon is alive", () => {
  writeLegacyRegistry({ "/repo::oma": record({ pid: process.pid }) });

  sweep();

  expect(existsSync(join(canonical, "serena-daemons.json"))).toBe(false);
  expect(existsSync(receiptPath())).toBe(false);
});

it("defers the move while a legacy client is alive", () => {
  writeLegacyRegistry({
    "/repo::oma": record({ clients: [process.pid] }),
  });

  sweep();

  expect(existsSync(join(canonical, "serena-daemons.json"))).toBe(false);
  expect(existsSync(receiptPath())).toBe(false);
});

it("defers the move when the legacy registry cannot be inspected", () => {
  writeFileSync(join(legacy, "serena-daemons.json"), "{ not json");

  sweep();

  expect(existsSync(join(canonical, "serena-daemons.json"))).toBe(false);
  expect(existsSync(receiptPath())).toBe(false);
});

it("removes stale registry temp files and keeps fresh ones", () => {
  const stale = join(legacy, ".serena-daemons.json.tmp-1-2-0");
  const fresh = join(legacy, ".serena-daemons.json.tmp-3-4-0");
  const staleCanonical = join(canonical, ".serena-daemons.json.tmp-5-6-0");
  for (const file of [stale, fresh, staleCanonical])
    writeFileSync(file, "{}\n");
  const anHourAgo = Date.now() / 1000 - 3600;
  utimesSync(stale, anHourAgo, anHourAgo);
  utimesSync(staleCanonical, anHourAgo, anHourAgo);

  sweep();

  expect(existsSync(stale)).toBe(false);
  expect(existsSync(staleCanonical)).toBe(false);
  expect(existsSync(fresh)).toBe(true);
});
