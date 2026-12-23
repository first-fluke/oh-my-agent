import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, expect, it } from "vitest";
import { daemonLifecycleEnv } from "./lifecycle-env.js";
import {
  _setOmaStateDirForTests,
  daemonKey,
  daemonRegistryPath,
} from "./registry.js";

let root: string;
beforeEach(() => {
  root = mkdtempSync(join(tmpdir(), "oma-lifecycle-"));
  mkdirSync(join(root, ".agents"));
  mkdirSync(join(root, ".git"));
  _setOmaStateDirForTests(join(root, "state"));
});
afterEach(() => {
  _setOmaStateDirForTests(null);
  rmSync(root, { recursive: true, force: true });
});

function lifecycle(config: string): unknown {
  writeFileSync(join(root, ".agents", "oma-config.yaml"), config);
  const env = daemonLifecycleEnv(12345, root, "oma", "repl");
  return JSON.parse(env.OMA_SERENA_DAEMON ?? "");
}

it("names the daemon's clients, its project and the default idle limits", () => {
  expect(lifecycle("language: en\n")).toEqual({
    registry: daemonRegistryPath(),
    key: daemonKey(root, "oma", "repl"),
    port: 12345,
    client: process.pid,
    projectPaths: [root, join(root, ".git")],
    idleSeconds: 900,
    languageServerIdleSeconds: 300,
  });
});

it("reads the idle limits, with 0 turning one off", () => {
  expect(
    lifecycle(
      "serena:\n  idle_minutes: 60\n  language_server_idle_minutes: 0\n",
    ),
  ).toMatchObject({ idleSeconds: 3600, languageServerIdleSeconds: 0 });
  expect(
    lifecycle(
      "serena:\n  idle_minutes: -1\n  language_server_idle_minutes: soon\n",
    ),
  ).toMatchObject({ idleSeconds: 900, languageServerIdleSeconds: 300 });
});
