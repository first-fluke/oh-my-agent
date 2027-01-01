/**
 * oh-my-agent — Prompt Hook (keyword detection)
 *
 * Works with: Claude Code (UserPromptSubmit), Codex CLI (UserPromptSubmit), and the other host CLIs in VENDORS
 *
 * Detects natural-language keywords in user prompts and injects
 * workflow instructions into the agent's context.
 */

import {
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  unlinkSync,
  writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { UNKNOWN_SESSION_ID, VENDORS } from "./constants.ts";
import { isRelayedAgentMessage } from "./prompt-input.ts";
// triggers.json is imported statically: the bundler inlines it into the oma
// binary, so `oma hook run` needs no file on disk.
import embeddedTriggers from "./triggers.json" with { type: "json" };
import type {
  HandlerCtx,
  HandlerResult,
  HookInput,
  ModeState,
} from "./types.ts";
import { callsWorkflow, workOrder } from "./workflow-call.ts";
import { callsWorkflowDone, stopWish } from "./workflow-stop.ts";

// ── Unicode normalization ─────────────────────────────────────

/**
 * Normalize text for keyword matching.
 * NFKC converts fullwidth Latin characters produced by CJK IMEs
 * (e.g. ｐａｒａｌｌｅｌ → parallel) to their ASCII equivalents,
 * then lowercases the result.
 */
export function normalizeForMatching(text: string): string {
  return text.normalize("NFKC").toLowerCase();
}

// ── CLI Invocation Guard ──────────────────────────────────────

/**
 * Brands that count as CLI invocations: Oma plus the host LLM CLIs declared
 * in `VENDORS` (claude, codex, cursor, qwen, …). The vendor list is
 * the single source of truth for hook-supported runtimes; pulling from it
 * here keeps the brand set in sync when a new vendor is added.
 *
 * Third-party harnesses (omc, omx, omo) are intentionally NOT included: they
 * are separate projects, not host CLIs a user would invoke from an Oma
 * session. opencode IS a supported vendor, but as an extension-class vendor
 * (EXTENSION_VENDORS in apps/cli/constants/vendors.ts): its hooks load as
 * in-process extensions outside VENDORS/HOOK_VENDORS, so it is intentionally
 * absent from this brand list.
 */
const CLI_INVOCATION_BRANDS = ["oma", ...VENDORS] as const;
const CLI_INVOCATION_SIGNALS = [
  "agent",
  "auto",
  "exec",
  "run",
  "spawn",
  String.raw`--\S+`,
  String.raw`\S+:\S+`,
] as const;

const BRANDS_RE_SOURCE = CLI_INVOCATION_BRANDS.join("|");
const SIGNALS_RE_SOURCE = CLI_INVOCATION_SIGNALS.join("|");
// Require a resource and action so conversational mentions of OMA still trigger.
const OMA_RESOURCE_ACTION = String.raw`oma\s+(?:schedule|memory|model|state|goal|ralph|auth|dashboard|hook|skill|slide|image|video|vault|search|serena|code)\s+(?:create|install|list|delete|run|sync|daemon|service|retry|maintain|init|setup|status|import|gc|upgrade|check|probe|propose|get|activate|archive|purge|repair|verify|emit|decisions|inject-log|summary|set|terminal|web|audit|lint|eval|preview|export|asset|style|vendor|provider|api|rss|reaper)(?=\s|$)`;

/**
 * Matches CLI invocations at the start of the prompt.
 *
 * All brand names require an explicit CLI signal after the brand. Brand-only
 * prefixes are NOT treated as CLI invocations because every brand name can
 * appear in natural-language usage ('claude, review this code', 'oma
 * 프로젝트의 brainstorm 알려줘', 'cursor in the editor moves'). Requiring
 * an explicit signal avoids false-positive skips on conversational prompts.
 *
 * Two accepted invocation shapes:
 *
 *   1. Slash form: '/oma:brainstorm', '/claude:exec'. The leading slash
 *      plus brand-colon prefix is a definitive CLI marker. Matches
 *      '/<brand>:'.
 *
 *   2. Bare form: '<brand>\s+<signal>' where <signal> is one of the
 *      enumerated subcommand verbs (agent / auto / exec / run / spawn),
 *      a --flag, or a colon-namespaced subcommand ('agent:spawn').
 *      Examples: 'oma agent spawn brainstorm', 'claude --help',
 *      'codex exec --workflow ralph', 'cursor agent', 'qwen run'.
 */
export const CLI_INVOCATION_AT_START = new RegExp(
  `^\\s*(?:${OMA_RESOURCE_ACTION}|\\/(?:${BRANDS_RE_SOURCE}):|(?:${BRANDS_RE_SOURCE})\\s+(?:${SIGNALS_RE_SOURCE}))`,
  "i",
);

/**
 * Skip ALL workflow triggers when the prompt starts with a CLI invocation of
 * `oma` or one of the host LLM CLIs in `VENDORS`.
 *
 * The regex is applied to the NFKC-lowercased `cleaned` text produced by
 * normalizeForMatching. All brand names are ASCII so NFKC has no effect on
 * them; the `^\s*` start-anchor is unaffected by normalization.
 */
export function shouldSkipAllWorkflows(text: string): boolean {
  return CLI_INVOCATION_AT_START.test(text);
}

// ── Guard: relayed inter-agent messages ──────────────────────
// Shared with skill-injector — see prompt-input.ts. Re-exported here so
// existing imports/tests keep resolving from this module.
export { isRelayedAgentMessage };

// ── Config Loading ────────────────────────────────────────────

export interface TriggerWorkflowDef {
  persistent: boolean;
  /** Names that start the workflow; nothing else in a prompt does. */
  keywords: Record<string, string[]>;
}

export interface TriggerConfig {
  workflows: Record<string, TriggerWorkflowDef>;
  informationalPatterns: Record<string, string[]>;
}

/**
 * The embedded (bundler-inlined / sibling-resolved) triggers config. Read
 * only — handlers never mutate it, so it is shared instead of cloned per call.
 */
const TRIGGERS = embeddedTriggers as unknown as TriggerConfig;

// ── Pattern Builder ───────────────────────────────────────────

export function escapeRegex(s: string): string {
  return s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

/**
 * Merge a language-keyed keyword bank into a single flat list: universal ("*")
 * + English + EVERY other language's entries, deduped case-insensitively. Users
 * prompt in whichever language they think in — `language` in oma-config.yaml
 * controls the RESPONSE language — so the bank is never gated by it.
 */
export function collectLangEntries(bank: Record<string, string[]>): string[] {
  const ordered = [
    ...(bank["*"] ?? []),
    ...(bank.en ?? []),
    ...Object.entries(bank)
      .filter(([key]) => key !== "*" && key !== "en")
      .flatMap(([, entries]) => entries),
  ];
  const seen = new Set<string>();
  const out: string[] = [];
  for (const entry of ordered) {
    const key = entry.toLowerCase();
    if (seen.has(key)) continue;
    seen.add(key);
    out.push(entry);
  }
  return out;
}

/**
 * Compile one literal keyword. The boundary choice depends only on the
 * keyword itself, never on the configured response language: ASCII keywords
 * get hyphen-rejecting word boundaries, keywords containing non-ASCII text
 * (CJK, accented Latin, Cyrillic) match as substrings because those scripts
 * attach particles/inflections directly to the word. If such a keyword begins
 * with an ASCII letter, that side keeps its boundary: "network 모드" holds no
 * "work 모드". Gating this on `language: ko|ja|zh` used to strip the boundaries
 * from EVERY ASCII keyword in CJK-configured projects, so "network" fired
 * `work` and "preview" fired `review`. Hangul/kana/Han are not `\w`, so a
 * boundary-wrapped ASCII keyword still matches when a CJK particle follows it
 * ("ralph로").
 */
export function compileKeyword(kw: string): RegExp {
  const escaped = escapeRegex(kw).replace(/\s+/g, "\\s+");
  const ascii = !/[^\p{ASCII}]/u.test(kw);
  const left = ascii || /^\w/.test(kw) ? "(?<![\\w-])" : "";
  const right = ascii ? "(?![\\w-])" : "";
  return new RegExp(`${left}${escaped}${right}`, "i");
}

export function buildPatterns(keywords: Record<string, string[]>): RegExp[] {
  return collectLangEntries(keywords).map(compileKeyword);
}

export function buildInformationalPatterns(config: TriggerConfig): RegExp[] {
  // RC4: suppression patterns are merged across ALL languages, never gated by
  // the configured language. Users prompt in whichever language they think in
  // (`language` in oma-config.yaml controls the RESPONSE language, not the
  // prompt language), so gating by config language silently disabled e.g. the
  // Korean suppression patterns for every `language: en` project. A pattern
  // written in language X can only match a prompt that contains X-script
  // text, so loading all languages cannot suppress unrelated prompts.
  const patterns = Object.values(config.informationalPatterns).flat();
  return patterns.map(compileKeyword);
}

const INFORMATIONAL_PATTERNS = buildInformationalPatterns(TRIGGERS);

/** Words that ask to be told something: after an order for work, its report. */
const TELLING_WORDS = new Set([
  "알려줘",
  "설명해",
  "explain",
  "describe",
  "tell me about",
]);
const TOPIC_PATTERNS = buildInformationalPatterns({
  ...TRIGGERS,
  informationalPatterns: Object.fromEntries(
    Object.entries(TRIGGERS.informationalPatterns).map(([language, words]) => [
      language,
      words.filter((word) => !TELLING_WORDS.has(word)),
    ]),
  ),
});

/**
 * The words that make the name a subject of talk. An order for work takes
 * their say: "@로 키워드 검색 만들어줘", "@ 버그 고쳐줘, 끝나면 알려줘".
 */
function informationalPatternsFor(
  order: ReturnType<typeof workOrder>,
): RegExp[] {
  if (order === "by-name") return [];
  return order === "after-name" ? TOPIC_PATTERNS : INFORMATIONAL_PATTERNS;
}

// ── Filters ───────────────────────────────────────────────────

export function isInformationalContext(
  prompt: string,
  matchIndex: number,
  infoPatterns: RegExp[],
): boolean {
  const windowStart = Math.max(0, matchIndex - 60);
  const window = prompt.slice(windowStart, matchIndex + 60);
  if (infoPatterns.some((p) => p.test(window))) return true;
  if (
    /\?\s*$/.test(prompt.trim()) &&
    infoPatterns.some((p) => p.test(prompt))
  ) {
    return true;
  }
  return false;
}

/**
 * Only match names in the first N chars of the user's prompt. A name deep in the
 * prompt is likely from pasted content, not user intent.
 */
const MATCH_LIMIT = 200;

export function isPastedContent(matchIndex: number): boolean {
  return matchIndex > MATCH_LIMIT;
}

/**
 * RC3 — technical-reference guard. A workflow keyword that is part of a
 * compound technical token is a reference to an ARTIFACT (CLI subcommand,
 * file, property, path segment), not a request to run the workflow:
 *
 *   `ralph:verify`                keyword + ':' + word  (CLI subcommand)
 *   `ralph.md`, `ralph.exec-tier` keyword + '.' + word  (file / property)
 *   `.agents/workflows/ralph`     word + '/' + keyword  (path segment)
 *
 * Sentence punctuation is NOT technical: "run ralph." has no word char after
 * the '.', and "ralph: do this" has none after the ':'. A mid-text slash
 * invocation ("run /ralph") has no word char before the '/', so it still
 * triggers. Matching is done on the cleaned text the patterns ran against;
 * backtick-wrapped tokens are already removed by stripCodeBlocks before this
 * guard is consulted.
 */
export function isTechnicalReference(
  text: string,
  tokenStart: number,
  token: string,
): boolean {
  const tokenEnd = tokenStart + token.length;

  const charBefore = tokenStart > 0 ? text[tokenStart - 1] : "";
  const charAfter = tokenEnd < text.length ? text[tokenEnd] : "";

  // 1. Path segment: preceded by '/' AND a word char before that slash
  //    (excludes leading-slash invocations like "/ralph" where charBefore-1 is start or space).
  if (
    charBefore === "/" &&
    tokenStart >= 2 &&
    /[\w-]/.test(text[tokenStart - 2] ?? "")
  ) {
    return true;
  }

  // 2. CLI subcommand: followed by ':' AND a word char after that colon
  //    (excludes prose colons like "ralph: do this" where charAfter+1 is space).
  if (
    charAfter === ":" &&
    tokenEnd + 1 < text.length &&
    /[\w-]/.test(text[tokenEnd + 1] ?? "")
  ) {
    return true;
  }

  // 3. File extension or property: followed by '.' AND a word char after that dot
  //    (excludes sentence-ending periods like "run ralph." where charAfter+1 is space/end).
  if (
    charAfter === "." &&
    tokenEnd + 1 < text.length &&
    /[\w-]/.test(text[tokenEnd + 1] ?? "")
  ) {
    return true;
  }

  return false;
}

/**
 * Check if the prompt's first line looks like an analytical/research question.
 * Questions about analysis, comparison, or references are not action requests.
 */
const QUESTION_PATTERNS: RegExp[] = [
  // Korean question patterns
  /^.*참고할/,
  /^.*비교해/,
  /^.*분석해/,
  /^.*분석도/,
  /^.*있냐/,
  /^.*있나\?/,
  /^.*있는지/,
  /^.*있을까/,
  /^.*볼만한/,
  /^.*쓸만한/,
  /^.*뭐가\s*있/,
  /^.*어떤\s*(게|것|거)\s*있/,
  /^.*차이가?\s*뭐/,
  /^.*(버그|문제|오류|에러)\s*(임|인가|인가요|야|이야|인지|\?)/,
  /^.*(이거|이것|그거|그것)(도|는)?\s*(버그|문제|오류|에러)/,
  // Korean meta-continuation patterns (referring to prior discussion)
  /^.*그것도/,
  /^.*보강할/,
  // English question patterns
  /^.*\bis there\b/i,
  /^.*\bare there\b/i,
  /^.*\banything worth\b/i,
  /^.*\bwhat.*(feature|difference|reference)/i,
  /^.*\bcompare\b/i,
  /^.*\b(is this|is it|is that)\s+(a\s+)?(bug|issue|problem|error)\b/i,
];

/**
 * Content-agnostic interrogative test. A line that BOTH leads with an
 * interrogative word AND ends with '?' is a question *about* something, not a
 * command — regardless of the topic. This generalises to any subject
 * (including workflow names) without enumerating topic words, unlike
 * QUESTION_PATTERNS which match specific phrasings.
 */
// The '?' terminator is the strong gate, so the interrogative word can be a
// loose contains — suppressing a question that merely contains a workflow name
// is exactly the desired behaviour.
const INTERROGATIVE_WORD =
  /(?:왜|어째서|어떻게|무슨|무엇|뭐|뭘|뭔|뭣|어디|언제|누가|누구|어느|버그|문제|에러|맞나|인가|인지|맞아|인가요|\bwhy\b|\bwhats?\b|\bhow\b|\bwhen\b|\bwhere\b|\bwhich\b|\bwhose\b|\bbug\b|\bissue\b|\bproblem\b|\berror\b)/i;

// Korean conversational questions frequently omit '?'. Pair an explicit Korean
// interrogative word with a question/explanatory sentence ending so imperative
// requests that include a question clause ("왜 실패하는지 ultrawork로 고쳐줘")
// are not suppressed.
const KO_INTERROGATIVE_WORD =
  /(?:왜|어째서|어떻게|무슨|무엇|뭐|뭘|뭔|뭣|어디|언제|누가|누구|어느)/;
const KO_QUESTION_ENDING =
  /(?:는데|은데|인데|건데|뭔데|한데|된데|거야|거임|건가|인가|인가요|인지|냐|냐고|나요|까요|가요|을까|ㄹ까)\s*$/;
// Korean confirmation/copula question endings ask *about* a subject without an
// explicit wh-word ("oma-mode는 초보자용으로 쓸 수 있는 거죠?"). Polite request
// forms ("ultrawork로 해줄래?", "고쳐줄 수 있나요?") are intentionally excluded.
const KO_CONFIRMATION_ENDING_WITH_Q =
  /(?:거죠|거지|거예요|거에요|건가요|건가|인가요|인가|맞죠|맞나요|맞아요|맞지|되나요|되죠)\s*$/;
const KO_CONFIRMATION_ENDING_BARE =
  /(?:거죠|건가요|건가|인가요|인가|맞죠|맞나요|맞지)\s*$/;

function isKoreanQuestionSentence(sentence: string): boolean {
  const trimmed = sentence.trim();
  return (
    (KO_INTERROGATIVE_WORD.test(trimmed) && KO_QUESTION_ENDING.test(trimmed)) ||
    KO_CONFIRMATION_ENDING_BARE.test(trimmed)
  );
}

function isInterrogativeSentence(line: string): boolean {
  const trimmed = line.trim();
  if (!/\?\s*$/.test(trimmed)) return false;
  const body = trimmed.replace(/\?\s*$/, "");
  return (
    INTERROGATIVE_WORD.test(body) || KO_CONFIRMATION_ENDING_WITH_Q.test(body)
  );
}

// Sentence terminators in NFKC-normalized text. A '?' or '.' glued to the next
// character ("page?id=1", "ralph.md", "v1.2") is not a terminator.
const SENTENCE_END = /\?(?=\s|$|["')\]}])|!(?=\s|$)|\.(?=\s|$)|。|\n/g;

/** The sentence that holds the name at `start`–`end`, cut around the name. */
function sentenceOf(
  text: string,
  start: number,
  end: number,
): { before: string; after: string; mark: string } {
  let from = 0;
  for (const mark of text.matchAll(SENTENCE_END)) {
    if (mark.index + mark[0].length <= start) {
      from = mark.index + mark[0].length;
      continue;
    }
    if (mark.index < end) continue;
    return {
      before: text.slice(from, start),
      after: text.slice(end, mark.index),
      mark: mark[0],
    };
  }
  return { before: text.slice(from, start), after: text.slice(end), mark: "" };
}

/**
 * A sentence that asks about the name in it: either ending with '?' and
 * carrying an interrogative word, or a Korean question sentence without '?'
 * (interrogative word + question ending).
 * isAnalyticalQuestion only sees a '?' that closes the first or last line, so a
 * question followed by an aside ("왜 orchestrate를 내세우는 거임? 참나") lost
 * its question status and started the workflow. The check is per sentence: a
 * command after a question ("Why is CI red? ultrawork a fix") is its own
 * sentence and still fires, and a polite explicit invocation with no
 * interrogative word ("ultrawork로 해줄래?") is unaffected.
 */
function isQuestionSentence(sentence: string, mark: string): boolean {
  return mark === "?"
    ? INTERROGATIVE_WORD.test(sentence) ||
        KO_CONFIRMATION_ENDING_WITH_Q.test(sentence.trim())
    : isKoreanQuestionSentence(sentence);
}

function firstAndLastLines(prompt: string): [string, string] {
  const lines = prompt
    .split("\n")
    .map((l) => l.trim())
    .filter(Boolean);
  return [lines[0] ?? "", lines[lines.length - 1] ?? ""];
}

export function isAnalyticalQuestion(prompt: string): boolean {
  const [firstLine, lastLine] = firstAndLastLines(prompt);
  return (
    isInterrogativeSentence(firstLine) ||
    isInterrogativeSentence(lastLine) ||
    QUESTION_PATTERNS.some((p) => p.test(firstLine) || p.test(lastLine))
  );
}

export function stripCodeBlocks(text: string): string {
  return text
    .replace(/(`{3,})[^\n]*\n[\s\S]*?\1/g, "") // multiline fenced blocks (3+ backticks, matched closing)
    .replace(/(`{3,})[^\n]*\n[\s\S]*/g, "") // unclosed fenced blocks (strip to end)
    .replace(/`{3,}[^`]*`{3,}/g, "") // single-line fenced blocks (```...```)
    .replace(/`[^`\n]+`/g, "") // inline code (no newlines allowed)
    .replace(/"[^"\n]*"/g, ""); // quoted strings
}

// System echo block patterns — strip pasted hook self-output to prevent
// re-trigger loops where the user pastes back oma's own context messages.
const SYSTEM_ECHO_LINE_PATTERNS: RegExp[] = [
  /^.*\[OMA WORKFLOW:[^\]]*\].*$/gim,
  /^.*\[OMA PERSISTENT MODE:[^\]]*\].*$/gim,
  /^.*\[OMA AGENT HINT:[^\]]*\].*$/gim,
  /^.*\[MAGIC KEYWORD:[^\]]*\].*$/gim,
  /^.*\[MAGIC KEYWORDS? DETECTED:[^\]]*\].*$/gim,
  /^.*Stop hook (?:blocking error|feedback|stopped continuation).*$/gim,
  /^.*PreToolUse:[^\n]*hook additional context:.*$/gim,
  /^.*PostToolUse:[^\n]*hook additional context:.*$/gim,
  /^.*hookSpecificOutput.*$/gim,
  /^.*The \/[a-z-]+ workflow is still active.*$/gim,
];

