import { fileURLToPath } from "node:url";
import { defineConfig } from "vitest/config";
import { isolateHome } from "./test/isolated-home.js";

// Forward slashes on every host: Vite's alias replacement is a plain string
// splice, and a win32 `C:\...\cli\` target followed by `io/chrome` is never
// resolved, so every "@cli/" import failed on Windows.
const CLI_DIR = fileURLToPath(new URL("./", import.meta.url)).replace(
  /\\/g,
  "/",
);

const GUARD = `${CLI_DIR}test/setup-real-machine-guard.ts`;
isolateHome(fileURLToPath(new URL("../../", import.meta.url)));

export default defineConfig({
  resolve: {
    alias: {
      // Mirror the "@cli/*" -> "./apps/cli/*" path alias from the root tsconfig so
      // tests resolve cross-slice imports the same way the build (bun build,
      // which reads tsconfig paths) does. The config lives in apps/cli/, so "@cli/"
      // maps to this directory.
      "@cli/": CLI_DIR,
    },
  },
  test: {
    setupFiles: [
      GUARD,
      "./test/setup-install-context.ts",
      "./test/setup-session-storage.ts",
      "./test/setup-orca-context.ts",
    ],
    // `--changed` runs the whole suite when one of these has changed. The
    // default takes every package.json and vitest.config.*, also those of the
    // projects in examples/, which no test here reads.
    forceRerunTriggers: [
      CLI_DIR.replace(/apps\/cli\/$/, "package.json"),
      `${CLI_DIR}package.json`,
      `${CLI_DIR}vitest.config.ts`,
    ],
    // The suite spawns many `bun cli.ts …` subprocesses (hook e2e, vendor
    // probes, install flows). Under full parallel load those routinely blow
    // vitest's 5s default even though they pass in isolation, so give every
    // test the headroom of the slowest spawn chain instead of per-file
    // overrides chasing whichever file flakes next.
    testTimeout: 60_000,
    // Same load problem at the other end of a worker's life: with the pool
    // saturated, a fork can need more than the 10s default to wind down, and
    // tinypool then reports "Timeout terminating forks worker" — an unhandled
    // error that fails a run in which every test passed (reproduced ~1 in 3
    // full runs locally, independent of the victim file's content).
    teardownTimeout: 30_000,
    projects: [
      {
        extends: true,
        test: { name: "main" },
      },
      {
        // Repo scripts (scripts/sns, scripts/utils) live outside apps/cli/ but are
        // first-party source with first-party tests, so they run in the same
        // vitest suite. They need the "@cli/" alias — scripts/utils/agent-spawn
        // reuses the cli's vendor resolution — but not the cli setup files,
        // which resolve relative to apps/cli/ and seed cli-only globals.
        // Vitest 5 made inline projects inherit the root config by default, so
        // opt out explicitly: inheriting would resolve the root setupFiles
        // against scripts/ (scripts/test/setup-*.ts) and fail every suite.
        extends: false,
        resolve: {
          alias: {
            "@cli/": CLI_DIR,
          },
        },
        test: {
          name: "scripts",
          root: fileURLToPath(new URL("../../scripts/", import.meta.url)),
          include: ["**/*.test.ts"],
          setupFiles: [GUARD],
          testTimeout: 60_000,
        },
      },
    ],
  },
});
