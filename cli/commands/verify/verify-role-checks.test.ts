import { execFileSync } from "node:child_process";
import {
  mkdirSync,
  mkdtempSync,
  rmSync,
  utimesSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { VerifyCheck } from "../../types/index.js";
import type { AgentType } from "./agent-types.js";
import { collectVerifyReport } from "./report.js";

/** Terraform is not installed everywhere; Git stays the real one. */
const terraform = vi.hoisted(() => vi.fn());
vi.mock("./check-utils.js", async (importOriginal) => ({
  ...(await importOriginal<typeof import("./check-utils.js")>()),
  runCheckCommand: terraform,
}));

let root: string;

function write(path: string, content = "x\n"): void {
  const file = join(root, path);
  mkdirSync(dirname(file), { recursive: true });
  writeFileSync(file, content);
}

function git(args: string[], date?: string): void {
  execFileSync(
    "git",
    [
      "-c",
      "core.hooksPath=/dev/null",
      "-c",
      "user.name=OMA test",
      "-c",
      "user.email=test@example.com",
      "-c",
      "commit.gpgsign=false",
      ...args,
    ],
    {
      cwd: root,
      stdio: "ignore",
      env: date ? { ...process.env, GIT_COMMITTER_DATE: date } : process.env,
    },
  );
}

/** A commit from long before the run. */
function commitBase(): void {
  git(["add", "-A"]);
  git(["commit", "--quiet", "-m", "base"], "@1000000000 +0000");
}

/** Written a minute ago, so that what a test does next comes after it. */
function plan(tasks: object[]): void {
  write(".agents/results/plan-s1.json", JSON.stringify({ tasks }));
  const before = new Date(Date.now() - 60_000);
  utimesSync(join(root, ".agents/results/plan-s1.json"), before, before);
}

async function check(
  role: AgentType,
  name: string,
): Promise<VerifyCheck | undefined> {
  const report = await collectVerifyReport(role, root, { sessionId: "s1" });
  return report.checks.find((entry) => entry.name === name);
}

beforeEach(() => {
  root = mkdtempSync(join(tmpdir(), "oma-verify-role-"));
  git(["init", "--quiet"]);
  write("src/api/add.ts");
});

afterEach(() => {
  terraform.mockReset();
  rmSync(root, { recursive: true, force: true });
});

describe("refactor: tests that were there stay as they were", () => {
  beforeEach(() => {
    write("src/api/add.test.ts", "expect(add(1, 1)).toBe(2);\n");
    write("src/api/sub_test.go", "package api\n");
    write("src/api/move.test.ts", "expect(move()).toBe(true);\n");
    commitBase();
    plan([{ id: "T1", agent: "refactor", scope: ["src/"] }]);
  });

  it("names the changed and removed test files, committed ones too", async () => {
    write("src/api/add.test.ts", "expect(add(1, 1)).toBe(3);\n");
    git(["commit", "--quiet", "-am", "make the test fit"]);
    rmSync(join(root, "src/api/sub_test.go"));
    write("src/api/new.test.ts", "expect(1).toBe(1);\n");

    expect(await check("refactor", "Existing Tests")).toMatchObject({
      status: "warn",
      details: [
        "src/api/add.test.ts (changed)",
        "src/api/sub_test.go (removed)",
      ],
    });
  });

  it("passes when a test only moved", async () => {
    git(["mv", "src/api/move.test.ts", "src/moved.test.ts"]);
    write("src/api/add.ts", "changed\n");

    expect(await check("refactor", "Existing Tests")).toMatchObject({
      status: "pass",
    });
  });
});

describe("docs: broken references in the changed documents", () => {
  beforeEach(() => {
    write("docs/old.md", "[gone](never-there.md)\n");
    write("docs/setup.md", "# Setup\n");
    commitBase();
  });

  it("fails on the documents of this task and leaves the others", async () => {
    write("docs/setup.md", "# Setup\n\n[guide](old-guide.md)\n");

    expect(await check("docs", "Doc References")).toMatchObject({
      status: "fail",
      message: "1 broken in the changed files",
      details: ["docs/setup.md:3   old-guide.md"],
    });
  });

  it("passes when the changed documents resolve", async () => {
    write("docs/new.md", "[setup](setup.md)\n");

    expect(await check("docs", "Doc References")).toMatchObject({
      status: "pass",
    });
  });
});

describe("tf-infra: terraform fmt and validate", () => {
  const answer = (exitCode: number, stdout = "") => ({
    exitCode,
    stdout,
    stderr: "",
    signal: null,
  });
  const invalid = (summary: string, detail: string) =>
    answer(
      1,
      JSON.stringify({
        valid: false,
        diagnostics: [
          {
            severity: "error",
            summary,
            detail,
            range: { filename: "vpc.tf", start: { line: 4 } },
          },
        ],
      }),
    );

  beforeEach(() => {
    commitBase();
    write("infra/vpc.tf", 'resource "aws_vpc" "main" {}\n');
  });

  it("reports the file to format and the error validate finds", async () => {
    terraform.mockImplementation((_bin: string, args: string[]) => {
      if (args[0] === "version") return answer(0);
      if (args[0] === "fmt") return answer(3, "infra/vpc.tf\n");
      return invalid("Reference to undeclared resource", "not declared");
    });

    expect(await check("tf-infra", "Terraform Format")).toMatchObject({
      status: "fail",
      message: "infra/vpc.tf",
    });
    expect(await check("tf-infra", "Terraform Validate")).toMatchObject({
      status: "fail",
      message: "Reference to undeclared resource (infra/vpc.tf:4)",
    });
  });

  it("skips a folder that was not initialized and says so", async () => {
    terraform.mockImplementation((_bin: string, args: string[]) =>
      args[0] === "validate"
        ? invalid("Missing required provider", "run terraform init")
        : answer(0),
    );

    expect(await check("tf-infra", "Terraform Validate")).toMatchObject({
      status: "skip",
      message: "Not validated: infra (run `terraform init`)",
    });
  });

  it("skips both when terraform is not installed", async () => {
    terraform.mockReturnValue(answer(1));

    expect(await check("tf-infra", "Terraform Format")).toMatchObject({
      status: "skip",
      message: "terraform is not available",
    });
    expect(await check("tf-infra", "Terraform Validate")).toMatchObject({
      status: "skip",
    });
  });

  it("does not validate a module that its caller configures", async () => {
    write("infra/vpc.tf", "# configuration_aliases = [aws.replica]\n");
    terraform.mockReturnValue(answer(0));

    expect(await check("tf-infra", "Terraform Validate")).toMatchObject({
      status: "skip",
      message: "Not validated: infra (validate the module that calls it)",
    });
  });
});

describe("db: a new migration says how to undo it", () => {
  const alembic = (downgrade: string) =>
    `down_revision = None\n\ndef upgrade() -> None:\n    op.drop_column("users", "nickname")\n\ndef downgrade() -> None:\n    ${downgrade}\n`;
  const advanced = (down: string) =>
    `down_revision = None\n\ndef upgrade() -> None:\n    schema_upgrades()\n\ndef downgrade() -> None:\n    schema_downgrades()\n\ndef schema_upgrades() -> None:\n    """up"""\n    op.drop_column("users", "nickname")\n\ndef schema_downgrades() -> None:\n    """down"""\n    ${down}\n`;
  const seaOrm = (down: string) =>
    `impl MigrationTrait for Migration {\n    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {\n        m.drop_table(Table::drop()).await\n    }\n    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {\n        ${down}\n    }\n}\n`;
  const drop = "ALTER TABLE users DROP COLUMN nickname;\n";

  beforeEach(commitBase);

  it.each([
    ["Alembic", "migrations/versions/a1.py", alembic("pass")],
    ["Advanced Alchemy", "migrations/versions/a2.py", advanced("pass")],
    ["SQLx", "migrations/0042_drop.up.sql", drop],
    ["sea-orm", "migration/src/m1.rs", seaOrm("todo!()")],
  ])("fails a %s migration without a way back", async (_tool, path, source) => {
    write(path, source);

    expect(await check("db", "Migrations")).toMatchObject({
      status: "fail",
      message: "1 new migration has no way back",
      details: [path, expect.stringContaining("irreversible")],
    });
  });

  it("fails a Prisma migration without down.sql, and a plain SQLx one", async () => {
    write("prisma/migrations/migration_lock.toml");
    write("prisma/migrations/1_drop/migration.sql", drop);
    write("Cargo.toml", '[dependencies]\nsqlx = "0.8"\n');
    write("migrations/0042_drop.sql", drop);

    expect(await check("db", "Migrations")).toMatchObject({
      status: "fail",
      message: "2 new migrations have no way back",
    });
  });

  it("passes with a way back or a written reason", async () => {
    write("migrations/versions/a1.py", alembic('op.add_column("users", c)'));
    write(
      "migrations/versions/a2.py",
      alembic("# irreversible: the data is gone\n    pass"),
    );
    write("migrations/versions/a3.py", advanced('op.add_column("users", c)'));
    write("migration/src/m1.rs", seaOrm("m.create_table(table()).await"));
    write("migrations/1_add.up.sql", drop);
    write(
      "migrations/1_add.down.sql",
      "ALTER TABLE users ADD nickname text;\n",
    );
    write("prisma/migrations/migration_lock.toml");
    write("prisma/migrations/1_drop/migration.sql", drop);
    write(
      "prisma/migrations/1_drop/down.sql",
      "ALTER TABLE users ADD a int;\n",
    );

    expect(await check("db", "Migrations")).toMatchObject({
      status: "pass",
      message: "6 new, each can be undone or says why not",
    });
  });

  it("leaves the SQL files of tools it does not know", async () => {
    write("supabase/migrations/1_drop.sql", drop);

    expect(await check("db", "Migrations")).toMatchObject({ status: "skip" });
  });
});

describe("architecture: decisions, not code", () => {
  beforeEach(() => {
    write("src/web/page.ts");
    commitBase();
    plan([
      { id: "T1", agent: "architecture", scope: ["docs/"] },
      { id: "T2", agent: "frontend", scope: ["src/web/"] },
    ]);
    write("docs/decisions/001-auth.md", "# Auth\n");
    write("src/web/page.ts", "changed by the frontend task\n");
  });

  it("passes when only its own records changed", async () => {
    expect(await check("architecture", "Changed Files")).toMatchObject({
      status: "pass",
    });
  });

  it("warns about code outside the decision records", async () => {
    write("src/api/add.ts", "changed\n");

    expect(await check("architecture", "Changed Files")).toMatchObject({
      status: "warn",
      details: ["src/api/add.ts"],
    });
  });
});
