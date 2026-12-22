import { existsSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { parseTimestampMs, readJsonlSync } from "../../conversation-log.js";
import {
  listDir,
  pathToProjectName,
  registerSessionParser,
  type Session,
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

registerSessionParser(
  "qwen",
  async () => existsSync(QWEN_BASE),
  function* () {
    for (const project of listDir(QWEN_BASE)) {
      const chats = join(QWEN_BASE, project, "chats");
      for (const name of listDir(chats))
        if (name.endsWith(".jsonl")) yield readSession(join(chats, name));
    }
  },
);
