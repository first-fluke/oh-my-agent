import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { parse as parseYaml } from "yaml";

const PROJECT_ROOT = resolve(
  dirname(fileURLToPath(import.meta.url)),
  "../../..",
);

describe("Skill versions workflow", () => {
  it("may write issues and nothing else", () => {
    const workflow = parseYaml(
      readFileSync(
        resolve(PROJECT_ROOT, ".github/workflows/skill-versions.yml"),
        "utf8",
      ),
    ) as {
      permissions: Record<string, string>;
      jobs: Record<string, { permissions?: unknown }>;
    };

    expect(workflow.permissions).toEqual({ contents: "read", issues: "write" });
    expect(workflow.jobs.compare?.permissions).toBeUndefined();
  });
});
