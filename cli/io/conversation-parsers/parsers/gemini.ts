import { existsSync, readFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { parseTimestampMs } from "../../conversation-log.js";
import {
  listDir,
  registerSessionParser,
  type Session,
} from "../utils/history-parser.js";

const GEMINI_BASE = join(homedir(), ".gemini", "tmp");

interface GeminiMessage {
  type?: string;
  timestamp?: string;
  content?: Array<{ text?: string }>;
  model?: string;
}

/** Gemini CLI keeps the absolute project path in `.project_root`. */
function projectRoot(project: string): string | undefined {
  const file = join(GEMINI_BASE, project, ".project_root");
  return existsSync(file) ? readFileSync(file, "utf-8").trim() : undefined;
}

function readSession(path: string, project: string, cwd?: string): Session {
  let data: { sessionId?: string; messages?: GeminiMessage[] } = {};
  try {
    data = JSON.parse(readFileSync(path, "utf-8"));
  } catch {
    // skip unreadable sessions
  }
  return {
    path,
    messages: (data.messages ?? [])
      .filter(({ type }) => type === "user" || type === "gemini")
      .map((message) => ({
        role: message.type === "user" ? "user" : "assistant",
        text: (message.content ?? [])
          .map((part) => part.text)
          .filter(Boolean)
          .join(" ")
          .trim(),
        timestamp: parseTimestampMs(message.timestamp),
        sessionId: data.sessionId || undefined,
        project,
        cwd,
        metadata: message.model ? { model: message.model } : undefined,
      })),
  };
}

registerSessionParser(
  "gemini",
  async () => existsSync(GEMINI_BASE),
  function* () {
    for (const project of listDir(GEMINI_BASE)) {
      const chats = join(GEMINI_BASE, project, "chats");
      for (const name of listDir(chats))
        if (/^session-.*\.json$/.test(name))
          yield readSession(join(chats, name), project, projectRoot(project));
    }
  },
);
