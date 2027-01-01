import {
  mkdirSync,
  mkdtempSync,
  rmSync,
  statSync,
  utimesSync,
  writeFileSync,
} from "node:fs";
import * as os from "node:os";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { afterEach, describe, expect, it, vi } from "vitest";

const tempHome = mkdtempSync(join(os.tmpdir(), "oma-cursor-home-"));

vi.mock("node:os", async () => {
  const actual = await vi.importActual<typeof import("node:os")>("node:os");
  return { ...actual, homedir: () => tempHome };
});

const { getParsers } = await import("../registry.js");
await import("./cursor.js");
const parser = getParsers().find((p) => p.name === "cursor");
const FOREVER = Number.MAX_SAFE_INTEGER;

function writeTranscript(slug: string, rows: unknown[]): string {
  const dir = join(
    tempHome,
    ".cursor/projects",
    slug,
    "agent-transcripts/session-1",
  );
  mkdirSync(dir, { recursive: true });
  const path = join(dir, "session-1.jsonl");
  writeFileSync(path, rows.map((row) => JSON.stringify(row)).join("\n"));
  return path;
}

function writeStore(meta: object, blobs: string[]): DatabaseSync {
  const dir = join(tempHome, ".cursor/chats/hash1/session-2");
  mkdirSync(dir, { recursive: true });
  const db = new DatabaseSync(join(dir, "store.db"));
  db.exec("CREATE TABLE meta (key TEXT, value TEXT)");
  db.exec("CREATE TABLE blobs (id TEXT, data BLOB)");
  db.prepare("INSERT INTO meta VALUES ('0', ?)").run(
    Buffer.from(JSON.stringify(meta)).toString("hex"),
  );
  for (const blob of blobs)
    db.prepare("INSERT INTO blobs VALUES ('x', ?)").run(Buffer.from(blob));
  return db;
}

const user = (text: string) => ({
  role: "user",
  message: { content: `<user_query>${text}</user_query>` },
});
const assistant = (text: string) => ({
  role: "assistant",
  message: { content: [{ type: "text", text }] },
});

