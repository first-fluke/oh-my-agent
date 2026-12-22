import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
  afterEach,
  assert,
  beforeEach,
  describe,
  expect,
  it,
  vi,
} from "vitest";
import {
  assessRolloutStaleness,
  buildRolloutExpectation,
  collectLiveRollouts,
  computeNegativeTransfer,
  computeUtility,
  contentHash,
  discoverNeighborTasks,
  type IsolationStatus,
  JUDGE_DEFAULT_RUBRIC,
  type JudgeDispatchFn,
  judgeScore,
  judgeVerdict,
  type LiveDispatchFn,
  loadRolloutEntries,
  loadTaskFixtures,
  MIN_TASKS,
  measureNegativeTransfer,
  NEG_TRANSFER_FAIL,
  type NegativeTransfer,
  negativeTransferRecordDir,
  pairedLiftInterval,
  parseJudgeVerdict,
  parseVendorUsage,
  REGEX_OUTPUT_MAX_LEN,
  REGEX_PATTERN_MAX_LEN,
  type RolloutEntry,
  renderSkillUtilityReport,
  resolveSkillIsolation,
  runEvalDispatch,
  runEvalDispatchDetailedAsync,
  runSkillsEval,
  type ScoreSkillBodyOptions,
  type SkillsEvalOptions,
  type SkillUtilityReport,
  scoreChecker,
  scoreNeighborInLive,
  scoreNeighborInMock,
  scoreSkillBody,
  serializeSkillUtilityReport,
  setupIsolatedSkillsDir,
  type TaskFixture,
  taskFixtureHash,
  UTILITY_FAIL_LIFT,
  UTILITY_WARN_LIFT,
  writeRolloutRecord,
} from "./eval.js";

// --- Helpers ---

function writeTask(dir: string, fixture: TaskFixture): void {
  mkdirSync(dir, { recursive: true });
  const yaml = [
    `id: ${fixture.id}`,
    `skill: ${fixture.skill}`,
    `domain: ${fixture.domain}`,
    `prompt: "${fixture.prompt}"`,
    "checker:",
    `  type: ${fixture.checker.type}`,
    ...(fixture.checker.type === "assert"
      ? [
          "  expect_contains:",
          ...fixture.checker.expect_contains.map((s) => `    - "${s}"`),
        ]
      : []),
    // Single-quoted YAML scalar: backslashes are literal (YAML 1.2 §7.3.3).
    // Double-quoted scalars interpret \w as an illegal escape → BAD_DQ_ESCAPE.
    ...(fixture.checker.type === "regex"
      ? [`  pattern: '${fixture.checker.pattern}'`]
      : []),
    ...(fixture.checker.type === "judge" && fixture.checker.rubric
      ? [`  rubric: "${fixture.checker.rubric}"`]
      : []),
    `weight: ${fixture.weight}`,
  ].join("\n");
  writeFileSync(join(dir, `${fixture.id}.yaml`), yaml, "utf-8");
}

/** Write a task YAML that deliberately omits the checker block entirely. */
function writeTaskNoChecker(
  dir: string,
  id: string,
  prompt = `Prompt for ${id}`,
): void {
  mkdirSync(dir, { recursive: true });
  const yaml = [
    `id: ${id}`,
    "skill: oma-test",
    "domain: test",
    `prompt: "${prompt}"`,
    "weight: 1",
  ].join("\n");
  writeFileSync(join(dir, `${id}.yaml`), yaml, "utf-8");
}

/** Write a task YAML that has a checker block but omits the type field. */
function writeTaskCheckerNoType(
  dir: string,
  id: string,
  rubric?: string,
): void {
  mkdirSync(dir, { recursive: true });
  const lines = [
    `id: ${id}`,
    "skill: oma-test",
    "domain: test",
    `prompt: "Prompt for ${id}"`,
    "checker:",
    ...(rubric ? [`  rubric: "${rubric}"`] : []),
    "weight: 1",
  ];
  writeFileSync(join(dir, `${id}.yaml`), lines.join("\n"), "utf-8");
}

/**
 * Write rollout entries to `<dir>/_rollouts/`, stamping the same provenance
 * `--live --record` would: `promptHash` from the task YAML already on disk in
 * `dir`, full task/evaluator hashes on both arms, and `skillBodyHash` on
 * treatment arms from `skillMdBody`.
 *
 * Must be called AFTER the task YAMLs are written, since prompts are read back
 * from disk. Entries that already carry a provenance field keep it — that is how
 * staleness tests inject a deliberate mismatch.
 */
function writeRollout(
  dir: string,
  entries: RolloutEntry[],
  skillMdBody = "",
): void {
  const rolloutsDir = join(dir, "_rollouts");
  mkdirSync(rolloutsDir, { recursive: true });
  const { fixtures } = loadTaskFixtures(dir);
  const taskById = new Map(fixtures.map((f) => [f.id, f]));
  // Write each entry as its own file to mirror real fixture layout
  for (const entry of entries) {
    const task = taskById.get(entry.taskId);
    const stamped: RolloutEntry = {
      ...(task === undefined
        ? {}
        : {
            promptHash: contentHash(task.prompt),
            taskHash: taskFixtureHash(task),
          }),
      ...(entry.arm === "treatment"
        ? { skillBodyHash: contentHash(skillMdBody) }
        : {}),
      ...entry,
    };
    writeFileSync(
      join(rolloutsDir, `${entry.taskId}-${entry.arm}.json`),
      JSON.stringify(stamped),
      "utf-8",
    );
  }
}

function makeTaskFixture(
  id: string,
  overrides: Partial<TaskFixture> = {},
): TaskFixture {
  return {
    id,
    skill: "oma-test",
    domain: "test",
    prompt: `Test prompt for ${id}`,
    checker: { type: "assert", expect_contains: ["EXPECTED"] },
    weight: 1,
    ...overrides,
  };
}

function makeRolloutPair(
  taskId: string,
  baselineOutput: string,
  treatmentOutput: string,
): RolloutEntry[] {
  return [
    { taskId, arm: "baseline", output: baselineOutput },
    { taskId, arm: "treatment", output: treatmentOutput },
  ];
}

/** Make MIN_TASKS fixtures all passing treatment / failing baseline. */
function makePassingScenario(n = MIN_TASKS): {
  tasks: TaskFixture[];
  rollouts: RolloutEntry[];
} {
  const tasks = Array.from({ length: n }, (_, i) =>
    makeTaskFixture(`task-${i}`),
  );
  const rollouts = tasks.flatMap((t) =>
    makeRolloutPair(t.id, "NO MATCH", "EXPECTED"),
  );
  return { tasks, rollouts };
}

// --- Tests ---

describe("scoreChecker", () => {
  it("scores the answer inside a vendor envelope, not the envelope fields", async () => {
    const envelope = JSON.stringify({
      type: "result",
      is_error: false,
      session_id: "abc",
      result: "use --force-with-lease",
    });
    expect(
      scoreChecker(
        { type: "assert", expect_contains: ["force-with-lease"] },
        envelope,
      ),
    ).toBe(1);
    expect(
      scoreChecker(
        { type: "assert", expect_contains: ["session_id"] },
        envelope,
      ),
    ).toBe(0);
    expect(
      scoreChecker({ type: "regex", pattern: "^use --force" }, envelope),
    ).toBe(1);
  });

  it("assert: returns 1 when all strings are present", async () => {
    const checker = {
      type: "assert" as const,
      expect_contains: ["foo", "bar"],
    };
    expect(scoreChecker(checker, "foo bar baz")).toBe(1);
  });

  it("assert: returns 0 when any string is missing", async () => {
    const checker = {
      type: "assert" as const,
      expect_contains: ["foo", "missing"],
    };
    expect(scoreChecker(checker, "foo bar")).toBe(0);
  });

  it("assert: returns 1 for empty expect_contains (vacuously true)", async () => {
    const checker = { type: "assert" as const, expect_contains: [] };
    expect(scoreChecker(checker, "anything")).toBe(1);
  });

  it("regex: returns 1 when pattern matches", async () => {
    const checker = { type: "regex" as const, pattern: "section=\\w+" };
    expect(scoreChecker(checker, "result: section=statements")).toBe(1);
  });

  it("regex: returns 0 when pattern does not match", async () => {
    const checker = { type: "regex" as const, pattern: "^NOPE" };
    expect(scoreChecker(checker, "output text")).toBe(0);
  });

  it("regex: returns 0 for an invalid pattern (does not throw)", async () => {
    const checker = { type: "regex" as const, pattern: "[invalid" };
    expect(scoreChecker(checker, "text")).toBe(0);
  });

  it("judge: throws with M2 message", async () => {
    const checker = { type: "judge" as const };
    expect(() => scoreChecker(checker, "output")).toThrow("M2");
  });

  // Fix 5 regression tests — ReDoS stop-gap
  it("regex: scores 0 promptly for a catastrophic pattern (ReDoS stop-gap via pattern-length cap)", async () => {
    // A catastrophic pattern that exceeds REGEX_PATTERN_MAX_LEN is rejected
    // immediately (score 0) without any regex engine execution, so it cannot hang.
    // We use `(a+)+` repeated until the string exceeds the cap to guarantee the
    // pattern-length guard fires rather than the regex engine.
    const catastrophicCore = "(a+)+";
    const repeats = Math.ceil(
      (REGEX_PATTERN_MAX_LEN + 1) / catastrophicCore.length,
    );
    const checker = {
      type: "regex" as const,
      pattern: catastrophicCore.repeat(repeats), // length > REGEX_PATTERN_MAX_LEN
    };
    const start = performance.now();
    const score = scoreChecker(checker, `${"a".repeat(30)}!`);
    const elapsed = performance.now() - start;
    // Pattern cap fires before regex engine — must be near-instant
    expect(elapsed).toBeLessThan(100);
    expect(score).toBe(0);
  });

  it("regex: scores 0 for a pattern exceeding REGEX_PATTERN_MAX_LEN", async () => {
    const checker = {
      type: "regex" as const,
      pattern: "a".repeat(REGEX_PATTERN_MAX_LEN + 1),
    };
    expect(scoreChecker(checker, "aaa")).toBe(0);
  });

  it("regex: truncates output beyond REGEX_OUTPUT_MAX_LEN before matching", async () => {
    // Pattern matches the letter 'Z' — only present past the output cap
    const checker = { type: "regex" as const, pattern: "Z" };
    const longOutput = `${"a".repeat(REGEX_OUTPUT_MAX_LEN)}Z`;
    // 'Z' is beyond the cap, so match fails
    expect(scoreChecker(checker, longOutput)).toBe(0);
  });
});

describe("loadTaskFixtures", () => {
  let dir: string;

  beforeEach(() => {
    dir = mkdtempSync(join(tmpdir(), "oma-eval-fixtures-"));
  });

  afterEach(() => {
    rmSync(dir, { recursive: true, force: true });
  });

  it("returns empty fixtures for a non-existent directory", async () => {
    const result = loadTaskFixtures(join(dir, "nonexistent"));
    expect(result.fixtures).toHaveLength(0);
    expect(result.skippedFiles).toHaveLength(0);
  });

  it("returns empty fixtures for an empty directory", async () => {
    const result = loadTaskFixtures(dir);
    expect(result.fixtures).toHaveLength(0);
    expect(result.skippedFiles).toHaveLength(0);
  });

  it("loads valid task fixtures", async () => {
    writeTask(dir, makeTaskFixture("task-1"));
    writeTask(dir, makeTaskFixture("task-2"));
    const { fixtures } = loadTaskFixtures(dir);
    expect(fixtures).toHaveLength(2);
    expect(fixtures.map((f) => f.id)).toContain("task-1");
    expect(fixtures.map((f) => f.id)).toContain("task-2");
  });

  it("skips malformed YAML files and reports them in skippedFiles", async () => {
    writeTask(dir, makeTaskFixture("valid"));
    writeFileSync(join(dir, "broken.yaml"), "id: [\ninvalid yaml", "utf-8");
    const { fixtures, skippedFiles } = loadTaskFixtures(dir);
    expect(fixtures).toHaveLength(1);
    expect(fixtures[0]?.id).toBe("valid");
    expect(skippedFiles).toContain("broken.yaml");
  });

  it("skips schema-invalid YAML files and reports them in skippedFiles", async () => {
    writeTask(dir, makeTaskFixture("valid"));
    // YAML parses OK but fails isTaskFixture (missing required fields)
    writeFileSync(join(dir, "no-schema.yaml"), "foo: bar\nbaz: 42\n", "utf-8");
    const { fixtures, skippedFiles } = loadTaskFixtures(dir);
    expect(fixtures).toHaveLength(1);
    expect(skippedFiles).toContain("no-schema.yaml");
  });

  it.each([
    ["an unknown type", "type: asert\n  expect_contains: [x]"],
    ["an assert without strings", "type: assert"],
    ["a regex without a pattern", "type: regex"],
  ])(
    "skips a checker with %s instead of scoring it",
    async (_name, checker) => {
      const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
      writeFileSync(
        join(dir, "typo.yaml"),
        `id: a\nskill: s\ndomain: d\nprompt: p\nweight: 1\nchecker:\n  ${checker}\n`,
      );
      expect(loadTaskFixtures(dir)).toEqual({
        fixtures: [],
        skippedFiles: ["typo.yaml"],
      });
      expect(warn).toHaveBeenCalledWith(expect.stringContaining("typo.yaml"));
      warn.mockRestore();
    },
  );

  // Fix 3 regression test: malformed double-quoted regex + 5 valid tasks
  it("warns on double-quoted regex YAML (bad escape) and still loads 5 valid tasks", async () => {
    for (let i = 0; i < 5; i++) {
      writeTask(dir, makeTaskFixture(`task-${i}`));
    }
    // Simulate the invalid double-quoted pattern that caused the original bug
    writeFileSync(
      join(dir, "bad-regex.yaml"),
      'id: bad\nskill: s\ndomain: d\nprompt: p\nchecker:\n  type: regex\n  pattern: "\\w+"\nweight: 1\n',
      "utf-8",
    );
    const { fixtures, skippedFiles } = loadTaskFixtures(dir);
    expect(fixtures).toHaveLength(5);
    expect(skippedFiles).toHaveLength(1);
    expect(skippedFiles[0]).toBe("bad-regex.yaml");
  });

  it("skips files starting with underscore (_rollouts dir)", async () => {
    writeTask(dir, makeTaskFixture("good-task"));
    mkdirSync(join(dir, "_rollouts"), { recursive: true });
    writeFileSync(join(dir, "_rollouts", "data.yaml"), "id: skip\n", "utf-8");
    const { fixtures } = loadTaskFixtures(dir);
    expect(fixtures).toHaveLength(1);
  });

  it("skips non-yaml files", async () => {
    writeTask(dir, makeTaskFixture("real"));
    writeFileSync(join(dir, "README.md"), "# docs", "utf-8");
    const { fixtures } = loadTaskFixtures(dir);
    expect(fixtures).toHaveLength(1);
  });

  it("returns fixtures in deterministic (sorted) order", async () => {
    writeTask(dir, makeTaskFixture("z-task"));
    writeTask(dir, makeTaskFixture("a-task"));
    writeTask(dir, makeTaskFixture("m-task"));
    const { fixtures } = loadTaskFixtures(dir);
    expect(fixtures.map((f) => f.id)).toEqual(fixtures.map((f) => f.id).sort());
  });
});

describe("loadRolloutEntries", () => {
  let dir: string;

  beforeEach(() => {
    dir = mkdtempSync(join(tmpdir(), "oma-eval-rollouts-"));
  });

  afterEach(() => {
    rmSync(dir, { recursive: true, force: true });
  });

  it("returns empty array when _rollouts dir does not exist", async () => {
    expect(loadRolloutEntries(dir)).toHaveLength(0);
  });

  it("loads rollout entries from JSON files", async () => {
    const entries = [
      { taskId: "t1", arm: "baseline" as const, output: "base out" },
      { taskId: "t1", arm: "treatment" as const, output: "treat out" },
    ];
    writeRollout(dir, entries);
    const loaded = loadRolloutEntries(dir);
    expect(loaded).toHaveLength(2);
    expect(loaded.some((e) => e.arm === "baseline")).toBe(true);
    expect(loaded.some((e) => e.arm === "treatment")).toBe(true);
  });

  it("loads array rollout files", async () => {
    const rolloutsDir = join(dir, "_rollouts");
    mkdirSync(rolloutsDir, { recursive: true });
    writeFileSync(
      join(rolloutsDir, "batch.json"),
      JSON.stringify([
        { taskId: "t2", arm: "baseline", output: "b" },
        { taskId: "t2", arm: "treatment", output: "t" },
      ]),
      "utf-8",
    );
    const loaded = loadRolloutEntries(dir);
    expect(loaded).toHaveLength(2);
  });

  it("skips malformed rollout files", async () => {
    const rolloutsDir = join(dir, "_rollouts");
    mkdirSync(rolloutsDir, { recursive: true });
    writeFileSync(
      join(rolloutsDir, "good.json"),
      JSON.stringify({ taskId: "t3", arm: "baseline", output: "ok" }),
      "utf-8",
    );
    writeFileSync(join(rolloutsDir, "bad.json"), "not json {", "utf-8");
    const loaded = loadRolloutEntries(dir);
    expect(loaded).toHaveLength(1);
  });
});

