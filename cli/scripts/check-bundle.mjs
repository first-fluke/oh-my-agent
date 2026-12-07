#!/usr/bin/env node
// Run the actual Node entrypoint: source tests cannot catch unresolved requires
// left inside bundled UMD dependencies (jsonc-parser in CLI 14.0.0).
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import {
  existsSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { BUNDLE_FILE } from "./write-bin-entry.mjs";

const entry = process.argv[2]
  ? resolve(process.argv[2])
  : fileURLToPath(new URL("../bin/cli.js", import.meta.url));
const { version } = JSON.parse(
  readFileSync(new URL("../package.json", import.meta.url), "utf8"),
);

// The entry must stay the compile-cache loader in front of the bundle
// (scripts/write-bin-entry.mjs). Shipping the bundle itself as the entry still
// runs, but silently drops the cache that keeps hook startup cheap.
const bundle = join(dirname(entry), BUNDLE_FILE);
assert.ok(existsSync(bundle), `missing CLI bundle next to entry: ${bundle}`);
assert.match(
  readFileSync(entry, "utf8"),
  /enableCompileCache/,
  `${entry} is not the compile-cache loader`,
);

for (const args of [["--version"], ["--help"], ["update", "--help"]]) {
  const result = spawnSync(process.execPath, [entry, ...args], {
    encoding: "utf8",
    timeout: 30_000,
    env: { ...process.env, OMA_SKIP_VERSION_CHECK: "1" },
  });
  const label = `CLI bundle ${args.join(" ")}`;
  if (result.error) throw result.error;
  assert.equal(
    result.status,
    0,
    `${label} failed (${result.signal ?? result.status}):\n${result.stderr}\n${result.stdout}`,
  );
  if (args[0] === "--version") {
    assert.equal(result.stdout.trim(), version, `${label}: stale bundle`);
  } else {
    assert.match(result.stdout, /Usage:/, `${label}: missing help output`);
    assert.match(result.stdout, /update/, `${label}: missing update command`);
  }
  console.log(`${label} OK`);
}

// A missing installation must reach update's own validation, not group help.
// Use an isolated cwd/home so this never updates a user's project or downloads.
const root = mkdtempSync(join(tmpdir(), "oma-bundle-update-"));
try {
  const result = spawnSync(process.execPath, [entry, "update"], {
    cwd: root,
    encoding: "utf8",
    timeout: 30_000,
    env: {
      ...process.env,
      OMA_HOME: root,
      OMA_INSTALL_GLOBAL: "0",
      OMA_SKIP_VERSION_CHECK: "1",
      OMA_YES: "1",
      CI: "true",
    },
  });
  if (result.error) throw result.error;
  const output = `${result.stdout}\n${result.stderr}`;
  assert.equal(
    result.status,
    1,
    `CLI bundle update must reject a missing install:\n${output}`,
  );
  assert.match(output, /oh-my-agent is not installed in this project/);
  assert.doesNotMatch(output, /Usage:/);
  console.log("CLI bundle update default action OK");
} finally {
  rmSync(root, { recursive: true, force: true });
}

// oxc-parser is a native module kept outside the bundle (--external). A bundle
// that cannot resolve it at runtime still exits cleanly but reports every
// changed JS/TS test as unchecked, so drive the real check through the entry.
const workspace = mkdtempSync(join(tmpdir(), "oma-bundle-test-smells-"));
try {
  const init = spawnSync("git", ["init", "--quiet"], {
    cwd: workspace,
    encoding: "utf8",
  });
  if (init.error) throw init.error;
  assert.equal(init.status, 0, `git init failed:\n${init.stderr}`);
  writeFileSync(
    join(workspace, "sample.test.ts"),
    'it("runs", () => {\n  run();\n});\n',
  );
  const result = spawnSync(
    process.execPath,
    [entry, "verify", "agent", "qa", "-w", workspace, "--json"],
    {
      cwd: workspace,
      encoding: "utf8",
      timeout: 30_000,
      env: {
        ...process.env,
        OMA_HOME: workspace,
        OMA_SKIP_VERSION_CHECK: "1",
        CI: "true",
      },
    },
  );
  if (result.error) throw result.error;
  const output = `${result.stdout}\n${result.stderr}`;
  let report;
  try {
    report = JSON.parse(result.stdout);
  } catch {
    assert.fail(`CLI bundle verify agent printed no JSON report:\n${output}`);
  }
  const smells = report.checks?.find((check) => check.name === "Test Smells");
  assert.equal(
    smells?.status,
    "fail",
    `CLI bundle must parse changed tests with oxc-parser:\n${output}`,
  );
  assert.match(smells.message, /sample\.test\.ts:1: JS001/);
  console.log("CLI bundle verify agent Test Smells (oxc-parser) OK");
} finally {
  rmSync(workspace, { recursive: true, force: true });
}
