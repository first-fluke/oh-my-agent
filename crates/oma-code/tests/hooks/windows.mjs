// bun windows.mjs <oma-code.exe> [rounds]. Use an isolated TEMP and home.
// No host or agent is started. Compare the same command with and without
// the front-end, rotating the order of launches after two warm-up rounds.
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import fs from "node:fs";
import { tmpdir } from "node:os";
import { delimiter, dirname, join, resolve } from "node:path";
import { BIN_ENTRY_SOURCE } from "../../../../apps/cli/scripts/write-bin-entry.mjs";
import { generateOmaHookWrapper } from "../../../../apps/cli/platform/hooks-composer/oma-hook-wrapper.ts";
import { buildCodexWindowsHookCmd } from "../../../../apps/cli/platform/hooks-composer/hook-command.ts";

assert.equal(process.platform, "win32");
const binary = fs.realpathSync(process.argv[2]);
const rounds = Number(process.argv[3] ?? 12);
assert(Number.isInteger(rounds) && rounds > 0);
const node = execFileSync("node", ["-p", "process.execPath"], { encoding: "utf8" }).trim();
const repo = resolve(import.meta.dir, "../../../..");
const work = fs.mkdtempSync(join(tmpdir(), "oma-hook-time-"));
const root = join(work, "shop");
const home = join(work, "home");
const npm = join(home, "npm");
const pkg = join(npm, "node_modules", "oh-my-agent");
const cli = join(pkg, "bin", "cli.js");
const probe = join(pkg, "bin", "probe.cjs");
const env = {
  ...Object.fromEntries(
    Object.entries(process.env).filter(
      ([name]) => !/^(CLAUDE|CODEX|ORCA|OMA|MCP|AGENTMEMORY|COPILOT|GROK|NODE_|GIT_|PATH$)/i.test(name),
    ),
  ),
  PATH: [npm, dirname(node), process.env.PATH].join(delimiter),
  HOME: home,
  USERPROFILE: home,
  APPDATA: home,
  LOCALAPPDATA: home,
  TEMP: work,
  TMP: work,
  TMPDIR: work,
  OMA_HOME: join(home, ".oma"),
  OMA_STATE_HOME: join(home, "state"),
  OMA_CODE_BIN: binary,
  NODE_COMPILE_CACHE: join(home, "cache"),
};
function write(path, value) {
  fs.mkdirSync(dirname(path), { recursive: true });
  fs.writeFileSync(path, value);
}
const matcher = "Bash|Edit|Write";
const event = "PreToolUse";
const pre = (vendor) => ["hook", "run", "--vendor", vendor, "--event", event, "--matcher", matcher];
const input = (command) =>
  JSON.stringify({ cwd: root, session_id: "one", tool_name: "Bash", tool_input: { command } });
function run(argv, data) {
  const start = performance.now();
  const result = spawnSync(argv[0], argv.slice(1), {
    cwd: root,
    env,
    input: data,
    encoding: "utf8",
    windowsHide: true,
    timeout: 5000,
  });
  const ms = performance.now() - start;
  assert.equal(result.status, 0, argv + " " + (result.error ?? result.stderr));
  assert.equal(result.stderr, "");
  return { ms, out: result.stdout };
}
async function fixture() {
  const result = await Bun.build({
    entrypoints: [join(repo, "apps/cli/cli-hook.ts")],
    target: "node",
    external: ["@napi-rs/keyring", "jsonc-parser", "oxc-parser"],
  });
  if (!result.success) throw new AggregateError(result.logs);
  write(cli, BIN_ENTRY_SOURCE);
  write(join(pkg, "bin/cli-hook.js"), await result.outputs[0].text());
  write(
    join(pkg, "package.json"),
    JSON.stringify({
      name: "oh-my-agent",
      type: "module",
      version: JSON.parse(fs.readFileSync(join(repo, "apps/cli/package.json"))).version,
      omaHookProtocol: 2,
    }),
  );
  write(probe, 'console.log("node")');
  write(
    join(npm, "oma"),
    '#!/bin/sh\nbasedir=$(dirname "$0")\nexec node "$basedir/node_modules/oh-my-agent/bin/cli.js" "$@"\n',
  );
  write(join(root, ".agents/oma-config.yaml"), fs.readFileSync(join(repo, ".agents/oma-config.yaml")));
  write(join(root, ".agents/skills/_version.json"), '{"version":"29.16.0","schemaVersion":2}');
  write(join(root, "cart.ts"), "export const total = 1;");
  write(join(root, "README.md"), "# Shop");
  const wrapper = generateOmaHookWrapper();
  const call = '"$__oma_node" "$__oma_cli" hook run "$@"';
  assert(wrapper.includes(call));
  write(join(root, "node/oma-hook.sh"), wrapper);
  write(
    join(root, "rust/oma-hook.sh"),
    wrapper.replace(
      call,
      '"$OMA_CODE_BIN" hook "' + node.replaceAll("\\", "/") + '" "$__oma_cli" hook run "$@"',
    ),
  );
  for (const host of ["claude", "codex"]) {
    const key = createHash("sha256")
      .update([fs.realpathSync(root), host, "one"].join("\0"))
      .digest("hex");
    const dir = join(env.OMA_STATE_HOME, "u/0/diagnostic-feedback", key);
    write(join(dir, "look/known.json"), "[]");
    write(join(dir, "work.json"), "{}");
  }
}

