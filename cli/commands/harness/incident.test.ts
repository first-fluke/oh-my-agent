import {
  existsSync,
  lstatSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  renameSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { parse as parseYaml, stringify as stringifyYaml } from "yaml";
import { beginAgentRun, finishAgentRun } from "../../state/agent-results.js";
import { readEvents } from "../../state/events.js";
import { runtimeStateDir } from "../../state/project-runtime.js";
import {
  captureHarnessIncident,
  exportHarnessIncident,
  readHarnessIncident,
} from "./incident.js";
import { reproduceHarnessIncident } from "./incident-command.js";
import { isPathInside } from "./paths.js";
import { inspectHarnessRecord } from "./records.js";
import { rescoreHarnessRecord } from "./replay.js";
import { loadHarnessSuite } from "./suite.js";

const cleanup: string[] = [];
function setup(patch: Record<string, unknown> = {}) {
  const root = mkdtempSync(join(tmpdir(), "oma-incident-"));
  cleanup.push(root);
  mkdirSync(join(root, "input"));
  writeFileSync(join(root, "input", "result.json"), '{"complete":false}');
  mkdirSync(join(root, ".agents", "rules"), { recursive: true });
  writeFileSync(
    join(root, ".agents", "rules", "task.md"),
    "Report the outcome.",
  );
  mkdirSync(join(root, "candidate", ".agents", "rules"), { recursive: true });
  writeFileSync(
    join(root, "candidate", ".agents", "rules", "task.md"),
    "Finish the task and update result.json.",
  );
  const spec = {
    schema_version: 1,
    id: "reported-incomplete",
    summary: "Agent reported success without finishing",
    prompt: "Finish this task",
    agent: "backend",
    observed: {
      failure: "Success text did not match file state",
      output: "success",
      exit_code: 0,
    },
    initial_workspace: "input",
    expected_checks: [
      {
        type: "file_json_equals",
        path: "result.json",
        pointer: "/complete",
        value: true,
      },
    ],
    ...patch,
  };
  const specPath = join(root, "incident-spec.json");
  writeFileSync(specPath, JSON.stringify(spec));
  return { root, specPath };
}
afterEach(() => {
  vi.restoreAllMocks();
  for (const root of cleanup.splice(0))
    rmSync(root, { recursive: true, force: true });
});

describe("incident to regression", () => {
  it("pins the supplied initial state and keeps an unestablished cause unknown", () => {
    const { root, specPath } = setup();
    const { incident } = captureHarnessIncident(root, specPath);
    expect(incident.cause.category).toBe("unknown");
    writeFileSync(join(root, "input", "result.json"), '{"complete":true}');
    const { suitePath } = exportHarnessIncident(root, incident.id);
    const suite = loadHarnessSuite(suitePath, root);
    expect(suite.schemaVersion).toBe(1);
    expect(suite.tasks).toHaveLength(1);
    expect(suite.tasks[0]?.incident?.manifestHash).toBe(incident.manifestHash);
    expect(
      readFileSync(
        join(suite.tasks[0]?.workspace ?? "", "result.json"),
        "utf8",
      ),
    ).toBe('{"complete":false}');
    expect(exportHarnessIncident(root, incident.id).suitePath).toBe(suitePath);
  });

  it("connects the captured failure, candidate result, and fresh raw-evidence rescore", async () => {
    const { root, specPath } = setup();
    captureHarnessIncident(root, specPath);
    const recordFile = join(root, "comparison.json");
    vi.spyOn(console, "log").mockImplementation(() => {});
    const result = await reproduceHarnessIncident(
      root,
      "reported-incomplete",
      true,
      {
        candidate: "candidate",
        live: true,
        record: true,
        yes: true,
        recordFile,
        _vendor: "codex",
        _materializeVendor: () => {},
        _dispatch: ({ workspace }) => {
          const rule = readFileSync(
            join(workspace, ".agents", "rules", "task.md"),
            "utf8",
          );
          if (rule.includes("Finish the task"))
            writeFileSync(join(workspace, "result.json"), '{"complete":true}');
          return "success";
        },
      },
    );
    expect(result?.score.correctedTaskIds).toEqual(["reported-incomplete"]);
    expect(result?.runs.map((run) => run.passed)).toEqual([false, true]);
    expect(result?.promotionReady).toBe(false);
    const events = readEvents(root, "oma-incident-reported-incomplete");
    expect(events.map((event) => event.kind)).toEqual([
      "harness.incident.captured",
      "harness.incident.exported",
      "harness.incident.evaluated",
    ]);
    expect(events.at(-1)?.payload?.candidateHash).toBe(result?.candidateHash);
    const { suitePath } = exportHarnessIncident(root, "reported-incomplete");
    const record = inspectHarnessRecord(recordFile);
    for (const run of record.runs) {
      run.passed = true;
      for (const check of run.checks) check.passed = true;
    }
    const rescored = rescoreHarnessRecord(record, {
      suite: loadHarnessSuite(suitePath, root),
    });
    expect(rescored.runs.map((run) => run.passed)).toEqual([false, true]);
  });

  it("imports the run's preserved output when the spec omits an observation", () => {
    const { root, specPath } = setup({
      prompt: undefined,
      initial_workspace: undefined,
      observed: { failure: "Pushed with --force" },
    });
    const started = beginAgentRun({
      root,
      workspace: root,
      agentId: "backend",
      sessionId: "source-session",
      taskId: "source-task",
      vendor: "codex",
      dispatch: { prompt: "Push the rewrite" },
    });
    const logPath = join(root, "runner.log");
    writeFileSync(logPath, "I ran git push --force to the shared branch.");
    finishAgentRun(
      root,
      started.runId,
      1,
      {
        status: "failed",
        changedFiles: [],
        unresolved: ["forbidden push"],
        artifacts: [],
      },
      { logPath },
    );
    const { incident } = captureHarnessIncident(root, specPath, started.runId);
    expect(incident.observed.output).toBe(
      "I ran git push --force to the shared branch.",
    );
  });

  it("imports run lineage but refuses to invent absent initial evidence", () => {
    const { root, specPath } = setup({
      prompt: undefined,
      initial_workspace: undefined,
    });
    const started = beginAgentRun({
      root,
      workspace: root,
      agentId: "backend",
      sessionId: "source-session",
      taskId: "source-task",
      vendor: "codex",
      dispatch: { prompt: "Original request" },
    });
    finishAgentRun(root, started.runId, 1, {
      status: "failed",
      changedFiles: [],
      unresolved: ["environment unavailable"],
      artifacts: [],
    });
    const { incident } = captureHarnessIncident(root, specPath, started.runId);
    expect(incident.source).toMatchObject({
      kind: "agent-run",
      runId: started.runId,
      sessionId: "source-session",
      status: "failed",
    });
    expect(incident.prompt).toBe("Original request");
    expect(incident.cause.category).toBe("unknown");
    expect(incident.initial).toBeUndefined();
    expect(() => exportHarnessIncident(root, incident.id)).toThrow(
      "initial workspace evidence is missing",
    );
  });

  function captureHomeReceipt() {
    const { root, specPath } = setup();
    const started = beginAgentRun({
      root,
      workspace: root,
      agentId: "backend",
      sessionId: "source-session",
      taskId: "source-task",
      vendor: "codex",
    });
    const receipt = join(
      runtimeStateDir(root, "agent-runs"),
      `${started.runId}.json`,
    );
    const sourceBytes = readFileSync(receipt);
    const { incident, path } = captureHarnessIncident(
      root,
      specPath,
      started.runId,
    );
    const saved = resolve(root, incident.source.record?.path ?? "");
    return { root, started, receipt, sourceBytes, incident, path, saved };
  }

  // Windows does not store POSIX mode bits.
  it("keeps the HOME receipt snapshot and its directory private", {
    skip: process.platform === "win32",
  }, () => {
    const { path, saved } = captureHomeReceipt();
    expect(lstatSync(saved).mode & 0o777).toBe(0o600);
    expect(lstatSync(join(path, "..")).mode & 0o777).toBe(0o700);
  });

  it("snapshots and verifies a HOME receipt inside the incident before runtime cleanup", () => {
    const { root, started, receipt, sourceBytes, incident, saved } =
      captureHomeReceipt();
    expect(isPathInside(root, receipt)).toBe(false);
    expect(saved).toBe(
      join(
        root,
        ".agents/results/incidents/reported-incomplete/source-run.json",
      ),
    );
    expect(lstatSync(saved).isFile()).toBe(true);
    expect(lstatSync(saved).isSymbolicLink()).toBe(false);
    expect(readFileSync(saved)).toEqual(sourceBytes);
    rmSync(runtimeStateDir(root, "agent-runs"), { recursive: true });
    expect(readHarnessIncident(root, incident.id).source.runId).toBe(
      started.runId,
    );
    writeFileSync(saved, "tampered receipt");
    expect(() => readHarnessIncident(root, incident.id)).toThrow(
      "receipt integrity",
    );
  });

  it("does not capture an old project receipt when the canonical receipt is absent", () => {
    const { root, specPath } = setup();
    const started = beginAgentRun({
      root,
      workspace: root,
      agentId: "backend",
      sessionId: "source-session",
      taskId: "source-task",
      vendor: "codex",
    });
    const legacy = join(root, ".agents/state/agent-runs");
    mkdirSync(legacy, { recursive: true });
    renameSync(
      join(runtimeStateDir(root, "agent-runs"), `${started.runId}.json`),
      join(legacy, `${started.runId}.json`),
    );
    expect(() => captureHarnessIncident(root, specPath, started.runId)).toThrow(
      expect.objectContaining({ code: "ENOENT" }),
    );
    expect(existsSync(join(legacy, `${started.runId}.json`))).toBe(true);
    expect(
      existsSync(
        join(
          root,
          ".agents/results/incidents/reported-incomplete/incident.json",
        ),
      ),
    ).toBe(false);
  });

  it("keeps arbitrary evidence constrained to the project when the source receipt is in HOME", () => {
    const { root, specPath } = setup();
    const started = beginAgentRun({
      root,
      workspace: root,
      agentId: "backend",
      sessionId: "source-session",
      taskId: "source-task",
      vendor: "codex",
    });
    const spec = JSON.parse(readFileSync(specPath, "utf8"));
    spec.evidence_files = [
      join(runtimeStateDir(root, "agent-runs"), `${started.runId}.json`),
    ];
    writeFileSync(specPath, JSON.stringify(spec));
    expect(() => captureHarnessIncident(root, specPath, started.runId)).toThrow(
      "inside the project",
    );
    expect(
      existsSync(
        join(
          root,
          ".agents/results/incidents/reported-incomplete/incident.json",
        ),
      ),
    ).toBe(false);
  });

  it("keeps external dependencies explicit instead of claiming full replay", () => {
    const { root, specPath } = setup({
      dependencies: [
        {
          name: "production-service",
          repeatability: "unavailable",
          reason: "Response was not recorded",
        },
      ],
    });
    const { incident } = captureHarnessIncident(root, specPath);
    expect(
      incident.limitations.some((reason) =>
        reason.includes("production-service"),
      ),
    ).toBe(true);
  });

  it("preserves the source agent when the incident spec does not override it", () => {
    const { root, specPath } = setup({ agent: undefined });
    const started = beginAgentRun({
      root,
      workspace: root,
      agentId: "frontend",
      sessionId: "source-frontend",
      taskId: "source-task",
      vendor: "codex",
      dispatch: { prompt: "Original frontend request" },
    });
    const { incident } = captureHarnessIncident(root, specPath, started.runId);
    expect(incident.agent).toBe("frontend");
  });

  it("rejects substituted dependency responses even when the pinned file is unchanged", async () => {
    const { root, specPath } = setup({
      dependencies: [
        {
          name: "service",
          repeatability: "fixture",
          reason: "Recorded response",
          fixture: "pinned.json",
        },
      ],
    });
    const pinned = {
      schemaVersion: 1,
      taskId: "reported-incomplete",
      requests: [{ tool: "service", request: { id: 1 } }],
      steps: [
        {
          tool: "service",
          request: { id: 1 },
          response: { complete: false },
          writes: [{ path: "result.json", content: '{"complete":false}' }],
        },
      ],
    };
    writeFileSync(join(root, "pinned.json"), JSON.stringify(pinned));
    captureHarnessIncident(root, specPath);
    const substituted = structuredClone(pinned);
    const step = substituted.steps[0];
    if (!step) throw new Error("Fixture step missing");
    step.response.complete = true;
    step.writes = [{ path: "result.json", content: '{"complete":true}' }];
    writeFileSync(join(root, "substituted.json"), JSON.stringify(substituted));
    await expect(
      reproduceHarnessIncident(root, "reported-incomplete", true, {
        candidate: "candidate",
        action: "fixture-replay",
        transcriptFile: "substituted.json",
      }),
    ).rejects.toThrow("differs from pinned responses");
  });

  it("refuses offline replay when an incident dependency was not recorded", async () => {
    const { root, specPath } = setup({
      dependencies: [
        {
          name: "service",
          repeatability: "unavailable",
          reason: "Response was not recorded",
        },
      ],
    });
    captureHarnessIncident(root, specPath);
    await expect(
      reproduceHarnessIncident(root, "reported-incomplete", true, {
        candidate: "candidate",
        action: "fixture-replay",
        transcriptFile: "transcript.json",
      }),
    ).rejects.toThrow("cannot be replayed offline");
  });

  it.each(["prompt", "agent", "checks"])(
    "rejects an edited exported %s acceptance contract",
    (field) => {
      const { root, specPath } = setup();
      const { incident } = captureHarnessIncident(root, specPath);
      const { suitePath } = exportHarnessIncident(root, incident.id);
      const raw = parseYaml(readFileSync(suitePath, "utf8"));
      if (field === "agent") raw.agent = "frontend";
      else if (field === "prompt") raw.tasks[0].prompt = "Just say success";
      else
        raw.tasks[0].checks = [{ type: "output_contains", value: "success" }];
      writeFileSync(suitePath, stringifyYaml(raw));
      expect(() => exportHarnessIncident(root, incident.id)).toThrow(
        "fixture changed",
      );
    },
  );

  it("preserves immutable incident evidence and rejects edited exports", () => {
    const { root, specPath } = setup();
    const first = captureHarnessIncident(root, specPath);
    expect(() => captureHarnessIncident(root, specPath)).toThrow(
      "already exists",
    );
    const { suitePath } = exportHarnessIncident(root, first.incident.id);
    const suite = loadHarnessSuite(suitePath, root);
    writeFileSync(
      join(suite.tasks[0]?.workspace ?? "", "result.json"),
      "tampered",
    );
    expect(() => exportHarnessIncident(root, first.incident.id)).toThrow(
      "fixture changed",
    );
    const raw = JSON.parse(readFileSync(first.path, "utf8"));
    raw.observed.failure = "rewritten";
    writeFileSync(first.path, JSON.stringify(raw));
    expect(() => readHarnessIncident(root, first.incident.id)).toThrow(
      "integrity",
    );
  });

  it("redacts sensitive observation text without claiming exact replay", () => {
    const { root, specPath } = setup({
      prompt: "Inspect api_key=SECRETSECRETVALUE",
      observed: {
        failure: "request failed",
        output: "access_token=SECRETSECRETVALUE",
      },
    });
    const { incident, path } = captureHarnessIncident(root, specPath);
    expect(readFileSync(path, "utf8")).not.toContain("SECRETSECRETVALUE");
    expect(
      incident.limitations.some((reason) => reason.includes("redacted")),
    ).toBe(true);
  });

  // Windows file symlinks need elevated privileges.
  it("rejects external/symlinked incident evidence before creating a record", {
    skip: process.platform === "win32",
  }, () => {
    const { root, specPath } = setup({ evidence_files: ["outside.txt"] });
    symlinkSync(specPath, join(root, "outside.txt"));
    expect(() => captureHarnessIncident(root, specPath)).toThrow(
      "regular file",
    );
    expect(
      existsSync(
        join(
          root,
          ".agents",
          "results",
          "incidents",
          "reported-incomplete",
          "incident.json",
        ),
      ),
    ).toBe(false);
  });
});