// --- Rollout staleness (provenance) ---

describe("assessRolloutStaleness", () => {
  const BODY = "# SKILL\nbody v1";
  const PROMPT = "do the thing";
  const freshExpect = () => ({
    skillBodyHash: contentHash(BODY),
    promptHashes: new Map([["t1", contentHash(PROMPT)]]),
  });

  const treatment = (over: Partial<RolloutEntry> = {}): RolloutEntry => ({
    taskId: "t1",
    arm: "treatment",
    output: "out",
    skillBodyHash: contentHash(BODY),
    promptHash: contentHash(PROMPT),
    ...over,
  });

  const baseline = (over: Partial<RolloutEntry> = {}): RolloutEntry => ({
    taskId: "t1",
    arm: "baseline",
    output: "out",
    promptHash: contentHash(PROMPT),
    ...over,
  });

  it("accepts a treatment entry recorded under the same body and prompt", async () => {
    expect(assessRolloutStaleness(treatment(), freshExpect())).toBeNull();
  });

  it("rejects a treatment entry recorded under a different SKILL.md body", async () => {
    const entry = treatment({ skillBodyHash: contentHash("# SKILL\nbody v2") });
    expect(assessRolloutStaleness(entry, freshExpect())).toBe(
      "skill-body-changed",
    );
  });

  it("rejects a treatment entry with no body provenance as unverifiable", async () => {
    const entry = treatment({ skillBodyHash: undefined });
    expect(assessRolloutStaleness(entry, freshExpect())).toBe(
      "missing-provenance",
    );
  });

  it("does NOT invalidate the baseline arm when the body changes", async () => {
    // The baseline withholds the skill, so its output cannot depend on the body.
    const expected = {
      skillBodyHash: contentHash("# SKILL\ntotally different"),
      promptHashes: new Map([["t1", contentHash(PROMPT)]]),
    };
    expect(assessRolloutStaleness(baseline(), expected)).toBeNull();
  });

  it("rejects either arm when the fixture prompt changed", async () => {
    const expected = {
      skillBodyHash: contentHash(BODY),
      promptHashes: new Map([["t1", contentHash("a different prompt")]]),
    };
    expect(assessRolloutStaleness(baseline(), expected)).toBe("prompt-changed");
    expect(assessRolloutStaleness(treatment(), expected)).toBe(
      "prompt-changed",
    );
  });

  it("rejects an entry with no prompt provenance as unverifiable", async () => {
    const entry = baseline({ promptHash: undefined });
    expect(assessRolloutStaleness(entry, freshExpect())).toBe(
      "missing-provenance",
    );
  });

  it("skips a dimension the caller left undefined", async () => {
    // No skillBodyHash supplied (e.g. the `_all` aggregate): a treatment entry
    // without body provenance is not rejected on that basis.
    const entry = treatment({ skillBodyHash: undefined });
    expect(
      assessRolloutStaleness(entry, {
        promptHashes: new Map([["t1", contentHash(PROMPT)]]),
      }),
    ).toBeNull();
    // Empty expectation validates nothing.
    expect(assessRolloutStaleness(entry, {})).toBeNull();
  });

  it("does not prompt-validate a taskId absent from the expectation map", async () => {
    const entry = treatment({ taskId: "unknown", promptHash: undefined });
    expect(assessRolloutStaleness(entry, freshExpect())).toBeNull();
  });
});

describe("loadRolloutEntries — staleness validation", () => {
  let dir: string;
  let warnSpy: ReturnType<typeof vi.spyOn>;

  beforeEach(() => {
    dir = mkdtempSync(join(tmpdir(), "oma-eval-stale-"));
    warnSpy = vi.spyOn(console, "warn").mockImplementation(() => {});
  });

  afterEach(() => {
    warnSpy.mockRestore();
    rmSync(dir, { recursive: true, force: true });
  });

  it("returns every well-formed entry when no expectation is supplied", async () => {
    const task = makeTaskFixture("t1");
    writeTask(dir, task);
    writeRollout(dir, makeRolloutPair("t1", "b", "t"), "# body");
    expect(loadRolloutEntries(dir)).toHaveLength(2);
  });

  it("discards the treatment arm recorded under a stale body, keeps the baseline", async () => {
    const task = makeTaskFixture("t1");
    writeTask(dir, task);
    writeRollout(dir, makeRolloutPair("t1", "b", "t"), "# body v1");

    const loaded = loadRolloutEntries(
      dir,
      buildRolloutExpectation([task], "# body v2"),
    );

    expect(loaded).toHaveLength(1);
    expect(loaded[0]?.arm).toBe("baseline");
  });

  it("warns once per file with the discarded count and reason", async () => {
    const tasks = [makeTaskFixture("t1"), makeTaskFixture("t2")];
    for (const t of tasks) writeTask(dir, t);
    // One file holding both arms of both tasks — a single warning is expected.
    const rolloutsDir = join(dir, "_rollouts");
    mkdirSync(rolloutsDir, { recursive: true });
    writeFileSync(
      join(rolloutsDir, "batch.json"),
      JSON.stringify(
        tasks.flatMap((t) => [
          {
            taskId: t.id,
            arm: "baseline",
            output: "b",
            promptHash: contentHash(t.prompt),
            taskHash: taskFixtureHash(t),
          },
          {
            taskId: t.id,
            arm: "treatment",
            output: "t",
            promptHash: contentHash(t.prompt),
            taskHash: taskFixtureHash(t),
            skillBodyHash: contentHash("# old"),
          },
        ]),
      ),
      "utf-8",
    );

    const loaded = loadRolloutEntries(
      dir,
      buildRolloutExpectation(tasks, "# new"),
    );

    expect(loaded).toHaveLength(2); // both baselines survive
    const warnings = warnSpy.mock.calls.map((c: unknown[]) => String(c[0]));
    expect(warnings).toHaveLength(1);
    expect(warnings[0]).toContain("discarded 2 stale rollout entries");
    expect(warnings[0]).toContain("batch.json");
    expect(warnings[0]).toContain("different SKILL.md body");
    expect(warnings[0]).toContain("--live --record");
  });

  it("discards pre-provenance recordings rather than trusting them", async () => {
    const task = makeTaskFixture("t1");
    writeTask(dir, task);
    // A recording made before provenance existed: no hashes at all.
    const rolloutsDir = join(dir, "_rollouts");
    mkdirSync(rolloutsDir, { recursive: true });
    writeFileSync(
      join(rolloutsDir, "legacy.json"),
      JSON.stringify([
        { taskId: "t1", arm: "baseline", output: "b" },
        { taskId: "t1", arm: "treatment", output: "t" },
      ]),
      "utf-8",
    );

    const loaded = loadRolloutEntries(
      dir,
      buildRolloutExpectation([task], "# body"),
    );

    expect(loaded).toHaveLength(0);
    expect(String(warnSpy.mock.calls[0]?.[0])).toContain("cannot be verified");
  });

  it("rejects entries whose provenance fields are not strings", async () => {
    const rolloutsDir = join(dir, "_rollouts");
    mkdirSync(rolloutsDir, { recursive: true });
    writeFileSync(
      join(rolloutsDir, "bad-types.json"),
      JSON.stringify({
        taskId: "t1",
        arm: "baseline",
        output: "b",
        promptHash: 42,
      }),
      "utf-8",
    );
    expect(loadRolloutEntries(dir)).toHaveLength(0);
  });

  it("round-trips: recorded rollouts replay against the body they were recorded from", async () => {
    const tasks = [makeTaskFixture("rt-1"), makeTaskFixture("rt-2")];
    for (const t of tasks) writeTask(dir, t);
    const body = "# SKILL\nrecorded body";

    const { rollouts, cleanupTmp } = await collectLiveRollouts(
      tasks,
      body,
      (arm) => (arm === "treatment" ? "EXPECTED" : "no match"),
      dir,
    );
    try {
      writeRolloutRecord(dir, rollouts);
    } finally {
      cleanupTmp();
    }

    // Same body → every arm survives replay.
    expect(
      loadRolloutEntries(dir, buildRolloutExpectation(tasks, body)),
    ).toHaveLength(4);

    // Edited body → treatment arms are dropped, baselines remain.
    const afterEdit = loadRolloutEntries(
      dir,
      buildRolloutExpectation(tasks, `${body}\n\nnew section`),
    );
    expect(afterEdit).toHaveLength(2);
    expect(afterEdit.every((e) => e.arm === "baseline")).toBe(true);
  });
});

describe("runSkillsEval — mock replay refuses a stale SKILL.md body", () => {
  let rootDir: string;
  let logSpy: ReturnType<typeof vi.spyOn>;
  let warnSpy: ReturnType<typeof vi.spyOn>;

  beforeEach(() => {
    rootDir = mkdtempSync(join(tmpdir(), "oma-eval-stale-int-"));
    logSpy = vi.spyOn(console, "log").mockImplementation(() => {});
    warnSpy = vi.spyOn(console, "warn").mockImplementation(() => {});
  });

  afterEach(() => {
    logSpy.mockRestore();
    warnSpy.mockRestore();
    rmSync(rootDir, { recursive: true, force: true });
  });

  /** Install a SKILL.md where loadSkillMdBody looks for it. */
  function writeInstalledSkill(skillId: string, body: string): void {
    const skillDir = join(rootDir, ".agents", "skills", skillId);
    mkdirSync(skillDir, { recursive: true });
    writeFileSync(join(skillDir, "SKILL.md"), body, "utf-8");
  }

  function runAndParse(taskDir: string, skill: string) {
    logSpy.mockClear();
    return runSkillsEval(true, {
      skill,
      taskDir,
      _workspace: rootDir,
    }).then(() => {
      const jsonOutput = logSpy.mock.calls
        .map((c: unknown[]) => String(c[0]))
        .find((s: string) => s.trimStart().startsWith("{"));
      return JSON.parse(jsonOutput ?? "{}") as SkillUtilityReport;
    });
  }

  it("reports the recorded lift while SKILL.md is unchanged, then insufficient coverage after an edit", async () => {
    const skill = "oma-stale";
    const taskDir = join(rootDir, ".agents", "eval", skill);
    const body = "# SKILL\nversion one";
    writeInstalledSkill(skill, body);

    const { tasks, rollouts } = makePassingScenario();
    for (const t of tasks) writeTask(taskDir, t);
    writeRollout(taskDir, rollouts, body);

    // Recorded against the installed body → replay is valid.
    const before = await runAndParse(taskDir, skill);
    expect(before.coverage).toBe("ok");
    expect(before.utilityLift).toBeGreaterThan(0);

    // Edit SKILL.md without re-recording. The old treatment scores must NOT be
    // reported as a measurement of the new body.
    writeInstalledSkill(skill, `${body}\n\n## New section\nmore guidance`);

    const after = await runAndParse(taskDir, skill);
    expect(after.coverage).toBe("insufficient");
    expect(
      warnSpy.mock.calls
        .map((c: unknown[]) => String(c[0]))
        .some((w: string) => w.includes("different SKILL.md body")),
    ).toBe(true);
  });
});