/**
 * Strip pasted system-echo blocks (oma's own hook outputs) so meta-discussion
 * about workflows doesn't re-trigger via paste-back. Operates line-by-line
 * to preserve surrounding user text.
 */
export function stripSystemEchoes(text: string): string {
  let cleaned = text;
  for (const pattern of SYSTEM_ECHO_LINE_PATTERNS) {
    cleaned = cleaned.replace(pattern, "");
  }
  return cleaned;
}

export function startsWithSlashCommand(prompt: string): boolean {
  return /^\/[a-zA-Z][\w-]*/.test(prompt.trim());
}

/**
 * The persistent workflow a prompt invokes as a slash command (`/ultrawork …`,
 * or namespaced as `/oma:ultrawork …`), or null. A typed slash command is the
 * most explicit invocation there is, so it must persist like a named one.
 */
export function persistentSlashWorkflow(
  prompt: string,
  config: TriggerConfig,
): string | null {
  const m = /^\/(?:[\w-]+:)?([a-zA-Z][\w-]*)(?=\s|$)/.exec(prompt.trim());
  const name = m?.[1]?.toLowerCase();
  if (!name) return null;
  return config.workflows[name]?.persistent ? name : null;
}

// ── State Management ──────────────────────────────────────────

function getStateDir(projectDir: string): string {
  const dir = join(projectDir, ".agents", "state");
  if (!existsSync(dir)) mkdirSync(dir, { recursive: true });
  return dir;
}

