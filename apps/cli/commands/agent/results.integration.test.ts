import { spawn, spawnSync } from "node:child_process";
import { once } from "node:events";
import {
  existsSync,
  linkSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { SessionExecution } from "../../io/session-execution.js";
import {
  testTask,
  writeTestPlan,
} from "../../state/__fixtures__/task-contract.js";
import {
  beginAgentRun,
  claimPath,
  readAgentRun,
  resultEvidenceValid,
} from "../../state/agent-results.js";
import { runtimeStateDir } from "../../state/project-runtime.js";
import { writeLauncher } from "../../test/launcher.js";
import { isProcessAlive } from "../../utils/process-alive.js";

// Upper bounds only: a busy machine may need many seconds to start the CLI.
const START_TIMEOUT = 90_000;

const cli = resolve(import.meta.dirname, "../../cli.ts");
describe("agent result CLI lifecycle", () => {
  const roots: string[] = [];
  afterEach(() => {
    for (const root of roots.splice(0))
      rmSync(root, { recursive: true, force: true });
  });

  it("executes graph-selected tests and matches them to declared acceptance checks", () => {
    const root = mkdtempSync(join(tmpdir(), "oma-graph-check-cli-"));
    roots.push(root);
    const command = [
      "bun",
      "run",
      "--cwd",
      "apps/cli",
      "test",
      "acceptance.test.ts",
    ];
    for (const [file, content] of Object.entries({
      ".agents/results/plan-s1.json": JSON.stringify({
        tasks: [
          testTask("T1", {
            required_checks: [
              { id: "graph-acceptance", criteria: ["AC1"], command, cwd: "." },
            ],
          }),
        ],
      }),
      ".agents/skills/fixture/SKILL.md": "Check: `apps/cli/acceptance.test.ts`",
      "apps/cli/package.json": JSON.stringify({
        scripts: { test: "bun test" },
      }),
      "apps/cli/acceptance.test.ts":
        'import {test,expect} from "bun:test"; import {readFileSync} from "node:fs"; test("acceptance",()=>expect(readFileSync("../../source.txt","utf8")).toBe("ok"));',
      "source.txt": "ok",
    })) {
      mkdirSync(join(root, file, ".."), { recursive: true });
      writeFileSync(join(root, file), content);
    }
    const call = (...args: string[]) =>
      spawnSync("bun", [cli, ...args], {
        cwd: root,
        encoding: "utf8",
        timeout: START_TIMEOUT,
      });
    const begun = call(
      "agent",
      "begin",
      "qa-reviewer",
      "T1",
      "s1",
      "--project-root",
      root,
    );
    expect(begun.status, begun.stderr).toBe(0);
    const { runId } = JSON.parse(begun.stdout);
    const checked = call(
      "agent",
      "verify",
      runId,
      "--project-root",
      root,
      "--affected",
      ".agents/skills/fixture/SKILL.md",
    );
    expect(checked.status, checked.stderr).toBe(0);
    expect(readAgentRun(root, runId).checks[0]).toMatchObject({
      checkId: "graph-acceptance",
      command,
      exitCode: 0,
    });
    const required = call(
      "agent",
      "verify",
      runId,
      "--project-root",
      root,
      "--required",
    );
    expect(required.status, required.stderr).toBe(0);
  }, 300_000);

  it("resumes a pending task through the real CLI dispatch and receipt lifecycle", () => {
    const root = mkdtempSync(join(tmpdir(), "oma-resume-cli-"));
    roots.push(root);
    // Resolve the executable before entering the fixture; a PATH shim may
    // depend on runtime version configuration from the repository directory.
    const runtime = spawnSync("bun", ["-p", "process.execPath"], {
      cwd: resolve(import.meta.dirname, "../.."),
      encoding: "utf8",
      timeout: START_TIMEOUT,
    });
    expect(runtime.status, runtime.stderr).toBe(0);
    const bun = runtime.stdout.trim();
    writeTestPlan(root);
    const fixture = join(root, "vendor-fixture.cjs");
    writeFileSync(
      fixture,
      `
const fs=require("node:fs"), path=require("node:path"), cp=require("node:child_process");
const dir=${JSON.stringify(runtimeStateDir(root, "agent-runs"))};
const run=fs.readdirSync(dir).filter(f=>f.endsWith(".json")&&!f.endsWith(".claim.json")&&f!=="_sequence.json").map(f=>JSON.parse(fs.readFileSync(path.join(dir,f),"utf8"))).find(r=>r.status==="running");
if(!run) process.exit(2);
const check=cp.spawnSync(${JSON.stringify(bun)},[${JSON.stringify(cli)},"agent", "verify",run.runId,"--required","--project-root",process.cwd()],{stdio:"inherit"});
if(check.status!==0) process.exit(3);
fs.writeFileSync(path.join(dir,run.runId+".claim.json"),JSON.stringify({status:"completed",changedFiles:[],unresolved:[],artifacts:[]}));
`,
    );
    writeFileSync(
      join(root, ".agents/oma-config.yaml"),
      JSON.stringify({ default_cli: "qwen", model_preset: "fixture" }),
    );
    const configDir = join(root, ".agents/skills/oma-orchestration/config");
    mkdirSync(configDir, { recursive: true });
    writeFileSync(
      join(configDir, "cli-config.yaml"),
      JSON.stringify({
        vendors: {
          qwen: {
            command: process.execPath,
            subcommand: fixture,
            prompt_flag: "-p",
          },
        },
      }),
    );
    // Keep real model CLIs unreachable even if fixture configuration regresses.
    const bin = join(root, "fixture-bin");
    mkdirSync(bin);
    // Windows file symlinks need elevation; a hard link to bun.exe keeps the
    // runtime reachable through PATH without privileges.
    if (process.platform === "win32") linkSync(bun, join(bin, "bun.exe"));
    else symlinkSync(bun, join(bin, "bun"));
    // Process ownership inspection stays available while model CLIs remain
    // unreachable in this isolated fixture PATH.
    const ps = ["/bin/ps", "/usr/bin/ps"].find((file) => existsSync(file));
    if (ps) symlinkSync(ps, join(bin, "ps"));
    const result = spawnSync(
      bun,
      [cli, "agent", "resume", "s1", "--project-root", root],
      {
        cwd: root,
        encoding: "utf8",
        timeout: START_TIMEOUT,
        env: {
          ...process.env,
          PATH: bin,
          OMA_RUNTIME_VENDOR: "codex",
          OMA_NO_AGENTMEMORY: "1",
        },
      },
    );
    expect(result.status, result.stderr.slice(-2000)).toBe(0);
    const dry = spawnSync(
      bun,
      [cli, "agent", "resume", "s1", "--project-root", root, "--dry-run"],
      { cwd: root, encoding: "utf8", timeout: START_TIMEOUT },
    );
    expect(dry.status, dry.stderr).toBe(0);
    expect(JSON.parse(dry.stdout).tasks[0]).toMatchObject({
      taskId: "T1",
      status: "reused",
    });
  }, 300_000);

  it("records the vendor of the session that begins a native run", () => {
    const root = mkdtempSync(join(tmpdir(), "oma-result-cli-"));
    roots.push(root);
    writeTestPlan(root);
    // An Orca worker on Codex begins its own run under a Claude coordinator.
    const begin = spawnSync(
      "bun",
      [
        cli,
        "agent",
        "begin",
        "qa-reviewer",
        "T1",
        "s1",
        "--project-root",
        root,
      ],
      {
        cwd: root,
        encoding: "utf8",
        timeout: START_TIMEOUT,
        env: { ...process.env, OMA_RUNTIME_VENDOR: "codex" },
      },
    );
    expect(begin.status, begin.stderr).toBe(0);
    const { runId } = JSON.parse(begin.stdout);
    expect(readAgentRun(root, runId)).toMatchObject({
      vendor: "native",
      runtimeVendor: "codex",
    });
  }, 300_000);

  it("prints only the receipts on stdout, and what the checks print on stderr", () => {
    const root = mkdtempSync(join(tmpdir(), "oma-result-cli-"));
    roots.push(root);
    // A launcher is a .cmd file on Windows, like npm.
    const command = [
      writeLauncher(
        join(root, "check tool"),
        "node",
        "console.log('one test passed'); console.error(process.argv[2]);\n",
      ),
      "one warning",
    ];
    mkdirSync(join(root, ".agents/results"), { recursive: true });
    writeFileSync(
      join(root, ".agents/results/plan-s1.json"),
      JSON.stringify({
        tasks: [
          testTask("T1", {
            required_checks: [
              { id: "noisy", criteria: ["AC1"], command, cwd: "." },
            ],
          }),
        ],
      }),
    );
    const { runId } = beginAgentRun({
      root,
      workspace: root,
      agentId: "qa-reviewer",
      taskId: "T1",
      sessionId: "s1",
      vendor: "native",
    });
    const verify = (...args: string[]) =>
      spawnSync(
        "bun",
        [cli, "agent", "verify", runId, "--project-root", root, ...args],
        { cwd: root, encoding: "utf8", timeout: START_TIMEOUT },
      );
    const required = verify("--required");
    expect(required.status, required.stderr).toBe(0);
    expect(JSON.parse(required.stdout)).toMatchObject([
      { checkId: "noisy", exitCode: 0 },
    ]);
    expect(required.stderr).toContain("one test passed");
    expect(required.stderr).toContain("one warning");

    const single = verify("--", ...command);
    expect(JSON.parse(single.stdout)).toMatchObject({ exitCode: 0 });
    expect(single.stderr).toContain("one test passed");
  }, 300_000);

  it("names the input that a check changed while it ran", () => {
    const root = mkdtempSync(join(tmpdir(), "oma-result-cli-"));
    roots.push(root);
    writeFileSync(join(root, "a.txt"), "a  \n");
    mkdirSync(join(root, ".agents/results"), { recursive: true });
    const format = `const fs = require("node:fs");
fs.writeFileSync("a.txt", fs.readFileSync("a.txt", "utf8").replace(/ +$/gm, ""));
fs.writeFileSync("log.txt", "formatted");`;
    writeFileSync(
      join(root, ".agents/results/plan-s1.json"),
      JSON.stringify({
        tasks: [
          testTask("T1", {
            inputs: ["a.txt"],
            required_checks: [
              {
                id: "format",
                criteria: ["AC1"],
                command: [process.execPath, "-e", format],
                cwd: ".",
              },
            ],
          }),
        ],
      }),
    );
    const { runId } = beginAgentRun({
      root,
      workspace: root,
      agentId: "qa-reviewer",
      taskId: "T1",
      sessionId: "s1",
      vendor: "native",
    });
    const verify = () =>
      spawnSync(
        "bun",
        [cli, "agent", "verify", runId, "--project-root", root, "--required"],
        { cwd: root, encoding: "utf8", timeout: START_TIMEOUT },
      );
    const first = verify();
    expect(first.status).toBe(1);
    expect(first.stderr).toContain(
      "a.txt changed while format ran, so this receipt does not count. Run the check again.",
    );
    const second = verify();
    expect(second.status, second.stderr).toBe(0);
    expect(second.stderr).not.toContain("changed while");
  }, 300_000);

  it("records real checks through Commander and invalidates completion after source edits", () => {
    const root = mkdtempSync(join(tmpdir(), "oma-result-cli-"));
    roots.push(root);
    writeTestPlan(root);
    const call = (...args: string[]) =>
      spawnSync("bun", [cli, ...args], {
        cwd: root,
        encoding: "utf8",
        timeout: START_TIMEOUT,
      });
    const begin = call(
      "agent",
      "begin",
      "qa-reviewer",
      "T1",
      "s1",
      "--project-root",
      root,
    );
    expect(begin.status, begin.stderr).toBe(0);
    const { runId } = JSON.parse(begin.stdout);
    const verified = call(
      "agent",
      "verify",
      runId,
      "--project-root",
      root,
      "--",
      process.execPath,
      "-e",
      "process.exit(0)",
    );
    expect(verified.status, verified.stderr).toBe(0);
    const file = claimPath(root, runId);
    writeFileSync(
      file,
      JSON.stringify({
        status: "completed",
        changedFiles: [],
        unresolved: [],
        artifacts: [],
      }),
    );
    const finished = call(
      "agent",
      "finish",
      runId,
      file,
      "--project-root",
      root,
    );
    expect(finished.status, finished.stderr).toBe(0);
    expect(resultEvidenceValid(readAgentRun(root, runId))).toBe(true);
    writeFileSync(join(root, "changed.ts"), "new behavior");
    expect(resultEvidenceValid(readAgentRun(root, runId))).toBe(false);
  }, 300_000);

  describe("when the checks of a claim have not run", () => {
    const claimed = {
      status: "completed",
      changedFiles: [],
      unresolved: [],
      artifacts: [],
    };
    /** A project whose native runs begin with a claim, and the CLI for them. */
    const begun = () => {
      const root = mkdtempSync(join(tmpdir(), "oma-result-cli-"));
      roots.push(root);
      writeTestPlan(root);
      const claim = join(root, ".agents/results/claim.json");
      const begin = () => {
        const run = beginAgentRun({
          root,
          workspace: root,
          agentId: "qa-reviewer",
          taskId: "T1",
          sessionId: "s1",
          vendor: "native",
        });
        writeFileSync(claim, JSON.stringify(claimed));
        return run;
      };
      const call = (...args: string[]) =>
        spawnSync("bun", [cli, "agent", ...args, "--project-root", root], {
          cwd: root,
          encoding: "utf8",
          timeout: START_TIMEOUT,
        });
      return { root, begin, call, claim };
    };

    it("runs them without an agent, also after the time of the session", () => {
      const { root, begin, call, claim } = begun();
      const { runId } = begin();
      const notes = ["The check was not run: there is no shell here"];
      writeFileSync(claim, JSON.stringify({ ...claimed, notes }));
      const finished = call("finish", runId, claim, "--no-recheck");
      expect(finished.status, finished.stderr).toBe(1);
      expect(JSON.parse(finished.stdout)).toMatchObject({
        status: "partial",
        notes,
        checksRun: 0,
        changed: [],
      });
      expect(finished.stderr).toContain(
        "Nobody has checked this: acceptance has not run. To run the checks and decide: oma agent resume s1 --no-agents",
      );

      const session = new SessionExecution("s1", root);
      session.stop("timed_out", 124);
      session.dispose();
      expect(call("resume", "s1").status).toBe(124);
      const decided = call("resume", "s1", "--no-agents");
      expect(decided.status, decided.stderr).toBe(0);
      expect(JSON.parse(decided.stdout)).toMatchObject({
        ok: true,
        checksRun: 1,
        tasks: [{ taskId: "T1", status: "completed", checksRun: 1, notes }],
      });
      expect(decided.stderr).toContain(
        "[recheck] OMA runs acceptance of T1, because acceptance has not run",
      );
    }, 300_000);

    it("brings a delivered file back, so that the claim holds again", () => {
      const { root, begin, call, claim } = begun();
      const name = ".agents/results/t.patch";
      const patch = join(root, name);
      writeFileSync(patch, "both hunks\n");
      const { runId } = begin();
      writeFileSync(claim, JSON.stringify({ ...claimed, artifacts: [name] }));
      expect(call("finish", runId, claim).status).toBe(0);
      writeFileSync(patch, "one hunk\n");

      const shown = call("restore", runId, "--dry-run");
      expect(shown.status, shown.stderr).toBe(0);
      expect(JSON.parse(shown.stdout)).toMatchObject({
        runId,
        files: [{ name, asClaimed: false }],
      });
      expect(shown.stderr).toContain("-both hunks\n+one hunk\n");
      expect(readFileSync(patch, "utf8")).toBe("one hunk\n");

      const restored = call("restore", runId, name);
      expect(restored.status, restored.stderr).toBe(0);
      expect(JSON.parse(restored.stdout)).toMatchObject({
        files: [{ name, asClaimed: true, replaced: expect.any(String) }],
      });
      expect(readFileSync(patch, "utf8")).toBe("both hunks\n");
      expect(
        JSON.parse(call("resume", "s1", "--dry-run").stdout),
      ).toMatchObject({ ok: true, tasks: [{ status: "reused" }] });
      expect(call("restore", runId, "README.md").status).toBe(1);
    }, 300_000);

    it("keeps the claim when somebody kills finish while a check runs", async () => {
      const { root, begin, call, claim } = begun();
      const pidFile = join(root, ".agents/state/check.pid");
      const slow = `const fs = require("node:fs");
if (!fs.existsSync(".agents/state/quick")) {
  fs.writeFileSync(".agents/state/check.pid", String(process.pid));
  setTimeout(() => {}, 120_000);
}`;
      mkdirSync(join(root, ".agents/state"), { recursive: true });
      writeFileSync(
        join(root, ".agents/results/plan-s1.json"),
        JSON.stringify({
          tasks: [
            testTask("T1", {
              required_checks: [
                {
                  id: "slow",
                  criteria: ["AC1"],
                  command: [process.execPath, "-e", slow],
                  cwd: ".",
                },
              ],
            }),
          ],
        }),
      );
      const { runId } = begin();
      const bun = spawnSync("bun", ["-p", "process.execPath"], {
        encoding: "utf8",
        timeout: START_TIMEOUT,
      }).stdout.trim();
      const finish = spawn(
        bun,
        [cli, "agent", "finish", runId, claim, "--project-root", root],
        { cwd: root, stdio: "ignore" },
      );
      try {
        await vi.waitUntil(() => existsSync(pidFile), {
          timeout: START_TIMEOUT,
        });
        expect(readAgentRun(root, runId)).toMatchObject({
          status: "partial",
          unresolved: ["Missing declared checks: slow has not run"],
          recheckPid: finish.pid,
        });
        expect(call("status", "s1", "qa-reviewer").stdout.trim()).toBe(
          "qa-reviewer:running",
        );
      } finally {
        const ended = once(finish, "exit");
        finish.kill("SIGKILL");
        await ended;
        // On Windows, Bun has ended the check together with its parent.
        const check = Number(readFileSync(pidFile, "utf8"));
        if (isProcessAlive(check)) process.kill(check, "SIGKILL");
      }
      expect(call("status", "s1", "qa-reviewer").stdout.trim()).toBe(
        "qa-reviewer:partial",
      );
      writeFileSync(join(root, ".agents/state/quick"), "");
      const decided = call("resume", "s1", "--no-agents");
      expect(decided.status, decided.stderr).toBe(0);
      expect(JSON.parse(decided.stdout)).toMatchObject({
        ok: true,
        checksRun: 1,
      });
    }, 300_000);
  });
});