function coverage(vendor) {
  const calls = [];
  function add(group, count, tool, payload, when = event) {
    calls.push([group, count, tool, payload, when]);
  }
  // 100 synchronous events per host, explicitly weighted. Post-shell is
  // background. Claude Read is post only. Codex has no Read registration.
  const claude = vendor === "claude";
  for (const cmd of ["git status -sb", "git diff --stat", "git log -5 --oneline", "git ls-files"])
    add("git", 3, "Bash", { command: cmd });
  for (const cmd of [
    "ls -la",
    "cat README.md",
    "sed -n '1,60p' cart.ts",
    "Get-Content .\\cart.ts | Select-Object -First 20",
    "cd src && pwd",
    "python -c 'print(1)'",
    "cargo check",
    "npm test",
    "gh pr view 1",
    "echo x > note",
  ])
    add("shell", claude ? 3 : 5, "Bash", { command: cmd });
  for (const cmd of ["rg total", "rg -n total cart.ts", "rg total && echo ok", "grep -n total cart.ts"])
    add("search", 2, "Bash", { command: cmd });
  for (const cmd of ["git add .env", "git commit -m x", "git push", "gh pr merge 1"])
    add("scm", 1, "Bash", { command: cmd });
  if (claude) {
    add("search", 4, "Grep", { pattern: "total" });
    add("search", 4, "Glob", { pattern: "**/*.ts" });
    add("read", 20, "Read", { file_path: "cart.ts" }, "PostToolUse");
    add("skill", 2, "Skill", { skill: "oma-qa" }, "PostToolUse");
  }
  for (const when of [event, "PostToolUse"]) {
    for (const [file, count] of [
      ["README.md", claude ? 3 : 5],
      ["cart.ts", claude ? 5 : 8],
    ])
      add(
        "edit",
        count,
        claude ? "Edit" : "apply_patch",
        claude ? { file_path: file } : { command: "*** Update File: " + file },
        when,
      );
  }
  const groups = {};
  for (const [group, n, tool_name, tool_input, when] of calls) {
    const { out } = run(
      [binary, "hook", node, probe, "hook", "run", "--vendor", vendor, "--event", when],
      JSON.stringify({ cwd: root, session_id: "one", tool_name, tool_input }),
    );
    for (const key of [group, when, "all"]) {
      const stats = (groups[key] ??= [0, 0]);
      if (!out.startsWith("node")) stats[0] += n;
      stats[1] += n;
    }
  }
  assert.equal(groups.all[1], 100);
  console.log(vendor, JSON.stringify(groups));
}

try {
  await fixture();
  coverage("claude");
  coverage("codex");
  const ps = ["powershell.exe", "-NoProfile", "-NonInteractive", "-Command"];
  const rows = [
    ["node startup", ["node", "-e", "0"]],
    ["bash startup", ["bash", "-c", ":"]],
    ["PowerShell startup", [...ps, "exit 0"]],
  ];
  for (const mode of ["node", "rust"]) {
    const prefix = mode === "rust" ? [binary, "hook"] : [];
    const direct = (host) => [...prefix, node, cli, ...pre(host)];
    const bash = ["bash", "--", mode + "/oma-hook.sh", ...pre("claude").slice(2)];
    const codex = [...ps, buildCodexWindowsHookCmd(mode, event, matcher)];
    const native = [
      ...ps,
      "& " +
        direct("codex")
          .map((s) => "'" + s.replaceAll("'", "''") + "'")
          .join(" "),
    ];
    for (const [label, argv] of [
      ["direct", direct("claude")],
      ["bash", bash],
      ["PS bash", codex],
      ["PS direct", native],
    ]) {
      for (const [kind, cmd] of [
        ["hit", "git status -sb"],
        ["miss", "rg total && echo ok"],
      ])
        rows.push([[label, mode, kind].join(" "), argv, cmd]);
    }
  }
  const samples = new Map(rows.map(([name]) => [name, []]));
  // A quiet wrapper that never managed to launch its target also prints
  // nothing. Check both output and actual Node starts before timing.
  const marker = join(home, "started");
  write(join(home, "record.cjs"), 'require("node:fs").appendFileSync(process.env.START_LOG, "1")');
  env.START_LOG = marker;
  env.NODE_OPTIONS = '--require="' + join(home, "record.cjs").replaceAll("\\", "/") + '"';
  for (const [name, argv, cmd] of rows) {
    if (!cmd) continue;
    write(marker, "");
    run(argv, input(cmd));
    assert.equal(fs.readFileSync(marker, "utf8"), name.endsWith("rust hit") ? "" : "1", name);
  }
  delete env.START_LOG;
  delete env.NODE_OPTIONS;
  for (let i = -2; i < rounds; i++) {
    for (let j = 0; j < rows.length; j++) {
      const [name, argv, cmd] = rows[(j + i + rows.length) % rows.length];
      const { ms, out } = run(argv, input(cmd));
      if (name.endsWith("miss")) assert.match(out, /code-intelligence-guard/, name);
      else assert.equal(out, "", name);
      if (i >= 0) samples.get(name).push(ms);
    }
  }
  for (const [name, values] of samples) {
    values.sort((a, b) => a - b);
    console.log(
      name,
      "median",
      ((values[Math.floor((rounds - 1) / 2)] + values[Math.floor(rounds / 2)]) / 2).toFixed(1),
      "p90",
      values[Math.ceil(rounds * 0.9) - 1].toFixed(1),
    );
  }
} finally {
  fs.rmSync(work, { recursive: true, force: true, maxRetries: 3 });
}