function activateMode(
  projectDir: string,
  workflow: string,
  sessionId: string,
  omaSid?: string | null,
): void {
  // Never persist a workflow under the unresolved-session fallback id: such a
  // file cannot be isolated per session and would cross-contaminate any later
  // session that also resolves to UNKNOWN_SESSION_ID. The workflow context is
  // still injected by the caller — it just won't be enforced across stops.
  if (sessionId === UNKNOWN_SESSION_ID) return;
  const state: ModeState = {
    workflow,
    sessionId,
    activatedAt: new Date().toISOString(),
    reinforcementCount: 0,
    ...(omaSid ? { omaSid } : {}),
  };
  writeFileSync(
    join(getStateDir(projectDir), `${workflow}-state-${sessionId}.json`),
    JSON.stringify(state, null, 2),
  );
}

/**
 * A message from the user is a sign of life for the session's persistent
 * workflows, and the Stop hook counts its blocks anew. `paused` says whether
 * the message asks the agent to wait.
 */
function noteUserMessage(
  projectDir: string,
  sessionId: string,
  paused: boolean,
): void {
  const stateDir = join(projectDir, ".agents", "state");
  if (!existsSync(stateDir)) return;
  try {
    for (const file of readdirSync(stateDir)) {
      if (!file.endsWith(`-state-${sessionId}.json`)) continue;
      const path = join(stateDir, file);
      const state = JSON.parse(readFileSync(path, "utf-8")) as ModeState;
      state.lastActiveAt = new Date().toISOString();
      state.reinforcementCount = 0;
      state.paused = paused || undefined;
      writeFileSync(path, JSON.stringify(state, null, 2));
    }
  } catch {
    // best-effort: the Stop hook then goes on with the old count
  }
}

