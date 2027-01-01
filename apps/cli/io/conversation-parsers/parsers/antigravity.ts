import { existsSync, readFileSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join } from "node:path";
import { parseTimestampMs, readJsonlSync } from "../../conversation-log.js";
import { registerParser } from "../registry.js";
import {
  contentText,
  inWindow,
  listDir,
  type Message,
  pairEntries,
  pathToProjectName,
} from "../utils/history-parser.js";

// Antigravity CLI stores per-conversation transcripts under brain/{conversationId}.
// Prompts live in history.jsonl too, but only transcripts carry model responses,
// so transcripts are the source of truth and history/cache only supply the workspace.
const ANTIGRAVITY_BASE = join(homedir(), ".gemini", "antigravity-cli");
const BRAIN_DIR = join(ANTIGRAVITY_BASE, "brain");
const TRANSCRIPT_REL = join(".system_generated", "logs", "transcript.jsonl");

interface TranscriptRow {
  step_index?: number;
  source?: string;
  type?: string;
  content?: string;
  truncated_fields?: unknown;
  created_at?: string;
}

// USER_INPUT content is wrapped as <USER_REQUEST>…</USER_REQUEST> plus metadata
// blocks. Pull the request body; fall back to stripping known metadata blocks.
function extractUserRequest(content: string): string {
  const match = content.match(/<USER_REQUEST>\s*([\s\S]*?)\s*<\/USER_REQUEST>/);
  if (match?.[1]) return match[1].trim();
  return content
    .replace(/<ADDITIONAL_METADATA>[\s\S]*?<\/ADDITIONAL_METADATA>/g, "")
    .replace(/<USER_SETTINGS_CHANGE>[\s\S]*$/g, "")
    .trim();
}

// conversationId → workspace path. history.jsonl maps it per line; the cache
// keeps only the last conversation per workspace, so it fills remaining gaps.
function buildWorkspaceMap(): Map<string, string> {
  const map = new Map<string, string>();

  const history = readJsonlSync<{
    conversationId?: string;
    workspace?: string;
  }>(join(ANTIGRAVITY_BASE, "history.jsonl"));
  for (const row of history) {
    if (row.conversationId && row.workspace) {
      map.set(row.conversationId, row.workspace);
    }
  }

  const cachePath = join(ANTIGRAVITY_BASE, "cache", "last_conversations.json");
  if (existsSync(cachePath)) {
    try {
      const cache = JSON.parse(readFileSync(cachePath, "utf-8")) as Record<
        string,
        string
      >;
      for (const [workspace, conversationId] of Object.entries(cache)) {
        if (!map.has(conversationId)) map.set(conversationId, workspace);
      }
    } catch {
      // ignore malformed cache
    }
  }

  return map;
}

/** Messages in step order, with cut-off texts taken from the full log. */
function readTranscript(file: string): Message[] {
  const rows = readJsonlSync<TranscriptRow>(file).map((row, i) => ({
    ...row,
    step: row.step_index ?? i,
    cut:
      Array.isArray(row.truncated_fields) &&
      row.truncated_fields.includes("content"),
  }));
  const full = new Map(
    rows.some((row) => row.cut)
      ? readJsonlSync<TranscriptRow>(
          join(dirname(file), "transcript_full.jsonl"),
        ).map((row, i) => [row.step_index ?? i, row.content])
      : [],
  );
  return rows
    .sort((a, b) => a.step - b.step)
    .flatMap((row): Message[] => {
      const text = contentText((row.cut && full.get(row.step)) || row.content);
      const timestamp = parseTimestampMs(row.created_at);
      if (row.source === "USER_EXPLICIT" && row.type === "USER_INPUT")
        return [{ role: "user", text: extractUserRequest(text), timestamp }];
      if (row.source === "MODEL" && row.type === "PLANNER_RESPONSE")
        return [{ role: "assistant", text, timestamp }];
      return [];
    });
}

registerParser({
  name: "antigravity",

  async detect() {
    return existsSync(BRAIN_DIR);
  },

  async parse(start, end) {
    const workspaces = buildWorkspaceMap();
    return listDir(BRAIN_DIR).flatMap((sessionId) => {
      const project = pathToProjectName(workspaces.get(sessionId));
      const messages = readTranscript(
        join(BRAIN_DIR, sessionId, TRANSCRIPT_REL),
      );
      // The last model text before the next prompt is the answer.
      return pairEntries("antigravity", messages, "last")
        .filter((entry) => inWindow(entry.timestamp, start, end))
        .map((entry) => ({ ...entry, project, sessionId }));
    });
  },
});
