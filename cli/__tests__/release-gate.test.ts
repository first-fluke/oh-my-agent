import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { parse as parseYaml } from "yaml";
import {
  decide,
  GATE_JOBS,
  GATE_PREFIX,
  MACOS_JOB,
  main,
  NO_RUNNER_MESSAGE,
} from "../../.github/scripts/release-gate.mjs";

const PROJECT_ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "../..");

type Job = Parameters<typeof decide>[0]["jobs"][number];
type Annotation = { annotation_level: string; message: string };

const MACOS_ID = 158511006815;

function ranJob(name: string, id: number, conclusion = "success"): Job {
  return {
    id,
    name,
    status: "completed",
    conclusion,
    runner_id: 1000039000 + id,
    runner_name: `GitHub Actions ${1000039000 + id}`,
    steps: [{ name: "Set up job" }],
  };
}

// Run 51310814975 attempt 1 (cli-v28.0.12): what the API returned for the job
// that GitHub never gave a runner.
const MACOS_WITHOUT_RUNNER: Job = {
  id: MACOS_ID,
  name: MACOS_JOB,
  status: "completed",
  conclusion: "cancelled",
  runner_id: 0,
  runner_name: "",
  steps: [],
};
const CAPACITY_NOTICE: Annotation = {
  annotation_level: "notice",
  message:
    "Due to capacity constraints, jobs targeting macOS arm64 runners may experience longer queue times.",
};
const NO_RUNNER: Annotation[] = [
  { annotation_level: "failure", message: NO_RUNNER_MESSAGE },
  CAPACITY_NOTICE,
];
// Test run 51119502369: a person cancelled it while the macOS job was queued.
// The job record has the same shape as the one above.
const CANCELLED_BY_PERSON: Annotation[] = [
  {
    annotation_level: "failure",
    message: "The run was canceled by @someone.",
  },
  CAPACITY_NOTICE,
];

/** The recorded job list, with single jobs replaced or left out. */
function jobList(changes: Record<string, Partial<Job> | null> = {}): Job[] {
  const names = ["release-please", "resolve-cli-target", ...GATE_JOBS];
  return names.flatMap((name, index) => {
    const change = changes[name];
    if (change === null) return [];
    return [{ ...ranJob(name, index + 1), ...change }];
  });
}

const withMacos = (macos: Partial<Job>) => jobList({ [MACOS_JOB]: macos });

function judge(
  jobs: Job[],
  annotations: Annotation[] = [],
  gateResult = "abandoned",
) {
  return decide({ gateResult, jobs, readAnnotations: async () => annotations });
}

describe("release gate decision", () => {
  it("publishes when every gate job passed", async () => {
    expect(await judge(jobList(), [], "success")).toMatchObject({
      publish: true,
      withoutMacos: false,
    });
  });

  it.each(["abandoned", "cancelled", "failure"])(
    "publishes without macOS when GitHub gave it no runner (gate result %s)",
    async (gateResult) => {
      expect(
        await judge(withMacos(MACOS_WITHOUT_RUNNER), NO_RUNNER, gateResult),
      ).toMatchObject({ publish: true, withoutMacos: true });
    },
  );

  it.each(["failure", "timed_out", "cancelled"])(
    "refuses when the macOS job started and ended as %s",
    async (conclusion) => {
      const jobs = withMacos(ranJob(MACOS_JOB, MACOS_ID, conclusion));
      expect((await judge(jobs, NO_RUNNER)).publish).toBe(false);
    },
  );

  it("refuses when a person cancelled the run while macOS was queued", async () => {
    const jobs = withMacos(MACOS_WITHOUT_RUNNER);
    expect((await judge(jobs, CANCELLED_BY_PERSON)).publish).toBe(false);
    expect(
      (await judge(jobs, [...NO_RUNNER, ...CANCELLED_BY_PERSON])).publish,
    ).toBe(false);
  });

  it.each<[string, Annotation[]]>([
    ["no annotation", []],
    ["only the capacity notice", [CAPACITY_NOTICE]],
    [
      "a reworded message",
      [{ annotation_level: "failure", message: `${NO_RUNNER_MESSAGE}!` }],
    ],
    [
      "the message as a notice",
      [{ annotation_level: "notice", message: NO_RUNNER_MESSAGE }],
    ],
  ])("refuses when GitHub leaves %s", async (_label, annotations) => {
    const jobs = withMacos(MACOS_WITHOUT_RUNNER);
    expect((await judge(jobs, annotations)).publish).toBe(false);
  });

  it.each<[string, Partial<Job>]>([
    ["a runner id", { runner_id: 7 }],
    ["a runner name", { runner_name: "GitHub Actions 7" }],
    ["a step", { steps: [{}] }],
    ["an unknown runner id", { runner_id: undefined }],
    ["an unknown runner name", { runner_name: null }],
    ["unknown steps", { steps: undefined }],
    ["no conclusion yet", { status: "queued", conclusion: null }],
    ["a skipped conclusion", { conclusion: "skipped" }],
    ["a failure conclusion", { conclusion: "failure" }],
  ])("refuses when the macOS job has %s", async (_label, change) => {
    const jobs = withMacos({ ...MACOS_WITHOUT_RUNNER, ...change });
    expect((await judge(jobs, NO_RUNNER)).publish).toBe(false);
  });

  describe.each(GATE_JOBS.filter((name) => name !== MACOS_JOB))(
    "%s",
    (name) => {
      it.each<[string, Partial<Job> | null]>([
        ["failed", { conclusion: "failure" }],
        ["was skipped", { conclusion: "skipped" }],
        ["got no runner either", { ...MACOS_WITHOUT_RUNNER, name }],
        ["has not finished", { status: "in_progress", conclusion: null }],
        ["is missing", null],
      ])("refuses when it %s", async (_label, change) => {
        const jobs = jobList({
          [MACOS_JOB]: MACOS_WITHOUT_RUNNER,
          [name]: change,
        });
        expect((await judge(jobs, NO_RUNNER)).publish).toBe(false);
      });
    },
  );

  it("refuses when the macOS job is missing or listed twice", async () => {
    const missing = jobList({ [MACOS_JOB]: null });
    expect((await judge(missing, [], "success")).publish).toBe(false);
    const twice = [...jobList(), ranJob(MACOS_JOB, 99)];
    expect((await judge(twice, [], "success")).publish).toBe(false);
  });

  it("refuses when a gate job outside the known list did not pass", async () => {
    const jobs = [
      ...withMacos(MACOS_WITHOUT_RUNNER),
      ranJob(`${GATE_PREFIX}new-check`, 99, "failure"),
    ];
    expect((await judge(jobs, NO_RUNNER)).publish).toBe(false);
  });

  it("refuses when the jobs passed but the gate result says otherwise", async () => {
    expect((await judge(jobList(), [], "cancelled")).publish).toBe(false);
  });
});

