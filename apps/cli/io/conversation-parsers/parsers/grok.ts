import { existsSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { parseTimestampMs, readJsonlSync } from "../../conversation-log.js";
import { registerParser } from "../registry.js";
import type { NormalizedEntry } from "../types.js";
import {
  contentText,
  inWindow,
  listDir,
  type Message,
  pairEntries,
  pathToProjectName,
} from "../utils/history-parser.js";

const GROK_SESSIONS = join(homedir(), ".grok", "sessions");

/** Decode a percent-encoded workspace path (e.g. %2FUsers%2Ffoo%2Fbar) */
function decodeWorkspacePath(encoded: string): string {
  try {
    return decodeURIComponent(encoded);
  } catch {
    return encoded;
  }
}

function readChat(path: string): Message[] {
  return readJsonlSync<{ role?: string; type?: string; content?: unknown }>(
    path,
  ).flatMap((row) => {
    const role = row.role || row.type;
    return role === "user" || role === "assistant"
      ? [{ role, text: contentText(row.content), timestamp: 0 }]
      : [];
  });
}

/**
 * Each workspace folder has a prompt_history.jsonl with what the user typed.
 * Answers are best effort, from the chat_history.jsonl of its sessions.
 */
registerParser({
  name: "grok",

  async detect() {
    return existsSync(GROK_SESSIONS);
  },

  async parse(start, end) {
    return listDir(GROK_SESSIONS).flatMap((encoded) => {
      const folder = join(GROK_SESSIONS, encoded);
      const workspace = decodeWorkspacePath(encoded);
      const entries: NormalizedEntry[] = readJsonlSync<{
        timestamp?: string;
        session_id?: string;
        prompt?: string;
        is_bash?: boolean;
      }>(join(folder, "prompt_history.jsonl"))
        .filter((row) => row.prompt && !row.is_bash)
        .map((row) => ({
          tool: "grok" as const,
          timestamp: parseTimestampMs(row.timestamp),
          project: pathToProjectName(workspace) ?? workspace,
          prompt: row.prompt ?? "",
          sessionId: row.session_id,
        }))
        .filter((entry) => inWindow(entry.timestamp, start, end));

      for (const sessionId of new Set(entries.map((e) => e.sessionId))) {
        const chat = readChat(
          join(folder, sessionId ?? "", "chat_history.jsonl"),
        );
        for (const { prompt, response } of pairEntries("grok", chat)) {
          const entry = entries.find(
            (e) =>
              e.sessionId === sessionId &&
              !e.response &&
              // The chat wraps some prompts in extra context.
              (prompt.includes(e.prompt.trim()) || e.prompt.startsWith(prompt)),
          );
          if (entry) entry.response = response;
        }
      }
      return entries;
    });
  },
});
