#!/usr/bin/env node
// Run the actual Node entrypoint: source tests cannot catch unresolved requires
// left inside bundled UMD dependencies (jsonc-parser in CLI 14.0.0).
import { spawnSync } from "node:child_process";
import {
  cpSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { inspect } from "node:util";
import { BUNDLE_FILE, HOOK_BUNDLE_FILE } from "./write-bin-entry.mjs";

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

// A hook starts on every event of an agent and reads a bundle of its own. That
// bundle stays small, needs no other, and answers as the whole CLI does.
const hookBundle = join(dirname(entry), HOOK_BUNDLE_FILE);
invariant(existsSync(hookBundle), `missing hook bundle: ${hookBundle}`);

// Neither workspace links nor repository sources ship in the npm tarball.
for (const file of [bundle, hookBundle]) {
  invariantNoMatch(
    readFileSync(file, "utf8"),
    /(?:from\s*|(?:import|require)\s*\(\s*|import\s*)["'](?:@oma\/|(?:\.\.\/)+packages\/)/,
    `${file} has a runtime import of a private workspace`,
  );
}

// A quarter above the size of the bundle when the limit was set.
const HOOK_BUNDLE_LIMIT = 920_000;
const hookBytes = statSync(hookBundle).size;
invariant(
  hookBytes <= HOOK_BUNDLE_LIMIT,
  `${hookBundle} has ${hookBytes} bytes and may have ${HOOK_BUNDLE_LIMIT}: every hook of every agent reads all of it. Something large is now imported under apps/cli/cli-hook.ts. Build that file as the build script of package.json does, with --metafile-md=hook.md, find the new input and keep it out of the hooks. Raise HOOK_BUNDLE_LIMIT in apps/cli/scripts/check-bundle.mjs only when the hooks need it.`,
);
console.log(`CLI hook bundle size OK (${hookBytes} bytes)`);

const toolCall = {
  hook_event_name: "PreToolUse",
  tool_name: "Bash",
  tool_input: { command: "git add .env" },
};
const hookCases = [
  {
    args: ["run", "--vendor", "claude", "--event", "PreToolUse"],
    payload: toolCall,
    answer: /scm-guard/,
  },
  {
    args: ["run", "--vendor", "claude", "--event", "UserPromptSubmit"],
    payload: { prompt: "ultrawork this" },
    answer: /ULTRAWORK/,
  },
  {
    args: ["run", "--vendor", "claude", "--event", "Stop"],
    payload: { hook_event_name: "Stop" },
    answer: /ULTRAWORK/,
  },
  {
    args: ["run", "--vendor", "opencode", "--event", "PreToolUse", "--raw"],
    payload: toolCall,
    answer: /scm-guard/,
  },
  {
    args: ["script", "--vendor", "opencode", "--script", "scm-guard.ts"],
    payload: toolCall,
    answer: /scm-guard/,
  },
];
// These have nothing to do with a host.
const otherCases = [
  { args: ["--help"], answer: /Usage:/ },
  {
    args: ["run", "--vendor", "claude", "--event", "Stop", "--nope"],
    answer: /unknown option '--nope'/,
  },
];

// The copy stands beside the real folder, so that it finds the same
// node_modules. Its bundle of the whole CLI cannot be loaded at first. To
// compare, the bundle of the hooks then has nothing in it, and the same calls
// reach the whole CLI.
const copy = mkdtempSync(join(dirname(entry), "..", ".hook-check-"));
const scratch = mkdtempSync(join(tmpdir(), "oma-bundle-hooks-"));
try {
  cpSync(entry, join(copy, basename(entry)));
  writeFileSync(
    join(copy, BUNDLE_FILE),
    'throw new Error("a hook loaded the bundle of the whole CLI");\n',
  );

  const project = join(scratch, "project");
  const home = join(scratch, "home");
  const env = {
    ...process.env,
    HOME: home,
    USERPROFILE: home,
    OMA_HOME: join(home, ".oma"),
    OMA_SKIP_VERSION_CHECK: "1",
  };
  for (const name of [
    "CLAUDE_CONFIG_DIR",
    "CLAUDE_PROJECT_DIR",
    "CODEX_HOME",
    "GEMINI_CONFIG_DIR",
    "GROK_HOME",
    "OMA_HOOK_BRIDGE_DIR",
    "OMA_HOOK_GLOBAL",
    "OMA_STATE_HOME",
    // A session of Orca waits for its workers and never blocks a stop.
    "ORCA_CLI_COMMAND",
    "ORCA_TERMINAL_HANDLE",
  ])
    delete env[name];

  // The answer of the copy, from a project and a home that are new.
  const answerOf = ({ args, payload }) => {
    rmSync(project, { recursive: true, force: true });
    rmSync(home, { recursive: true, force: true });
    mkdirSync(join(project, ".agents", "state"), { recursive: true });
    mkdirSync(home);
    spawnSync("git", ["init", "--quiet"], { cwd: project });
    writeFileSync(
      join(project, ".agents", "state", "ultrawork-state-check.json"),
      JSON.stringify({
        workflow: "ultrawork",
        sessionId: "check",
        activatedAt: new Date().toISOString(),
        reinforcementCount: 0,
      }),
    );
    const script = join(copy, basename(entry));
    const result = spawnSync(process.execPath, [script, "hook", ...args], {
      cwd: project,
      encoding: "utf8",
      timeout: 30_000,
      env,
      input: payload
        ? JSON.stringify({ ...payload, cwd: project, session_id: "check" })
        : "",
    });
    if (result.error) throw result.error;
    // Each run makes its own session number and times.
    return `exit ${result.status}\n${result.stdout}\n${result.stderr}`
      .replace(/\d{4}-\d{2}-\d{2}_[\w-]{16}/g, "<sid>")
      .replace(/\d{4}-\d{2}-\d{2}T[\d:.]+Z/g, "<time>");
  };

  cpSync(hookBundle, join(copy, HOOK_BUNDLE_FILE));
  const own = hookCases.map(answerOf);

  // The HTTP client and Node's network modules wait for a request
  // (apps/cli/io/http.ts). A hook that sends none must not load them.
  const probe = join(scratch, "loaded.cjs");
  const loaded = join(scratch, "loaded.txt");
  writeFileSync(
    probe,
    `process.on("exit", () => require("node:fs").writeFileSync(${JSON.stringify(loaded)}, process.moduleLoadList.join("\\n")));\n`,
  );
  const probed = spawnSync(
    process.execPath,
    [
      "--require",
      probe,
      join(copy, basename(entry)),
      "hook",
      ...hookCases[0].args,
    ],
    {
      cwd: project,
      encoding: "utf8",
      timeout: 30_000,
      env,
      input: JSON.stringify({ ...toolCall, cwd: project, session_id: "check" }),
    },
  );
  if (probed.error) throw probed.error;
  invariantNoMatch(
    readFileSync(loaded, "utf8"),
    /^NativeModule (http|https|http2|tls)$/m,
    "a hook loads Node's network modules at start. Something imports them, or axios, at the top of a file under apps/cli/cli-hook.ts; load them where the request is made, as apps/cli/io/http.ts does",
  );
  console.log("CLI hook bundle loads no network modules OK");

  cpSync(bundle, join(copy, BUNDLE_FILE));
  for (const other of otherCases) {
    const label = `CLI bundle hook ${other.args.join(" ")}`;
    invariantMatch(answerOf(other), other.answer, `${label}: wrong answer`);
    console.log(`${label} OK`);
  }

  writeFileSync(join(copy, HOOK_BUNDLE_FILE), "");
  const whole = hookCases.map(answerOf);
  for (const [index, { args, answer }] of hookCases.entries()) {
    const label = `CLI hook bundle hook ${args.join(" ")}`;
    invariantMatch(own[index], answer, `${label}: wrong answer`);
    invariantEqual(
      own[index],
      whole[index],
      `${label}: the two bundles answer differently`,
    );
    console.log(`${label} OK`);
  }
} finally {
  rmSync(copy, { recursive: true, force: true });
  rmSync(scratch, { recursive: true, force: true });
}

// The HTTP client is loaded at the first request, so a bundle that cannot load
// it starts well and fails at the first download. Ask a closed port.
const offline = mkdtempSync(join(tmpdir(), "oma-bundle-request-"));
try {
  const result = spawnSync(
    process.execPath,
    [entry, "memory", "status", "--json"],
    {
      cwd: offline,
      encoding: "utf8",
      timeout: 30_000,
      env: {
        ...process.env,
        HOME: offline,
        USERPROFILE: offline,
        OMA_HOME: offline,
        OMA_SKIP_VERSION_CHECK: "1",
        OMA_NO_AGENTMEMORY: "",
        AGENTMEMORY_URL: "http://127.0.0.1:1",
        NO_PROXY: "127.0.0.1",
        no_proxy: "127.0.0.1",
      },
    },
  );
  if (result.error) throw result.error;
  invariantMatch(
    result.stdout,
    /ECONNREFUSED|timeout of \d+ms exceeded/,
    `CLI bundle must be able to send a request:\n${result.stderr}`,
  );
  console.log("CLI bundle HTTP request OK");
} finally {
  rmSync(offline, { recursive: true, force: true });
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