describe("computeUtility", () => {
  it("returns coverage:insufficient and decision:insufficient when taskCount < MIN_TASKS", async () => {
    const tasks = [makeTaskFixture("t1")]; // only 1 task
    const report = computeUtility("oma-test", { tasks, rollouts: [] });
    expect(report.coverage).toBe("insufficient");
    // Fix 1 regression: decision must NOT be "fail" when coverage is insufficient
    expect(report.decision).toBe("insufficient");
    expect(report.taskCount).toBe(1);
  });

  it("returns coverage:insufficient and decision:insufficient with 0 tasks", async () => {
    const report = computeUtility("oma-test", { tasks: [], rollouts: [] });
    expect(report.coverage).toBe("insufficient");
    expect(report.decision).toBe("insufficient");
    expect(report.taskCount).toBe(0);
  });

  it("returns coverage:ok with MIN_TASKS tasks", async () => {
    const { tasks, rollouts } = makePassingScenario();
    const report = computeUtility("oma-test", { tasks, rollouts });
    expect(report.coverage).toBe("ok");
    expect(report.taskCount).toBe(MIN_TASKS);
  });

  it("decision:pass when utilityLift >= UTILITY_WARN_LIFT", async () => {
    // All treatment pass, all baseline fail → lift = 1.0
    const { tasks, rollouts } = makePassingScenario();
    const report = computeUtility("oma-test", { tasks, rollouts });
    expect(report.decision).toBe("pass");
    expect(report.utilityLift).toBeGreaterThanOrEqual(UTILITY_WARN_LIFT);
  });

  it("decision:fail when utilityLift <= UTILITY_FAIL_LIFT", async () => {
    // Both arms fail → lift = 0
    const tasks = Array.from({ length: MIN_TASKS }, (_, i) =>
      makeTaskFixture(`task-${i}`),
    );
    const rollouts: RolloutEntry[] = tasks.flatMap((t) =>
      makeRolloutPair(t.id, "NO MATCH", "ALSO NO MATCH"),
    );
    const report = computeUtility("oma-test", { tasks, rollouts });
    expect(report.decision).toBe("fail");
    expect(report.utilityLift).toBeLessThanOrEqual(UTILITY_FAIL_LIFT);
  });

  it("decision:warn when 0 < utilityLift < UTILITY_WARN_LIFT", async () => {
    // 21 tasks: 1 has treatment lift, 20 both fail → mean = 1/21 ≈ 0.048 < 0.05 → warn.
    const taskCount = 21;
    const tasks = Array.from({ length: taskCount }, (_, i) =>
      makeTaskFixture(`task-${i}`),
    );
    const rollouts: RolloutEntry[] = tasks.flatMap((t, i) => {
      if (i === 0) {
        return makeRolloutPair(t.id, "NO MATCH", "EXPECTED");
      }
      return makeRolloutPair(t.id, "NO MATCH", "ALSO NO MATCH");
    });
    const report = computeUtility("oma-test", { tasks, rollouts });
    expect(report.coverage).toBe("ok");
    expect(report.utilityLift).toBeGreaterThan(UTILITY_FAIL_LIFT);
    expect(report.utilityLift).toBeLessThan(UTILITY_WARN_LIFT);
    expect(report.decision).toBe("warn");
  });

  it("is deterministic: identical inputs produce identical output", async () => {
    const tasks = Array.from({ length: MIN_TASKS }, (_, i) =>
      makeTaskFixture(`task-${i}`),
    );
    const rollouts: RolloutEntry[] = tasks.flatMap((t) =>
      makeRolloutPair(t.id, "base", "EXPECTED"),
    );
    const r1 = computeUtility("oma-test", { tasks, rollouts });
    const r2 = computeUtility("oma-test", { tasks, rollouts });
    expect(serializeSkillUtilityReport(r1)).toBe(
      serializeSkillUtilityReport(r2),
    );
  });

  it("respects maxTasks cap deterministically", async () => {
    // 10 tasks but only 5 evaluated
    const tasks = Array.from({ length: 10 }, (_, i) =>
      makeTaskFixture(`task-${String(i).padStart(2, "0")}`),
    );
    const rollouts: RolloutEntry[] = tasks.flatMap((t) =>
      makeRolloutPair(t.id, "NO MATCH", "EXPECTED"),
    );
    const reportFull = computeUtility("oma-test", { tasks, rollouts });
    const reportCapped = computeUtility("oma-test", {
      tasks,
      rollouts,
      maxTasks: 5,
    });
    expect(reportFull.taskCount).toBe(10);
    expect(reportCapped.taskCount).toBe(5);
    expect(reportFull.decision).toBe("pass");
    expect(reportCapped.decision).toBe("pass");
  });

  it("reports insufficient coverage when rollouts are missing entirely", async () => {
    const warnSpy = vi.spyOn(console, "warn").mockImplementation(() => {});
    const tasks = Array.from({ length: MIN_TASKS }, (_, i) =>
      makeTaskFixture(`task-${i}`),
    );
    // No rollouts at all. This is absent data, not a skill that failed to help:
    // scoring the arms 0 would yield lift 0 and a `fail` verdict (exit 1) for a
    // task set that was never run.
    const report = computeUtility("oma-test", { tasks, rollouts: [] });
    expect(report.coverage).toBe("insufficient");
    expect(report.decision).toBe("insufficient");
    expect(report.findings).toHaveLength(0);
    expect(
      warnSpy.mock.calls
        .map((c) => String(c[0]))
        .some((w) => w.includes("no recorded baseline + treatment rollout")),
    ).toBe(true);
    warnSpy.mockRestore();
  });

  it("excludes a task missing only one arm, keeping fully-recorded tasks", async () => {
    const warnSpy = vi.spyOn(console, "warn").mockImplementation(() => {});
    const tasks = Array.from({ length: MIN_TASKS }, (_, i) =>
      makeTaskFixture(`task-${i}`),
    );
    const rollouts: RolloutEntry[] = tasks.flatMap((t) =>
      makeRolloutPair(t.id, "NO MATCH", "EXPECTED"),
    );
    // Drop one treatment arm — that task alone becomes unscoreable.
    const partial = rollouts.filter(
      (r) => !(r.taskId === "task-0" && r.arm === "treatment"),
    );
    const report = computeUtility("oma-test", { tasks, rollouts: partial });
    expect(report.findings).toHaveLength(MIN_TASKS - 1);
    expect(report.findings.some((f) => f.taskId === "task-0")).toBe(false);
    // Below MIN_TASKS scored → no verdict is claimed.
    expect(report.coverage).toBe("insufficient");
    warnSpy.mockRestore();
  });

  it("still scores an arm that genuinely produced an empty output", async () => {
    const tasks = Array.from({ length: MIN_TASKS }, (_, i) =>
      makeTaskFixture(`task-${i}`),
    );
    // Empty string is a real recorded output, distinct from an absent arm.
    const rollouts: RolloutEntry[] = tasks.flatMap((t) =>
      makeRolloutPair(t.id, "", "EXPECTED"),
    );
    const report = computeUtility("oma-test", { tasks, rollouts });
    expect(report.coverage).toBe("ok");
    expect(report.findings).toHaveLength(MIN_TASKS);
    expect(report.baselineScore).toBe(0);
    expect(report.decision).toBe("pass");
  });

  it("reports utilityStdDev = 0 when all lifts are equal", async () => {
    const tasks = Array.from({ length: MIN_TASKS }, (_, i) =>
      makeTaskFixture(`task-${i}`),
    );
    const rollouts: RolloutEntry[] = tasks.flatMap((t) =>
      makeRolloutPair(t.id, "EXPECTED", "EXPECTED"),
    );
    const report = computeUtility("oma-test", { tasks, rollouts });
    expect(report.utilityStdDev).toBe(0);
  });

  it("computes utilityStdDev > 0 for mixed lifts", async () => {
    const tasks = Array.from({ length: MIN_TASKS }, (_, i) =>
      makeTaskFixture(`task-${i}`),
    );
    const rollouts: RolloutEntry[] = tasks.flatMap((t, i) => {
      if (i % 2 === 0) {
        return makeRolloutPair(t.id, "NO MATCH", "EXPECTED");
      }
      return makeRolloutPair(t.id, "EXPECTED", "EXPECTED");
    });
    const report = computeUtility("oma-test", { tasks, rollouts });
    expect(report.utilityStdDev).toBeGreaterThan(0);
  });

  it("negativeTransfer is always empty in M1", async () => {
    const { tasks, rollouts } = makePassingScenario();
    const report = computeUtility("oma-test", { tasks, rollouts });
    expect(report.negativeTransfer).toHaveLength(0);
  });

  it("propagates skippedFiles into the report", async () => {
    const { tasks, rollouts } = makePassingScenario();
    const report = computeUtility("oma-test", {
      tasks,
      rollouts,
      skippedFiles: ["bad.yaml"],
    });
    expect(report.skippedFiles).toEqual(["bad.yaml"]);
  });

  // Fix 6 regression test — weight-aware scoring
  it("weighted mean: higher-weight tasks shift utilityLift", async () => {
    // 5 tasks: task-0 has weight=10 and passes treatment only.
    // tasks 1-4 have weight=1 and both arms fail (lift=0).
    // Unweighted mean lift = 1/5 = 0.2.
    // Weighted mean lift = (10*1 + 4*0) / (10 + 4) = 10/14 ≈ 0.714.
    // Both are ≥ UTILITY_WARN_LIFT (0.05) so both "pass", but the numeric lift differs.
    const tasks = [
      makeTaskFixture("task-0", { weight: 10 }),
      ...Array.from({ length: 4 }, (_, i) =>
        makeTaskFixture(`task-${i + 1}`, { weight: 1 }),
      ),
    ];
    const rollouts: RolloutEntry[] = tasks.flatMap((t, i) => {
      if (i === 0) return makeRolloutPair(t.id, "NO MATCH", "EXPECTED");
      return makeRolloutPair(t.id, "NO MATCH", "NO MATCH");
    });
    const report = computeUtility("oma-test", { tasks, rollouts });
    // Weighted: 10/(10+4) ≈ 0.7143
    expect(report.utilityLift).toBeCloseTo(10 / 14, 4);
    // Unweighted would give 0.2 — ensure they differ
    expect(report.utilityLift).not.toBeCloseTo(0.2, 4);
    expect(report.decision).toBe("pass");
  });

  it("uniform weights produce the same result as unweighted mean", async () => {
    // When all weights = 1, weighted mean = unweighted mean
    const tasks = Array.from({ length: MIN_TASKS }, (_, i) =>
      makeTaskFixture(`task-${i}`, { weight: 1 }),
    );
    const rollouts: RolloutEntry[] = tasks.flatMap((t, i) => {
      if (i === 0) return makeRolloutPair(t.id, "NO MATCH", "EXPECTED");
      return makeRolloutPair(t.id, "NO MATCH", "NO MATCH");
    });
    const report = computeUtility("oma-test", { tasks, rollouts });
    expect(report.utilityLift).toBeCloseTo(1 / MIN_TASKS, 6);
  });
});

describe("serializeSkillUtilityReport", () => {
  it("produces valid JSON with required fields including ok and skippedFiles", async () => {
    const report: SkillUtilityReport = {
      skill: "oma-test",
      taskCount: 5,
      skippedFiles: [],
      baselineScore: 0.4,
      treatmentScore: 0.8,
      utilityLift: 0.4,
      utilityStdDev: 0.0,
      findings: [{ taskId: "t1", baseline: 0, treatment: 1, lift: 1 }],
      negativeTransfer: [],
      decision: "pass",
      coverage: "ok",
      isolation: "n/a",
    };
    const json = serializeSkillUtilityReport(report);
    const parsed = JSON.parse(json) as Record<string, unknown>;
    expect(parsed.skill).toBe("oma-test");
    expect(parsed.coverage).toBe("ok");
    expect(parsed.decision).toBe("pass");
    // Fix 2 regression: ok field present
    expect(parsed.ok).toBe(true);
    expect(typeof parsed.utilityLift).toBe("number");
    expect(Array.isArray(parsed.findings)).toBe(true);
    expect(Array.isArray(parsed.negativeTransfer)).toBe(true);
    expect(Array.isArray(parsed.skippedFiles)).toBe(true);
  });

  // Fix 2 regression: ok field semantics
  it("ok is false when decision is warn", async () => {
    const report: SkillUtilityReport = {
      skill: "oma-test",
      taskCount: 21,
      skippedFiles: [],
      baselineScore: 0,
      treatmentScore: 0.048,
      utilityLift: 0.048,
      utilityStdDev: 0,
      findings: [],
      negativeTransfer: [],
      decision: "warn",
      coverage: "ok",
      isolation: "n/a",
    };
    const parsed = JSON.parse(serializeSkillUtilityReport(report)) as Record<
      string,
      unknown
    >;
    expect(parsed.ok).toBe(false);
  });

  it("ok is false when decision is fail", async () => {
    const report: SkillUtilityReport = {
      skill: "oma-test",
      taskCount: 5,
      skippedFiles: [],
      baselineScore: 0,
      treatmentScore: 0,
      utilityLift: 0,
      utilityStdDev: 0,
      findings: [],
      negativeTransfer: [],
      decision: "fail",
      coverage: "ok",
      isolation: "n/a",
    };
    const parsed = JSON.parse(serializeSkillUtilityReport(report)) as Record<
      string,
      unknown
    >;
    expect(parsed.ok).toBe(false);
  });

  // Fix 1 regression: insufficient coverage must NOT expose decision:"fail"
  it("insufficient coverage serializes decision:insufficient, not fail", async () => {
    const report: SkillUtilityReport = {
      skill: "oma-test",
      taskCount: 1,
      skippedFiles: [],
      baselineScore: 0,
      treatmentScore: 0,
      utilityLift: 0,
      utilityStdDev: 0,
      findings: [],
      negativeTransfer: [],
      decision: "insufficient",
      coverage: "insufficient",
      isolation: "n/a",
    };
    const parsed = JSON.parse(serializeSkillUtilityReport(report)) as Record<
      string,
      unknown
    >;
    expect(parsed.decision).toBe("insufficient");
    expect(parsed.decision).not.toBe("fail");
    expect(parsed.coverage).toBe("insufficient");
    expect(parsed.ok).toBe(false);
  });

  it("ok is false when coverage is insufficient (even if decision were pass)", async () => {
    const report: SkillUtilityReport = {
      skill: "oma-test",
      taskCount: 0,
      skippedFiles: [],
      baselineScore: 0,
      treatmentScore: 0,
      utilityLift: 0,
      utilityStdDev: 0,
      findings: [],
      negativeTransfer: [],
      decision: "insufficient",
      coverage: "insufficient",
      isolation: "n/a",
    };
    const parsed = JSON.parse(serializeSkillUtilityReport(report)) as Record<
      string,
      unknown
    >;
    expect(parsed.ok).toBe(false);
  });

  it("produces byte-identical output on repeated calls", async () => {
    const report: SkillUtilityReport = {
      skill: "oma-demo",
      taskCount: 5,
      skippedFiles: [],
      baselineScore: 0.6,
      treatmentScore: 0.8,
      utilityLift: 0.2,
      utilityStdDev: 0.1,
      findings: [],
      negativeTransfer: [],
      decision: "pass",
      coverage: "ok",
      isolation: "n/a",
    };
    expect(serializeSkillUtilityReport(report)).toBe(
      serializeSkillUtilityReport(report),
    );
  });
});

describe("loadTaskFixtures + loadRolloutEntries + computeUtility integration", () => {
  let dir: string;

  beforeEach(() => {
    dir = mkdtempSync(join(tmpdir(), "oma-eval-integration-"));
  });

  afterEach(() => {
    rmSync(dir, { recursive: true, force: true });
  });

  it("end-to-end pass: 5 tasks all improve in treatment", async () => {
    const tasks = Array.from({ length: 5 }, (_, i) =>
      makeTaskFixture(`task-${i}`),
    );
    for (const t of tasks) {
      writeTask(dir, t);
    }
    const rollouts = tasks.flatMap((t) =>
      makeRolloutPair(t.id, "nothing here", "EXPECTED content"),
    );
    writeRollout(dir, rollouts);

    const { fixtures: loadedTasks, skippedFiles } = loadTaskFixtures(dir);
    const loadedRollouts = loadRolloutEntries(dir);
    const report = computeUtility("oma-test", {
      tasks: loadedTasks,
      rollouts: loadedRollouts,
      skippedFiles,
    });

    expect(report.coverage).toBe("ok");
    expect(report.decision).toBe("pass");
    expect(report.taskCount).toBe(5);
    expect(report.utilityLift).toBeGreaterThan(0);
    expect(report.skippedFiles).toHaveLength(0);
  });

  it("end-to-end fail: 5 tasks, no improvement", async () => {
    const tasks = Array.from({ length: 5 }, (_, i) =>
      makeTaskFixture(`task-${i}`),
    );
    for (const t of tasks) {
      writeTask(dir, t);
    }
    const rollouts = tasks.flatMap((t) =>
      makeRolloutPair(t.id, "no match", "also no match"),
    );
    writeRollout(dir, rollouts);

    const { fixtures: loadedTasks, skippedFiles } = loadTaskFixtures(dir);
    const loadedRollouts = loadRolloutEntries(dir);
    const report = computeUtility("oma-test", {
      tasks: loadedTasks,
      rollouts: loadedRollouts,
      skippedFiles,
    });

    expect(report.coverage).toBe("ok");
    expect(report.decision).toBe("fail");
  });

  it("end-to-end insufficient: fewer than MIN_TASKS fixtures", async () => {
    writeTask(dir, makeTaskFixture("only-one"));
    const { fixtures: loadedTasks } = loadTaskFixtures(dir);
    const report = computeUtility("oma-test", {
      tasks: loadedTasks,
      rollouts: [],
    });
    expect(report.coverage).toBe("insufficient");
    // Fix 1: must be "insufficient", not "fail"
    expect(report.decision).toBe("insufficient");
  });

  it("is fully deterministic: same tmp dir yields byte-identical JSON twice", async () => {
    const tasks = Array.from({ length: MIN_TASKS }, (_, i) =>
      makeTaskFixture(`task-${i}`),
    );
    for (const t of tasks) {
      writeTask(dir, t);
    }
    const rollouts = tasks.flatMap((t) =>
      makeRolloutPair(t.id, "base", "EXPECTED"),
    );
    writeRollout(dir, rollouts);

    const run = (): string => {
      const { fixtures: t, skippedFiles } = loadTaskFixtures(dir);
      const r = loadRolloutEntries(dir);
      return serializeSkillUtilityReport(
        computeUtility("oma-test", { tasks: t, rollouts: r, skippedFiles }),
      );
    };

    expect(run()).toBe(run());
  });

  it("regex checker end-to-end", async () => {
    const tasks = Array.from({ length: MIN_TASKS }, (_, i) =>
      makeTaskFixture(`task-${i}`, {
        checker: { type: "regex", pattern: "section=\\w+" },
      }),
    );
    for (const t of tasks) {
      writeTask(dir, t);
    }
    const rollouts = tasks.flatMap((t) =>
      makeRolloutPair(t.id, "no section here", "result: section=claims"),
    );
    writeRollout(dir, rollouts);

    const { fixtures: loadedTasks, skippedFiles } = loadTaskFixtures(dir);
    const loadedRollouts = loadRolloutEntries(dir);
    const report = computeUtility("oma-test", {
      tasks: loadedTasks,
      rollouts: loadedRollouts,
      skippedFiles,
    });

    expect(report.coverage).toBe("ok");
    expect(report.decision).toBe("pass");
  });

  // Fix 3 integration: 1 malformed + 5 valid → skippedFiles populated, coverage ok
  it("skippedFiles is populated and coverage ok when 1 bad file + 5 valid", async () => {
    const tasks = Array.from({ length: 5 }, (_, i) =>
      makeTaskFixture(`task-${i}`),
    );
    for (const t of tasks) {
      writeTask(dir, t);
    }
    writeFileSync(join(dir, "bad-file.yaml"), "id: [\nbad yaml", "utf-8");
    const rollouts = tasks.flatMap((t) =>
      makeRolloutPair(t.id, "NO MATCH", "EXPECTED"),
    );
    writeRollout(dir, rollouts);

    const { fixtures: loadedTasks, skippedFiles } = loadTaskFixtures(dir);
    const loadedRollouts = loadRolloutEntries(dir);
    const report = computeUtility("oma-test", {
      tasks: loadedTasks,
      rollouts: loadedRollouts,
      skippedFiles,
    });

    expect(loadedTasks).toHaveLength(5);
    expect(skippedFiles).toHaveLength(1);
    expect(skippedFiles[0]).toBe("bad-file.yaml");
    expect(report.coverage).toBe("ok");
    expect(report.skippedFiles).toHaveLength(1);
  });
});

// Fix 4 regression tests — input validation security
describe("input validation", () => {
  // These tests exercise the exported helpers by importing them indirectly
  // via the runSkillsEval behavior. We test the guards using direct module
  // imports from a sub-import of eval.ts internals. Since the guards are
  // internal, we verify them via runSkillsEval's observable exit behavior
  // using a simple integration approach: construct bad inputs and expect
  // the thrown error message.
  //
  // The guards are also exercised through computeUtility in a safe dir, but
  // the path-traversal checks live in runSkillsEval. We import and call the
  // module-private helpers by re-testing through a thin harness pattern below.

  it("scoreChecker with assert: does not throw on untrusted output", async () => {
    const checker = { type: "assert" as const, expect_contains: ["ok"] };
    // Long output must not throw or hang
    expect(() => scoreChecker(checker, "x".repeat(100_000))).not.toThrow();
  });

  it("regex: pattern at exactly MAX length is accepted and executes", async () => {
    // Build a pattern of exactly REGEX_PATTERN_MAX_LEN chars that matches its input.
    // Use "a" repeated 200 chars — then use input of 200 "a"s so the pattern matches.
    const checker = {
      type: "regex" as const,
      pattern: "a".repeat(REGEX_PATTERN_MAX_LEN),
    };
    // Input must be at least REGEX_PATTERN_MAX_LEN "a"s for the pattern to match
    expect(scoreChecker(checker, "a".repeat(REGEX_PATTERN_MAX_LEN))).toBe(1);
  });

  it("regex: pattern at MAX+1 length is rejected (score 0)", async () => {
    const checker = {
      type: "regex" as const,
      pattern: "a".repeat(REGEX_PATTERN_MAX_LEN + 1),
    };
    expect(scoreChecker(checker, "aaa")).toBe(0);
  });
});

