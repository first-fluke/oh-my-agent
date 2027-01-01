import { execSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { collectVerifyReport } from "./report.js";

function setupWorkspace(): string {
  const workspace = mkdtempSync(join(tmpdir(), "oma-verify-backend-"));
  mkdirSync(join(workspace, ".agents", "skills", "oma-backend", "stack"), {
    recursive: true,
  });
  return workspace;
}

function writeStack(workspace: string, yaml: string): void {
  writeFileSync(
    join(workspace, ".agents", "skills", "oma-backend", "stack", "stack.yaml"),
    yaml,
  );
}

function findCheck(
  result: Awaited<ReturnType<typeof collectVerifyReport>>,
  namePrefix: string,
) {
  return result.checks.find((c) => c.name.startsWith(namePrefix));
}

// The raw-SQL scan and binary lookup run in-process (no grep/which/pipes),
// so this suite runs on every platform, including Windows.
describe("verify backend — stack.yaml dispatch", () => {
  let workspace: string;

  beforeEach(() => {
    workspace = setupWorkspace();
  });

  afterEach(() => {
    rmSync(workspace, { recursive: true, force: true });
  });

  it("skips backend checks when stack.yaml is missing", async () => {
    rmSync(join(workspace, ".agents", "skills", "oma-backend", "stack"), {
      recursive: true,
    });
    const result = await collectVerifyReport("backend", workspace);
    const check = findCheck(result, "Backend Stack");
    expect(check?.status).toBe("skip");
    expect(check?.message).toContain("stack.yaml not found");
  });

  it("flags python f-string SQL injection from python variant patterns", async () => {
    writeStack(
      workspace,
      [
        "language: python",
        "verify:",
        "  raw_sql:",
        "    patterns:",
        '      - "f[\\"\'].*(SELECT|INSERT|UPDATE|DELETE)"',
        '    include_glob: "*.py"',
        "    exclude_dirs: [test, tests]",
        "",
      ].join("\n"),
    );
    writeFileSync(
      join(workspace, "app.py"),
      'q = f"SELECT * FROM users WHERE id = {uid}"\n',
    );
    const result = await collectVerifyReport("backend", workspace);
    const sql = findCheck(result, "SQL Injection");
    expect(sql?.status).toBe("fail");
    expect(sql?.message).toMatch(/app\.py/);
  });

  it("passes SQL injection when python file uses parameterized query", async () => {
    writeStack(
      workspace,
      [
        "language: python",
        "verify:",
        "  raw_sql:",
        "    patterns:",
        '      - "f[\\"\'].*(SELECT|INSERT|UPDATE|DELETE)"',
        '    include_glob: "*.py"',
        "    exclude_dirs: [test, tests]",
        "",
      ].join("\n"),
    );
    writeFileSync(
      join(workspace, "app.py"),
      'q = "SELECT * FROM users WHERE id = ?"\n',
    );
    const result = await collectVerifyReport("backend", workspace);
    const sql = findCheck(result, "SQL Injection");
    expect(sql?.status).toBe("pass");
  });

  it("flags node Prisma $queryRawUnsafe calls", async () => {
    writeStack(
      workspace,
      [
        "language: node",
        "verify:",
        "  raw_sql:",
        "    patterns:",
        '      - "\\\\$queryRawUnsafe\\\\("',
        '      - "sql\\\\.raw\\\\("',
        '    include_glob: "*.ts"',
        "    exclude_dirs: [node_modules, dist]",
        "",
      ].join("\n"),
    );
    writeFileSync(
      join(workspace, "repo.ts"),
      "const row = await prisma.$queryRawUnsafe(userSuppliedQuery);\n",
    );
    const result = await collectVerifyReport("backend", workspace);
    const sql = findCheck(result, "SQL Injection");
    expect(sql?.status).toBe("fail");
    expect(sql?.message).toMatch(/repo\.ts/);
  });

  it("skips tests check when skip_if_missing binary is absent", async () => {
    writeStack(
      workspace,
      [
        "language: rust",
        "verify:",
        "  tests:",
        '    cmd: "cargo test"',
        "    skip_if_missing: oma-bin-that-does-not-exist-xyz",
        "",
      ].join("\n"),
    );
    const result = await collectVerifyReport("backend", workspace);
    const tests = findCheck(result, "Rust Tests");
    expect(tests?.status).toBe("skip");
    expect(tests?.message).toMatch(/not available/);
  });

  it("names checks using the variant language", async () => {
    writeStack(
      workspace,
      // Cross-platform no-op: `true` is a POSIX binary, and upstream's
      // fail-closed checker would report a spawn failure as FAIL on Windows.
      [
        "language: rust",
        "verify:",
        "  syntax:",
        '    cmd: "git --version"',
        "",
      ].join("\n"),
    );
    const result = await collectVerifyReport("backend", workspace);
    expect(findCheck(result, "Rust Syntax")?.status).toBe("pass");
  });

  it("uses the project's stack.yaml for a part in a subfolder, from the root", async () => {
    writeFileSync(join(workspace, ".agents", "oma-config.yaml"), "");
    writeFileSync(join(workspace, "at-the-root.txt"), "only here\n");
    writeStack(
      workspace,
      [
        "language: rust",
        "verify:",
        "  syntax:",
        '    cmd: "git hash-object at-the-root.txt"',
        "",
      ].join("\n"),
    );
    const part = join(workspace, "apps", "api");
    mkdirSync(part, { recursive: true });
    const result = await collectVerifyReport("backend", part);
    expect(findCheck(result, "Rust Syntax")?.status).toBe("pass");
  });

  it("runs the commands in verify.cwd, for the root and for the part", async () => {
    writeFileSync(join(workspace, ".agents", "oma-config.yaml"), "");
    const part = join(workspace, "apps", "api");
    mkdirSync(part, { recursive: true });
    writeFileSync(join(part, "in-the-part.txt"), "only here\n");
    writeStack(
      workspace,
      [
        "language: rust",
        "verify:",
        "  cwd: apps/api",
        "  syntax:",
        '    cmd: "git hash-object in-the-part.txt"',
        "",
      ].join("\n"),
    );
    for (const from of [workspace, part]) {
      const result = await collectVerifyReport("backend", from);
      expect(findCheck(result, "Rust Syntax")?.status, from).toBe("pass");
    }
  });

  it("returns skip for raw_sql when no stack.verify.raw_sql present", async () => {
    writeStack(workspace, "language: python\n");
    const result = await collectVerifyReport("backend", workspace);
    const sql = findCheck(result, "SQL Injection");
    expect(sql?.status).toBe("skip");
  });

  it("reproduces PR #265 scenario: f-string pattern no longer mis-escaped", async () => {
    // Regression guard: the buggy command `f['"].*SELECT...` was swallowed by
    // runCommand's try/catch and always returned PASS. The scan now runs
    // in-process (no grep), applying the pattern verbatim on every platform.
    writeStack(
      workspace,
      [
        "language: python",
        "verify:",
        "  raw_sql:",
        "    patterns:",
        '      - "f[\\"\'].*(SELECT|INSERT|UPDATE|DELETE)"',
        '    include_glob: "*.py"',
        "",
      ].join("\n"),
    );
    writeFileSync(join(workspace, "bad2.py"), "q = f'UPDATE t SET x = {v}'\n");
    const result = await collectVerifyReport("backend", workspace);
    const sql = findCheck(result, "SQL Injection");
    expect(sql?.status).toBe("fail");
  });
});

// Sanity: ensure `execSync` is the binding we think it is (no mock residue).
describe("verify backend — runtime sanity", () => {
  it("has real execSync available for shell dispatch", () => {
    expect(typeof execSync).toBe("function");
  });
});
