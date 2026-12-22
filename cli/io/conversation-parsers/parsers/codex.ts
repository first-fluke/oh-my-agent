import { existsSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { parseTimestampMs, readJsonlSync } from "../../conversation-log.js";
import { registerParser } from "../registry.js";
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

const CODEX_DIR = process.env.CODEX_HOME?.trim() || join(homedir(), ".codex");
const HISTORY_PATH = join(CODEX_DIR, "history.jsonl");
const SESSION_DIRS = ["sessions", "archived_sessions"].map((name) =>
  join(CODEX_DIR, name),
);

interface CodexRow {
  timestamp?: string;
  type?: string;
  payload?: {
    id?: string;
    timestamp?: string;
    cwd?: string;
    role?: string;
    content?: unknown;
  };
}

/** Context Codex injects in the user's name. */
const INJECTED = /^<(environment_context|user_instructions)>/;

function readSession(path: string): Session {
  const [first, ...rows] = readJsonlSync<CodexRow>(path);
  const sessionId = first?.payload?.id;
  if (first?.type !== "session_meta" || !sessionId)
    return { path, messages: [] };
  const cwd = first.payload?.cwd;
  const messages = rows.flatMap(({ type, timestamp, payload }): Message[] => {
    const role = payload?.role;
    if (type !== "response_item" || (role !== "user" && role !== "assistant"))
      return [];
    const kind = role === "user" ? "input_text" : "output_text";
    const text = contentText(payload?.content, " ", kind);
    if (role === "user" && INJECTED.test(text)) return [];
    return [
      {
        role,
        text,
        timestamp: parseTimestampMs(timestamp ?? payload?.timestamp),
        sessionId,
        project: pathToProjectName(cwd),
        cwd,
      },
    ];
  });
  return { path, messages };
}

function* readSessions(): Generator<Session> {
  for (const dir of SESSION_DIRS)
    for (const name of listDir(dir, true))
      if (name.endsWith(".jsonl")) yield readSession(join(dir, name));
}

registerParser({
  name: "codex",

  async detect() {
    return [HISTORY_PATH, ...SESSION_DIRS].some((path) => existsSync(path));
  },

  async parseRaw(start, end) {
    return toRawTurns("codex", readSessions(), start, end);
  },

  // history.jsonl holds what the user typed; session files also hold the
  // prompts of `codex exec` runs, so they only supply project and answers.
  async parse(start, end) {
    const history = readJsonlSync<{
      ts?: number;
      text?: string;
      session_id?: string;
    }>(HISTORY_PATH)
      // Codex uses Unix seconds.
      .map((row) => ({ ...row, timestamp: (row.ts ?? 0) * 1000 }))
      .filter((row) => row.text && inWindow(row.timestamp, start, end));
    if (history.length === 0) return [];

    const sessions = new Map(
      Array.from(readSessions(), ({ messages }) => [
        messages[0]?.sessionId,
        {
          project: messages[0]?.project,
          answers: new Map(
            pairEntries("codex", messages)
              .filter((entry) => entry.response)
              .map((entry) => [entry.prompt.slice(0, 100), entry.response]),
          ),
        },
      ]),
    );
    return history.map(({ text = "", session_id, timestamp }) => {
      const session = session_id ? sessions.get(session_id) : undefined;
      return {
        tool: "codex" as const,
        timestamp,
        project: session?.project,
        prompt: text,
        response: session?.answers.get(text.trim().slice(0, 100)),
        sessionId: session_id || undefined,
      };
    });
  },
});
