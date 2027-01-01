import { readdirSync, readFileSync } from "node:fs";
import { join, relative } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";

const CLI_DIR = fileURLToPath(new URL("..", import.meta.url));
const REPO_ROOT = join(CLI_DIR, "../..");
const WORKFLOW_PATH = join(REPO_ROOT, ".github", "workflows", "test.yml");

function collectTestFiles(dir: string): string[] {
  const results: string[] = [];
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const { name } = entry;
    if (name === "node_modules" || name === "bin" || name.startsWith(".")) {
      continue;
    }
    const full = join(dir, name);
    if (entry.isDirectory()) {
      results.push(...collectTestFiles(full));
    } else if (entry.isFile() && name.endsWith(".test.ts")) {
      results.push(relative(CLI_DIR, full).replace(/\\/g, "/"));
    }
  }
  return results;
}

function parseWin32TestPatterns(workflowYaml: string): string[] {
  const lines = workflowYaml.split(/\r?\n/);
  const stepIdx = lines.findIndex((line) =>
    line.includes("name: Test win32-only code paths"),
  );
  if (stepIdx === -1) return [];

  const runIdx = lines.findIndex(
    (line, idx) => idx > stepIdx && /^\s+run:\s*>-\s*$/.test(line),
  );
  if (runIdx === -1) return [];

  const baseIndent = lines[runIdx]?.match(/^(\s*)/)?.[1]?.length ?? 0;
  const blockLines: string[] = [];
  for (let i = runIdx + 1; i < lines.length; i++) {
    const line = lines[i] ?? "";
    if (line.trim() === "") break;
    const indent = line.match(/^(\s*)/)?.[1]?.length ?? 0;
    if (indent <= baseIndent) break;
    blockLines.push(line.trim());
  }

  const tokens = blockLines.join(" ").split(/\s+/).filter(Boolean);
  const testIdx = tokens.indexOf("test");
  return testIdx === -1 ? [] : tokens.slice(testIdx + 1);
}

describe("CI win32-only test list (.github/workflows/test.yml)", () => {
  it("resolves every listed win32 test pattern to at least one test file without duplicates", () => {
    const yaml = readFileSync(WORKFLOW_PATH, "utf-8");
    const patterns = parseWin32TestPatterns(yaml);
    const allTests = collectTestFiles(CLI_DIR);

    expect(patterns.length).toBeGreaterThan(0);
    expect(new Set(patterns).size).toBe(patterns.length);

    for (const pattern of patterns) {
      const matches = allTests.filter((file) => file.includes(pattern));
      expect(
        matches.length,
        `win32 CI pattern "${pattern}" matched no test file under apps/cli/`,
      ).toBeGreaterThan(0);
    }
  });
});
