/**
 * Decides whether release-please.yml may publish, from the gate-tests jobs of
 * the current run attempt.
 *
 * Publishing needs every gate job to pass. One exception: the macOS job may
 * have no result when GitHub never gave it a runner. Everything else, and
 * everything this script cannot read, means no.
 *
 * The facts come from the REST API because the job result alone cannot carry
 * this decision. A job that got no runner and a job that was still queued when
 * a person cancelled the run are both "cancelled", with no runner and no steps;
 * only the annotation GitHub leaves on the job tells them apart. In the `needs`
 * context the first one has been seen as "abandoned", a value GitHub does not
 * document.
 */

import { appendFileSync } from "node:fs";
import { setTimeout as delay } from "node:timers/promises";
import { pathToFileURL } from "node:url";

/** A job of a called workflow is listed as "<calling job> / <job name>". */
export const GATE_PREFIX = "gate-tests / ";

export const MACOS_JOB = `${GATE_PREFIX}macos-latest`;

/** Every job of test.yml. cli/__tests__/release-gate.test.ts keeps it in step. */
export const GATE_JOBS = [
  `${GATE_PREFIX}ubuntu-latest`,
  MACOS_JOB,
  `${GATE_PREFIX}windows-latest`,
  `${GATE_PREFIX}claude plugin installation and discovery`,
  `${GATE_PREFIX}codex plugin installation and discovery`,
  `${GATE_PREFIX}copilot Agent Plugins package installation`,
  `${GATE_PREFIX}qwen Agent Plugins package installation`,
];

/** Compared exactly: if GitHub rewords it, the release waits for a person. */
export const NO_RUNNER_MESSAGE =
  "The job was not acquired by Runner of type hosted even after multiple attempts";

/**
 * @typedef {object} Job
 * @property {number} id
 * @property {string} name
 * @property {string} status
 * @property {string | null} conclusion
 * @property {number | null} [runner_id]
 * @property {string | null} [runner_name]
 * @property {unknown[]} [steps]
 *
 * @typedef {object} Annotation
 * @property {string} annotation_level
 * @property {string} message
 *
 * @typedef {object} Verdict
 * @property {boolean} publish
 * @property {boolean} withoutMacos
 * @property {string} reason
 */

/** @param {string} reason @returns {Verdict} */
const refuse = (reason) => ({ publish: false, withoutMacos: false, reason });

/** @param {Job} job */
const passed = (job) =>
  job.status === "completed" && job.conclusion === "success";

/** @param {Job} job */
const describe = (job) =>
  `${JSON.stringify(job.name)} is ${JSON.stringify(job.conclusion ?? job.status)}`;

/**
 * @param {object} facts
 * @param {string} facts.gateResult `needs.gate-tests.result`
 * @param {Job[]} facts.jobs all jobs of the current run attempt
 * @param {(jobId: number) => Promise<Annotation[]>} facts.readAnnotations
 * @returns {Promise<Verdict>}
 */
export async function decide({ gateResult, jobs, readAnnotations }) {
  const gateJobs = jobs.filter((job) => job.name.startsWith(GATE_PREFIX));

  for (const name of GATE_JOBS) {
    const count = gateJobs.filter((job) => job.name === name).length;
    if (count !== 1) {
      return refuse(
        `expected one gate job ${JSON.stringify(name)}, found ${count}`,
      );
    }
  }

  const failing = gateJobs.filter((job) => !passed(job));
  if (failing.length === 0) {
    return gateResult === "success"
      ? { publish: true, withoutMacos: false, reason: "every gate job passed" }
      : refuse(
          `every gate job passed, but the gate itself is ${JSON.stringify(gateResult)}`,
        );
  }

  const others = failing.filter((job) => job.name !== MACOS_JOB);
  if (others.length > 0) return refuse(others.map(describe).join("; "));

  // Only the macOS job is left. Each field must be present and say "never
  // started"; a field that is missing is unknown, not empty.
  const [macos] = failing;
  if (macos.status !== "completed" || macos.conclusion !== "cancelled") {
    return refuse(describe(macos));
  }
  if (
    macos.runner_id !== 0 ||
    macos.runner_name !== "" ||
    !Array.isArray(macos.steps) ||
    macos.steps.length !== 0
  ) {
    return refuse(`${describe(macos)}, and it may have had a runner`);
  }

  // A cancelled run adds its own failure annotation, so every failure on the
  // job has to be the missing runner.
  const failures = (await readAnnotations(macos.id)).filter(
    (annotation) => annotation.annotation_level === "failure",
  );
  if (
    failures.length === 0 ||
    failures.some((annotation) => annotation.message !== NO_RUNNER_MESSAGE)
  ) {
    return refuse(
      `${describe(macos)}, and GitHub does not say that it got no runner`,
    );
  }
  return {
    publish: true,
    withoutMacos: true,
    reason:
      "GitHub never gave the macOS job a runner; every other gate job passed",
  };
}

