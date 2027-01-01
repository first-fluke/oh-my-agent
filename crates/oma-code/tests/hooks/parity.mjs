// Run with bun parity.mjs <path-to-oma-code> [workers] [--foreground].
// Every call runs twice with the same stdin, cwd, environment and previous
// events. The Rust child gets a stand-in for the CLI that only echoes its
// arguments and stdin. The real hook runs next, even if Rust said to skip it.
// Thus only the TypeScript handler advances the state of each scenario.
import assert from "node:assert/strict";
import { execFileSync, execSync, spawn } from "node:child_process";
import { createHash } from "node:crypto";
import fs from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { onlyReads } from "../../../../.agents/hooks/core/reading-command.ts";
import { CONFIGS, scenarios, shell } from "./scenarios.mjs";
import { writes } from "./writes.mjs";
import { foreground } from "./foreground.mjs";

assert(process.argv[2], "Expected the path to oma-code");
const binary = fs.realpathSync(process.argv[2]);
// Resolve the executable even where a version manager supplies a .cmd shim.
const node = execSync("node -p process.execPath", { encoding: "utf8" }).trim();
const workers = Number(process.argv[3] ?? 4);
assert(Number.isInteger(workers) && workers > 0);
const repo = resolve(import.meta.dir, "../../../..");
const pin = JSON.parse(fs.readFileSync(join(repo, ".agents/hooks/core/oma-code.json"))).versions[
  "oma-code"
];
const pinned = execFileSync(binary, ["--version"], { encoding: "utf8" }).trim() === "oma-code " + pin;
const work = fs.mkdtempSync(join(fs.realpathSync.native(tmpdir()), "oma-hook-parity-"));
const template = join(work, "template");
const cli = join(work, "bin", "cli.js");
const entry = join(work, "hook.mjs");
const answers = join(work, process.platform === "win32" ? "answers.exe" : "answers");
const clean = Object.fromEntries(
  Object.entries(process.env).filter(
    ([name]) =>
      !/^(?:CLAUDE|ORCA|OMA|NODE_|AGENTMEMORY|MCP|CODEX|COPILOT|CURSOR|GROK|QWEN|QODER|KIRO|GEMINI|AGY|ANTIGRAVITY|MINIMAX|KIMI|GIT_)/i.test(
        name,
      ),
  ),
);

function write(file, text) {
  fs.mkdirSync(dirname(file), { recursive: true });
  fs.writeFileSync(file, text);
}

async function fixtures() {
  execFileSync("rustc", ["--edition=2024", join(import.meta.dir, "answers.rs"), "-o", answers]);
  write(
    join(work, "package.json"),
    JSON.stringify({
      name: "oh-my-agent",
      version: JSON.parse(fs.readFileSync(join(repo, "apps/cli/package.json"))).version,
      omaHookProtocol: 2,
      omaHookCodeVersion: pin,
    }),
  );
  write(
    cli,
    'process.stdout.write(JSON.stringify([process.argv.slice(2), require("node:fs").readFileSync(0).toString("base64")]));',
  );
  const result = await Bun.build({
    entrypoints: [join(repo, "apps/cli/cli-hook.ts")],
    target: "node",
    external: ["@napi-rs/keyring", "jsonc-parser", "oxc-parser"],
  });
  if (!result.success) throw new AggregateError(result.logs, "Cannot load hook");
  assert.equal(result.outputs.length, 1);
  write(join(work, "cli-hook.mjs"), await result.outputs[0].text());
  write(
    entry,
    'import { runInstalledHook } from "./cli-hook.mjs";\nif (!await runInstalledHook(process.argv.slice(3))) throw Error("Unexpected hook arguments");\n',
  );

  const put = (name, text) => write(join(template, name), text);
  put("cart.ts", "export const total: number = 1;\n");
  put("src/a.ts", "export const a = 1;\n");
  put("README.md", "# Shop\n");
  put(".gitignore", ".agents/state/\n.agents/results/\n.env\n");
  put(".env", "KEY=1\n");
  put(".agents/hooks/core/filter-test-output.sh", "#!/bin/sh\ncat\n");
  put("package.json", '{ "scripts": { "test": "node test.js" } }\n');
  for (const name of [
    "skills/oma-frontend/SKILL.md",
    "skills/oma-qa/SKILL.md",
    "agents/qa-reviewer.md",
    "workflows/ultrawork.md",
  ]) {
    const path = join(repo, ".agents", name);
    if (fs.existsSync(path)) put(join(".agents", name), fs.readFileSync(path));
  }
  put(
    ".agents/skills/_version.json",
    '{ "version": "29.16.0", "schemaVersion": 2, "mode": "project" }\n',
  );
  const git = (...args) =>
    execFileSync("git", args, {
      cwd: template,
      env: { ...clean, GIT_CONFIG_GLOBAL: join(work, "empty-config") },
    });
  git("init", "-q");
  git("config", "user.email", "a@example.com");
  git("config", "user.name", "A");
  git("config", "core.autocrlf", "false");
  git("add", "-A");
  git("commit", "-q", "-m", "first");
}

