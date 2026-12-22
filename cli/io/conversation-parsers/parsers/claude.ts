import { existsSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { parseTimestampMs, readJsonlSync } from "../../conversation-log.js";
import { registerParser } from "../registry.js";
import type { NormalizedEntry } from "../types.js";
import {
  inWindow,
  listDir,
  pairEntries,
  pathToProjectName,
  type Session,
  toRawTurns,
} from "../utils/history-parser.js";

const CLAUDE_DIR =
  process.env.CLAUDE_CONFIG_DIR?.trim() || join(homedir(), ".claude");
const HISTORY_PATH = join(CLAUDE_DIR, "history.jsonl");
const PROJECTS_DIR = join(CLAUDE_DIR, "projects");

type Content = string | Array<{ type?: string; text?: string }>;

/** Claude content is a string or blocks; the first text block is the message. */
function extractText(content: Content = ""): string {
  const text =
    typeof content === "string"
      ? content
      : content.find((block) => block?.type === "text" && block.text)?.text;
  return (text ?? "").trim();
}

/** The sessions with the given ids, or all of them. */
function* readSessions(ids?: Set<string | undefined>): Generator<Session> {
  for (const project of listDir(PROJECTS_DIR)) {
    for (const name of listDir(join(PROJECTS_DIR, project))) {
      const sessionId = name.replace(".jsonl", "");
      if (!name.endsWith(".jsonl") || (ids && !ids.has(sessionId))) continue;
      const path = join(PROJECTS_DIR, project, name);
      const messages = readJsonlSync<{
        type?: string;
        timestamp?: string | number;
        cwd?: string;
        message?: { content?: Content };
      }>(path)
        .filter(({ type }) => type === "user" || type === "assistant")
        .map((row) => ({
          role: row.type as "user" | "assistant",
          text: extractText(row.message?.content),
          timestamp: parseTimestampMs(row.timestamp),
          sessionId,
          project,
          cwd: row.cwd,
        }));
      yield { path, messages };
    }
  }
}

registerParser({
  name: "claude",

  async detect() {
    return existsSync(HISTORY_PATH) || existsSync(PROJECTS_DIR);
  },

  async parseRaw(start, end) {
    return toRawTurns("claude", readSessions(), start, end);
  },

  // history.jsonl holds what the user typed; session files also hold commands,
  // hook output and sub-agent prompts, so they only supply the answers.
  async parse(start, end) {
    const entries: NormalizedEntry[] = readJsonlSync<{
      timestamp?: number;
      display?: string;
      project?: string;
      sessionId?: string;
    }>(HISTORY_PATH).flatMap((row) =>
      row.display && inWindow(row.timestamp ?? Number.NaN, start, end)
        ? [
            {
              tool: "claude" as const,
              timestamp: row.timestamp as number,
              project: pathToProjectName(row.project),
              prompt: row.display,
              sessionId: row.sessionId || undefined,
            },
          ]
        : [],
    );

    const answered = new Map<string | undefined, NormalizedEntry[]>();
    const ids = new Set(entries.map((entry) => entry.sessionId));
    for (const { messages } of readSessions(ids))
      answered.set(messages[0]?.sessionId, pairEntries("claude", messages));
    const asked = new Map<string, number>();
    for (const entry of entries) {
      const pairs = entry.sessionId && answered.get(entry.sessionId);
      if (!entry.sessionId || !pairs) continue;
      const index = asked.get(entry.sessionId) ?? 0;
      asked.set(entry.sessionId, index + 1);
      // `display` may be cut short, so compare it as a prefix; else fall back
      // to the position within the session.
      const prompt = entry.prompt.trim();
      const match = pairs.find((pair) => pair.prompt.startsWith(prompt));
      entry.response = (match ?? pairs[index])?.response;
    }
    return entries;
  },
});