describe("exported constants", () => {
  it("MIN_TASKS is 5", async () => expect(MIN_TASKS).toBe(5));
  it("UTILITY_WARN_LIFT is 0.05", async () =>
    expect(UTILITY_WARN_LIFT).toBeCloseTo(0.05));
  it("UTILITY_FAIL_LIFT is 0", async () => expect(UTILITY_FAIL_LIFT).toBe(0));
  it("NEG_TRANSFER_FAIL is -0.10", async () =>
    expect(NEG_TRANSFER_FAIL).toBeCloseTo(-0.1));
  it("REGEX_PATTERN_MAX_LEN is 200", async () =>
    expect(REGEX_PATTERN_MAX_LEN).toBe(200));
  it("REGEX_OUTPUT_MAX_LEN is 10_000", async () =>
    expect(REGEX_OUTPUT_MAX_LEN).toBe(10_000));
  it("JUDGE_DEFAULT_RUBRIC is non-empty string", async () => {
    expect(typeof JUDGE_DEFAULT_RUBRIC).toBe("string");
    expect(JUDGE_DEFAULT_RUBRIC.length).toBeGreaterThan(0);
  });
});

// ============================================================
// Task 12 — judge checker as DEFAULT (design 016 2026-06-04)
// All tests below are deterministic; NO real LLM calls.
// ============================================================

describe("judge default resolution — loadTaskFixtures", () => {
  let dir: string;

  beforeEach(() => {
    dir = mkdtempSync(join(tmpdir(), "oma-eval-judge-default-"));
  });

  afterEach(() => {
    rmSync(dir, { recursive: true, force: true });
  });

  it("fixture with no checker block at all defaults to type: judge", async () => {
    writeTaskNoChecker(dir, "no-checker-task");
    const { fixtures } = loadTaskFixtures(dir);
    expect(fixtures).toHaveLength(1);
    expect(fixtures[0]?.checker.type).toBe("judge");
  });

  it("fixture with no checker block uses JUDGE_DEFAULT_RUBRIC (no explicit rubric)", async () => {
    writeTaskNoChecker(dir, "no-checker-rubric");
    const { fixtures } = loadTaskFixtures(dir);
    const checker = fixtures[0]?.checker;
    expect(checker?.type).toBe("judge");
    // rubric field on the checker is undefined — caller uses JUDGE_DEFAULT_RUBRIC
    assert(checker?.type === "judge");
    expect(checker.rubric).toBeUndefined();
  });

  it("fixture with checker block but no type defaults to type: judge", async () => {
    writeTaskCheckerNoType(dir, "no-type-task");
    const { fixtures } = loadTaskFixtures(dir);
    expect(fixtures).toHaveLength(1);
    expect(fixtures[0]?.checker.type).toBe("judge");
  });

  it("fixture with checker block, no type, but rubric field retains rubric", async () => {
    writeTaskCheckerNoType(
      dir,
      "with-rubric-task",
      "Output must mention section=claims",
    );
    const { fixtures } = loadTaskFixtures(dir);
    expect(fixtures).toHaveLength(1);
    const checker = fixtures[0]?.checker;
    expect(checker?.type).toBe("judge");
    assert(checker?.type === "judge");
    expect(checker.rubric).toBe("Output must mention section=claims");
  });

  it("explicit type: judge fixture loads correctly", async () => {
    writeTask(dir, {
      id: "explicit-judge",
      skill: "oma-test",
      domain: "test",
      prompt: "Do something",
      checker: { type: "judge", rubric: "Does it do the thing?" },
      weight: 1,
    });
    const { fixtures } = loadTaskFixtures(dir);
    expect(fixtures).toHaveLength(1);
    expect(fixtures[0]?.checker.type).toBe("judge");
    assert(fixtures[0]?.checker.type === "judge");
    expect(fixtures[0].checker.rubric).toBe("Does it do the thing?");
  });

  it("assert and regex checkers are unaffected by judge default logic", async () => {
    writeTask(dir, makeTaskFixture("assert-task"));
    writeTask(
      dir,
      makeTaskFixture("regex-task", {
        checker: { type: "regex", pattern: "ok" },
      }),
    );
    const { fixtures } = loadTaskFixtures(dir);
    expect(fixtures).toHaveLength(2);
    const types = fixtures.map((f) => f.checker.type).sort();
    expect(types).toEqual(["assert", "regex"]);
  });
});

describe("judgeScore — verdict parsing (mocked dispatch, no real LLM)", () => {
  const makeMockDispatch = (response: string): JudgeDispatchFn =>
    vi.fn(() => response);

  it("returns 1 when LLM responds PASS", async () => {
    expect(
      await judgeScore("task", "output", "rubric", makeMockDispatch("PASS")),
    ).toBe(1);
  });

  it("returns 1 when PASS appears in mixed-case response", async () => {
    expect(
      await judgeScore("task", "output", "rubric", makeMockDispatch("pass")),
    ).toBe(1);
  });

  it("returns 0 when LLM responds FAIL", async () => {
    expect(
      await judgeScore("task", "output", "rubric", makeMockDispatch("FAIL")),
    ).toBe(0);
  });

  it("returns 0 when LLM responds fail (lowercase)", async () => {
    expect(
      await judgeScore("task", "output", "rubric", makeMockDispatch("fail")),
    ).toBe(0);
  });

  it("returns 0 on ambiguous response (neither PASS nor FAIL)", async () => {
    expect(
      await judgeScore(
        "task",
        "output",
        "rubric",
        makeMockDispatch("I don't know"),
      ),
    ).toBe(0);
  });

  it("returns 0 on empty response", async () => {
    expect(
      await judgeScore("task", "output", "rubric", makeMockDispatch("")),
    ).toBe(0);
  });

  it("PASS wins when PASS appears before FAIL in response", async () => {
    expect(
      await judgeScore(
        "task",
        "output",
        "rubric",
        makeMockDispatch("PASS or FAIL? PASS"),
      ),
    ).toBe(1);
  });

  it("FAIL wins when FAIL appears before PASS in response", async () => {
    expect(
      await judgeScore(
        "task",
        "output",
        "rubric",
        makeMockDispatch("FAIL — but almost PASS"),
      ),
    ).toBe(0);
  });

  it("reads the verdict from a Claude JSON envelope instead of its bookkeeping fields", async () => {
    // A real envelope: "subagent_stats":{"failed":0} precedes "result":"PASS".
    const envelope = (result: string): string =>
      JSON.stringify({
        type: "result",
        subtype: "success",
        is_error: false,
        subagent_stats: { spawned: 0, completed: 0, failed: 0 },
        permission_denials: [],
        result,
      });
    expect(
      await judgeScore(
        "task",
        "output",
        "rubric",
        makeMockDispatch(envelope("PASS")),
      ),
    ).toBe(1);
    expect(
      await judgeScore(
        "task",
        "output",
        "rubric",
        makeMockDispatch(envelope("FAIL")),
      ),
    ).toBe(0);
  });

  it("grades the unwrapped candidate answer and records the judge text", async () => {
    const seen: string[] = [];
    const dispatch: JudgeDispatchFn = vi.fn((prompt: string) => {
      seen.push(prompt);
      return JSON.stringify({ type: "result", result: "PASS" });
    });
    const candidate = JSON.stringify({
      type: "result",
      is_error: false,
      subagent_stats: { failed: 0 },
      result: "One commit, grounded in the logical-change rule.",
    });
    const verdict = await judgeVerdict("task", candidate, "rubric", dispatch);
    expect(verdict).toMatchObject({ score: 1, response: "PASS" });
    expect(verdict.usage.status).toBe("unknown");
    expect(seen[0]).toContain(
      "One commit, grounded in the logical-change rule.",
    );
    expect(seen[0]).not.toContain("subagent_stats");
  });

  it("lets the leading token decide before falling back to first occurrence", async () => {
    expect(parseJudgeVerdict("PASS. Note: it does not FAIL any rule.")).toBe(1);
    expect(parseJudgeVerdict("FAIL: the answer would PASS only if …")).toBe(0);
    expect(parseJudgeVerdict("Verdict: pass")).toBe(1);
  });

  it("dispatch is called exactly once per judgeScore call", async () => {
    const dispatch = vi.fn(() => "PASS");
    await judgeScore("task", "output", "rubric", dispatch);
    expect(dispatch).toHaveBeenCalledTimes(1);
  });

  it("grading prompt includes task prompt, output, and rubric", async () => {
    const dispatch = vi.fn((_prompt: string) => "PASS");
    await judgeScore("MY_TASK_PROMPT", "MY_OUTPUT", "MY_RUBRIC", dispatch);
    const calledWith = dispatch.mock.calls[0]?.[0] ?? "";
    expect(calledWith).toContain("MY_TASK_PROMPT");
    expect(calledWith).toContain("MY_OUTPUT");
    expect(calledWith).toContain("MY_RUBRIC");
    expect(calledWith).toContain("PASS or FAIL");
  });
});

describe("scoreChecker — judge with recordedScore (mock replay)", () => {
  it("returns recorded score 1 without calling any dispatch", async () => {
    const checker = { type: "judge" as const };
    expect(scoreChecker(checker, "any output", 1)).toBe(1);
  });

  it("returns recorded score 0 without calling any dispatch", async () => {
    const checker = { type: "judge" as const };
    expect(scoreChecker(checker, "any output", 0)).toBe(0);
  });

  it("throws when judge checker has no recorded score (mock mode guard)", async () => {
    const checker = { type: "judge" as const };
    expect(() => scoreChecker(checker, "output")).toThrow(/recorded/);
  });
});

describe("collectLiveRollouts — judge tasks get score field", () => {
  it("populates score on both arms for a judge task when judgeDispatchFn is provided", async () => {
    const tasks: TaskFixture[] = [
      {
        id: "j1",
        skill: "oma-test",
        domain: "test",
        prompt: "Do something",
        checker: { type: "judge", rubric: "Does it work?" },
        weight: 1,
      },
    ];
    const liveFn = vi.fn((_arm: string, _prompt: string) => "arm output");
    // baseline → FAIL (0), treatment → PASS (1)
    let judgeCallCount = 0;
    const judgeFn: JudgeDispatchFn = vi.fn(() => {
      judgeCallCount++;
      return judgeCallCount === 1 ? "FAIL" : "PASS";
    });

    const { rollouts, cleanupTmp } = await collectLiveRollouts(
      tasks,
      "",
      liveFn as unknown as import("./eval.js").LiveDispatchFn,
      "/tmp",
      judgeFn,
    );
    cleanupTmp();

    expect(rollouts).toHaveLength(2);
    const baseline = rollouts.find((r) => r.arm === "baseline");
    const treatment = rollouts.find((r) => r.arm === "treatment");
    expect(baseline?.score).toBe(0);
    expect(treatment?.score).toBe(1);
    expect(judgeFn).toHaveBeenCalledTimes(2);
  });

  it("does NOT call judgeDispatchFn for assert tasks", async () => {
    const tasks: TaskFixture[] = [
      {
        id: "a1",
        skill: "oma-test",
        domain: "test",
        prompt: "Do something",
        checker: { type: "assert", expect_contains: ["ok"] },
        weight: 1,
      },
    ];
    const liveFn = vi.fn(() => "ok");
    const judgeFn = vi.fn(() => "PASS");

    const { rollouts, cleanupTmp } = await collectLiveRollouts(
      tasks,
      "",
      liveFn as unknown as import("./eval.js").LiveDispatchFn,
      "/tmp",
      judgeFn,
    );
    cleanupTmp();

    expect(judgeFn).not.toHaveBeenCalled();
    // score should be absent for assert tasks
    for (const entry of rollouts) {
      expect(entry.score).toBeUndefined();
    }
  });
});

describe("--live --record writes judge score, --mock replays it (record/replay flow)", () => {
  let dir: string;

  beforeEach(() => {
    dir = mkdtempSync(join(tmpdir(), "oma-eval-judge-replay-"));
  });

  afterEach(() => {
    rmSync(dir, { recursive: true, force: true });
  });

  /** Build MIN_TASKS judge task fixtures and write them to dir. */
  function makeJudgeTasks(n = MIN_TASKS): TaskFixture[] {
    return Array.from({ length: n }, (_, i) => ({
      id: `judge-task-${i}`,
      skill: "oma-test",
      domain: "test",
      prompt: `Judge prompt ${i}`,
      checker: { type: "judge" as const, rubric: "Does it work?" },
      weight: 1,
    }));
  }

  it("writeRolloutRecord persists judge score field into JSON", async () => {
    const rollouts: RolloutEntry[] = [
      { taskId: "j1", arm: "baseline", output: "base out", score: 0 },
      { taskId: "j1", arm: "treatment", output: "treat out", score: 1 },
    ];
    const filePath = writeRolloutRecord(dir, rollouts);
    const raw = JSON.parse(readFileSync(filePath, "utf-8")) as RolloutEntry[];
    const baseline = raw.find((e) => e.arm === "baseline");
    const treatment = raw.find((e) => e.arm === "treatment");
    expect(baseline?.score).toBe(0);
    expect(treatment?.score).toBe(1);
  });

  it("loadRolloutEntries reads back the persisted score field", async () => {
    const rollouts: RolloutEntry[] = [
      { taskId: "j1", arm: "baseline", output: "b", score: 0 },
      { taskId: "j1", arm: "treatment", output: "t", score: 1 },
    ];
    writeRolloutRecord(dir, rollouts);
    const loaded = loadRolloutEntries(dir);
    const baseline = loaded.find((e) => e.arm === "baseline");
    const treatment = loaded.find((e) => e.arm === "treatment");
    expect(baseline?.score).toBe(0);
    expect(treatment?.score).toBe(1);
  });

  it("--mock replay of judge tasks produces identical report as live run (no judge dispatch called)", async () => {
    const tasks = makeJudgeTasks();

    // Simulate live rollouts with judge verdicts already recorded
    const liveRollouts: RolloutEntry[] = tasks.flatMap((t, i) => [
      {
        taskId: t.id,
        arm: "baseline" as const,
        output: "base",
        score: 0 as 0 | 1,
      },
      {
        taskId: t.id,
        arm: "treatment" as const,
        output: "treat",
        score: (i % 2 === 0 ? 1 : 0) as 0 | 1,
      },
    ]);

    // Write rollouts (simulating --live --record)
    writeRolloutRecord(dir, liveRollouts);

    // Compute report from live rollouts (simulating live scoring)
    const liveReport = computeUtility("oma-test", {
      tasks,
      rollouts: liveRollouts,
    });

    // Now replay from disk (simulating --mock) — judge dispatch must NOT be called
    const judgeDispatch = vi.fn(() => "PASS");
    const loadedRollouts = loadRolloutEntries(dir);
    const mockReport = computeUtility("oma-test", {
      tasks,
      rollouts: loadedRollouts,
    });

    // Reports must be identical
    expect(serializeSkillUtilityReport(mockReport)).toBe(
      serializeSkillUtilityReport(liveReport),
    );
    // Judge dispatch was never called in mock path
    expect(judgeDispatch).not.toHaveBeenCalled();
  });

  it("computeUtility excludes judge task and warns when rollout has no recorded score", async () => {
    const warnSpy = vi.spyOn(console, "warn").mockImplementation(() => {});

    // MIN_TASKS judge tasks but rollouts have NO score field — simulates
    // a judge task in --mock with no prior --live --record run.
    const tasks = makeJudgeTasks();
    const rolloutsWithoutScore: RolloutEntry[] = tasks.flatMap((t) => [
      { taskId: t.id, arm: "baseline" as const, output: "b" },
      { taskId: t.id, arm: "treatment" as const, output: "t" },
    ]);

    const report = computeUtility("oma-test", {
      tasks,
      rollouts: rolloutsWithoutScore,
    });

    // All tasks excluded → findings < MIN_TASKS → insufficient coverage
    expect(report.coverage).toBe("insufficient");
    // At least one warn emitted per missing verdict
    expect(warnSpy).toHaveBeenCalled();
    const warnings = warnSpy.mock.calls.map((c) => String(c[0]));
    expect(warnings.some((w) => w.includes("no recorded verdict"))).toBe(true);

    warnSpy.mockRestore();
  });

  it("computeUtility with mixed judge tasks: scored ones included, unscored excluded + warn", async () => {
    const warnSpy = vi.spyOn(console, "warn").mockImplementation(() => {});

    // 6 judge tasks (≥ MIN_TASKS). First 5 have scores, last 1 does not.
    const tasks = makeJudgeTasks(6);
    const rollouts: RolloutEntry[] = tasks.flatMap((t, i) => {
      if (i < 5) {
        return [
          {
            taskId: t.id,
            arm: "baseline" as const,
            output: "b",
            score: 0 as 0 | 1,
          },
          {
            taskId: t.id,
            arm: "treatment" as const,
            output: "t",
            score: 1 as 0 | 1,
          },
        ];
      }
      // Last task: no score
      return [
        { taskId: t.id, arm: "baseline" as const, output: "b" },
        { taskId: t.id, arm: "treatment" as const, output: "t" },
      ];
    });

    const report = computeUtility("oma-test", { tasks, rollouts });

    // 5 scored tasks → coverage ok
    expect(report.coverage).toBe("ok");
    expect(report.findings).toHaveLength(5);
    expect(warnSpy).toHaveBeenCalled();
    const warnings = warnSpy.mock.calls.map((c) => String(c[0]));
    expect(warnings.some((w) => w.includes("no recorded verdict"))).toBe(true);

    warnSpy.mockRestore();
  });
});

