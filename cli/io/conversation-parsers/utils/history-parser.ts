import { readdirSync } from "node:fs";
import { isAbsolute } from "node:path";
import type { MemoryRawTurn } from "../../../types/memory.js";
import { shortHash } from "../../../utils/hash.js";
import { type HistoryParser, registerParser } from "../registry.js";
import type { NormalizedEntry, ToolName } from "../types.js";

// Every vendor keeps its conversations in another shape. A parser turns them
// into messages; pairing prompts with answers (recap) and building raw turns
// (memory import) happens here, once.

/** Max characters kept from an assistant response preview. */
export const RESPONSE_PREVIEW = 200;

/** Truncate text to a preview length (default {@link RESPONSE_PREVIEW}). */
export function preview(text: string, max = RESPONSE_PREVIEW): string {
  return text.length > max ? text.slice(0, max) : text;
}

/** Last non-empty path segment as a project name (ignores trailing slashes). */
export function pathToProjectName(path?: string): string | undefined {
  if (!path) return undefined;
  const parts = path.split("/").filter(Boolean);
  return parts[parts.length - 1] || undefined;
}

/** True when ts is a finite number inside the half-open range [start, end). */
export function inWindow(ts: number, start: number, end: number): boolean {
  return Number.isFinite(ts) && ts >= start && ts < end;
}

/** Names in a folder; none when it is missing or unreadable. */
export function listDir(dir: string, recursive = false): string[] {
  try {
    return readdirSync(dir, { recursive, encoding: "utf-8" });
  } catch {
    return [];
  }
}

/** The text parts of a message content, which may also be a plain string. */
export function contentText(
  content: unknown,
  separator = "\n",
  type = "text",
): string {
  if (typeof content === "string") return content.trim();
  if (!Array.isArray(content)) return "";
  return content
    .filter((part) => part?.type === type && typeof part.text === "string")
    .map((part) => part.text)
    .filter(Boolean)
    .join(separator)
    .trim();
}

/** One user or assistant text, in the order of the conversation. */
export interface Message {
  role: "user" | "assistant";
  text: string;
  timestamp: number;
  sessionId?: string;
  project?: string;
  /** Working folder as the vendor recorded it. */
  cwd?: string;
  metadata?: NormalizedEntry["metadata"];
}

/** A conversation file and its messages. */
export interface Session {
  path: string;
  messages: Message[];
}

/**
 * One entry per prompt, with a preview of its answer: the first assistant text
 * before the next prompt, or the last one.
 */
export function pairEntries(
  tool: ToolName,
  messages: Message[],
  answer: "first" | "last" = "first",
): NormalizedEntry[] {
  const entries: NormalizedEntry[] = [];
  let current: NormalizedEntry | undefined;
  for (const { role, text, ...message } of messages) {
    if (!text) continue;
    if (role === "user") {
      current = {
        tool,
        timestamp: message.timestamp,
        project: message.project,
        prompt: text,
        sessionId: message.sessionId,
        metadata: message.metadata,
      };
      entries.push(current);
    } else if (current && (answer === "last" || !current.response)) {
      current.response = preview(text);
    }
  }
  return entries;
}

/** The messages inside the window as turns for `oma memory import`. */
export function toRawTurns(
  vendor: MemoryRawTurn["vendor"],
  sessions: Iterable<Session>,
  start: number,
  end: number,
): MemoryRawTurn[] {
  // Array.from maps while it reads, so only one session is held in full.
  return Array.from(sessions, ({ path, messages }) =>
    messages
      .filter(({ text, timestamp }) => text && inWindow(timestamp, start, end))
      .map(({ role, text, timestamp, sessionId = path, project, cwd }) => ({
        vendor,
        role,
        text,
        timestamp,
        sourcePath: path,
        vendorSessionId: sessionId,
        project,
        projectDir: cwd && isAbsolute(cwd) ? cwd : undefined,
        idempotencyKey: [
          vendor,
          sessionId,
          timestamp,
          role,
          shortHash([path, text]),
        ].join(":"),
      })),
  )
    .flat()
    .sort((a, b) => a.timestamp - b.timestamp);
}

/** Register a vendor whose session files hold everything recap needs. */
export function registerSessionParser(
  name: MemoryRawTurn["vendor"],
  detect: HistoryParser["detect"],
  readSessions: () => Iterable<Session>,
): void {
  registerParser({
    name,
    detect,
    parse: async (start, end) =>
      Array.from(readSessions(), ({ messages }) =>
        pairEntries(name, messages).filter((entry) =>
          inWindow(entry.timestamp, start, end),
        ),
      ).flat(),
    parseRaw: async (start, end) =>
      toRawTurns(name, readSessions(), start, end),
  });
}