function run(program, args, cwd, env, input) {
  return new Promise((done, fail) => {
    const child = spawn(program, args, { cwd, env, windowsHide: true });
    const stdout = [],
      stderr = [];
    child.stdout.on("data", (chunk) => stdout.push(chunk));
    child.stderr.on("data", (chunk) => stderr.push(chunk));
    child.stdin.on("error", (error) => {
      if (error.code !== "EPIPE") fail(error);
    });
    child.stdin.end(input);
    child.on("error", fail);
    child.on("close", (code) =>
      done({
        code,
        stdout: Buffer.concat(stdout).toString(),
        stderr: Buffer.concat(stderr).toString(),
      }),
    );
  });
}

// Preserve empty directories, binary contents and the mock's question log.
// No timestamp or session-id normalization should hide a rewritten state file.
function snapshot(root, files = new Map()) {
  for (const item of fs.readdirSync(root, { withFileTypes: true })) {
    const path = join(root, item.name);
    if (item.isDirectory()) {
      files.set(path, null);
      snapshot(path, files);
    } else files.set(path, item.isSymbolicLink() ? fs.readlinkSync(path) : fs.readFileSync(path));
  }
  return files;
}

function memory(request, response) {
  let body = "";
  request
    .on("data", (chunk) => {
      body += chunk;
    })
    .on("end", () => {
      const { project: owner = "" } = body ? JSON.parse(body) : {};
      const reply = request.url.endsWith("/health")
        ? { service: "agentmemory", status: "healthy", version: "0.9.5" }
        : request.url.endsWith("/search")
          ? {
              results: [
                {
                  score: 5,
                  observation: {
                    concepts: ["oma-project:" + owner.slice(4)],
                    narrative: "Prices are in cents.",
                    type: "decision",
                  },
                },
              ],
            }
          : { ok: true };
      response.setHeader("content-type", "application/json").end(JSON.stringify(reply));
    });
}

function claude(event, fields) {
  return {
    args: ["run", "--vendor", "claude", "--event", event],
    payload: { session_id: "one", hook_event_name: event, cwd: "<project>", ...fields },
  };
}

// Use the same session throughout: pre-tool on a new project must first
// establish the baseline, even for commands the hook later knows to skip.
function adversarial() {
  const steps = [claude("PreToolUse", shell("claude", "make"))];
  assert.equal(writes.length, 91);
  for (const command of writes) {
    assert.equal(onlyReads(command), false, command);
    steps.push({ change: "write" }, claude("PostToolUse", shell("claude", command)));
  }
  return { name: "adversarial", steps };
}

const controls = [
  claude("PreToolUse", shell("claude", "make")),
  claude("PreToolUse", shell("claude", "ls")),
  claude("PostToolUse", shell("claude", "ls")),
  claude("PostToolUse", { tool_name: "Read", tool_input: { file_path: "<project>/README.md" } }),
];

const original = [...scenarios()];
assert.equal(original.length, 711);
assert.equal(
  original.reduce((n, item) => n + item.steps.filter((step) => !step.change).length, 0),
  1334,
);
const all = [...foreground(pinned)];
if (process.argv[4] !== "--foreground") all.push(...original);
const cases = all.length;
const calls = all.reduce((sum, item) => sum + item.steps.filter((step) => !step.change).length, 0);
all.push({ name: "controls", steps: controls }, adversarial());
let taken = 0,
  skips = 0,
  blocks = 0,
  completed = 0;