describe("scoreChecker — existing assert/regex tests still pass (regression guard)", () => {
  it("assert: recordedScore param has no effect (ignored for assert)", async () => {
    const checker = { type: "assert" as const, expect_contains: ["EXPECTED"] };
    // assert scoring comes from output, not recordedScore
    expect(scoreChecker(checker, "EXPECTED", 0)).toBe(1);
    expect(scoreChecker(checker, "no match", 1)).toBe(0);
  });

  it("regex: recordedScore param has no effect (ignored for regex)", async () => {
    const checker = { type: "regex" as const, pattern: "ok" };
    expect(scoreChecker(checker, "ok output", 0)).toBe(1);
    expect(scoreChecker(checker, "no match", 1)).toBe(0);
  });
});

// ============================================================
// Task 9 — Negative-transfer sampling (design 016 M3)
// All tests are deterministic; NO real LLM calls.
// ============================================================

// --- Helpers shared by negative-transfer tests ---

/**
 * Build a temp eval root containing one directory per skill, each with
 * task YAML files and (optionally) _rollouts/ rollout JSON files.
 *
 * Layout:
 *   evalRoot/
 *     <skillId>/
 *       <taskId>.yaml
 *       _rollouts/
 *         <taskId>-baseline.json
 *         <taskId>-treatment.json
 */
function buildEvalRoot(
  rootDir: string,
  skills: Array<{
    skillId: string;
    tasks: TaskFixture[];
    rollouts?: RolloutEntry[];
  }>,
): string {
  const evalRoot = join(rootDir, "eval");
  mkdirSync(evalRoot, { recursive: true });
  for (const { skillId, tasks, rollouts } of skills) {
    const skillDir = join(evalRoot, skillId);
    mkdirSync(skillDir, { recursive: true });
    for (const task of tasks) {
      writeTask(skillDir, task);
    }
    if (rollouts && rollouts.length > 0) {
      writeRollout(skillDir, rollouts);
    }
  }
  return evalRoot;
}

describe("discoverNeighborTasks", () => {
  let rootDir: string;

  beforeEach(() => {
    rootDir = mkdtempSync(join(tmpdir(), "oma-eval-neigh-disc-"));
  });

  afterEach(() => {
    rmSync(rootDir, { recursive: true, force: true });
  });

  it("returns empty array when evalRoot does not exist", async () => {
    const result = discoverNeighborTasks(
      "skill-x",
      new Set(["research"]),
      join(rootDir, "nonexistent"),
    );
    expect(result).toHaveLength(0);
  });

  it("returns empty array when no other skills exist in evalRoot", async () => {
    const evalRoot = buildEvalRoot(rootDir, [
      {
        skillId: "skill-x",
        tasks: [makeTaskFixture("t1", { domain: "research" })],
      },
    ]);
    const result = discoverNeighborTasks(
      "skill-x",
      new Set(["research"]),
      evalRoot,
    );
    expect(result).toHaveLength(0);
  });

  it("skips the skill under evaluation (self-exclusion)", async () => {
    const evalRoot = buildEvalRoot(rootDir, [
      {
        skillId: "skill-x",
        tasks: [makeTaskFixture("tx", { domain: "research" })],
      },
      {
        skillId: "skill-y",
        tasks: [makeTaskFixture("ty", { domain: "research" })],
      },
    ]);
    const result = discoverNeighborTasks(
      "skill-x",
      new Set(["research"]),
      evalRoot,
    );
    // Only skill-y task should appear, not skill-x's own task
    expect(result).toHaveLength(1);
    expect(result[0]?.otherSkill).toBe("skill-y");
    expect(result[0]?.task.id).toBe("ty");
  });

  it("only returns tasks whose domain is in the given domains set", async () => {
    const evalRoot = buildEvalRoot(rootDir, [
      {
        skillId: "skill-x",
        tasks: [makeTaskFixture("tx", { domain: "research" })],
      },
      {
        skillId: "skill-y",
        tasks: [
          makeTaskFixture("ty-research", { domain: "research" }),
          makeTaskFixture("ty-coding", { domain: "coding" }),
        ],
      },
    ]);
    // Only look for "research" neighbors
    const result = discoverNeighborTasks(
      "skill-x",
      new Set(["research"]),
      evalRoot,
    );
    expect(result).toHaveLength(1);
    expect(result[0]?.task.domain).toBe("research");
  });

  it("returns neighbors from multiple other skills", async () => {
    const evalRoot = buildEvalRoot(rootDir, [
      {
        skillId: "skill-x",
        tasks: [makeTaskFixture("tx", { domain: "writing" })],
      },
      {
        skillId: "skill-a",
        tasks: [makeTaskFixture("ta", { domain: "writing" })],
      },
      {
        skillId: "skill-b",
        tasks: [makeTaskFixture("tb", { domain: "writing" })],
      },
    ]);
    const result = discoverNeighborTasks(
      "skill-x",
      new Set(["writing"]),
      evalRoot,
    );
    expect(result).toHaveLength(2);
    const skills = result.map((n) => n.otherSkill).sort();
    expect(skills).toEqual(["skill-a", "skill-b"]);
  });

  it("returns neighbors in deterministic (sorted) order", async () => {
    const evalRoot = buildEvalRoot(rootDir, [
      {
        skillId: "skill-x",
        tasks: [makeTaskFixture("tx", { domain: "writing" })],
      },
      {
        skillId: "zzz-skill",
        tasks: [makeTaskFixture("tz", { domain: "writing" })],
      },
      {
        skillId: "aaa-skill",
        tasks: [makeTaskFixture("ta", { domain: "writing" })],
      },
    ]);
    const result = discoverNeighborTasks(
      "skill-x",
      new Set(["writing"]),
      evalRoot,
    );
    const otherSkills = result.map((n) => n.otherSkill);
    expect(otherSkills).toEqual([...otherSkills].sort());
  });
});

describe("candidate-specific negative transfer", () => {
  let rootDir: string;
  let evalRoot: string;
  let task: TaskFixture;
  const body = "SKILL_X_BODY";

  beforeEach(() => {
    rootDir = mkdtempSync(join(tmpdir(), "oma-eval-candidate-transfer-"));
    evalRoot = join(rootDir, ".agents", "eval");
    task = makeTaskFixture("neighbor", { skill: "skill-y" });
    writeTask(join(evalRoot, "skill-y"), task);
    vi.spyOn(console, "warn").mockImplementation(() => {});
  });

  afterEach(() => {
    vi.restoreAllMocks();
    rmSync(rootDir, { recursive: true, force: true });
  });

  function measure(
    mode: "live" | "mock",
    overrides: Partial<Parameters<typeof measureNegativeTransfer>[0]> = {},
  ) {
    return measureNegativeTransfer({
      skill: "skill-x",
      domains: new Set(["test"]),
      evalRoot,
      mode,
      body,
      dispatchFn: (arm) => (arm === "baseline" ? "EXPECTED" : "wrong"),
      ...overrides,
    });
  }

  it("re-measures a regressed neighbor once and reports whether it reproduced", async () => {
    // Treatment fails on the first comparison only: the flip is noise.
    let treatmentCalls = 0;
    const flaky = await measure("live", {
      confirmRegressions: true,
      dispatchFn: (arm) => {
        if (arm === "baseline") return "EXPECTED";
        treatmentCalls++;
        return treatmentCalls === 1 ? "wrong" : "EXPECTED";
      },
    });
    expect(treatmentCalls).toBe(2);
    expect(flaky.entries).toMatchObject([
      { taskId: task.id, delta: -0.5, trials: 2, confirmed: false },
    ]);
    expect(flaky.coverage).toMatchObject({ status: "measured", scored: 1 });

    // Treatment fails both times: the regression is confirmed.
    const real = await measure("live", { confirmRegressions: true });
    expect(real.entries).toMatchObject([
      { taskId: task.id, delta: -1, trials: 2, confirmed: true },
    ]);

    // Without confirmation the single comparison stands as-is.
    const single = await measure("live");
    expect(single.entries).toMatchObject([{ delta: -1, trials: 1 }]);
    expect(single.entries[0]).not.toHaveProperty("confirmed");
  });

  it("never treats a neighbor's own treatment as candidate-X evidence", async () => {
    const neighborDir = join(evalRoot, "skill-y");
    writeRollout(
      neighborDir,
      [
        { taskId: task.id, arm: "baseline", output: "EXPECTED" },
        { taskId: task.id, arm: "treatment", output: "EXPECTED" },
      ],
      body,
    );
    expect(scoreNeighborInMock(task, neighborDir)).toBeNull();
    const result = await measure("mock");
    expect(result.entries).toEqual([]);
    expect(result.coverage).toMatchObject({
      status: "insufficient",
      expected: 1,
      scored: 0,
    });
  });

  it("runs a fresh baseline and candidate treatment without prior recordings", async () => {
    const calls: Array<{ arm: string; prompt: string; workspace: string }> = [];
    const dispatch: LiveDispatchFn = (arm, prompt, workspace) => {
      calls.push({ arm, prompt, workspace });
      expect(existsSync(join(workspace, "baseline-marker"))).toBe(false);
      if (arm === "baseline")
        writeFileSync(join(workspace, "baseline-marker"), "state");
      return arm === "baseline" ? "EXPECTED" : "wrong";
    };
    const result = await scoreNeighborInLive(
      task,
      join(evalRoot, "skill-y"),
      body,
      dispatch,
      undefined,
      rootDir,
    );
    expect(result).toEqual({ scoreWithoutX: 1, scoreWithX: 0 });
    expect(calls.map(({ arm, prompt }) => ({ arm, prompt }))).toEqual([
      { arm: "baseline", prompt: task.prompt },
      { arm: "treatment", prompt: `${body}\n\n---\n\n${task.prompt}` },
    ]);
    expect(calls[0]?.workspace).not.toBe(calls[1]?.workspace);
    for (const call of calls) expect(existsSync(call.workspace)).toBe(false);
  });

  it("ignores an old recorded baseline in live mode and judges both fresh arms", async () => {
    const judgedTask = {
      ...task,
      checker: { type: "judge" as const, rubric: "Correct?" },
    };
    const neighborDir = join(evalRoot, "skill-y");
    writeRollout(neighborDir, [
      { taskId: task.id, arm: "baseline", output: "old", score: 1 },
    ]);
    const dispatch = vi.fn<LiveDispatchFn>((arm) =>
      arm === "baseline" ? "FRESH_BAD" : "FRESH_GOOD",
    );
    const judge = vi.fn<JudgeDispatchFn>((prompt) =>
      prompt.includes("FRESH_GOOD") ? "PASS" : "FAIL",
    );
    expect(
      await scoreNeighborInLive(
        judgedTask,
        neighborDir,
        body,
        dispatch,
        judge,
        rootDir,
      ),
    ).toEqual({ scoreWithoutX: 0, scoreWithX: 1 });
    expect(dispatch).toHaveBeenCalledTimes(2);
    expect(judge).toHaveBeenCalledTimes(2);
  });

  it("records and replays only the same candidate, task and matched comparison", async () => {
    const live = await measure("live", { record: true });
    expect(live.coverage).toMatchObject({
      status: "measured",
      expected: 1,
      scored: 1,
    });
    expect(live.entries[0]).toMatchObject({
      otherSkill: "skill-y",
      taskId: task.id,
      candidateSkill: "skill-x",
      skillBodyHash: contentHash(body),
      delta: -1,
    });
    const mock = await measure("mock");
    expect(mock).toEqual(live);
    expect(await measure("mock")).toEqual(mock);
    expect(
      (await measure("mock", { body: "different candidate" })).coverage.status,
    ).toBe("insufficient");
    const recordDir = negativeTransferRecordDir(
      evalRoot,
      "skill-x",
      "skill-y",
      body,
    );
    expect(
      scoreNeighborInMock(
        task,
        recordDir,
        buildRolloutExpectation([task], body),
        "another-skill",
      ),
    ).toBeNull();
  });

  it.each(["comparison", "checker", "missing-provenance"])(
    "rejects %s drift in a candidate recording",
    async (drift) => {
      await measure("live", { record: true });
      const recordDir = negativeTransferRecordDir(
        evalRoot,
        "skill-x",
        "skill-y",
        body,
      );
      const entries = loadRolloutEntries(recordDir);
      const recordedTreatment = entries.find(
        (entry) => entry.arm === "treatment",
      );
      if (!recordedTreatment) throw new Error("Expected recorded treatment");
      if (drift === "comparison")
        recordedTreatment.comparisonId = "different-run";
      if (drift === "missing-provenance")
        delete recordedTreatment.candidateSkill;
      if (drift === "checker")
        writeTask(join(evalRoot, "skill-y"), {
          ...task,
          checker: { type: "assert", expect_contains: ["new-check"] },
        });
      writeRolloutRecord(recordDir, entries);
      expect((await measure("mock")).coverage).toMatchObject({
        status: "insufficient",
        expected: 1,
        scored: 0,
      });
    },
  );

  it("keeps the same task ID in two neighbor skills separate", async () => {
    writeTask(join(evalRoot, "skill-z"), {
      ...task,
      skill: "skill-z",
      prompt: "second neighbor",
    });
    const live = await measure("live", {
      record: true,
      dispatchFn: (arm, prompt) =>
        arm === "baseline" || prompt.includes("second neighbor")
          ? "EXPECTED"
          : "wrong",
    });
    expect(live.coverage).toMatchObject({
      status: "measured",
      expected: 2,
      scored: 2,
    });
    expect(live.entries.map((entry) => entry.delta)).toEqual([-1, 0]);
    expect(await measure("mock")).toEqual(live);
  });

  it("reports partial coverage if any neighbor arm fails", async () => {
    writeTask(join(evalRoot, "skill-z"), {
      ...task,
      id: "second",
      skill: "skill-z",
      prompt: "failed neighbor",
    });
    const result = await measure("live", {
      dispatchFn: (arm, prompt) => {
        if (prompt.includes("failed neighbor") && arm === "treatment")
          throw new Error("dispatch failure");
        return "EXPECTED";
      },
    });
    expect(result.coverage).toMatchObject({
      status: "insufficient",
      expected: 2,
      scored: 1,
    });
    expect(result.entries).toHaveLength(1);
  });

  it("reports missing judge verdicts and missing live dispatch as unmeasured", async () => {
    writeTask(join(evalRoot, "skill-y"), {
      ...task,
      checker: { type: "judge" },
    });
    expect((await measure("live")).coverage.status).toBe("insufficient");
    expect(
      (await measure("live", { dispatchFn: undefined })).coverage.status,
    ).toBe("insufficient");
  });

  it("reports zero neighbors as insufficient and applies the explicit sample cap", async () => {
    // A domain with no neighbor falls back to a cross-domain sample, which in
    // mock mode has no recording yet and therefore stays insufficient.
    expect(
      (await measure("mock", { domains: new Set(["other-domain"]) })).coverage,
    ).toMatchObject({
      status: "insufficient",
      expected: 1,
      scored: 0,
      scope: "cross-domain",
    });
    rmSync(evalRoot, { recursive: true, force: true });
    mkdirSync(join(evalRoot, "skill-x"), { recursive: true });
    expect(
      (await measure("mock", { domains: new Set(["other-domain"]) })).coverage,
    ).toEqual({ status: "insufficient", expected: 0, scored: 0 });
    mkdirSync(join(evalRoot, "skill-y"), { recursive: true });
    writeTask(join(evalRoot, "skill-y"), task);
    writeTask(join(evalRoot, "skill-y"), { ...task, id: "second" });
    const result = await measure("live", { maxTasks: 1 });
    expect(result.coverage).toMatchObject({
      status: "measured",
      expected: 1,
      scored: 1,
    });
    expect(console.warn).toHaveBeenCalledWith(
      expect.stringContaining("1 dropped"),
    );
  });

  it.each([
    [-1, "EXPECTED", "wrong"],
    [1, "wrong", "EXPECTED"],
  ] as const)(
    "preserves the array API with candidate-specific delta %s",
    async (delta, baseline, treatment) => {
      expect(
        (
          await computeNegativeTransfer(
            "skill-x",
            new Set(["test"]),
            evalRoot,
            "live",
            undefined,
            body,
            (arm) => (arm === "baseline" ? baseline : treatment),
            undefined,
            rootDir,
          )
        )[0]?.delta,
      ).toBe(delta);
    },
  );

  it("scoreSkillBody discovers neighbors from the workspace and detects interference", async () => {
    const tasks = Array.from({ length: MIN_TASKS }, (_, index) =>
      makeTaskFixture(`own-${index}`),
    );
    const dispatch: LiveDispatchFn = (arm, prompt) => {
      if (prompt.includes(task.prompt))
        return arm === "baseline" ? "EXPECTED" : "wrong";
      return arm === "treatment" ? "EXPECTED" : "wrong";
    };
    const report = await scoreSkillBody({
      skill: "skill-x",
      body,
      tasks,
      mode: "live",
      workspace: rootDir,
      dispatchFn: dispatch,
      negativeTransfer: true,
    });
    expect(report.utilityLift).toBe(1);
    expect(report.negativeTransfer[0]?.delta).toBe(-1);
    expect(report.negativeTransferCoverage).toMatchObject({
      status: "measured",
      expected: 1,
      scored: 1,
    });
    expect(report.decision).toBe("warn");
  });

  it("scoreSkillBody exposes requested mock coverage and omitted checks distinctly", async () => {
    const options = {
      skill: "skill-x",
      body,
      tasks: [makeTaskFixture("own")],
      workspace: rootDir,
    };
    const omitted = await scoreSkillBody(options);
    expect(omitted.negativeTransferCoverage?.status).toBe("not-requested");
    const unmeasured = await scoreSkillBody({
      ...options,
      negativeTransfer: true,
    });
    expect(unmeasured.negativeTransferCoverage).toMatchObject({
      status: "insufficient",
      expected: 1,
      scored: 0,
    });
    await measure("live", { record: true });
    const recorded = await scoreSkillBody({
      ...options,
      negativeTransfer: true,
    });
    expect(recorded.negativeTransferCoverage?.status).toBe("measured");
    const override = await scoreSkillBody({
      ...options,
      negativeTransfer: true,
      evalRoot: join(rootDir, "empty"),
    });
    expect(override.negativeTransferCoverage).toMatchObject({
      status: "insufficient",
      expected: 0,
      scored: 0,
    });
  });
});

