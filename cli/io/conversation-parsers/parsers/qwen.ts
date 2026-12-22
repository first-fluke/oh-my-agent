import { existsSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { parseTimestampMs, readJsonlSync } from "../../conversation-log.js";
import { registerParser } from "../registry.js";
import {
  inWindow,
  listDir,
  pairEntries,
  pathToProjectName,
  type Session,
  toRawTurns,
} from "../utils/history-parser.js";

const QWEN_BASE = join(homedir(), ".qwen", "projects");

interface QwenRow {
  type?: string;
  timestamp?: string;
  message?: { parts?: Array<{ text?: string }> };
  cwd?: string;
  sessionId?: string;
  gitBranch?: string;
}

function readSession(path: string): Session {
  return {
    path,
    messages: readJsonlSync<QwenRow>(path)
      .filter(({ type }) => type === "user" || type === "assistant")
      .map((row) => ({
        role: row.type as "user" | "assistant",
        text: (row.message?.parts ?? [])
          .map((part) => part.text)
          .filter(Boolean)
          .join(" ")
          .trim(),
        timestamp: parseTimestampMs(row.timestamp),
        sessionId: row.sessionId || undefined,
        project: pathToProjectName(row.cwd),
        cwd: row.cwd,
        metadata: { gitBranch: row.gitBranch || undefined },
      })),
  };
}

function* readSessions(): Generator<Session> {
  for (const project of listDir(QWEN_BASE)) {
    const chats = join(QWEN_BASE, project, "chats");
    for (const name of listDir(chats))
      if (name.endsWith(".jsonl")) yield readSession(join(chats, name));
  }
}

registerParser({
  name: "qwen",

  async detect() {
    return existsSync(QWEN_BASE);
  },

  async parse(start, end) {
    return Array.from(readSessions(), ({ messages }) =>
      pairEntries("qwen", messages).filter((entry) =>
        inWindow(entry.timestamp, start, end),
      ),
    ).flat();
  },

  async parseRaw(start, end) {
    return toRawTurns("qwen", readSessions(), start, end);
  },
});
