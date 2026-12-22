import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { type AgentVendor, runAgent } from "../../utils/agent-spawn.ts";
import { parseAgentJson, withParseRetry } from "./agent-json.ts";
import type { ArticleDraft, EnglishDraft, SkipPayload } from "./types.ts";

const GITHUB_URL = "https://github.com/first-fluke/oh-my-agent";

/** What differs between the sites that carry a translated article. */
export interface ArticlePlatform {
  id: "qiita" | "tabnews";
  name: string;
  lang: "ja" | "pt";
  /** Language names as the prompts spell them. */
  prose: string;
  draftLanguage: string;
  targetLanguage: string;
  hasTags: boolean;
  /** Introduces the source link in the article footer. */
  sourceLabel: string;
  /** Prefix of the saved prompt files, and how the log names the translator. */
  promptPrefix: string;
  translator: string;
  draftState: string;
  publish(
    draft: ArticleDraft,
    publish: boolean,
  ): Promise<{ id?: string; url?: string }>;
}

function requireEnv(...names: string[]): string[] {
  const values = names.map((name) => process.env[name] ?? "");
  if (values.some((value) => !value)) {
    throw new Error(
      names.length > 1
        ? `${names.join(" and ")} must be set. Export them in ~/.zshenv or your shell rc.`
        : `${names[0]} is not set. Export it in ~/.zshenv or your shell rc.`,
    );
  }
  return values;
}

async function postJson<T>(
  label: string,
  url: string,
  headers: Record<string, string>,
  body: unknown,
): Promise<T> {
  const response = await fetch(url, {
    method: "POST",
    headers: { ...headers, "Content-Type": "application/json" },
    body: JSON.stringify(body),
  });
  if (!response.ok) {
    throw new Error(`${label} ${response.status}: ${await response.text()}`);
  }
  return (await response.json()) as T;
}

export const QIITA: ArticlePlatform = {
  id: "qiita",
  name: "Qiita",
  lang: "ja",
  prose: "Japanese",
  draftLanguage: "Japanese",
  targetLanguage: "Japanese",
  hasTags: true,
  sourceLabel: "原文（英語）",
  promptPrefix: "",
  translator: "translator",
  draftState: "saved as private draft",
  publish(draft, publish) {
    const [apiKey] = requireEnv("QIITA_API_KEY");
    return postJson(
      "Qiita API",
      "https://qiita.com/api/v2/items",
      { Authorization: `Bearer ${apiKey}` },
      {
        title: draft.title,
        body: draft.body,
        tags: (draft.tags ?? []).map((name) => ({ name })),
        private: !publish,
        coedit: true,
      },
    );
  },
};

const TABNEWS_BASE = "https://www.tabnews.com.br";

// TabNews has no API-key dashboard: authenticate with email + password to mint
// a session token, then send it as the `session_id` cookie on writes.
let cachedSession: string | undefined;

async function getTabnewsSession(): Promise<string> {
  if (cachedSession) return cachedSession;
  const [email, password] = requireEnv("TABNEWS_EMAIL", "TABNEWS_PASSWORD");
  const { token } = await postJson<{ token?: string }>(
    "TabNews session API",
    `${TABNEWS_BASE}/api/v1/sessions`,
    {},
    { email, password },
  );
  if (!token) throw new Error("TabNews session API returned no token.");
  cachedSession = token;
  return token;
}

export const TABNEWS: ArticlePlatform = {
  id: "tabnews",
  name: "TabNews",
  lang: "pt",
  prose: "Portuguese",
  draftLanguage: "Brazilian Portuguese",
  targetLanguage: "Brazilian Portuguese (pt-BR)",
  hasTags: false,
  sourceLabel: "Texto original (em ingles)",
  promptPrefix: "tabnews-",
  translator: "pt-BR translator",
  draftState: "saved as draft",
  async publish(draft, publish) {
    const json = await postJson<{
      id?: string;
      owner_username?: string;
      slug?: string;
    }>(
      "TabNews API",
      `${TABNEWS_BASE}/api/v1/contents`,
      { Cookie: `session_id=${await getTabnewsSession()}` },
      {
        title: draft.title,
        body: draft.body,
        source_url: draft.source_url,
        status: publish ? "published" : "draft",
      },
    );
    const url =
      json.owner_username && json.slug
        ? `${TABNEWS_BASE}/${json.owner_username}/${json.slug}`
        : undefined;
    return { id: json.id, url };
  },
};

/** SOUL.md (author voice) or REVIEW.md (review protocol) of a platform. */
export function readGuide(
  platform: ArticlePlatform,
  file: "SOUL.md" | "REVIEW.md",
): string {
  const here = dirname(fileURLToPath(import.meta.url));
  return readFileSync(resolve(here, "..", platform.id, file), "utf8");
}

function outputRules(platform: ArticlePlatform, rules: string[]): string[] {
  const tags = platform.hasTags ? '"tags": string[1..5], ' : "";
  return [
    "",
    "## Output requirements",
    "- Output JSON ONLY (no markdown fence, no commentary).",
    `- Schema: { "title": string, "body": string, ${tags}"source_url": string }.`,
    ...rules,
  ];
}