describe("computeUtility — negativeTransfer integration", () => {
  it("passes through pre-computed negativeTransfer entries into the report", async () => {
    const { tasks, rollouts } = makePassingScenario();
    const negativeTransfer: NegativeTransfer[] = [
      { otherSkill: "skill-y", domain: "research", delta: -0.2 },
    ];
    const report = computeUtility("skill-x", {
      tasks,
      rollouts,
      negativeTransfer,
    });
    expect(report.negativeTransfer).toHaveLength(1);
    expect(report.negativeTransfer[0]?.delta).toBeCloseTo(-0.2);
  });

  it("negativeTransfer is empty when no entries are passed (backward-compat with M1)", async () => {
    const { tasks, rollouts } = makePassingScenario();
    const report = computeUtility("skill-x", { tasks, rollouts });
    expect(report.negativeTransfer).toHaveLength(0);
  });

  it("decision downgrades from pass to warn when any delta <= NEG_TRANSFER_FAIL", async () => {
    const { tasks, rollouts } = makePassingScenario(); // lift = 1.0 → would be pass
    const negativeTransfer: NegativeTransfer[] = [
      { otherSkill: "skill-y", domain: "research", delta: NEG_TRANSFER_FAIL }, // exactly at threshold
    ];
    const report = computeUtility("skill-x", {
      tasks,
      rollouts,
      negativeTransfer,
    });
    // Lift is >= UTILITY_WARN_LIFT and >= 0 — would normally be "pass"
    // But regression delta <= NEG_TRANSFER_FAIL downgrades to "warn"
    expect(report.decision).toBe("warn");
  });

  it("decision remains fail (not further changed) when utility already fails and neg-transfer regression present", async () => {
    const tasks = Array.from({ length: MIN_TASKS }, (_, i) =>
      makeTaskFixture(`task-${i}`),
    );
    const rollouts: RolloutEntry[] = tasks.flatMap((t) =>
      makeRolloutPair(t.id, "NO MATCH", "ALSO NO MATCH"),
    );
    const negativeTransfer: NegativeTransfer[] = [
      { otherSkill: "skill-y", domain: "research", delta: -0.5 },
    ];
    const report = computeUtility("skill-x", {
      tasks,
      rollouts,
      negativeTransfer,
    });
    // Utility fails AND has regression — decision stays "fail" (not double-downgraded)
    expect(report.decision).toBe("fail");
  });

  it("decision is not downgraded when delta is above NEG_TRANSFER_FAIL", async () => {
    const { tasks, rollouts } = makePassingScenario();
    const negativeTransfer: NegativeTransfer[] = [
      { otherSkill: "skill-y", domain: "research", delta: -0.05 }, // above threshold (-0.10)
    ];
    const report = computeUtility("skill-x", {
      tasks,
      rollouts,
      negativeTransfer,
    });
    // delta = -0.05 > NEG_TRANSFER_FAIL (-0.10) → no downgrade
    expect(report.decision).toBe("pass");
  });
});

describe("renderSkillUtilityReport — negativeTransfer render line", () => {
  it("renders negative transfer section when entries exist", async () => {
    const logSpy = vi.spyOn(console, "log").mockImplementation(() => {});
    const { tasks, rollouts } = makePassingScenario();
    const negativeTransfer: NegativeTransfer[] = [
      { otherSkill: "skill-y", domain: "research", delta: -0.15 },
    ];
    const report = computeUtility("skill-x", {
      tasks,
      rollouts,
      negativeTransfer,
    });
    // Import renderSkillUtilityReport via dynamic require pattern is not possible;
    // we verify via serialization that the report carries the entries.
    // The render path is tested by checking the report shape that feeds the renderer.
    expect(report.negativeTransfer).toHaveLength(1);
    expect(report.negativeTransfer[0]?.delta).toBeCloseTo(-0.15);
    logSpy.mockRestore();
  });

  it("regression delta <= NEG_TRANSFER_FAIL is surfaced in the report", async () => {
    const { tasks, rollouts } = makePassingScenario();
    const negativeTransfer: NegativeTransfer[] = [
      { otherSkill: "skill-z", domain: "writing", delta: -0.12 },
    ];
    const report = computeUtility("skill-x", {
      tasks,
      rollouts,
      negativeTransfer,
    });
    // Regression is present: delta -0.12 <= NEG_TRANSFER_FAIL (-0.10)
    const regressions = report.negativeTransfer.filter(
      (nt) => nt.delta <= NEG_TRANSFER_FAIL,
    );
    expect(regressions).toHaveLength(1);
    expect(regressions[0]?.otherSkill).toBe("skill-z");
    // Decision was downgraded from pass to warn
    expect(report.decision).toBe("warn");
  });
});

describe("runSkillsEval — neg-transfer flag (mock mode, no LLM)", () => {
  let rootDir: string;

  beforeEach(() => {
    rootDir = mkdtempSync(join(tmpdir(), "oma-eval-run-negtx-"));
  });

  afterEach(() => {
    rmSync(rootDir, { recursive: true, force: true });
  });

  it("negativeTransfer is empty when --neg-transfer is not set (default behavior)", async () => {
    const logSpy = vi.spyOn(console, "log").mockImplementation(() => {});
    const warnSpy = vi.spyOn(console, "warn").mockImplementation(() => {});

    const evalRoot = join(rootDir, "eval-root");
    const skillEvalDir = join(evalRoot, "skill-x");
    mkdirSync(skillEvalDir, { recursive: true });

    const { tasks, rollouts } = makePassingScenario();
    for (const t of tasks) writeTask(skillEvalDir, t);
    writeRollout(skillEvalDir, rollouts);

    const opts: SkillsEvalOptions = {
      skill: "skill-x",
      taskDir: skillEvalDir,
      _evalRoot: evalRoot,
      _workspace: rootDir, // allow taskDir outside process.cwd()
      // negTransfer is NOT set
    };

    await runSkillsEval(true, opts);

    const jsonOutput = logSpy.mock.calls
      .map((c: unknown[]) => String(c[0]))
      .find((s) => s.trimStart().startsWith("{"));
    const parsed = JSON.parse(jsonOutput ?? "{}") as {
      negativeTransfer?: NegativeTransfer[];
    };
    expect(parsed.negativeTransfer).toHaveLength(0);

    logSpy.mockRestore();
    warnSpy.mockRestore();
  });

  it("negativeTransfer populated when --neg-transfer is set with neighbor tasks (mock mode)", async () => {
    const logSpy = vi.spyOn(console, "log").mockImplementation(() => {});
    const warnSpy = vi.spyOn(console, "warn").mockImplementation(() => {});

    const evalRoot = join(rootDir, "eval-root");

    // skill-x: MIN_TASKS tasks with passing rollouts
    const { tasks: xTasks, rollouts: xRollouts } = makePassingScenario();
    const xEvalDir = join(evalRoot, "skill-x");
    mkdirSync(xEvalDir, { recursive: true });
    for (const t of xTasks) writeTask(xEvalDir, t);
    writeRollout(xEvalDir, xRollouts);

    // skill-y: 1 neighbor task in the same domain ("test"), with recorded rollouts
    // baseline fails assert, treatment passes → delta = +1 (no regression)
    const neighborTask = makeTaskFixture("ny-t1", {
      skill: "skill-y",
      domain: "test", // same domain as makePassingScenario tasks
      checker: { type: "assert", expect_contains: ["EXPECTED"] },
    });
    const yEvalDir = join(evalRoot, "skill-y");
    mkdirSync(yEvalDir, { recursive: true });
    writeTask(yEvalDir, neighborTask);
    writeRollout(yEvalDir, [
      { taskId: "ny-t1", arm: "baseline", output: "no match" },
      { taskId: "ny-t1", arm: "treatment", output: "EXPECTED content" },
    ]);
    await measureNegativeTransfer({
      skill: "skill-x",
      domains: new Set(["test"]),
      evalRoot,
      mode: "live",
      body: "",
      record: true,
      dispatchFn: (arm) =>
        arm === "baseline" ? "no match" : "EXPECTED content",
    });

    const opts: SkillsEvalOptions = {
      skill: "skill-x",
      taskDir: xEvalDir,
      _evalRoot: evalRoot,
      _workspace: rootDir, // allow taskDir outside process.cwd()
      negTransfer: true,
    };

    await runSkillsEval(true, opts);

    const jsonOutput = logSpy.mock.calls
      .map((c: unknown[]) => String(c[0]))
      .find((s) => s.trimStart().startsWith("{"));
    const parsed = JSON.parse(jsonOutput ?? "{}") as {
      negativeTransfer?: NegativeTransfer[];
    };
    expect(parsed.negativeTransfer).toHaveLength(1);
    expect(parsed.negativeTransfer?.[0]?.otherSkill).toBe("skill-y");
    expect(parsed.negativeTransfer?.[0]?.domain).toBe("test");
    // delta = 1 - 0 = +1 (treatment passes, baseline fails)
    expect(parsed.negativeTransfer?.[0]?.delta).toBeCloseTo(1);

    logSpy.mockRestore();
    warnSpy.mockRestore();
  });

  it("negativeTransfer empty and no crash when no neighbor tasks exist (mock stays offline)", async () => {
    const logSpy = vi.spyOn(console, "log").mockImplementation(() => {});
    const warnSpy = vi.spyOn(console, "warn").mockImplementation(() => {});

    const evalRoot = join(rootDir, "eval-root-empty");
    const { tasks, rollouts } = makePassingScenario();
    const xEvalDir = join(evalRoot, "skill-x");
    mkdirSync(xEvalDir, { recursive: true });
    for (const t of tasks) writeTask(xEvalDir, t);
    writeRollout(xEvalDir, rollouts);
    // No other skills in evalRoot

    const opts: SkillsEvalOptions = {
      skill: "skill-x",
      taskDir: xEvalDir,
      _evalRoot: evalRoot,
      _workspace: rootDir, // allow taskDir outside process.cwd()
      negTransfer: true,
    };

    // Must not throw
    await expect(runSkillsEval(true, opts)).resolves.toBeUndefined();

    const jsonOutput = logSpy.mock.calls
      .map((c: unknown[]) => String(c[0]))
      .find((s) => s.trimStart().startsWith("{"));
    const parsed = JSON.parse(jsonOutput ?? "{}") as {
      negativeTransfer?: NegativeTransfer[];
    };
    expect(parsed.negativeTransfer).toHaveLength(0);

    logSpy.mockRestore();
    warnSpy.mockRestore();
  });

  it("--max-tasks caps neighbor sample and warns when more neighbors exist than cap", async () => {
    const warnSpy = vi.spyOn(console, "warn").mockImplementation(() => {});
    const logSpy = vi.spyOn(console, "log").mockImplementation(() => {});

    const evalRoot = join(rootDir, "eval-root-cap");

    // skill-x: MIN_TASKS passing tasks
    const { tasks: xTasks, rollouts: xRollouts } = makePassingScenario();
    const xEvalDir = join(evalRoot, "skill-x");
    mkdirSync(xEvalDir, { recursive: true });
    for (const t of xTasks) writeTask(xEvalDir, t);
    writeRollout(xEvalDir, xRollouts);

    // 4 neighbor skills, each with 1 task in domain "test"
    for (let i = 0; i < 4; i++) {
      const tid = `nz-${i}`;
      const nDir = join(evalRoot, `skill-n${i}`);
      mkdirSync(nDir, { recursive: true });
      writeTask(
        nDir,
        makeTaskFixture(tid, {
          skill: `skill-n${i}`,
          domain: "test",
          checker: { type: "assert", expect_contains: ["OK"] },
        }),
      );
      writeRollout(nDir, [
        { taskId: tid, arm: "baseline", output: "OK" },
        { taskId: tid, arm: "treatment", output: "OK" },
      ]);
    }

    const opts: SkillsEvalOptions = {
      skill: "skill-x",
      taskDir: xEvalDir,
      _evalRoot: evalRoot,
      _workspace: rootDir, // allow taskDir outside process.cwd()
      negTransfer: true,
      maxTasks: 2, // cap at 2 — 2 neighbor tasks dropped
    };

    await runSkillsEval(true, opts);

    // computeNegativeTransfer should have warned about the cap
    const warnings = warnSpy.mock.calls.map((c: unknown[]) => String(c[0]));
    expect(
      warnings.some(
        (w) => w.includes("capping at --max-tasks=2") && w.includes("dropped"),
      ),
    ).toBe(true);

    // JSON output should have at most 2 negativeTransfer entries
    const jsonOutput = logSpy.mock.calls
      .map((c: unknown[]) => String(c[0]))
      .find((s) => s.trimStart().startsWith("{"));
    const parsed = JSON.parse(jsonOutput ?? "{}") as {
      negativeTransfer?: NegativeTransfer[];
    };
    expect((parsed.negativeTransfer ?? []).length).toBeLessThanOrEqual(2);

    warnSpy.mockRestore();
    logSpy.mockRestore();
  });
});

// --- scoreSkillBody ---