/**
 * @param {Record<string, string | undefined>} env
 * @param {typeof globalThis.fetch} fetch
 * @param {(ms: number) => Promise<unknown>} wait
 */
function githubReader(env, fetch, wait) {
  const base = `${env.GITHUB_API_URL}/repos/${env.GITHUB_REPOSITORY}`;

  /** @param {string} path @returns {Promise<any>} */
  async function read(path) {
    for (let attempt = 1; ; attempt++) {
      /** @type {string} */
      let problem;
      let retry = true;
      try {
        const response = await fetch(`${base}${path}`, {
          headers: {
            Accept: "application/vnd.github+json",
            Authorization: `Bearer ${env.GITHUB_TOKEN}`,
            "X-GitHub-Api-Version": "2022-11-28",
          },
          signal: AbortSignal.timeout(30_000),
        });
        if (response.ok) return await response.json();
        problem = `HTTP ${response.status}`;
        retry = response.status === 429 || response.status >= 500;
      } catch (error) {
        problem = error instanceof Error ? error.message : String(error);
      }
      if (!retry || attempt === 3) {
        throw new Error(`GET ${path} failed: ${problem}`);
      }
      await wait(attempt * 5_000);
    }
  }

  return {
    /** @returns {Promise<Job[]>} */
    async jobs() {
      const { GITHUB_RUN_ID: run, GITHUB_RUN_ATTEMPT: attempt } = env;
      const body = await read(
        `/actions/runs/${run}/attempts/${attempt}/jobs?per_page=100`,
      );
      if (!Array.isArray(body.jobs) || body.jobs.length !== body.total_count) {
        throw new Error("the job list of this run attempt is incomplete");
      }
      return body.jobs;
    },
    /**
     * For Actions the job id is also the id of its check run.
     * @param {number} jobId
     * @returns {Promise<Annotation[]>}
     */
    async annotations(jobId) {
      const body = await read(`/check-runs/${jobId}/annotations?per_page=100`);
      if (!Array.isArray(body)) {
        throw new Error("the annotations of the macOS job are not a list");
      }
      return body;
    },
  };
}

/**
 * Workflow commands end at a newline, so text from the API is escaped.
 * @param {string} text
 */
const escapeCommand = (text) =>
  text.replace(/%/g, "%25").replace(/\r/g, "%0D").replace(/\n/g, "%0A");

/**
 * @param {object} io
 * @param {Record<string, string | undefined>} io.env
 * @param {typeof globalThis.fetch} [io.fetch]
 * @param {(ms: number) => Promise<unknown>} [io.wait]
 * @param {(line: string) => void} [io.log]
 * @param {(file: string, text: string) => void} [io.append]
 * @returns {Promise<Verdict>}
 */
export async function main({
  env,
  fetch = globalThis.fetch,
  wait = delay,
  log = console.log,
  append = appendFileSync,
}) {
  const tag = env.RELEASE_TAG || "this release";
  const github = githubReader(env, fetch, wait);

  /** @type {Verdict} */
  let verdict;
  try {
    verdict = await decide({
      gateResult: env.GATE_RESULT ?? "",
      jobs: await github.jobs(),
      readAnnotations: github.annotations,
    });
  } catch (error) {
    const detail = error instanceof Error ? error.message : String(error);
    verdict = refuse(`the gate facts could not be read (${detail})`);
  }

  let level = "notice";
  let title = "Release gate passed";
  let text = `Publishing ${tag}: ${verdict.reason}.`;
  if (verdict.withoutMacos) {
    level = "warning";
    title = "Publishing without the macOS check";
    text = `${tag} is being published WITHOUT the macOS check: ${verdict.reason}. Re-run the failed macOS job of this run to test it afterwards; that does not publish anything twice.`;
  } else if (!verdict.publish) {
    level = "error";
    title = "Release gate refused";
    text = `Not publishing ${tag}: ${verdict.reason}.`;
  }
  log(`::${level} title=${title}::${escapeCommand(text)}`);
  append(env.GITHUB_STEP_SUMMARY ?? "", `## ${title}\n\n${text}\n`);
  append(env.GITHUB_OUTPUT ?? "", `publish=${verdict.publish}\n`);
  return verdict;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const { publish } = await main({ env: process.env });
  // Red, so a release that did not go out is never a green run.
  if (!publish) process.exitCode = 1;
}