describe("release gate run", () => {
  const JOBS_PATH = "/actions/runs/42/attempts/3/jobs?per_page=100";
  const ANNOTATIONS_PATH = `/check-runs/${MACOS_ID}/annotations?per_page=100`;

  async function run(responses: Record<string, () => Response>) {
    const requests: string[] = [];
    const lines: string[] = [];
    const files: Record<string, string> = {};
    const verdict = await main({
      env: {
        GITHUB_API_URL: "https://api.test",
        GITHUB_REPOSITORY: "owner/repo",
        GITHUB_RUN_ID: "42",
        GITHUB_RUN_ATTEMPT: "3",
        GITHUB_TOKEN: "test-token",
        GITHUB_STEP_SUMMARY: "summary",
        GITHUB_OUTPUT: "output",
        GATE_RESULT: "abandoned",
        RELEASE_TAG: "cli-v28.0.12",
      },
      fetch: (async (url: string) => {
        const path = url.replace("https://api.test/repos/owner/repo", "");
        requests.push(path);
        return responses[path]?.() ?? new Response("{}", { status: 404 });
      }) as typeof fetch,
      wait: async () => {},
      log: (line: string) => lines.push(line),
      append: (file: string, text: string) => {
        files[file] = (files[file] ?? "") + text;
      },
    });
    return { verdict, requests, lines, files };
  }

  const jobsResponse = (jobs: Job[], total = jobs.length) => ({
    [JOBS_PATH]: () => Response.json({ total_count: total, jobs }),
  });

  it("reads the current attempt and warns that macOS was not checked", async () => {
    const { requests, lines, files } = await run({
      ...jobsResponse(withMacos(MACOS_WITHOUT_RUNNER)),
      [ANNOTATIONS_PATH]: () => Response.json(NO_RUNNER),
    });
    expect(requests).toEqual([JOBS_PATH, ANNOTATIONS_PATH]);
    expect(files.output).toBe("publish=true\n");
    expect(lines).toHaveLength(1);
    expect(lines[0]).toMatch(
      /^::warning .*cli-v28\.0\.12 is being published WITHOUT the macOS check/,
    );
    expect(files.summary).toContain(
      "cli-v28.0.12 is being published WITHOUT the macOS check",
    );
  });

  it.each<[string, Record<string, () => Response>]>([
    ["the job list cannot be read", {}],
    ["the job list is incomplete", jobsResponse(jobList(), 101)],
    [
      "the annotations cannot be read",
      jobsResponse(withMacos(MACOS_WITHOUT_RUNNER)),
    ],
    [
      "the annotations are not a list",
      {
        ...jobsResponse(withMacos(MACOS_WITHOUT_RUNNER)),
        [ANNOTATIONS_PATH]: () => Response.json({ message: "?" }),
      },
    ],
  ])("refuses when %s", async (_label, responses) => {
    const { verdict, lines, files } = await run(responses);
    expect(verdict.publish).toBe(false);
    expect(files.output).toBe("publish=false\n");
    expect(lines[0]).toMatch(/^::error /);
  });

  it("retries a server error, and gives up after three tries", async () => {
    let calls = 0;
    const recovered = await run({
      ...jobsResponse(withMacos(MACOS_WITHOUT_RUNNER)),
      [ANNOTATIONS_PATH]: () =>
        ++calls < 3
          ? new Response("", { status: 502 })
          : Response.json(NO_RUNNER),
    });
    expect(recovered.verdict.publish).toBe(true);

    const down = await run({
      [JOBS_PATH]: () => new Response("", { status: 502 }),
    });
    expect(down.requests).toHaveLength(3);
    expect(down.verdict.publish).toBe(false);
  });

  it("keeps text from the API inside one workflow command", async () => {
    const { lines } = await run(
      jobsResponse([
        ...jobList(),
        ranJob(`${GATE_PREFIX}x\n::notice::injected%0A`, 99, "failure"),
      ]),
    );
    expect(lines).toHaveLength(1);
    expect(lines[0]).not.toContain("\n");
    expect(lines[0]).not.toContain("%0A::");
  });
});