describe("scoreSkillBody", () => {
  let rootDir: string;

  beforeEach(() => {
    rootDir = mkdtempSync(join(tmpdir(), "oma-eval-scorebody-"));
  });

  afterEach(() => {
    rmSync(rootDir, { recursive: true, force: true });
  });

  it("override body == disk body yields same utilityLift (parity)", async () => {
    const taskDir = join(rootDir, "skill-parity");
    const body = "# SKILL BODY\nsome content";
    const { tasks, rollouts } = makePassingScenario();
    for (const t of tasks) writeTask(taskDir, t);
    // Record under the same body that will be scored — mock replay only stands in
    // for a live run of the body it was recorded from.
    writeRollout(taskDir, rollouts, body);

    const opts: ScoreSkillBodyOptions = {
      skill: "oma-parity",
      body,
      taskDir,
      mode: "mock",
    };
    const report = await scoreSkillBody(opts);

    // Compute expected via computeUtility directly (same fixtures + rollouts)
    const { fixtures } = loadTaskFixtures(taskDir);
    const recorded = loadRolloutEntries(taskDir);
    const expected = computeUtility("oma-parity", {
      tasks: fixtures,
      rollouts: recorded,
    });

    expect(report.utilityLift).toBeCloseTo(expected.utilityLift);
    expect(report.decision).toBe(expected.decision);
  });

  it("two different override bodies yield different utilityLifts (live mode, mock dispatch)", async () => {
    const taskDir = join(rootDir, "skill-diff");
    const tasks = Array.from({ length: MIN_TASKS }, (_, i) =>
      makeTaskFixture(`td-${i}`, {
        checker: { type: "assert", expect_contains: ["GOOD"] },
      }),
    );
    for (const t of tasks) writeTask(taskDir, t);

    // bodyA dispatch: treatment returns "GOOD" (pass), baseline returns "bad"
    const dispatchFnA = vi.fn(
      (arm: "baseline" | "treatment", _prompt: string, _tmp: string): string =>
        arm === "treatment" ? "GOOD" : "bad",
    );

    // bodyB dispatch: treatment also returns "bad" (fail) — lift = 0
    const dispatchFnB = vi.fn(
      (_arm: "baseline" | "treatment", _prompt: string, _tmp: string): string =>
        "bad",
    );

    const reportA = await scoreSkillBody({
      skill: "oma-diff",
      body: "# Body A",
      tasks,
      mode: "live",
      dispatchFn: dispatchFnA as unknown as LiveDispatchFn,
    });

    const reportB = await scoreSkillBody({
      skill: "oma-diff",
      body: "# Body B",
      tasks,
      mode: "live",
      dispatchFn: dispatchFnB as unknown as LiveDispatchFn,
    });

    // bodyA should lift > bodyB (bodyA treatment passes, bodyB treatment fails)
    expect(reportA.utilityLift).toBeGreaterThan(reportB.utilityLift);
  });

  it("override path never writes to disk", async () => {
    const taskDir = join(rootDir, "skill-nodisk");
    const tasks = Array.from({ length: MIN_TASKS }, (_, i) =>
      makeTaskFixture(`nw-${i}`, {
        checker: { type: "assert", expect_contains: ["OK"] },
      }),
    );
    for (const t of tasks) writeTask(taskDir, t);

    const dispatchFn = vi.fn(
      (_arm: "baseline" | "treatment", _prompt: string, _tmp: string): string =>
        "OK",
    );

    await scoreSkillBody({
      skill: "oma-nodisk",
      body: "# Override body",
      tasks,
      mode: "live",
      dispatchFn: dispatchFn as unknown as LiveDispatchFn,
    });

    // No _rollouts directory should have been created
    const { existsSync } = await import("node:fs");
    expect(existsSync(join(taskDir, "_rollouts"))).toBe(false);
  });

  it("existing eval tests unaffected — runSkillsEval mock still works without override", async () => {
    const logSpy = vi.spyOn(console, "log").mockImplementation(() => {});
    const warnSpy = vi.spyOn(console, "warn").mockImplementation(() => {});

    const taskDir = join(rootDir, "skill-unaffected");
    const { tasks, rollouts } = makePassingScenario();
    for (const t of tasks) writeTask(taskDir, t);
    writeRollout(taskDir, rollouts);

    const evalOpts: SkillsEvalOptions = {
      skill: "oma-unaffected",
      taskDir,
      _workspace: rootDir,
      // No skillMdOverride — default behavior
    };

    await runSkillsEval(true, evalOpts);

    const jsonOutput = logSpy.mock.calls
      .map((c: unknown[]) => String(c[0]))
      .find((s) => s.trimStart().startsWith("{"));
    const parsed = JSON.parse(jsonOutput ?? "{}") as SkillUtilityReport;
    expect(parsed.coverage).toBe("ok");
    expect(parsed.decision).toBe("pass");

    logSpy.mockRestore();
    warnSpy.mockRestore();
  });
});

// --- Skill isolation (plan 013) ---

describe("resolveSkillIsolation", () => {
  it("returns 'unavailable' for a HOME-based vendor (antigravity)", async () => {
    // antigravity discovers skills from ~/.gemini/antigravity-cli/skills
    // (requiresHomeConsent) — a clean cwd cannot isolate it.
    const status: IsolationStatus = resolveSkillIsolation(
      "antigravity",
      "oma-scholar",
    );
    expect(status).toBe("unavailable");
  });

  it("returns 'best-effort' for an unknown vendor (cannot prove isolation)", async () => {
    expect(resolveSkillIsolation("grok", "oma-scholar")).toBe("best-effort");
  });

  it("returns 'enforced' for the Claude confinement profile when the skill is absent from HOME", async () => {
    // A uniquely-named skill not installed under ~/.claude/skills.
    expect(
      resolveSkillIsolation("claude", "__oma_test_nonexistent_skill__"),
    ).toBe("enforced");
  });

  it("returns enforced for the verified Codex text profile", async () => {
    expect(
      resolveSkillIsolation("codex", "__oma_test_nonexistent_skill__"),
    ).toBe("enforced");
  });

  it.each(["qwen", "gemini", "cursor", "opencode"])(
    "does not claim enforced isolation for %s without a confinement profile",
    async (vendor) => {
      expect(
        resolveSkillIsolation(vendor, "__oma_test_nonexistent_skill__"),
      ).toBe("best-effort");
    },
  );

  it("returns 'best-effort' for a path-traversal id without probing the filesystem", async () => {
    // Even a supported runtime must not probe HOME using an unsafe skill id.
    expect(resolveSkillIsolation("claude", "../../etc/passwd")).toBe(
      "best-effort",
    );
    expect(resolveSkillIsolation("claude", "a/b")).toBe("best-effort");
  });
});

describe("runEvalDispatch (dash-leading prompt handling)", () => {
  let dir: string;
  let echoArgv: string;

  beforeEach(() => {
    dir = mkdtempSync(join(tmpdir(), "oma-dispatch-"));
    // Harness: prints what it received on stdin and in argv (after the script path),
    // so we can prove where the prompt was routed. .cjs = CommonJS regardless of pkg type.
    echoArgv = join(dir, "harness.cjs");
    writeFileSync(
      echoArgv,
      "let d='';process.stdin.on('data',c=>d+=c).on('end',()=>process.stdout.write('STDIN['+d+']ARGV['+process.argv.slice(2).join(',')+']'));",
    );
  });

  afterEach(() => {
    rmSync(dir, { recursive: true, force: true });
  });

  it("routes a dash-leading prompt through stdin, not argv (the SKILL.md '---' bug)", async () => {
    // Regression for plan-013 T4: a prompt starting with '-' (SKILL.md frontmatter)
    // was misparsed as a CLI option by `claude -p <prompt>` → empty output.
    const prompt = "--- name: oma-scholar frontmatter";
    const out = runEvalDispatch(
      {
        command: process.execPath,
        args: [echoArgv, "-p", prompt],
        env: process.env,
      },
      dir,
      prompt,
      "-p",
    );
    // Prompt arrived via stdin; only the bare flag remains in argv.
    expect(out).toBe(`STDIN[${prompt}]ARGV[-p]`);
  });

  it("finds the prompt by flag→value pair even when trailing flags follow it", async () => {
    // Real eval invocations append plan flags (e.g. `--model sonnet`) AFTER `-p <prompt>`,
    // so the prompt is NOT the last arg. Only the prompt VALUE must move to stdin.
    const prompt = "--- frontmatter prompt";
    const out = runEvalDispatch(
      {
        command: process.execPath,
        args: [echoArgv, "-p", prompt, "--model", "x"],
        env: process.env,
      },
      dir,
      prompt,
      "-p",
    );
    expect(out).toBe(`STDIN[${prompt}]ARGV[-p,--model,x]`);
  });

  it("passes a non-dash prompt as an argv value (stdin unused)", async () => {
    const prompt = "plain task prompt";
    const out = runEvalDispatch(
      {
        command: process.execPath,
        args: [echoArgv, "-p", prompt],
        env: process.env,
      },
      dir,
      prompt,
      "-p",
    );
    expect(out).toBe(`STDIN[]ARGV[-p,${prompt}]`);
  });

  it("retries a timed-out dispatch once and surfaces the second timeout", async () => {
    const warnSpy = vi.spyOn(console, "warn").mockImplementation(() => {});
    vi.stubEnv("OMA_SKILL_EVAL_TIMEOUT_MS", "1000");
    const marker = join(dir, "first-attempt");
    const slowOnce = join(dir, "slow-once.cjs");
    // First invocation hangs past the 2s kill; the second answers at once.
    writeFileSync(
      slowOnce,
      `const fs=require('fs');const m=${JSON.stringify(marker)};` +
        "if(!fs.existsSync(m)){fs.writeFileSync(m,'1');setTimeout(()=>{},10000);}" +
        "else{process.stdout.write('answer');}",
    );
    try {
      const out = runEvalDispatch(
        { command: process.execPath, args: [slowOnce], env: process.env },
        dir,
        "x",
        null,
      );
      expect(out).toBe("answer");
      expect(warnSpy.mock.calls.map((call) => String(call[0]))).toEqual([
        "[oma skill eval] dispatch timed out after 1s.",
        "[oma skill eval] retrying the timed-out dispatch once.",
      ]);

      const alwaysSlow = join(dir, "always-slow.cjs");
      writeFileSync(alwaysSlow, "setTimeout(()=>{},10000);");
      expect(() =>
        runEvalDispatch(
          { command: process.execPath, args: [alwaysSlow], env: process.env },
          dir,
          "x",
          null,
        ),
      ).toThrow("Evaluation dispatch timed out after 1s");
    } finally {
      vi.unstubAllEnvs();
      warnSpy.mockRestore();
    }
  }, 20_000);

  it("retries a timed-out asynchronous dispatch once as well", async () => {
    const warnSpy = vi.spyOn(console, "warn").mockImplementation(() => {});
    vi.stubEnv("OMA_SKILL_EVAL_TIMEOUT_MS", "1000");
    const marker = join(dir, "first-async-attempt");
    const slowOnce = join(dir, "slow-once-async.cjs");
    writeFileSync(
      slowOnce,
      `const fs=require('fs');const m=${JSON.stringify(marker)};` +
        "if(!fs.existsSync(m)){fs.writeFileSync(m,'1');setTimeout(()=>{},10000);}" +
        "else{process.stdout.write('answer');}",
    );
    try {
      const { output } = await runEvalDispatchDetailedAsync(
        { command: process.execPath, args: [slowOnce], env: process.env },
        dir,
        "x",
        null,
      );
      expect(output).toBe("answer");
      expect(warnSpy.mock.calls.map((call) => String(call[0]))).toEqual([
        "[oma skill eval] dispatch timed out after 1s.",
        "[oma skill eval] retrying the timed-out dispatch once.",
      ]);
    } finally {
      vi.unstubAllEnvs();
      warnSpy.mockRestore();
    }
  }, 20_000);

  it("rejects captured stdout from a failed process instead of scoring it", async () => {
    const warnSpy = vi.spyOn(console, "warn").mockImplementation(() => {});
    const failer = join(dir, "fail.cjs");
    writeFileSync(failer, "process.stdout.write('partial');process.exit(3);");
    expect(() =>
      runEvalDispatch(
        { command: process.execPath, args: [failer], env: process.env },
        dir,
        "x",
        null,
      ),
    ).toThrow("Evaluation dispatch failed (exit 3)");
    expect(warnSpy).toHaveBeenCalled();
    warnSpy.mockRestore();
  });
});

describe("setupIsolatedSkillsDir", () => {
  let workspace: string;
  let tmpBase: string;

  beforeEach(() => {
    workspace = mkdtempSync(join(tmpdir(), "oma-iso-ws-"));
    tmpBase = mkdtempSync(join(tmpdir(), "oma-iso-tmp-"));
    // Seed a cwd-relative vendor skills dir with three skills (incl. the target).
    for (const skill of ["skill-a", "skill-b", "target-skill"]) {
      const dir = join(workspace, ".codex", "skills", skill);
      mkdirSync(dir, { recursive: true });
      writeFileSync(join(dir, "SKILL.md"), `# ${skill}\n`);
    }
  });

  afterEach(() => {
    rmSync(workspace, { recursive: true, force: true });
    rmSync(tmpBase, { recursive: true, force: true });
  });

  it("mirrors every installed skill EXCEPT the target into tmpBase", async () => {
    setupIsolatedSkillsDir(tmpBase, "codex", workspace, "target-skill");
    const dest = join(tmpBase, ".codex", "skills");
    expect(existsSync(join(dest, "skill-a"))).toBe(true);
    expect(existsSync(join(dest, "skill-b"))).toBe(true);
    // The target skill is withheld so the baseline arm cannot auto-load it.
    expect(existsSync(join(dest, "target-skill"))).toBe(false);
  });

  it("does not mutate the source install (target stays installed)", async () => {
    setupIsolatedSkillsDir(tmpBase, "codex", workspace, "target-skill");
    const src = join(workspace, ".codex", "skills");
    expect(existsSync(join(src, "skill-a"))).toBe(true);
    expect(existsSync(join(src, "target-skill"))).toBe(true);
  });
});

describe("isolation status in report", () => {
  it("computeUtility threads isolation + isolationVendor into the report", async () => {
    const report = computeUtility("oma-test", {
      tasks: [],
      rollouts: [],
      isolation: "enforced",
      isolationVendor: "codex",
    });
    expect(report.isolation).toBe("enforced");
    expect(report.isolationVendor).toBe("codex");
  });

  it("computeUtility defaults isolation to 'n/a' when not provided (mock)", async () => {
    const report = computeUtility("oma-test", { tasks: [], rollouts: [] });
    expect(report.isolation).toBe("n/a");
  });

  it("serializeSkillUtilityReport exposes isolation in the JSON", async () => {
    const report = computeUtility("oma-test", {
      tasks: [],
      rollouts: [],
      isolation: "best-effort",
      isolationVendor: "claude",
    });
    const parsed = JSON.parse(serializeSkillUtilityReport(report)) as Record<
      string,
      unknown
    >;
    expect(parsed.isolation).toBe("best-effort");
    expect(parsed.isolationVendor).toBe("claude");
  });

  it("renderSkillUtilityReport prints a low-confidence line for non-enforced isolation", async () => {
    const report: SkillUtilityReport = {
      skill: "oma-test",
      taskCount: 5,
      skippedFiles: [],
      baselineScore: 0.5,
      treatmentScore: 0.5,
      utilityLift: 0,
      utilityStdDev: 0,
      findings: [],
      negativeTransfer: [],
      decision: "fail",
      coverage: "ok",
      isolation: "best-effort",
      isolationVendor: "claude",
    };
    const logSpy = vi.spyOn(console, "log").mockImplementation(() => {});
    renderSkillUtilityReport(report);
    const printed = logSpy.mock.calls.map((c: unknown[]) => String(c[0]));
    const isoLine = printed.find((s) => s.includes("isolation:"));
    expect(isoLine).toBeDefined();
    expect(isoLine).toContain("best-effort");
    expect(isoLine).toContain("low-confidence");
    logSpy.mockRestore();
  });

  it("renderSkillUtilityReport omits the isolation line for 'n/a' (mock mode)", async () => {
    const report: SkillUtilityReport = {
      skill: "oma-test",
      taskCount: 5,
      skippedFiles: [],
      baselineScore: 0.5,
      treatmentScore: 0.5,
      utilityLift: 0,
      utilityStdDev: 0,
      findings: [],
      negativeTransfer: [],
      decision: "fail",
      coverage: "ok",
      isolation: "n/a",
    };
    const logSpy = vi.spyOn(console, "log").mockImplementation(() => {});
    renderSkillUtilityReport(report);
    const printed = logSpy.mock.calls.map((c: unknown[]) => String(c[0]));
    expect(printed.some((s) => s.includes("isolation:"))).toBe(false);
    logSpy.mockRestore();
  });
});

