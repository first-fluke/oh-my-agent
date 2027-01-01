#!/usr/bin/env node
// Re-runs `oma emit --target all` into a scratch base directory and fails if
// the result differs from the committed artifacts at the repo root.
//
// Only artifacts that something actually reads are gated: the Claude plugin
// marketplace at `.claude-plugin/marketplace.json`, the generated
// `apps/cli/AGENTS.md`, and the Agent Plugins 1.0.0 package at the
// repo root (`plugin.json`, `skills/`, `mcp.json`, `com.github.copilot/`) —
// conformant clients (Copilot CLI, Kiro, Qwen Code, Hermes, Codex) discover
// those files at the package root, so a git clone of this repo is the
// installable package (root `plugin.json` references `./.agents/` directly
// instead of duplicating it into `com.firstfluke.oma/`). The same applies to
// the `.grok-plugin/`, `.zcode-plugin/`, `.kimi-plugin/` manifests the Grok,
// ZCode, and Kimi hosts read at the repo root. The packages hosts install
// from npm or a local path (`codex-plugin/`, `opencode-package/`,
// `pi-package/`, `antigravity-plugin/`, `commandcode-mod/`) are gitignored:
// the release workflow emits them and publishes them to npm or as release
// assets, and their emitters are covered by unit tests. The
// agent-skills/agents-md trees that `oma emit` also writes under `generated/`
// are NOT committed here — the portable skills are already included in the
// root package. `oma emit --target agent-skills` also emits standalone skills
// for users' own projects. See apps/cli/commands/emit/targets.ts and
// apps/cli/platform/emit/*.ts.

import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { checkPluginVersions } from "./check-plugin-versions.mjs";

const REPO_ROOT = fileURLToPath(new URL("../../..", import.meta.url));
const COMMITTED_PATHS = [
  ".agents/plugins/marketplace.json",
  ".claude-plugin",
  ".grok-plugin",
  ".kimi-plugin",
  ".zcode-plugin",
  "apps/cli/AGENTS.md",
  "com.github.copilot",
  "mcp.json",
  "plugin.json",
  "skills",
];

// Release Please bumps package.json and every manifest together, so a version
// that lags behind is an error of its own and never shows up as drift below.
const versionIssues = checkPluginVersions(REPO_ROOT);
if (versionIssues.length > 0) {
  console.error("Plugin release version check failed:");
  for (const issue of versionIssues) console.error(`  ${issue}`);
  process.exit(1);
}

const scratchDir = mkdtempSync(join(tmpdir(), "oma-emit-drift-"));
const run = (command, args, cwd) =>
  execFileSync(command, args, {
    cwd,
    encoding: "utf8",
    maxBuffer: 64 * 1024 * 1024,
    stdio: ["ignore", "pipe", "inherit"],
    // Reading another work tree must not refresh the repository's index.
    env: { ...process.env, GIT_OPTIONAL_LOCKS: "0" },
  });

try {
  // Run from REPO_ROOT (not apps/cli/): `oma emit` resolves its project root from
  // the cwd, and apps/cli/ itself may contain a stray `.agents/` (e.g. agent
  // scratch state) that would shadow the real SSOT.
  const emit = ["apps/cli/cli.ts", "emit", "--target", "all", "--json"];
  run("bun", [...emit, "--output-dir", scratchDir], REPO_ROOT);

  // Compare the fresh tree with the index: `diff` reports changed and stale
  // (D) files, `ls-files --others` the emitted files that are not committed.
  const gitDir = run("git", ["rev-parse", "--absolute-git-dir"], REPO_ROOT);
  const git = (...args) =>
    run(
      "git",
      [
        "-c",
        "core.fileMode=false",
        `--git-dir=${gitDir.trim()}`,
        "--work-tree=.",
        ...args,
        "--",
        ...COMMITTED_PATHS,
      ],
      scratchDir,
    );
  const drift =
    git("diff", "--name-status") +
    git("ls-files", "--others", "--exclude=__pycache__/").replace(
      /^(?=.)/gm,
      "A\t",
    );

  if (drift) {
    console.error(
      `emit drift between a fresh \`oma emit\` (A added, M changed, D stale) and the committed output:\n${drift}` +
        "Run `oma emit --target all` at the repo root and commit the changes.",
    );
    process.exitCode = 1;
  } else {
    console.log(`emit drift: none in ${COMMITTED_PATHS.join(", ")}`);
  }
} finally {
  rmSync(scratchDir, { recursive: true, force: true });
}
