import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { collectVerifyReport } from "./report.js";

let workspace: string;

function write(files: Record<string, string>): void {
  for (const [file, content] of Object.entries(files)) {
    mkdirSync(dirname(join(workspace, file)), { recursive: true });
    writeFileSync(join(workspace, file), content);
  }
}
const git = (...args: string[]) =>
  execFileSync(
    "git",
    ["-c", "user.name=t", "-c", "user.email=t@example.com", ...args],
    { cwd: workspace, stdio: "pipe" },
  );

/** A backend, a frontend and a mobile part, committed. */
beforeEach(() => {
  workspace = mkdtempSync(join(tmpdir(), "oma-verify-engineer-"));
  write({
    "apps/api/go.mod": "module example.com/api\n",
    "apps/web/package.json": JSON.stringify({
      dependencies: { react: "^19.0.0", "react-dom": "^19.0.0" },
    }),
    "apps/app/pubspec.yaml":
      "name: app\ndependencies:\n  flutter:\n    sdk: flutter\n",
    ".agents/skills/oma-backend/stack/stack.yaml":
      "language: go\nverify:\n  cwd: apps/api\n  syntax:\n    cmd: git ls-files --error-unmatch go.mod\n",
  });
  git("init", "-q");
  git("add", "-A");
  git("commit", "-qm", "base");
});
afterEach(() => {
  rmSync(workspace, { recursive: true, force: true });
});

/** The checks that `engineer` ran for a domain, by name. */
async function domainChecks() {
  const { checks } = await collectVerifyReport("engineer", workspace);
  return checks.filter(
    (check) =>
      /\((backend|frontend|mobile)\b/.test(check.name) ||
      check.name === "Stack Checks",
  );
}
const names = async () => (await domainChecks()).map((check) => check.name);

const plan = (task: string) =>
  write({
    ".agents/results/plan-s1.json": JSON.stringify({
      tasks: [{ id: "t1", agent: "engineer", scope: ["apps/"], task }],
    }),
  });

describe("verify engineer — the stack checks of what changed", () => {
  it("runs the checks of each part that holds a changed file", async () => {
    write({
      "apps/api/main.go": "package main\n",
      "apps/web/app.ts": "export const a = 1;\n",
    });

    const checks = await domainChecks();

    expect(
      checks.find((check) => check.name === "Go Syntax (backend, apps/api)")
        ?.status,
    ).toBe("pass");
    expect(checks.map((check) => check.name)).toContain(
      "Any Types (frontend, apps/web)",
    );
    expect(checks.some((check) => check.name.includes("mobile"))).toBe(false);
  });

  it("runs only the domains whose skills the planned task names", async () => {
    plan("Add the endpoint and its screen. Read oma-backend.");
    write({
      "apps/api/main.go": "package main\n",
      "apps/web/app.ts": "export const a = 1;\n",
    });

    const found = await names();

    expect(found).toContain("Go Syntax (backend, apps/api)");
    expect(found.some((name) => name.includes("frontend"))).toBe(false);
  });

  it("leaves out a named domain without a changed file", async () => {
    plan("Read oma-backend and oma-mobile.");
    write({ "apps/api/main.go": "package main\n" });

    const found = await names();

    expect(found.length).toBeGreaterThan(0);
    expect(found.every((name) => name.includes("backend"))).toBe(true);
  });

  it("runs the checks of one manifest and folder once", async () => {
    write({
      "apps/worker/go.mod": "module example.com/worker\n",
      "apps/worker/main.go": "package main\n",
      "apps/api/main.go": "package main\n",
    });

    // Both Go parts fall back to the stack.yaml of the root, which runs in api.
    expect(await names()).toEqual([
      "Go Syntax (backend, apps/api)",
      "SQL Injection (backend, apps/api)",
      "Go Tests (backend, apps/api)",
    ]);
  });

  it("says so when no changed file is in a part", async () => {
    write({ "docs/note.md": "# Note\n" });

    const checks = await domainChecks();

    expect(checks).toMatchObject([{ name: "Stack Checks", status: "skip" }]);
  });
});