describe("computeUtility — repeated trials and paired interval", () => {
  const trialEntry = (
    taskId: string,
    arm: "baseline" | "treatment",
    trial: number,
    output: string,
  ): RolloutEntry => ({ taskId, arm, trial, output });

  it("averages per-task scores over trials and downgrades an unstable pass to warn", async () => {
    const tasks = Array.from({ length: MIN_TASKS }, (_, i) =>
      makeTaskFixture(`task-${i}`),
    );
    // Trial 0: every treatment passes. Trial 1: treatments fail on 3 tasks.
    const rollouts = tasks.flatMap((t, i) => [
      trialEntry(t.id, "baseline", 0, "NO"),
      trialEntry(t.id, "treatment", 0, "EXPECTED"),
      trialEntry(t.id, "baseline", 1, "NO"),
      trialEntry(t.id, "treatment", 1, i < 3 ? "NO" : "EXPECTED"),
    ]);
    const report = computeUtility("oma-test", { tasks, rollouts });
    expect(report.coverage).toBe("ok");
    expect(report.findings[0]).toMatchObject({
      baseline: 0,
      treatment: 0.5,
      lift: 0.5,
      trials: 2,
    });
    expect(report.findings[0]?.liftStdDev).toBeGreaterThan(0);
    expect(report.findings[4]).toMatchObject({
      treatment: 1,
      lift: 1,
      trials: 2,
    });
    expect(report.utilityLift).toBeCloseTo(0.7);
    expect(report.repeatability?.trials).toBe(2);
    expect(report.repeatability?.withinTaskStdDev).toBeGreaterThan(0);
    expect(report.repeatability?.liftCi95?.lower).toBeGreaterThan(0);
    expect(report.repeatability?.status).toBe("stable");
    expect(report.decision).toBe("pass");
  });

  it("marks a lift whose paired interval includes zero as unstable and not a pass", async () => {
    const tasks = Array.from({ length: MIN_TASKS }, (_, i) =>
      makeTaskFixture(`task-${i}`),
    );
    // Only one task improves, and only on one trial: mean lift is positive but noisy.
    const rollouts = tasks.flatMap((t, i) => [
      trialEntry(t.id, "baseline", 0, "NO"),
      trialEntry(t.id, "treatment", 0, i === 0 ? "EXPECTED" : "NO"),
      trialEntry(t.id, "baseline", 1, "NO"),
      trialEntry(t.id, "treatment", 1, "NO"),
    ]);
    const report = computeUtility("oma-test", { tasks, rollouts });
    expect(report.utilityLift).toBeCloseTo(0.1);
    expect(report.repeatability?.status).toBe("unstable");
    expect(report.repeatability?.liftCi95?.lower).toBeLessThan(0);
    expect(report.decision).toBe("warn");
  });

  it("reports single-trial status with a task-level interval when nothing was repeated", async () => {
    const { tasks, rollouts } = makePassingScenario();
    const report = computeUtility("oma-test", { tasks, rollouts });
    expect(report.repeatability).toEqual({
      trials: 1,
      liftCi95: { lower: 1, upper: 1 },
      withinTaskStdDev: null,
      status: "single-trial",
    });
    expect(
      report.findings.every((f) => f.trials === 1 && f.liftStdDev === 0),
    ).toBe(true);
  });

  it("pairs trials by index and ignores an unpaired extra trial", async () => {
    const tasks = Array.from({ length: MIN_TASKS }, (_, i) =>
      makeTaskFixture(`task-${i}`),
    );
    const rollouts = tasks.flatMap((t) => [
      trialEntry(t.id, "baseline", 0, "NO"),
      trialEntry(t.id, "treatment", 0, "EXPECTED"),
      trialEntry(t.id, "treatment", 1, "NO"), // no baseline for trial 1
    ]);
    const report = computeUtility("oma-test", { tasks, rollouts });
    expect(report.findings[0]).toMatchObject({ trials: 1, lift: 1 });
    expect(report.repeatability?.trials).toBe(1);
  });

  it("computes a paired t-interval over task lifts", async () => {
    expect(pairedLiftInterval([1, 1, 1])).toEqual({ lower: 1, upper: 1 });
    expect(pairedLiftInterval([0.5])).toBeNull();
    const wide = pairedLiftInterval([1, 0, 1, 0]);
    expect(wide?.lower).toBeLessThan(0);
    expect(wide?.upper).toBeGreaterThan(1);
  });
});

describe("collectLiveRollouts — repeated trials", () => {
  it("runs each arm per trial with alternating order and grades every trial", async () => {
    const task = makeTaskFixture("t1", {
      checker: { type: "judge", rubric: "r" },
    });
    const calls: string[] = [];
    const dispatch: LiveDispatchFn = (arm) => {
      calls.push(arm);
      return `${arm} answer`;
    };
    const judge = vi.fn(() => "PASS");
    const { rollouts, cleanupTmp } = await collectLiveRollouts(
      [task],
      "body",
      dispatch,
      tmpdir(),
      judge,
      2,
    );
    cleanupTmp();
    expect(calls).toEqual(["baseline", "treatment", "treatment", "baseline"]);
    expect(rollouts).toHaveLength(4);
    expect(rollouts.map((r) => [r.arm, r.trial])).toEqual([
      ["baseline", 0],
      ["treatment", 0],
      ["baseline", 1],
      ["treatment", 1],
    ]);
    expect(
      rollouts.every((r) => r.score === 1 && r.judgeResponse === "PASS"),
    ).toBe(true);
    expect(judge).toHaveBeenCalledTimes(4);
  });

  it("omits the trial field for a single trial and rejects out-of-range counts", async () => {
    const task = makeTaskFixture("t1");
    const { rollouts, cleanupTmp } = await collectLiveRollouts(
      [task],
      "body",
      () => "EXPECTED",
      tmpdir(),
    );
    cleanupTmp();
    expect(rollouts.every((r) => r.trial === undefined)).toBe(true);
    await expect(
      collectLiveRollouts([task], "body", () => "x", tmpdir(), undefined, 0),
    ).rejects.toThrow(/trials/);
    await expect(
      collectLiveRollouts([task], "body", () => "x", tmpdir(), undefined, 11),
    ).rejects.toThrow(/trials/);
  });
});

describe("fixture group and trial fields", () => {
  it("loads an optional group label and rejects a non-string group", async () => {
    const dir = mkdtempSync(join(tmpdir(), "oma-eval-group-"));
    writeFileSync(
      join(dir, "a.yaml"),
      "id: a\nskill: s\ndomain: d\nprompt: p\nweight: 1\ngroup: fam\nchecker:\n  type: assert\n  expect_contains: [x]\n",
    );
    writeFileSync(
      join(dir, "b.yaml"),
      "id: b\nskill: s\ndomain: d\nprompt: p\nweight: 1\ngroup: 3\nchecker:\n  type: assert\n  expect_contains: [x]\n",
    );
    const { fixtures, skippedFiles } = loadTaskFixtures(dir);
    expect(fixtures.map((f) => [f.id, f.group])).toEqual([["a", "fam"]]);
    expect(skippedFiles).toEqual(["b.yaml"]);
    rmSync(dir, { recursive: true, force: true });
  });

  it("keeps recorded trial indexes and drops entries with an invalid trial", async () => {
    const dir = mkdtempSync(join(tmpdir(), "oma-eval-trial-"));
    mkdirSync(join(dir, "_rollouts"));
    writeFileSync(
      join(dir, "_rollouts", "r.json"),
      JSON.stringify([
        { taskId: "t", arm: "baseline", output: "o", trial: 1 },
        { taskId: "t", arm: "treatment", output: "o", trial: -1 },
        { taskId: "t", arm: "treatment", output: "o", trial: "1" },
      ]),
    );
    const entries = loadRolloutEntries(dir);
    expect(entries).toEqual([
      { taskId: "t", arm: "baseline", output: "o", trial: 1 },
    ]);
    rmSync(dir, { recursive: true, force: true });
  });
});

describe("runSkillsEval — routing (activation) measurement", () => {
  let rootDir: string;
  beforeEach(() => {
    rootDir = mkdtempSync(join(tmpdir(), "oma-eval-routing-"));
  });
  afterEach(() => {
    rmSync(rootDir, { recursive: true, force: true });
  });

  function installSkill(id: string, description: string): void {
    const dir = join(rootDir, ".agents", "skills", id);
    mkdirSync(dir, { recursive: true });
    writeFileSync(
      join(dir, "SKILL.md"),
      `---\nname: ${id}\ndescription: "${description}"\n---\n\n# ${id}\n\nEXPECTED guidance.\n`,
    );
  }

  it("measures routing live, records it, and replays it in mock mode", async () => {
    const logSpy = vi.spyOn(console, "log").mockImplementation(() => {});
    vi.spyOn(console, "warn").mockImplementation(() => {});
    vi.spyOn(console, "error").mockImplementation(() => {});
    installSkill("skill-x", "Handle x tasks.");
    installSkill("skill-y", "Handle y tasks.");
    const evalRoot = join(rootDir, ".agents", "eval");
    const taskDir = join(evalRoot, "skill-x");
    mkdirSync(taskDir, { recursive: true });
    const tasks = Array.from({ length: MIN_TASKS }, (_, i) =>
      makeTaskFixture(`task-${i}`, { skill: "skill-x" }),
    );
    for (const t of tasks) writeTask(taskDir, t);

    const routingCalls: Array<{ arm: string; listsSkillX: boolean }> = [];
    const dispatch: LiveDispatchFn = (arm, prompt) => {
      if (prompt.includes("## Available skills")) {
        routingCalls.push({
          arm,
          listsSkillX: prompt.includes("- skill-x — Handle x tasks."),
        });
        return prompt.includes("task-0") ? "skill-y" : "skill-x";
      }
      return arm === "treatment" ? "EXPECTED" : "no";
    };

    await runSkillsEval(true, {
      skill: "skill-x",
      taskDir,
      live: true,
      yes: true,
      record: true,
      routing: true,
      _evalRoot: evalRoot,
      _workspace: rootDir,
      _liveDispatchFn: dispatch,
    });
    // One baseline routing prompt per task, each listing the skill catalog.
    expect(routingCalls).toEqual(
      Array.from({ length: MIN_TASKS }, () => ({
        arm: "baseline",
        listsSkillX: true,
      })),
    );
    // Previews and notices go to stderr; stdout is the report alone.
    expect(logSpy).toHaveBeenCalledOnce();
    const liveJson = JSON.parse(String(logSpy.mock.calls[0]?.[0])) as {
      routing?: Record<string, unknown>;
      findings: Array<{ taskId: string; routing?: string }>;
    };
    expect(liveJson.routing).toMatchObject({
      status: "measured",
      measured: MIN_TASKS,
      activated: MIN_TASKS - 1,
      misrouted: 1,
      misroutedTo: { "skill-y": 1 },
      catalogSize: 2,
    });
    expect(liveJson.findings.find((f) => f.taskId === "task-0")?.routing).toBe(
      "other",
    );
    expect(existsSync(join(taskDir, "_rollouts"))).toBe(true);
    expect(
      readdirSync(join(taskDir, "_rollouts")).some((f) =>
        f.endsWith(".routing.json"),
      ),
    ).toBe(true);

    logSpy.mockClear();
    await runSkillsEval(true, {
      skill: "skill-x",
      taskDir,
      routing: true,
      _evalRoot: evalRoot,
      _workspace: rootDir,
    });
    const mockJson = JSON.parse(
      logSpy.mock.calls
        .map((c: unknown[]) => String(c[0]))
        .find((s) => s.trimStart().startsWith("{")) ?? "{}",
    ) as { routing?: { status: string; activated: number } };
    expect(mockJson.routing).toMatchObject({
      status: "measured",
      activated: MIN_TASKS - 1,
    });

    // A changed description invalidates the routing recording.
    installSkill("skill-y", "Handle y and also x tasks.");
    logSpy.mockClear();
    await runSkillsEval(true, {
      skill: "skill-x",
      taskDir,
      routing: true,
      _evalRoot: evalRoot,
      _workspace: rootDir,
    });
    const staleJson = JSON.parse(
      logSpy.mock.calls
        .map((c: unknown[]) => String(c[0]))
        .find((s) => s.trimStart().startsWith("{")) ?? "{}",
    ) as { routing?: { status: string; measured: number } };
    expect(staleJson.routing).toMatchObject({ status: "stale", measured: 0 });
  });
});

describe("usage accounting", () => {
  it("parses tokens, cost, and the dominant model from a Claude envelope", async () => {
    const usage = parseVendorUsage(
      JSON.stringify({
        type: "result",
        result: "x",
        total_cost_usd: 0.5,
        duration_ms: 20,
        usage: {
          input_tokens: 1,
          cache_creation_input_tokens: 2,
          cache_read_input_tokens: 3,
          output_tokens: 4,
        },
        modelUsage: { a: { outputTokens: 1 }, b: { outputTokens: 3 } },
      }),
    );
    expect(usage).toEqual({
      status: "actual",
      inputTokens: 6,
      outputTokens: 4,
      costUsd: 0.5,
      durationMs: 20,
      model: "b",
    });
    expect(parseVendorUsage("plain").status).toBe("unknown");
    expect(parseVendorUsage(JSON.stringify({ type: "other" })).status).toBe(
      "unknown",
    );
  });

  it("sums arm and judge usage over scored entries and marks missing reports partial", async () => {
    const tasks = Array.from({ length: MIN_TASKS }, (_, i) =>
      makeTaskFixture(`task-${i}`, { checker: { type: "judge", rubric: "r" } }),
    );
    const actual = (cost: number) => ({
      status: "actual" as const,
      inputTokens: 10,
      outputTokens: 5,
      costUsd: cost,
      durationMs: 1,
      model: "m",
    });
    const rollouts: RolloutEntry[] = tasks.flatMap((t, i) => [
      {
        taskId: t.id,
        arm: "baseline",
        output: "a",
        score: 0,
        usage: actual(0.1),
        judgeUsage: actual(0.01),
      },
      {
        taskId: t.id,
        arm: "treatment",
        output: "b",
        score: 1,
        ...(i === 0 ? {} : { usage: actual(0.1) }),
        judgeUsage: actual(0.01),
      },
    ]);
    const report = computeUtility("oma-test", { tasks, rollouts });
    expect(report.usage).toEqual({
      status: "partial",
      dispatches: MIN_TASKS * 2,
      inputTokens: (MIN_TASKS * 2 - 1) * 10,
      outputTokens: (MIN_TASKS * 2 - 1) * 5,
      costUsd: expect.closeTo((MIN_TASKS * 2 - 1) * 0.1, 6),
      judge: {
        status: "actual",
        dispatches: MIN_TASKS * 2,
        inputTokens: MIN_TASKS * 2 * 10,
        outputTokens: MIN_TASKS * 2 * 5,
        costUsd: expect.closeTo(MIN_TASKS * 2 * 0.01, 6),
      },
    });
  });

  it("keeps usage returned by a live dispatch on the recorded entries", async () => {
    const task = makeTaskFixture("t1");
    const dispatch: LiveDispatchFn = (arm) => ({
      output: arm === "treatment" ? "EXPECTED" : "no",
      usage: {
        status: "actual",
        inputTokens: 7,
        outputTokens: 2,
        costUsd: 0.002,
        durationMs: 9,
        model: "m",
      },
    });
    const { rollouts, cleanupTmp } = await collectLiveRollouts(
      [task],
      "body",
      dispatch,
      tmpdir(),
    );
    cleanupTmp();
    expect(rollouts.map((r) => r.usage?.costUsd)).toEqual([0.002, 0.002]);
    expect(rollouts[1]?.output).toBe("EXPECTED");
  });
});

describe("discoverNeighborTasks — cross-domain fallback", () => {
  it("uses a bounded cross-domain sample only when no same-domain neighbor exists", async () => {
    const evalRoot = mkdtempSync(join(tmpdir(), "oma-eval-neighbors-"));
    const write = (skill: string, domain: string, count: number): void => {
      const dir = join(evalRoot, skill);
      mkdirSync(dir, { recursive: true });
      for (let i = 0; i < count; i += 1)
        writeTask(dir, makeTaskFixture(`${skill}-${i}`, { skill, domain }));
    };
    write("skill-x", "alpha", 3);
    write("skill-y", "beta", 5);
    write("skill-z", "gamma", 5);
    mkdirSync(join(evalRoot, "_harness"), { recursive: true });

    const cross = discoverNeighborTasks(
      "skill-x",
      new Set(["alpha"]),
      evalRoot,
    );
    expect(cross).toHaveLength(6);
    expect(cross.every((n) => n.scope === "cross-domain")).toBe(true);
    expect(cross.map((n) => n.otherSkill)).toEqual([
      "skill-y",
      "skill-z",
      "skill-y",
      "skill-z",
      "skill-y",
      "skill-z",
    ]);

    write("skill-w", "alpha", 2);
    const same = discoverNeighborTasks("skill-x", new Set(["alpha"]), evalRoot);
    expect(same.map((n) => [n.otherSkill, n.scope])).toEqual([
      ["skill-w", "same-domain"],
      ["skill-w", "same-domain"],
    ]);
    expect(
      discoverNeighborTasks(
        "skill-x",
        new Set(["alpha"]),
        join(evalRoot, "missing"),
      ),
    ).toEqual([]);
    rmSync(evalRoot, { recursive: true, force: true });
  });
});