/**
 * A session's index pointer is LIVE while its event log exists, has no
 * session.ended, and its newest event is fresher than this TTL: a crashed
 * session that never emitted session.ended must not hold active.main forever.
 */
const LIVE_SESSION_TTL_MS = 2 * 60 * 60 * 1000;

function isLiveL1Session(
  readEvents: (
    projectDir: string,
    sid: string,
  ) => Array<{ kind: string; ts: string }>,
  projectDir: string,
  sid: string,
): boolean {
  const events = readEvents(projectDir, sid);
  if (events.length === 0) return false; // orphan pointer — claimable
  if (events.some((event) => event.kind === "session.ended")) return false;
  const newest = events[events.length - 1];
  const newestMs = newest ? new Date(newest.ts).getTime() : Number.NaN;
  if (Number.isNaN(newestMs)) return false;
  return Date.now() - newestMs < LIVE_SESSION_TTL_MS;
}

async function activateL1WorkflowSession(
  projectDir: string,
  workflow: string,
  vendor: string,
  vendorSid: string,
  trigger?: Record<string, unknown>,
  category = "main",
): Promise<string | null> {
  try {
    const [
      { claimActiveSession, createSessionId, readEvents, vendorHomePayload },
      { emitEvent },
    ] = await Promise.all([
      import("./state-core.ts"),
      import("./state-emit.ts"),
    ]);
    // Session IDs use the canonical YYYY-MM-DD_<16> format from
    // session-storage; consumers (L1 probe tests, state repair) rely on it.
    const sid = createSessionId();
    // M12c: never stomp a LIVE different session's pointer. The claim runs
    // inside the index lock; when the slot is held by a live session we still
    // create our own session + events under the new sid (persistent-mode gate
    // events use the omaSid stored in the per-vendor-session state file), but
    // active[category] keeps pointing at the live session until it ends or
    // goes stale. getActiveSid consumers (state-boundary rehydration) thus
    // stay pinned to the session that actually owns the workflow.
    claimActiveSession(projectDir, category, sid, (existingSid) =>
      isLiveL1Session(readEvents, projectDir, existingSid),
    );
    await emitEvent(projectDir, sid, {
      kind: "session.created",
      vendor,
      vendorSid,
      // `trigger` records WHY the workflow was routed (matched keyword or
      // explicit slash) — never the prompt text.
      payload: {
        workflow,
        category,
        ...(trigger ? { trigger } : {}),
        ...vendorHomePayload(vendor),
      },
    });
    return sid;
  } catch (e) {
    const msg = e instanceof Error ? e.message : String(e);
    process.stderr.write(`[oma] L1 session activation failed: ${msg}\n`);
    return null;
  }
}

