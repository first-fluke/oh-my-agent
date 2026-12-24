#!/usr/bin/env node
// Run the actual Node entrypoint: source tests cannot catch unresolved requires
// left inside bundled UMD dependencies (jsonc-parser in CLI 14.0.0).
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
import { inspect } from "node:util";
import { BUNDLE_FILE } from "./write-bin-entry.mjs";

// Runtime checks against the real bundle; each throws a descriptive Error.
function invariant(condition, message) {
  if (!condition) throw new Error(message);
}

function invariantEqual(actual, expected, message) {
  if (!Object.is(actual, expected))
    throw new Error(
      `${message}: expected ${inspect(expected)}, got ${inspect(actual)}`,
    );
}

function invariantMatch(input, pattern, message) {
  if (!pattern.test(input))
    throw new Error(`${message} (expected ${pattern}):\n${input}`);
}

function invariantNoMatch(input, pattern, message) {
  if (pattern.test(input))
    throw new Error(`${message} (unexpected ${pattern}):\n${input}`);
}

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
invariant(existsSync(bundle), `missing CLI bundle next to entry: ${bundle}`);
invariantMatch(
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
  invariantEqual(
    result.status,
    0,
    `${label} failed (${result.signal ?? result.status}):\n${result.stderr}\n${result.stdout}`,
  );
  if (args[0] === "--version") {
    invariantEqual(result.stdout.trim(), version, `${label}: stale bundle`);
  } else {
    invariantMatch(result.stdout, /Usage:/, `${label}: missing help output`);
    invariantMatch(result.stdout, /update/, `${label}: missing update command`);
  }
  console.log(`${label} OK`);
}

// The second command of the package. Without the program that it stands for, a
// host still gets a server from it.
const omaCode = join(dirname(entry), "oma-code.js");
const nowhere = join(tmpdir(), "oma-bundle-nowhere");
const reply = spawnSync(process.execPath, [omaCode, "mcp"], {
  encoding: "utf8",
  timeout: 30_000,
  env: { ...process.env, OMA_HOME: nowhere, OMA_CODE_BIN: "" },
  input: '{"id": 1, "method": "tools/call"}\n',
});
if (reply.error) throw reply.error;
invariantMatch(
  reply.stdout,
  /oma code install/,
  `oma-code mcp must answer without the program:\n${reply.stderr}`,
);
invariantMatch(
  readFileSync(omaCode, "utf8"),
  /^#!\/usr\/bin\/env node\n/,
  `${omaCode} must start with Node`,
);
console.log("CLI bundle oma-code mcp OK");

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
  invariantEqual(
    result.status,
    1,
    `CLI bundle update must reject a missing install:\n${output}`,
  );
  invariantMatch(
    output,
    /oh-my-agent is not installed in this project/,
    "CLI bundle update must report the missing install",
  );
  invariantNoMatch(
    output,
    /Usage:/,
    "CLI bundle update must not fall back to group help",
  );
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
  invariantEqual(init.status, 0, `git init failed:\n${init.stderr}`);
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
    throw new Error(
      `CLI bundle verify agent printed no JSON report:\n${output}`,
    );
  }
  const smells = report.checks?.find((check) => check.name === "Test Smells");
  invariantEqual(
    smells?.status,
    "fail",
    `CLI bundle must parse changed tests with oxc-parser:\n${output}`,
  );
  invariantMatch(
    smells.message,
    /sample\.test\.ts:1: JS001/,
    "CLI bundle Test Smells must report the planted JS001 smell",
  );
  console.log("CLI bundle verify agent Test Smells (oxc-parser) OK");
} finally {
  rmSync(workspace, { recursive: true, force: true });
}
