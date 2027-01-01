import { existsSync, readFileSync, statSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import {
  extractUserPrompt,
  parseTimestampMs,
  readJsonlSync,
} from "../../conversation-log.js";
import { registerParser } from "../registry.js";
import type { NormalizedEntry } from "../types.js";
import {
  contentText,
  inWindow,
  listDir,
  type Message,
  pairEntries,
  pathToProjectName,
  type Session,
  toRawTurns,
} from "../utils/history-parser.js";

const CURSOR_DIR = join(homedir(), ".cursor");

/** Slugs are lossy, so only the path Cursor wrote down itself counts. */
function workspacePath(slug: string): string | undefined {
  try {
    const file = join(CURSOR_DIR, "projects", slug, ".workspace-trusted");
    return JSON.parse(readFileSync(file, "utf-8")).workspacePath;
  } catch {
    return undefined;
  }
}

/** Best guess at a name for display when Cursor recorded no path. */
function slugToName(slug: string): string {
  const rest = slug.replace(
    /^(Users-[^-]+-Documents|private-tmp|private)-/,
    "",
  );
  return rest === slug ? (slug.split("-").at(-1) ?? slug) : rest;
}

function toMessage(
  role: string | undefined,
  content: unknown,
): Pick<Message, "role" | "text"> | undefined {
  if (role !== "user" && role !== "assistant") return undefined;
  const text = contentText(content);
  return {
    role,
    text: role === "user" ? (extractUserPrompt(text) ?? "") : text,
  };
}

/** Agent transcripts. Cursor writes no time per message. */
function* readTranscripts(): Generator<Session> {
  for (const slug of listDir(join(CURSOR_DIR, "projects"))) {
    const folder = join(CURSOR_DIR, "projects", slug, "agent-transcripts");
    const cwd = workspacePath(slug);
    for (const sessionId of listDir(folder)) {
      const path = join(folder, sessionId, `${sessionId}.jsonl`);
      if (!existsSync(path)) continue;
      // Undated rows follow the row before them, the first one the start of
      // the session: rows added later leave the times, and so the idempotency
      // keys, of earlier ones unchanged.
      let clock = sessionStart(path);
      const messages = readJsonlSync<{
        role?: string;
        timestamp?: string | number;
        createdAt?: string | number;
        message?: { content?: unknown };
      }>(path).flatMap((row): Message[] => {
        const message = toMessage(row.role, row.message?.content);
        if (!message) return [];
        clock = parseTimestampMs(row.timestamp ?? row.createdAt) || clock + 1;
        const project = pathToProjectName(cwd) ?? slugToName(slug);
        return [{ ...message, timestamp: clock, sessionId, project, cwd }];
      });
      yield { path, messages };
    }
  }
}

function sessionStart(path: string): number {
  const { birthtimeMs, ctimeMs } = statSync(path);
  return Math.round(birthtimeMs || ctimeMs);
}

/** Prompts of a transcript, spread over the time its file was written in. */
function transcriptEntries({ path, messages }: Session): NormalizedEntry[] {
  const entries = pairEntries("cursor", messages);
  const start = sessionStart(path);
  const step =
    (statSync(path).mtimeMs - start) / Math.max(entries.length - 1, 1);
  return entries.map((entry, i) => ({
    ...entry,
    timestamp: entries.length > 1 ? Math.round(start + i * step) : start,
  }));
}

function storePaths(): string[] {
  const chats = join(CURSOR_DIR, "chats");
  return listDir(chats).flatMap((hash) =>
    listDir(join(chats, hash))
      .map((session) => join(chats, hash, session, "store.db"))
      .filter((path) => existsSync(path)),
  );
}

/**
 * Prompts of a chat store, all at the time the chat was created. The stores
 * can add up to gigabytes, so a chat outside the window is not read.
 */
function storeEntries(
  path: string,
  start: number,
  end: number,
): NormalizedEntry[] {
  const db = new DatabaseSync(path, { readOnly: true });
  try {
    // A running Cursor may hold the store for a moment.
    db.exec("PRAGMA busy_timeout = 5000");
    const row = db.prepare("SELECT value FROM meta WHERE key = '0'").get();
    const meta: { name?: string; createdAt?: number; lastUsedModel?: string } =
      JSON.parse(Buffer.from(String(row?.value), "hex").toString("utf-8"));
    const timestamp = meta.createdAt ?? 0;
    if (!inWindow(timestamp, start, end)) return [];
    let workspace: string | undefined;
    const messages: Message[] = [];
    for (const { data } of db.prepare("SELECT data FROM blobs").all()) {
      const text = Buffer.from((data ?? "") as Uint8Array).toString("utf-8");
      workspace ??= /Workspace Path:\s*((?:\/[^\s<\\]+)+)/.exec(text)?.[1];
      if (!text.startsWith("{")) continue;
      try {
        const { role, content } = JSON.parse(text);
        const message = toMessage(role, content);
        if (message) messages.push({ ...message, timestamp });
      } catch {
        // skip non-JSON blobs
      }
    }
    const project = pathToProjectName(workspace) ?? (meta.name || undefined);
    const metadata = meta.lastUsedModel
      ? { model: meta.lastUsedModel }
      : undefined;
    return pairEntries("cursor", messages).map((entry) => ({
      ...entry,
      project,
      metadata,
    }));
  } finally {
    db.close();
  }
}

/** A chat can be in a transcript and a store: keep the more complete copy. */
function dedupe(entries: NormalizedEntry[]): NormalizedEntry[] {
  const seen = new Map<string, NormalizedEntry>();
  for (const entry of entries) {
    const prompt = entry.prompt.replace(/\s+/g, " ").toLowerCase();
    const key = `${entry.project ?? ""}|${prompt}`;
    const known = seen.get(key);
    if (
      !known ||
      (!known.sessionId && entry.sessionId) ||
      (entry.response?.length ?? 0) > (known.response?.length ?? 0) ||
      entry.timestamp > known.timestamp
    )
      seen.set(key, entry);
  }
  return [...seen.values()].sort((a, b) => a.timestamp - b.timestamp);
}

registerParser({
  name: "cursor",

  async detect() {
    return !readTranscripts().next().done || storePaths().length > 0;
  },

  async parse(start, end) {
    const entries = Array.from(readTranscripts(), transcriptEntries).flat();
    for (const path of storePaths()) {
      try {
        entries.push(...storeEntries(path, start, end));
      } catch {
        // skip locked and unreadable stores
      }
    }
    return dedupe(
      entries
        .filter((entry) => inWindow(entry.timestamp, start, end))
        .map((entry) => ({
          ...entry,
          prompt:
            entry.prompt.length > 500
              ? `${entry.prompt.slice(0, 500)}...`
              : entry.prompt,
        })),
    );
  },

  async parseRaw(start, end) {
    const stores = storePaths().length;
    return {
      turns: toRawTurns("cursor", readTranscripts(), start, end),
      warnings: stores
        ? [
            `cursor store.db raw import skipped for ${stores} stores because per-message timestamps are unavailable`,
          ]
        : [],
    };
  },
});