// ── Deactivation ──────────────────────────────────────────────

/** Delete all of a session's persistent-workflow state files. */
export function deactivateAllPersistentModes(
  projectDir: string,
  sessionId: string,
): void {
  const stateDir = join(projectDir, ".agents", "state");
  if (!existsSync(stateDir)) return;
  try {
    for (const file of readdirSync(stateDir)) {
      if (file.endsWith(`-state-${sessionId}.json`)) {
        unlinkSync(join(stateDir, file));
      }
    }
  } catch {
    // ignore cleanup errors
  }
}

/** Whether the L1 record of a session says that it has ended. */
export async function hasSessionEnded(
  projectDir: string,
  sid: string,
): Promise<boolean> {
  try {
    const { readEvents } = await import("./state-core.ts");
    return readEvents(projectDir, sid).some(
      (event) => event.kind === "session.ended",
    );
  } catch {
    return false;
  }
}

/** Close the L1 record of a session, once, and write its summary. */
export async function recordSessionEnd(
  projectDir: string,
  sid: string,
  payload: {
    workflow: string;
    status: "completed" | "failed";
    reason: string;
    summary?: string;
  },
): Promise<void> {
  if (await hasSessionEnded(projectDir, sid)) return;
  try {
    const { emitEvent } = await import("./state-emit.ts");
    await emitEvent(projectDir, sid, { kind: "session.ended", payload });
  } catch (error) {
    process.stderr.write(
      `[oma] Could not record the end of ${sid}: ${error instanceof Error ? error.message : String(error)}\n`,
    );
    return;
  }
  // Summary export is optional and follows successful terminal persistence.
  try {
    const { exportSessionSummary } = await import("./session-summary.ts");
    await exportSessionSummary({ projectDir, sid });
  } catch {
    // Optional export failure must not undo the terminal event or stop.
  }
}

