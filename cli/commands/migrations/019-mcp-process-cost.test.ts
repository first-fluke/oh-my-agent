import {
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { homedir, tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { migrateMcpProcessCost } from "./019-mcp-process-cost.js";

vi.mock("node:os", { spy: true });

let cwd: string;
beforeEach(() => {
  cwd = mkdtempSync(join(tmpdir(), "oma-mig019-"));
  vi.mocked(homedir).mockReturnValue(join(cwd, "home"));
});

afterEach(() => {
  vi.mocked(homedir).mockReset();
  rmSync(cwd, { recursive: true, force: true });
});

it.each([
  ".mcp.json",
  ".agents/mcp.json",
  ".agents/mcp_config.json",
  ".cursor/mcp.json",
  ".kimi-code/mcp.json",
  "home/.claude.json",
])("preserves the user's existing Context7 config in %s", (relPath) => {
  const path = join(cwd, relPath);
  const original = JSON.stringify({
    mcpServers: {
      context7: {
        command: "npx",
        args: ["-y", "@upstash/context7-mcp@latest"],
        env: { CONTEXT7_API_KEY: "fixture-context7-key" },
      },
    },
  });
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, original);

  expect(migrateMcpProcessCost.up(cwd)).toEqual([]);
  expect(readFileSync(path, "utf-8")).toBe(original);
});

describe("migrateMcpProcessCost — serena project.yml repair", () => {
  function writeProjectYml(content: string): void {
    mkdirSync(join(cwd, ".serena"), { recursive: true });
    writeFileSync(join(cwd, ".serena", "project.yml"), content);
  }

  function readProjectYml(): string {
    return readFileSync(join(cwd, ".serena", "project.yml"), "utf-8");
  }

  it("restores the legacy key a newer serena dropped", () => {
    // Without `languages:`, serena 1.6.1 dies with KeyError before starting.
    writeProjectYml(
      'project_name: "t"\nlanguage_servers:\n- typescript\n- bash\n',
    );

    const actions = migrateMcpProcessCost.up(cwd);

    expect(actions).toHaveLength(1);
    const result = readProjectYml();
    expect(result).toContain("languages:\n- typescript\n- bash\n");
    expect(result).toContain("language_servers:\n- typescript\n- bash\n");
  });

  it("does not change which language servers run", () => {
    writeProjectYml("language_servers:\n- typescript\n- dart\n");

    migrateMcpProcessCost.up(cwd);

    expect(readProjectYml()).toContain(
      "language_servers:\n- typescript\n- dart\n",
    );
  });

  it("leaves a file that already has the legacy key alone", () => {
    writeProjectYml("languages:\n- typescript\n");
    expect(migrateMcpProcessCost.up(cwd)).toEqual([]);
  });

  it("is idempotent", () => {
    writeProjectYml("language_servers:\n- typescript\n");

    migrateMcpProcessCost.up(cwd);
    expect(migrateMcpProcessCost.up(cwd)).toEqual([]);
  });

  it("leaves malformed yaml alone", () => {
    writeProjectYml("language_servers:\n  - [unclosed\n");
    expect(migrateMcpProcessCost.up(cwd)).toEqual([]);
  });
});
