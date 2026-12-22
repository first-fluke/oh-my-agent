import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import type { ArticleDraft, BlueskyPost, EnglishDraft } from "./types.ts";

export function ensureDraftDir(baseDir: string): string {
  mkdirSync(baseDir, { recursive: true });
  return baseDir;
}

const safeName = (label: string) => label.replace(/[^a-zA-Z0-9._-]+/g, "-");

/** Save an article as Markdown and as JSON. Returns the Markdown path. */
export function writeDraft(
  dir: string,
  label: string,
  lang: "en" | "ja" | "pt",
  draft: EnglishDraft | ArticleDraft,
): string {
  const base = join(dir, `${safeName(label)}-${lang}`);
  writeFileSync(
    `${base}.md`,
    "body" in draft ? draft.body : draft.body_markdown,
  );
  writeFileSync(`${base}.json`, JSON.stringify(draft, null, 2));
  return `${base}.md`;
}

export function writeBlueskyDraft(
  dir: string,
  label: string,
  post: BlueskyPost,
): { txtPath: string } {
  const txtPath = join(dir, `${safeName(label)}-bsky.txt`);
  writeFileSync(txtPath, post.text);
  return { txtPath };
}

export function writePrompt(
  dir: string,
  label: string,
  prompt: string,
): string {
  const promptsDir = join(dir, "prompts");
  mkdirSync(promptsDir, { recursive: true });
  const path = join(promptsDir, `${safeName(label)}.txt`);
  writeFileSync(path, prompt);
  return path;
}