/** The L1 sessions that the state files of this chat name, with their workflow. */
export function openSessions(
  projectDir: string,
  sessionId: string,
): Map<string, string> {
  const sessions = new Map<string, string>();
  const stateDir = join(projectDir, ".agents", "state");
  if (!existsSync(stateDir)) return sessions;
  try {
    for (const file of readdirSync(stateDir)) {
      if (!file.endsWith(`-state-${sessionId}.json`)) continue;
      try {
        const { omaSid, workflow } = JSON.parse(
          readFileSync(join(stateDir, file), "utf-8"),
        ) as ModeState;
        if (omaSid) sessions.set(omaSid, workflow);
      } catch {
        // a corrupt state file names no session
      }
    }
  } catch {
    // best-effort, as the removal of the files is
  }
  return sessions;
}

/**
 * The user ends the workflows of this chat: remove them and close their records.
 * `done` says that the user calls them finished; a stopped run is not completed.
 */
async function endPersistentModes(
  projectDir: string,
  sessionId: string,
  done: boolean,
): Promise<void> {
  const sessions = openSessions(projectDir, sessionId);
  deactivateAllPersistentModes(projectDir, sessionId);
  for (const [sid, workflow] of sessions) {
    await recordSessionEnd(projectDir, sid, {
      workflow,
      status: done ? "completed" : "failed",
      reason: done ? "workflow_done" : "stopped_by_user",
    });
  }
}

