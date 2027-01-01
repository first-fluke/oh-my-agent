/**
 * role-guard keeps a role within its limits when it writes a file. The tests
 * send what Claude Code and Codex send before an edit through the whole hook
 * run, in real temp projects: the guard asks the installation which roles it has.
 */

import {
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { REVIEWING_ROLES } from "../../../.agents/hooks/core/role-guard.ts";
import { runHookDispatch } from "../commands/hook/dispatch.js";

const SKILL = ".agents/skills/oma-backend/SKILL.md";

let temp: string;
let project: string;

function put(path: string, content: string) {
  const file = join(project, path);
  mkdirSync(dirname(file), { recursive: true });
  writeFileSync(file, content);
}

beforeEach(() => {
  temp = mkdtempSync(join(tmpdir(), "oma-role-guard-"));
  project = join(temp, "project");
  put(".agents/oma-config.yaml", "language: en\n");
  put(".agents/skills/_version.json", '{"version":"1.0.0","mode":"project"}');
  put(".agents/agents/backend-engineer.md", "body\n");
  put(SKILL, "body\n");
});

afterEach(() => {
  rmSync(temp, { recursive: true, force: true });
});

/** Why the host must refuse the call, or "" when it may go on. */
async function refusal(
  vendor: "claude" | "codex",
  payload: Record<string, unknown>,
): Promise<string> {
  const { output } = await runHookDispatch({
    vendor,
    nativeEvent: "PreToolUse",
    rawStdin: JSON.stringify({
      hook_event_name: "PreToolUse",
      cwd: project,
      ...payload,
    }),
    cwd: project,
  });
  return output
    ? JSON.parse(output).hookSpecificOutput.permissionDecisionReason
    : "";
}

/** Claude Code reports that `role` is about to write `path`. */
const write = (role: string | undefined, path: string) =>
  refusal("claude", {
    ...(role ? { agent_id: "a1", agent_type: role } : {}),
    tool_name: "Write",
    tool_input: { file_path: join(project, path), content: "x" },
  });

/** Codex reports that `role` is about to apply a patch. */
const patch = (role: string, ...lines: string[]) =>
  refusal("codex", {
    agent_id: "a1",
    agent_type: role,
    tool_name: "apply_patch",
    tool_input: {
      command: ["*** Begin Patch", ...lines, "*** End Patch"].join("\n"),
    },
  });

describe("role-guard — a role that only reviews", () => {
  it.each([
    "qa-reviewer",
    "design-reviewer",
    "judge",
    "research-explorer",
    "oma:qa-reviewer",
    "oma-security:qa-reviewer",
  ])("keeps %s from changing the project", async (role) => {
    expect(await write(role, "src/app.ts")).toContain(
      "does not change the project (src/app.ts)",
    );
  });

  it("covers every tool that edits a file", async () => {
    const calls = {
      Write: { file_path: "src/app.ts" },
      Edit: { file_path: "src/app.ts" },
      NotebookEdit: { notebook_path: "src/app.ts" },
    };
    const refused = await Promise.all(
      Object.entries(calls).map(async ([tool_name, tool_input]) => {
        const call = { agent_type: "qa-reviewer", tool_name, tool_input };
        return (await refusal("claude", call)) && tool_name;
      }),
    );
    expect(refused).toEqual(Object.keys(calls));
  });

  it("lets it write its results, its notes and files outside of the project", async () => {
    put(".agents/mcp.json", '{"memoryConfig":{"basePath":".serena/memories"}}');
    const answers = await Promise.all(
      [
        ".agents/results/result-qa.md",
        ".agents/state/sessions/s1/claim.json",
        ".serena/memories/progress-qa.md",
        "../scratch/notes.md",
      ].map((path) => write("qa-reviewer", path)),
    );
    expect(answers).toEqual(["", "", "", ""]);
  });

  it("leaves everyone else alone", async () => {
    const answers = await Promise.all(
      [
        undefined,
        "backend-engineer",
        "general-purpose",
        "their-plugin:qa-reviewer",
      ].map((role) => write(role, "src/app.ts")),
    );
    expect(answers).toEqual(["", "", "", ""]);
  });

  it("knows every role that Claude Code gives no edit tools", () => {
    const { agents } = JSON.parse(
      readFileSync(
        fileURLToPath(
          new URL(
            "../../../.agents/agents/variants/claude.json",
            import.meta.url,
          ),
        ),
        "utf-8",
      ),
    ) as { agents: Record<string, { extra?: { disallowedTools?: string } }> };
    const denied = Object.keys(agents).filter((role) =>
      agents[role]?.extra?.disallowedTools?.includes("Edit"),
    );
    expect(denied).toContain("qa-reviewer");
    expect(denied.filter((role) => !REVIEWING_ROLES.has(role))).toEqual([]);
  });
});

describe("role-guard — the `.agents/` folder of an installation", () => {
  it("keeps a role from changing it, also through a link", async () => {
    mkdirSync(join(project, ".claude", "skills"), { recursive: true });
    symlinkSync(
      join(project, ".agents", "skills", "oma-backend"),
      join(project, ".claude", "skills", "oma-backend"),
      "junction",
    );
    const reason = `does not change \`.agents/\` (${SKILL})`;
    expect(await write("backend-engineer", SKILL)).toContain(reason);
    expect(
      await write("backend-engineer", ".claude/skills/oma-backend/SKILL.md"),
    ).toContain(reason);
  });

  it("lets a role write its results there", async () => {
    expect(
      await write("backend-engineer", ".agents/results/result-backend.md"),
    ).toBe("");
  });

  it("lets the session and agents that are no role of oma change it", async () => {
    expect(await write(undefined, SKILL)).toBe("");
    expect(await write("general-purpose", SKILL)).toBe("");
  });

  it("lets a role edit it where it is the source and nothing installed it", async () => {
    put(".agents/skills/_version.json", '{"version":"1.0.0"}');
    expect(await write("backend-engineer", SKILL)).toBe("");
  });
});

describe("role-guard — a patch in Codex", () => {
  it.each([
    ["adds", ["*** Add File: src/new.ts", "+x"], "src/new.ts"],
    ["changes", ["*** Update File: src/app.ts", "@@", "+x"], "src/app.ts"],
    ["deletes", ["*** Delete File: src/old.ts"], "src/old.ts"],
    [
      "moves a report into",
      ["*** Update File: .agents/results/a.md", "*** Move to: docs/a.md"],
      "docs/a.md",
    ],
  ])("refuses one that %s a file of the project", async (_, lines, path) => {
    expect(await patch("qa-reviewer", ...lines)).toContain(
      `does not change the project (${path})`,
    );
  });

  it("lets a patch through that only writes the report", async () => {
    expect(
      await patch("qa-reviewer", "*** Add File: .agents/results/r.md", "+x"),
    ).toBe("");
  });
});

it("role-guard is off with `role_guard.enabled: false`", async () => {
  put(
    ".agents/oma-config.yaml",
    "language: en\nrole_guard:\n  enabled: false\n",
  );
  expect(await write("qa-reviewer", "src/app.ts")).toBe("");
  expect(await write("backend-engineer", SKILL)).toBe("");
});