describe("cursor parser", () => {
  afterEach(() => {
    rmSync(join(tempHome, ".cursor"), { recursive: true, force: true });
  });

  it("imports transcript rows with their workspace, undated ones too", async () => {
    const ts = new Date("2026-05-29T00:00:00.000Z").getTime();
    const transcriptDir = join(
      tempHome,
      ".cursor",
      "projects",
      "Users-alice-Documents-oh-my-agent",
      "agent-transcripts",
      "cursor-session-1",
    );
    const transcriptPath = join(transcriptDir, "cursor-session-1.jsonl");
    mkdirSync(transcriptDir, { recursive: true });
    writeFileSync(
      transcriptPath,
      [
        JSON.stringify({
          role: "user",
          timestamp: new Date(ts).toISOString(),
          message: {
            content: [
              {
                type: "text",
                text: "<user_query>fix cursor import</user_query>",
              },
            ],
          },
        }),
        JSON.stringify({
          role: "assistant",
          timestamp: new Date(ts + 1000).toISOString(),
          message: { content: [{ type: "text", text: "fixed" }] },
        }),
        JSON.stringify({
          role: "user",
          message: {
            content: [
              { type: "text", text: "<user_query>missing ts</user_query>" },
            ],
          },
        }),
      ].join("\n"),
      "utf-8",
    );
    writeFileSync(
      join(transcriptDir, "..", "..", ".workspace-trusted"),
      JSON.stringify({ workspacePath: "/Users/alice/Documents/oh-my-agent" }),
      "utf-8",
    );

    const result = await parser?.parseRaw?.(ts - 10_000, ts + 10_000);
    const raw = Array.isArray(result)
      ? { turns: result, warnings: [] }
      : result;

    expect(raw?.turns).toHaveLength(3);
    expect(raw?.turns[0]).toMatchObject({
      vendor: "cursor",
      role: "user",
      text: "fix cursor import",
      sourcePath: transcriptPath,
      vendorSessionId: "cursor-session-1",
      project: "oh-my-agent",
      projectDir: "/Users/alice/Documents/oh-my-agent",
    });
    expect(raw?.turns[1]).toMatchObject({
      role: "assistant",
      text: "fixed",
      sourcePath: transcriptPath,
    });
    expect(raw?.turns[2]).toMatchObject({
      text: "missing ts",
      timestamp: ts + 1001,
    });

    // A transcript without any time starts at the birth of its file.
    writeFileSync(
      transcriptPath,
      JSON.stringify({ role: "user", message: { content: "undated" } }),
      "utf-8",
    );
    const undated = await parser?.parseRaw?.(0, Date.now() + 10_000);
    const [turn] = Array.isArray(undated) ? undated : (undated?.turns ?? []);
    expect(turn?.timestamp).toBe(
      Math.round(statSync(transcriptPath).birthtimeMs) + 1,
    );
  });

  it.each([
    ["Users-alice-Documents-oh-my-agent", "oh-my-agent"],
    ["private-tmp-oma-cursor-c25-work", "oma-cursor-c25-work"],
    ["Users-alice-work-app", "app"],
  ])("guesses a project name from %s", async (slug, project) => {
    writeTranscript(slug, [user("hi")]);
    expect(await parser?.parse(0, FOREVER)).toMatchObject([{ project }]);
  });

  it("spreads prompts from file birth to its last change", async () => {
    const path = writeTranscript("p", [
      user("one"),
      assistant("answer"),
      user("two"),
    ]);
    const birth = statSync(path).birthtimeMs || statSync(path).ctimeMs;
    utimesSync(path, birth / 1000 + 3600, birth / 1000 + 3600);

    const entries = (await parser?.parse(0, FOREVER)) ?? [];

    expect(entries).toMatchObject([
      { prompt: "one", response: "answer", sessionId: "session-1" },
      { prompt: "two" },
    ]);
    const [first = 0, second = 0] = entries.map((entry) => entry.timestamp);
    expect(Math.abs(first - birth)).toBeLessThan(5000);
    expect(Math.abs(second - birth - 3_600_000)).toBeLessThan(5000);
  });

  it("stamps a single prompt at file birth, not at its last change", async () => {
    const path = writeTranscript("p", [user("only")]);
    const birth = statSync(path).birthtimeMs || statSync(path).ctimeMs;
    utimesSync(path, birth / 1000 + 3600, birth / 1000 + 3600);
    const [entry] = (await parser?.parse(0, FOREVER)) ?? [];
    expect(Math.abs((entry?.timestamp ?? 0) - birth)).toBeLessThan(5000);
  });

  it("reads chat stores of any size and skips a broken one", async () => {
    const db = writeStore(
      { name: "Demo", createdAt: 1_700_000_000_000, lastUsedModel: "composer" },
      [
        "<user_info>Workspace Path: /private/tmp/demo-work</user_info>",
        JSON.stringify({
          role: "user",
          content: "<user_query>hi</user_query>",
        }),
        JSON.stringify({ role: "assistant", content: "x".repeat(2_000_000) }),
      ],
    );
    expect(await parser?.parse(0, FOREVER)).toMatchObject([
      {
        prompt: "hi",
        response: "x".repeat(200),
        project: "demo-work",
        timestamp: 1_700_000_000_000,
        metadata: { model: "composer" },
      },
    ]);
    db.close();

    writeFileSync(
      join(tempHome, ".cursor/chats/hash1/session-2/store.db"),
      "not a database",
    );
    expect(await parser?.parse(0, FOREVER)).toEqual([]);
  });

  it("keeps the copy that has a session when a chat is stored twice", async () => {
    writeTranscript("Users-a-work-demo", [user("hi"), assistant("hello")]);
    writeStore({ createdAt: 1 }, [
      "Workspace Path: /work/demo",
      JSON.stringify({ role: "user", content: "hi" }),
    ]).close();
    expect(await parser?.parse(0, FOREVER)).toMatchObject([
      { sessionId: "session-1", response: "hello" },
    ]);
  });
});