/** Injected context that starts a workflow the user named. */
export function buildWorkflowContext(workflow: string): string {
  return [
    `[OMA WORKFLOW: ${workflow.toUpperCase()}]`,
    `User intent matches the /${workflow} workflow.`,
    `Read and follow \`.agents/skills/${workflow}/SKILL.md\` step by step.`,
    `IMPORTANT: Start the workflow IMMEDIATELY. Do not ask for confirmation.`,
  ].join("\n");
}

interface CalledWorkflow {
  workflow: string;
  name: string;
  index: number;
}

/** The workflow that a prompt calls by its name. */
export function calledWorkflow(prompt: string): CalledWorkflow | undefined {
  // Code blocks, inline code and pasted system-echo blocks are no user intent.
  // NFKC normalization collapses fullwidth Latin.
  const cleaned = normalizeForMatching(
    stripSystemEchoes(stripCodeBlocks(prompt)),
  );
  if (shouldSkipAllWorkflows(cleaned) || isAnalyticalQuestion(cleaned)) return;

  // The position limit must reflect the user's ACTUAL prompt: stripping quoted
  // and code spans shrinks the text and pulls names toward the front.
  const origPrompt = normalizeForMatching(prompt);

  // The longest name wins, then the earliest one.
  let called: CalledWorkflow | undefined;
  for (const [workflow, { keywords }] of Object.entries(TRIGGERS.workflows)) {
    for (const name of collectLangEntries(keywords)) {
      for (const match of cleaned.matchAll(
        new RegExp(compileKeyword(name), "gi"),
      )) {
        const start = match.index;
        const found = origPrompt.indexOf(match[0], start);
        const index = found >= 0 ? found : start;
        if (isPastedContent(index)) break;
        const { before, after, mark } = sentenceOf(
          cleaned,
          start,
          start + match[0].length,
        );
        if (
          // `ralph:verify`, `ralph.md`, `workflows/ralph` name an artifact.
          isTechnicalReference(cleaned, start, match[0]) ||
          // The sentence is read for an order only when a word is near.
          (isInformationalContext(cleaned, start, INFORMATIONAL_PATTERNS) &&
            isInformationalContext(
              cleaned,
              start,
              informationalPatternsFor(workOrder(before, after)),
            )) ||
          isQuestionSentence(before + match[0] + after, mark) ||
          !callsWorkflow(workflow, before, after)
        ) {
          continue;
        }
        if (
          !called ||
          name.length > called.name.length ||
          (name.length === called.name.length && index < called.index)
        ) {
          called = { workflow, name, index };
        }
      }
    }
  }
  return called;
}