/** Weekly update written from the git history; Qiita only. */
export function buildWeeklyPrompt(soul: string, gitContext: string): string {
  return [
    "You are drafting a Qiita post for the oh-my-agent project.",
    "Follow the author voice guide below EXACTLY. Summarize the git context as a weekly update in natural Japanese.",
    "",
    "## Author voice guide (SOUL.md)",
    soul,
    "",
    "## Git context",
    gitContext,
    ...outputRules(QIITA, [
      `- source_url must be: ${GITHUB_URL}`,
      "- body must include required sections from SOUL.md.",
      "- Installation block must follow SOUL.md exactly.",
      `- body must end with footer per SOUL.md including: ${GITHUB_URL}`,
      "- Do not use em-dashes in Japanese prose.",
      '- If the git context shows no meaningful changes, return { "skip": true, "reason": "<one line>" }.',
    ]),
  ].join("\n");
}

export function buildTranslatePrompt(
  platform: ArticlePlatform,
  soul: string,
  english: EnglishDraft,
): string {
  const sourceUrl = english.source_url ?? GITHUB_URL;
  return [
    `Rewrite the following dev.to article as a ${platform.name} post in natural ${platform.targetLanguage}.`,
    "Use this only for --sync mode (existing dev.to article). Follow SOUL.md voice.",
    "",
    "## Author voice guide (SOUL.md)",
    soul,
    "",
    "## Source article metadata",
    `title: ${english.title}`,
    `url: ${sourceUrl}`,
    `tags: ${english.tags.join(", ")}`,
    "",
    "## Source body (Markdown)",
    english.body_markdown,
    ...outputRules(platform, [
      ...(platform.hasTags
        ? []
        : [`- ${platform.name} has NO tags; do not emit a tags field.`]),
      `- source_url must be exactly: ${sourceUrl}`,
      "- title must be a faithful translation of the source title above: same claim, no added facts (version numbers, dates, counts) and none dropped. Do not retitle the article.",
      `- body footer must include ${platform.sourceLabel}: ${sourceUrl} and: ${GITHUB_URL}`,
      "- Preserve all code blocks verbatim.",
      `- Do not use em-dashes in ${platform.prose} prose.`,
      '- If the article is empty or untranslatable, return { "skip": true, "reason": "<one line>" }.',
    ]),
  ].join("\n");
}

/** Review a draft against its source: the git context, or the English article. */
export function buildReviewPrompt(
  platform: ArticlePlatform,
  reviewGuide: string,
  soul: string,
  source: string | EnglishDraft,
  draft: ArticleDraft,
): string {
  const weekly = typeof source === "string";
  return [
    `Review and revise the ${platform.draftLanguage} ${platform.name} draft below against the ${weekly ? "git context" : "English dev.to source"}.`,
    "Follow the review protocol EXACTLY. Return the polished draft, not a review report.",
    "",
    "## Review protocol (REVIEW.md)",
    reviewGuide,
    "",
    "## Author voice reference (SOUL.md)",
    soul,
    "",
    ...(weekly
      ? ["## Git context (source of truth)", source]
      : [
          "## English source (dev.to)",
          `title: ${source.title}`,
          `tags: ${source.tags.join(", ")}`,
          "",
          source.body_markdown,
        ]),
    "",
    `## ${platform.prose} draft to revise`,
    JSON.stringify(draft, null, 2),
    ...outputRules(platform, [
      `- source_url must remain: ${draft.source_url}`,
      ...(weekly
        ? ["- Facts must match the git context."]
        : [
            "- title must stay a faithful translation of the English source title: same claim, no added facts (version numbers, dates, counts). Revise it only to fix a mistranslation.",
            "- Preserve all code blocks verbatim from the English source.",
          ]),
      `- Do not use em-dashes in ${platform.prose} prose.`,
      '- If the draft is unsalvageable, return { "skip": true, "reason": "<one line>" }.',
    ]),
  ].join("\n");
}

export function parseArticleDraft(
  platform: ArticlePlatform,
  raw: string,
): ArticleDraft | SkipPayload {
  const parsed = parseAgentJson(raw);
  if (parsed.skip === true) {
    return { skip: true, reason: String(parsed.reason ?? "skipped") };
  }
  const { title, body, source_url, tags } = parsed;
  if (
    typeof title !== "string" ||
    typeof body !== "string" ||
    typeof source_url !== "string" ||
    (platform.hasTags && !Array.isArray(tags))
  ) {
    throw new Error(
      `Agent output missing required fields (title, body, ${platform.hasTags ? "tags, " : ""}source_url).`,
    );
  }
  if (!platform.hasTags) return { title, body, source_url };
  const names = (tags as unknown[]).map(String).filter(Boolean);
  if (names.length === 0) {
    throw new Error("Agent output must include at least one tag.");
  }
  return { title, body, tags: names.slice(0, 5), source_url };
}

/** Run an author/translator/reviewer agent; retry when its output is unparseable. */
export function runArticleAgent(
  platform: ArticlePlatform,
  label: "author" | "translate" | "review",
  prompt: string,
  vendor?: AgentVendor,
): ArticleDraft | SkipPayload {
  return withParseRetry(
    () => runAgent({ vendor, prompt, timeoutMs: 10 * 60 * 1000 }),
    (raw) => parseArticleDraft(platform, raw),
    {
      attempts: 3,
      onRetry: (n, total, err) =>
        console.warn(
          `[${platform.lang}/${platform.id}] ${label} output unparseable (attempt ${n}/${total}): ${err.message}; retrying`,
        ),
    },
  );
}