describe("release gate wiring", () => {
  type WorkflowJob = {
    name?: string;
    needs?: string | string[];
    if?: string;
    uses?: string;
    permissions?: Record<string, string>;
    strategy?: { matrix: Record<string, unknown> };
    steps?: Array<{ name?: string; if?: string; run?: string }>;
  };
  const jobsOf = (file: string) =>
    (
      parseYaml(
        readFileSync(resolve(PROJECT_ROOT, ".github/workflows", file), "utf8"),
      ) as { jobs: Record<string, WorkflowJob> }
    ).jobs;
  const release = jobsOf("release-please.yml");

  /** Job names as GitHub shows them, with the matrix values filled in. */
  function jobNames(id: string, job: WorkflowJob): string[] {
    const { include, ...axes } = job.strategy?.matrix ?? {};
    const rows = Array.isArray(include)
      ? (include as Record<string, string>[])
      : Object.entries(axes).flatMap(([axis, values]) =>
          (values as string[]).map((value) => ({ [axis]: value })),
        );
    const template = job.name ?? id;
    if (rows.length === 0) return [template];
    return rows.map((row: Record<string, string>) =>
      template.replace(
        /\$\{\{ matrix\.(\w+) \}\}/g,
        (_match, key: string) => row[key] ?? "",
      ),
    );
  }

  it("knows every job of test.yml", () => {
    const names = Object.entries(jobsOf("test.yml")).flatMap(([id, job]) =>
      jobNames(id, job).map((name) => `${GATE_PREFIX}${name}`),
    );
    expect([...GATE_JOBS].sort()).toEqual(names.sort());
    expect(release[GATE_PREFIX.split(" / ")[0] ?? ""]?.uses).toBe(
      "./.github/workflows/test.yml",
    );
  });

  it("gives the verdict job read access only", () => {
    expect(release["release-gate"]?.permissions).toEqual({
      contents: "read",
      actions: "read",
      checks: "read",
    });
  });

  it("publishes only on the verdict, and never in a cancelled run", () => {
    expect(release["release-gate"]?.if).toContain("!cancelled()");
    for (const id of ["publish-artifacts", "publish-npm"]) {
      expect(release[id]?.needs).toEqual([
        "resolve-cli-target",
        "release-gate",
      ]);
      expect(release[id]?.if).toBe(
        "$" +
          "{{ !cancelled() && needs.release-gate.result == 'success' && needs.release-gate.outputs.publish == 'true' }}",
      );
    }
  });

  it("does not publish what is already published", () => {
    const step = (id: string, name: string) =>
      release[id]?.steps?.find((candidate) => candidate.name === name);
    expect(step("publish-artifacts", "Upload release artifacts")?.if).toContain(
      "steps.release_assets.outputs.complete != 'true'",
    );
    expect(step("publish-npm", "Publish primary NPM package")?.if).toContain(
      "steps.npm_version.outputs.exists != 'true'",
    );
  });

  it("passes no expression into the shell of the new steps", () => {
    const steps = [
      ...(release["release-gate"]?.steps ?? []),
      ...(release["publish-artifacts"]?.steps ?? []),
    ];
    const scripts = steps.flatMap((step) => step.run ?? []).join("\n");
    expect(scripts).toContain("node .github/scripts/release-gate.mjs");
    expect(scripts).not.toContain("$" + "{{");
  });
});
