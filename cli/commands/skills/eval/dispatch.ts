import { execFile } from "node:child_process";
import {
  cpSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  realpathSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { homedir, tmpdir } from "node:os";
import { dirname, join, sep } from "node:path";
import { AGENTS_DIR, AGENTS_STATE_DIR } from "../../../constants/paths.js";
import {
  CLI_SKILLS_DIR,
  INSTALLED_SKILLS_DIR,
  type SkillTargetSpec,
} from "../../../constants/vendors.js";
import {
  getProtectedTextCapability,
  type ProtectedAccess,
  protectTextInvocation,
  selectedArgs,
  type WorkAccess,
} from "../../../io/protected-text.js";
import {
  type Invocation,
  planDispatch,
  plannedModel,
} from "../../../io/runtime-dispatch.js";
import { renderVendorAgentFiles } from "../../../platform/agent-composer.js";
import {
  resolvePromptFlag,
  resolveVendor,
  type VendorConfig,
} from "../../../platform/agent-config.js";
import { parseFrontmatter } from "../../../utils/frontmatter.js";
import { hostPath, readFolders } from "../../../utils/host-folder.js";
import {
  type DispatchUsage,
  parseVendorUsage,
  UNKNOWN_USAGE,
  unwrapVendorEnvelope,
} from "./envelope.js";
import { NEUTRAL_GIT } from "./project.js";
import type {
  EvalRunner,
  IsolationStatus,
  JudgeDispatchFn,
  LiveAccess,
  LiveDispatchFn,
} from "./types.js";

const DISPATCH_TIMEOUT_MS: Record<LiveAccess, number> = {
  none: 180_000,
  read: 180_000,
  /** Changing a project takes many turns. */
  work: 900_000,
  /** A workflow waits for one agent after the other. */
  team: 3_600_000,
};

/** A failed process or API envelope is missing evaluation data, not an answer. */
export class EvalDispatchError extends Error {
  constructor(
    message: string,
    readonly output: string = "",
    /** The process was killed by the dispatch timeout rather than failing. */
    readonly timedOut: boolean = false,
  ) {
    super(message);
    this.name = "EvalDispatchError";
  }
}

export function evalDispatchTimeoutMs(access: LiveAccess = "read"): number {
  const configured = Number.parseInt(
    process.env.OMA_SKILL_EVAL_TIMEOUT_MS ?? "",
    10,
  );
  if (Number.isFinite(configured) && configured >= 1_000) return configured;
  return DISPATCH_TIMEOUT_MS[access];
}

export interface EvalInvocation extends Invocation {
  input?: string;
  outputKind?: "text" | "vendor-envelope";
  /** `read` when absent. */
  access?: LiveAccess;
}

function changesProject(access: LiveAccess | undefined): boolean {
  return access === "work" || access === "team";
}

/**
 * Run a built dispatch invocation and return the answer with its usage. It is
 * asynchronous so that several arms and judges can be in flight at once.
 *
 * Dash-leading prompts: the claude/qwen CLIs receive the prompt as the value of
 * `promptFlag` (e.g. `-p <prompt>`). A prompt that starts with `-`, as an
 * injected `SKILL.md` does (`---` frontmatter), would be parsed as an unknown
 * option, so its value is dropped from argv and sent over stdin instead. The
 * value is searched for, because plan flags (`--model sonnet`) can follow it.
 *
 * Failed processes and API error envelopes throw. Captured stdout is diagnostic
 * data on the error and must never be scored or recorded as an answer.
 */
export async function runEvalDispatch(
  invocation: EvalInvocation,
  cwd: string,
  prompt: string,
  promptFlag: string | null,
): Promise<{ output: string; usage: DispatchUsage }> {
  const { args } = invocation;
  const promptIdx =
    promptFlag !== null && prompt.startsWith("-")
      ? args.findIndex(
          (arg, index) => arg === prompt && args[index - 1] === promptFlag,
        )
      : -1;
  const viaStdin = promptIdx >= 0;
  const attempt = () =>
    runEvalDispatchOnce(
      invocation,
      viaStdin ? args.filter((_, index) => index !== promptIdx) : args,
      cwd,
      invocation.input ?? (viaStdin ? prompt : undefined),
    );
  try {
    return await attempt();
  } catch (err) {
    // A timed-out dispatch is a transport failure, not an answer; one retry
    // keeps a single slow response from voiding a run. A project has no second
    // try, because the first one has already changed it.
    if (
      !(err instanceof EvalDispatchError && err.timedOut) ||
      changesProject(invocation.access)
    )
      throw err;
    console.warn("[oma skill eval] retrying the timed-out dispatch once.");
    return attempt();
  }
}

function runEvalDispatchOnce(
  invocation: EvalInvocation,
  args: string[],
  cwd: string,
  input: string | undefined,
): Promise<{ output: string; usage: DispatchUsage }> {
  const timeoutMs = evalDispatchTimeoutMs(invocation.access);
  const started = performance.now();
  return new Promise((resolve, reject) => {
    const child = execFile(
      invocation.command,
      args,
      {
        cwd,
        env: invocation.env,
        encoding: "utf-8",
        maxBuffer: 64 * 1024 * 1024,
        timeout: timeoutMs + 1_000,
        killSignal: "SIGTERM",
      },
      (error, stdout, stderr) => {
        if (error) {
          reject(
            mapDispatchFailure(
              Object.assign(error, {
                stdout: typeof stdout === "string" ? stdout : "",
                stderr: typeof stderr === "string" ? stderr : "",
              }),
              timeoutMs,
            ),
          );
          return;
        }
        try {
          const { output, usage } = interpretDispatchOutput(
            invocation,
            String(stdout),
          );
          // Not the time in the envelope: after a message from a background
          // agent, that is only the time of the last turn.
          const durationMs = Math.round(performance.now() - started);
          resolve({
            output,
            usage: usage.status === "actual" ? { ...usage, durationMs } : usage,
          });
        } catch (err) {
          reject(err);
        }
      },
    );
    // A CLI that ends early closes this pipe; its exit code tells the reason.
    child.stdin?.on("error", () => {});
    child.stdin?.end(input);
  });
}

function interpretDispatchOutput(
  invocation: EvalInvocation,
  text: string,
): { output: string; usage: DispatchUsage } {
  if (invocation.outputKind !== "text" && warnOnErrorEnvelope(text)) {
    throw new EvalDispatchError(
      "Evaluation dispatch returned an API error envelope",
      text,
    );
  }
  if (invocation.outputKind === "text")
    return { output: text, usage: UNKNOWN_USAGE };
  return { output: unwrapVendorEnvelope(text), usage: parseVendorUsage(text) };
}

/** Map a child-process failure to the typed dispatch error and warn once. */
function mapDispatchFailure(
  err: unknown,
  timeoutMs: number,
): EvalDispatchError {
  if (err instanceof EvalDispatchError) return err;
  const e = err as {
    code?: number | string;
    stderr?: unknown;
    stdout?: unknown;
  };
  const stdout = typeof e.stdout === "string" ? e.stdout : "";
  if (isDispatchTimeout(err)) {
    const seconds = Math.round(timeoutMs / 1000);
    console.warn(`[oma skill eval] dispatch timed out after ${seconds}s.`);
    return new EvalDispatchError(
      `Evaluation dispatch timed out after ${seconds}s`,
      stdout,
      true,
    );
  }
  const stderrSnippet =
    typeof e.stderr === "string"
      ? e.stderr.replace(/\s+/g, " ").trim().slice(0, 200)
      : "";
  console.warn(
    `[oma skill eval] dispatch failed (exit ${e.code ?? "?"})${
      stderrSnippet ? `: ${stderrSnippet}` : ""
    }`,
  );
  return new EvalDispatchError(
    `Evaluation dispatch failed (exit ${e.code ?? "?"})`,
    stdout,
  );
}

function isDispatchTimeout(err: unknown): boolean {
  const e = err as {
    signal?: string | null;
    killed?: boolean;
    code?: string;
  };
  return e.signal === "SIGTERM" || e.killed === true || e.code === "ETIMEDOUT";
}

/**
 * Warn when a dispatch "succeeded" (exit 0) but the vendor's JSON envelope
 * carries an API error — e.g. the claude CLI returns exit 0 with
 * `{"is_error":true,…,"api_error_status":429,"result":"You've hit your
 * session limit …"}` when the subscription limit is hit. Without this check
 * the error envelope is scored (and, with --record, persisted) as a normal
 * rollout: a silent failure that poisons every arm after the limit.
 */
export function warnOnErrorEnvelope(output: string): boolean {
  const trimmed = output.trim();
  if (!trimmed.startsWith("{")) return false;
  try {
    const parsed = JSON.parse(trimmed) as {
      is_error?: boolean;
      api_error_status?: number;
      result?: string;
    };
    if (parsed.is_error !== true) return false;
    const status = parsed.api_error_status
      ? ` (HTTP ${parsed.api_error_status})`
      : "";
    const reason =
      typeof parsed.result === "string"
        ? `: ${parsed.result.replace(/\s+/g, " ").trim().slice(0, 160)}`
        : "";
    console.warn(
      `[oma skill eval] dispatch returned an API error envelope${status}${reason} — excluding this arm from evaluation.`,
    );
    return true;
  } catch {
    return false;
  }
}

/**
 * Determine the isolation status for a live eval run of `skillId` via `vendor`
 * (plan 013). A filtered temporary cwd controls automatic skill discovery, but
 * does not prevent tools from reading the original project outside that cwd.
 * Protected text capabilities disable discovery and tools before model input.
 *
 * - `enforced`    — an implemented text-only profile and no HOME copy.
 * - `best-effort` — a HOME copy remains visible, the skill id is unsafe, or the
 *                   vendor lacks an implemented evaluation confinement profile.
 * - `unavailable` — the vendor finds oma's skills only in HOME (Hermes), where
 *                   cwd cannot isolate; baseline may be contaminated.
 */
export function resolveSkillIsolation(
  vendor: string,
  skillId: string,
): IsolationStatus {
  const spec = CLI_SKILLS_DIR[vendor as keyof typeof CLI_SKILLS_DIR] as
    | SkillTargetSpec
    | undefined;
  if (!spec) return "best-effort"; // unknown vendor — cannot prove isolation
  if (spec.requiresHomeConsent && !spec.native) return "unavailable";
  // Defense-in-depth: never build a filesystem probe path from an unsanitized id.
  // A non-simple id (path separators / "..") cannot name a real installed skill,
  // so we cannot claim enforced isolation — report best-effort without probing.
  if (
    skillId.includes("..") ||
    skillId.includes("/") ||
    skillId.includes(sep)
  ) {
    return "best-effort";
  }
  if (!getProtectedTextCapability(vendor).supported) return "best-effort";
  const homeSkills = hostPath(homedir(), spec.homePath, true, readFolders());
  return existsSync(join(homeSkills, skillId)) ? "best-effort" : "enforced";
}

/**
 * Seed `tmpBase` with a filtered skills directory containing every installed skill
 * for `vendor` EXCEPT `excludeSkillId`, so a dispatch run with `cwd = tmpBase`
 * cannot auto-load the target skill from runtime discovery. Other skills remain
 * available, so the agent keeps its normal capability — only the target is withheld.
 *
 * Per-entry symlinks (cheap; recursive copy fallback on error). Idempotent per
 * tmpBase. Never mutates the real install — only reads the source dir and writes
 * into tmpBase.
 */
export function setupIsolatedSkillsDir(
  tmpBase: string,
  vendor: string,
  workspace: string,
  excludeSkillId: string,
): void {
  const spec = CLI_SKILLS_DIR[vendor as keyof typeof CLI_SKILLS_DIR] as
    | SkillTargetSpec
    | undefined;
  const subPath =
    spec && !spec.native ? spec.projectPath : INSTALLED_SKILLS_DIR;
  const vendorSrc = join(workspace, subPath);
  // Prefer the vendor's own skills dir (what that CLI discovers); fall back to the
  // SSOT .agents/skills if the vendor dir is absent.
  const sourceDir = existsSync(vendorSrc)
    ? vendorSrc
    : join(workspace, INSTALLED_SKILLS_DIR);
  if (!existsSync(sourceDir)) return; // nothing to mirror
  const destDir = join(tmpBase, subPath);
  mkdirSync(destDir, { recursive: true });
  for (const entry of readdirSync(sourceDir)) {
    if (entry === excludeSkillId) continue; // exclude the target skill
    const from = join(sourceDir, entry);
    const to = join(destDir, entry);
    if (existsSync(to)) continue;
    try {
      symlinkSync(from, to);
    } catch {
      try {
        cpSync(from, to, { recursive: true, dereference: true });
      } catch {
        // best-effort: skip this entry
      }
    }
  }
}

/**
 * Evaluation arms must not receive persistent memory. The OMA
 * boundary hook honors this environment variable and degrades to local L1-only
 * context, so no AgentMemory recall reaches an arm.
 */
export function isolateEvalMemory(invocation: Invocation): Invocation {
  return {
    ...invocation,
    env: { ...invocation.env, OMA_NO_AGENTMEMORY: "1" },
  };
}

/**
 * `codex exec` refuses a directory outside Git unless told otherwise, and would
 * parse a prompt that starts with the `---` of a SKILL.md as an option, so the
 * prompt goes over stdin. Without `--json`, stdout holds only the final answer.
 */
function codexEvalInvocation(
  invocation: Invocation,
  prompt: string,
  work: boolean,
): EvalInvocation {
  return {
    ...isolateEvalMemory(invocation),
    args: [
      "exec",
      "--sandbox",
      work ? "workspace-write" : "read-only",
      "--ephemeral",
      "--skip-git-repo-check",
      ...selectedArgs(invocation.args, ["-m", "--model", "-c"]),
      "-",
    ],
    input: prompt,
    outputKind: "text",
  };
}

/** The CLI and model that the `eval` role resolves to right now. */
export function resolveEvalRunner(): EvalRunner {
  const { vendor, config } = resolveVendor("eval-agent");
  const model = plannedModel(
    "eval-agent",
    vendor,
    config?.vendors?.[vendor] ?? {},
  );
  return { vendor, ...(model ? { model } : {}) };
}

function planEvalInvocation(
  vendor: string,
  vendorConfig: VendorConfig,
  promptFlag: string | null,
  prompt: string,
  access: LiveAccess,
  folder?: WorkAccess,
): EvalInvocation {
  const { invocation } = planDispatch(
    "eval-agent",
    vendor,
    vendorConfig,
    promptFlag,
    prompt,
    process.env,
    { readOnly: true },
  );
  if (getProtectedTextCapability(vendor).supported) {
    const allowed: ProtectedAccess =
      folder ?? (access === "none" ? "none" : "read");
    return {
      ...protectTextInvocation(invocation, vendor, prompt, allowed),
      access,
    };
  }
  if (vendor === "codex")
    return {
      ...codexEvalInvocation(invocation, prompt, folder !== undefined),
      access,
    };
  return isolateEvalMemory(invocation);
}

/** The checks lie in the project under test, and the other runs beside this one. */
function workAccess(runDir: string, workspace: string): WorkAccess {
  const dir = realpathSync(runDir);
  return { dir, closed: [realpathSync(workspace), dirname(dir)] };
}

/** `--agents` wants a list where the file of an agent may have text. */
function asList(tools: unknown): string[] | undefined {
  if (tools === undefined) return undefined;
  return [tools].flat().flatMap((entry) => String(entry).split(/,\s*/));
}

/** The roles of the workspace, all on the model that is measured. */
function roleAgents(workspace: string): string {
  const roles = renderVendorAgentFiles(workspace, "claude").map(
    ({ agentKey, content }) => {
      const { frontmatter, body } = parseFrontmatter(content);
      const { name, description, maxTurns } = frontmatter;
      // `skills` stays out: a run loads none, and each role reads its own.
      return [
        name ?? agentKey,
        {
          description,
          prompt: body,
          maxTurns,
          tools: asList(frontmatter.tools),
          disallowedTools: asList(frontmatter.disallowedTools),
        },
      ];
    },
  );
  return JSON.stringify(Object.fromEntries(roles));
}

/**
 * What a workflow finds in an installed project: a preset, here for the CLI that
 * runs, and a place for the records of its agents, here in the folder of the run.
 * Nothing tells it that the measurement itself was started by Orca.
 */
function teamEnv(
  env: NodeJS.ProcessEnv,
  runDir: string,
  vendor: string,
): NodeJS.ProcessEnv {
  const config = join(runDir, AGENTS_DIR, "oma-config.yaml");
  if (!existsSync(config)) writeFileSync(config, `model_preset: ${vendor}\n`);
  return {
    ...Object.fromEntries(
      Object.entries(env).filter(([name]) => !name.startsWith("ORCA_")),
    ),
    OMA_HOME: join(runDir, AGENTS_STATE_DIR, "home"),
    // The CLI would stop waiting for its agents after ten minutes.
    CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS: String(evalDispatchTimeoutMs("team")),
  };
}

/** Whether these CLIs keep an agent, or a team of them, in the folder of a project. */
export function canWorkInProject(vendor: string, team = false): boolean {
  return (
    getProtectedTextCapability(vendor).supported ||
    (vendor === "codex" && !team)
  );
}

/**
 * Build the real live-dispatch function that spawns a subprocess via planDispatch
 * and captures its stdout.
 *
 * Skill isolation (plan 013): every arm runs in a folder of its own, and only the
 * caller puts the skill there and into the prompt, so that the skill is the single
 * controlled variable. The protected profile switches discovery off. For the other
 * vendors the folder is seeded with every skill EXCEPT `excludeSkillId`, so that
 * the baseline cannot load the installed one; they cannot claim enforced isolation.
 * Without a per-call workspace (legacy/tests), cwd falls back to `workspace` (repo
 * root) and no isolation is applied.
 */
export function buildLiveDispatchFn(
  workspace: string,
  excludeSkillId?: string,
): LiveDispatchFn {
  const { vendor, config } = resolveVendor("eval-agent");
  const vendorConfig = config?.vendors?.[vendor] ?? {};
  const promptFlag = resolvePromptFlag(vendor, vendorConfig.prompt_flag);
  // Each arm has its own directory. Repeated calls using one directory may reuse
  // its filtered skill discovery setup.
  const isolatedBases = new Set<string>();

  const discovers = !getProtectedTextCapability(vendor).supported;

  return (_arm, prompt, perCallWorkspace, access = "read") => {
    let cwd = workspace;
    if (perCallWorkspace) {
      cwd = perCallWorkspace;
      if (discovers && excludeSkillId && !isolatedBases.has(perCallWorkspace)) {
        setupIsolatedSkillsDir(
          perCallWorkspace,
          vendor,
          workspace,
          excludeSkillId,
        );
        isolatedBases.add(perCallWorkspace);
      }
    }

    const folder = changesProject(access)
      ? workAccess(cwd, workspace)
      : undefined;
    if (folder && access === "team") folder.agents = roleAgents(workspace);
    const invocation = planEvalInvocation(
      vendor,
      vendorConfig,
      promptFlag,
      prompt,
      access,
      folder,
    );
    if (folder) invocation.env = { ...invocation.env, ...NEUTRAL_GIT };
    if (folder && access === "team")
      invocation.env = teamEnv(invocation.env, folder.dir, vendor);
    return runEvalDispatch(invocation, cwd, prompt, promptFlag);
  };
}

/**
 * Build the real judge dispatch function.
 * Sends a grading prompt to the same vendor as live eval arms, with
 * readOnly: true (deterministic grading, temp=0 is a model-level concern).
 *
 * DATA-EGRESS: the candidate arm output is sent to the judge vendor for
 * grading. Design 016 Tier-2 flagged this for an opt-in warning; a one-line
 * console.warn is emitted on the FIRST judge dispatch within a --live run.
 */
export function buildJudgeDispatchFn(): JudgeDispatchFn {
  const { vendor, config } = resolveVendor("eval-agent");
  const vendorConfig = config?.vendors?.[vendor] ?? {};
  const promptFlag = resolvePromptFlag(vendor, vendorConfig.prompt_flag);
  // Warned flag is scoped to this invocation so each runSkillsEval call warns
  // independently. A module-level flag would suppress the warning in subsequent
  // calls within the same process (e.g. tests, long-running shells).
  let judgeEgressWarned = false;
  return (gradingPrompt: string) => {
    if (!judgeEgressWarned) {
      console.warn(
        "[oma skill eval] DATA-EGRESS: candidate output is sent to the judge vendor for grading.",
      );
      judgeEgressWarned = true;
    }

    const invocation = planEvalInvocation(
      vendor,
      vendorConfig,
      promptFlag,
      gradingPrompt,
      "none",
    );
    const judgeWorkspace = mkdtempSync(join(tmpdir(), "oma-eval-judge-"));
    // The workspace must outlive the subprocess; removing it in a synchronous
    // finally would delete the judge's cwd while it is still running.
    return runEvalDispatch(
      invocation,
      judgeWorkspace,
      gradingPrompt,
      promptFlag,
    ).finally(() => {
      rmSync(judgeWorkspace, { recursive: true, force: true });
    });
  };
}