async function lane(index) {
  const root = join(work, String(index));
  const project = join(root, "project");
  const home = join(root, "home");
  let requests = 0;
  const server = createServer((req, res) => {
    requests++;
    memory(req, res);
  });
  await new Promise((done, fail) => server.on("error", fail).listen(0, "127.0.0.1", done));
  const defaults = {
    ...clean,
    HOME: home,
    USERPROFILE: home,
    APPDATA: join(home, "AppData"),
    LOCALAPPDATA: join(home, "Local"),
    OMA_HOME: join(home, ".oma"),
    OMA_STATE_HOME: join(home, "state"),
    OMA_SKIP_VERSION_CHECK: "1",
    OMA_DIAGNOSTIC_FEEDBACK_TIMEOUT_MS: "10000",
    NODE_COMPILE_CACHE: join(work, "cache"),
    OMA_CODE_BIN: answers,
    ASKED_LOG: join(home, "asked.txt"),
    AGENTMEMORY_URL: "http://127.0.0.1:" + server.address().port,
    NO_PROXY: "127.0.0.1",
    no_proxy: "127.0.0.1",
  };
  try {
    while (taken < all.length) {
      const { name, config = "code", workflow, steps, shipped, layers = [] } = all[taken++];
      fs.rmSync(root, { recursive: true, force: true, maxRetries: 3 });
      fs.mkdirSync(home, { recursive: true });
      fs.cpSync(template, project, { recursive: true });
      if (shipped)
        fs.copyFileSync(join(repo, ".agents/oma-config.yaml"), join(project, ".agents/oma-config.yaml"));
      else if (CONFIGS[config]) write(join(project, ".agents/oma-config.yaml"), CONFIGS[config]);
      for (const [scope, file, text] of layers)
        write(join(scope === "global" ? defaults.OMA_HOME : project, ".agents", file), text);
      if (workflow)
        write(
          join(project, ".agents/state/ultrawork-state-one.json"),
          JSON.stringify({
            workflow: "ultrawork",
            sessionId: "one",
            activatedAt: new Date().toISOString(),
            reinforcementCount: 0,
          }),
        );
      for (const [at, step] of steps.entries()) {
        if (step.change) {
          fs.appendFileSync(join(project, "cart.ts"), "// " + step.change + "\n");
          continue;
        }
        const input =
          step.raw ??
          JSON.stringify(step.payload).replaceAll("<project>", project.replaceAll("\\", "/"));
        const cwd = join(project, step.cwd ?? "");
        const args = ["hook", ...step.args];
        const env = { ...defaults, OMA_PROFILE: step.profile ?? "0", ...step.env };
        if (step.installed) {
          delete env.OMA_CODE_BIN;
          write(
            join(
              env.OMA_HOME,
              "tools/oma-code",
              pin,
              process.platform === "win32" ? "oma-code.exe" : "oma-code",
            ),
            "",
          );
        }
        if (name === "controls" || shipped) delete env.OMA_SKIP_VERSION_CHECK;
        if (step.work) {
          const { sessionId, session_id, conversation_id } = step.payload;
          const key = createHash("sha256")
            .update(
              [fs.realpathSync(project), step.args[2], sessionId ?? session_id ?? conversation_id].join(
                "\0",
              ),
            )
            .digest("hex");
          write(
            join(env.OMA_STATE_HOME, "u", env.OMA_PROFILE, "diagnostic-feedback", key, "work.json"),
            typeof step.work === "string" ? step.work : JSON.stringify(step.work),
          );
        }
        if (step.warning)
          write(join(step.global ? env.OMA_HOME : project, ".agents", step.warning), "broken: [");
        const before = snapshot(root);
        const count = requests;
        const front = await run(binary, ["hook", node, cli, ...args], cwd, env, input);
        const skip = !front.stdout.startsWith("[");
        const actual = await run(node, [entry, ...args], cwd, env, input);
        const label = name + " step " + at + " " + (step.expect ? input : "");
        assert.equal(front.code, 0, label + " " + front.stderr);
        assert.equal(front.stderr, "", label);
        assert.equal(actual.code, 0, label + " " + actual.stderr);
        if (!skip)
          assert.deepEqual(
            JSON.parse(front.stdout),
            [args, Buffer.from(input).toString("base64")],
            label,
          );
        if (step.expect)
          assert.equal(skip ? (front.stdout ? "deny" : "quiet") : "node", step.expect, label);
        if (step.delivered) assert.match(actual.stdout, /diagnostic feedback.*delivered/, label);
        if (step.warning) assert.match(actual.stderr, /warn|CUE/, label);
        if (name === "controls") assert.equal(skip, at > 0, label);
        if (name === "adversarial") {
          assert(!skip, label + " " + input);
          if (at === 0)
            assert(
              [...snapshot(root).keys()].some((file) => file.endsWith(join("look", "known.json"))),
              "missing diagnostic baseline",
            );
        } else if (skip) {
          assert.equal(front.stdout, actual.stdout, label);
          if (front.stdout) blocks++;
          assert.equal(actual.stderr, "", label);
          assert.equal(requests, count, label + " sent a memory request");
          assert.deepEqual(snapshot(root), before, label + " changed files");
          if (name !== "controls") skips++;
        }
        completed++;
      }
    }
  } finally {
    server.close();
  }
}

try {
  await fixtures();
  // The wrapper cannot replay a consumed stream. Check a payload larger
  // than the inspection buffer and malformed UTF-8 byte for byte.
  const args = ["hook", "run", "--vendor", "claude", "--event", "PreToolUse"];
  for (const input of [Buffer.alloc(512 * 1024, 97), Buffer.from([0xff, 0, 13, 10])]) {
    const front = await run(binary, ["hook", node, cli, ...args], work, clean, input);
    assert.equal(front.code, 0, front.stderr);
    assert.deepEqual(JSON.parse(front.stdout), [args, input.toString("base64")]);
  }
  const results = await Promise.allSettled(Array.from({ length: workers }, (_, i) => lane(i)));
  for (const result of results) if (result.status === "rejected") throw result.reason;
  assert.equal(completed, calls + writes.length + 1 + controls.length);
  assert(skips > 0, "Rust never skipped a call");
  console.log(
    cases +
      " scenarios, " +
      calls +
      " calls, " +
      skips +
      " handled (" +
      blocks +
      " denials) with no missed effects, " +
      controls.length +
      " controls, " +
      writes.length +
      " adversarial commands passed through",
  );
} finally {
  fs.rmSync(work, { recursive: true, force: true, maxRetries: 3 });
}