// ── Pure handler (canonical ABI) ─────────────────────────────

/**
 * Pure decision function — the single logic source for keyword detection.
 *
 * Returns a `context` HandlerResult when a workflow keyword matches, or
 * `null` when no match / early-exit condition (no stdout side-effect here).
 *
 * NOTE: `ctx.cwd` is expected to be the resolved git-root project directory.
 */
export async function run(
  input: HookInput,
  ctx: HandlerCtx,
): Promise<HandlerResult | null> {
  if (input.kind !== "prompt") return null;

  const { prompt } = input;
  const { cwd: projectDir, sid: sessionId = "unknown" } = ctx;
  // Recorded on the L1 session only; the output dialect stays ctx.vendor.
  const vendor = ctx.host ?? ctx.vendor;

  if (!prompt.trim()) return null;
  // Relayed inter-agent messages carry another agent's text, not a user
  // request — their content must not drive workflow keyword detection.
  if (isRelayedAgentMessage(prompt)) return null;
  // Hosts without a blocking Stop hook post the persistent-mode reinforcement
  // back as a prompt. It names the phrase that ends the workflow.
  if (prompt.trimStart().startsWith("[OMA PERSISTENT MODE:")) return null;

  const wish = stopWish(prompt);
  if (wish?.kind === "end")
    await endPersistentModes(projectDir, sessionId, callsWorkflowDone(prompt));
  noteUserMessage(projectDir, sessionId, wish?.kind === "wait");

  if (startsWithSlashCommand(prompt)) {
    // The command itself loads the workflow; the hook only makes a
    // persistent one enforceable by writing its state file.
    const slashWorkflow = persistentSlashWorkflow(prompt, TRIGGERS);
    if (slashWorkflow) {
      const omaSid = await activateL1WorkflowSession(
        projectDir,
        slashWorkflow,
        vendor,
        sessionId,
        { source: "user-explicit", command: `/${slashWorkflow}` },
      );
      activateMode(projectDir, slashWorkflow, sessionId, omaSid);
    }
    return null;
  }

  // "stop ultrawork and commit" does not call ultrawork.
  const called = calledWorkflow(wish ? wish.rest : prompt);
  if (!called) return null;

  // Activate the L1 session first so its sid can be recorded in the
  // persistent-mode state file (the Stop hook emits gate events under it).
  const { workflow, name } = called;
  const omaSid = await activateL1WorkflowSession(
    projectDir,
    workflow,
    vendor,
    sessionId,
    { source: "user-explicit", matchedKeyword: name },
  );
  activateMode(projectDir, workflow, sessionId, omaSid);

  return { type: "context", additionalContext: buildWorkflowContext(workflow) };
}
