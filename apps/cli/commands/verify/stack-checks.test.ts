import {
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, describe, expect, it } from "vitest";
import { parse as parseYaml } from "yaml";
import {
  lintBackendRawSql,
  type StackManifest,
  searchBackendRawSql,
} from "./stack-checks.js";

const repoRoot = fileURLToPath(new URL("../../../..", import.meta.url));
const tempRoots: string[] = [];

afterEach(() => {
  for (const root of tempRoots) rmSync(root, { recursive: true, force: true });
  tempRoots.length = 0;
});

function workspaceWith(files: Record<string, string>): string {
  const workspace = mkdtempSync(join(tmpdir(), "oma-stack-checks-"));
  tempRoots.push(workspace);
  for (const [path, content] of Object.entries(files)) {
    mkdirSync(dirname(join(workspace, path)), { recursive: true });
    writeFileSync(join(workspace, path), content);
  }
  return workspace;
}

/** The linter's verdict, or else the text search, as `verify` joins them. */
function rawSqlCheck(manifest: StackManifest, workspace: string) {
  return (
    lintBackendRawSql(manifest, workspace) ??
    searchBackendRawSql(manifest, workspace)
  );
}

type RawSql = NonNullable<NonNullable<StackManifest["verify"]>["raw_sql"]>;

function search(raw_sql: RawSql, files: Record<string, string>) {
  return rawSqlCheck(
    { language: "python", verify: { raw_sql } },
    workspaceWith(files),
  );
}

function shippedManifest(language: string): StackManifest {
  return parseYaml(
    readFileSync(
      join(
        repoRoot,
        ".agents/skills/oma-backend/variants",
        language,
        "stack.yaml",
      ),
      "utf-8",
    ),
  );
}

const BAD = 'q = f"SELECT * FROM users WHERE id = {uid}"\n';

describe("raw SQL check — pattern search", () => {
  const patterns = ['f"SELECT\\b[^"]*\\{'];

  it("finds a statement that spans lines", () => {
    const check = search(
      { patterns: ['run\\(\\s*f"SELECT\\b[^"]*\\{'], include_glob: "*.py" },
      {
        "app.py": 'run(\n    f"SELECT *\n    FROM users WHERE id = {uid}"\n)\n',
      },
    );
    expect(check).toMatchObject({
      status: "fail",
      message: "Raw SQL pattern in ./app.py",
    });
  });

  it.each([
    ["the file name", "src/latest_orders.py", BAD],
    ["a folder name", "src/contest/orders.py", BAD],
    ["the code", "src/orders.py", BAD.replace("users", "test_users")],
  ])("finds a hit when a term is only part of %s", (_part, path, code) => {
    expect(
      search({ patterns, exclude_dirs: ["test", "tests"] }, { [path]: code }),
    ).toMatchObject({
      status: "fail",
      message: `Raw SQL pattern in ./${path}`,
    });
  });

  it("does not enter excluded folders", () => {
    expect(
      search(
        { patterns, exclude_dirs: ["tests", "src/generated", "./out/"] },
        {
          "app/tests/test_orders.py": BAD,
          "src/generated/client.py": BAD,
          "out/bundle.py": BAD,
          "node_modules/pkg/build.py": BAD,
        },
      ).status,
    ).toBe("pass");
  });

  it("says that a pass is only the result of a text search", () => {
    expect(search({ patterns }, { "app.py": "x = 1\n" })).toMatchObject({
      status: "pass",
      message: expect.stringContaining("not a proof"),
    });
  });
});

describe("raw SQL check — linter", () => {
  /** A linter that prints `output` and ends with `code`. */
  function lintWith(output: string, code: number, app: string) {
    return search(
      {
        linter: {
          cmd: "node linter.mjs",
          finding: "S608",
          skip_if_missing: "node",
        },
        patterns: ['f"SELECT\\b[^"]*\\{'],
        include_glob: "*.py",
      },
      {
        "linter.mjs": `console.log(${JSON.stringify(output)});\nprocess.exitCode = ${code};\n`,
        "app.py": app,
      },
    );
  }

  it("fails with the line of the linter", () => {
    expect(
      lintWith(
        "app.py:3:5: S608 Possible SQL injection\nFound 1 error.",
        1,
        "x = 1\n",
      ),
    ).toMatchObject({
      status: "fail",
      message: "app.py:3:5: S608 Possible SQL injection",
    });
  });

  it("takes a clean run of the linter over the patterns", () => {
    expect(lintWith("All checks passed!", 0, BAD)).toMatchObject({
      status: "pass",
      message: expect.stringContaining("S608"),
    });
  });

  it("falls back to the patterns when the linter stops without a finding", () => {
    const output = "error: Failed to fetch the linter";
    expect(lintWith(output, 2, BAD).status).toBe("fail");
    expect(lintWith(output, 2, "x = 1\n")).toMatchObject({
      status: "pass",
      message: expect.stringContaining("text search"),
    });
  });

  it("falls back to the patterns when the linter is not installed", () => {
    expect(
      search(
        {
          linter: {
            cmd: "oma-bin-that-does-not-exist-xyz check .",
            finding: "S608",
            skip_if_missing: "oma-bin-that-does-not-exist-xyz",
          },
          patterns: ['f"SELECT\\b[^"]*\\{'],
        },
        { "app.py": BAD },
      ).message,
    ).toBe("Raw SQL pattern in ./app.py");
  });
});

// The linter is left out: it would need the network, and the patterns have to
// hold without it.
describe("shipped raw_sql patterns", () => {
  function searchShipped(language: string, file: string, code: string) {
    const manifest = shippedManifest(language);
    delete manifest.verify?.raw_sql?.linter;
    return rawSqlCheck(manifest, workspaceWith({ [file]: code })).status;
  }

  it.each([
    'q = f"SELECT * FROM users WHERE id = {uid}"',
    'q = f"select * from users where id = {uid}"',
    'q = f"""\n    SELECT *\n    FROM users\n    WHERE id = {uid}\n"""',
    "q = f'UPDATE users SET name = {name}'",
    'q = f"{base} UNION SELECT * FROM {table}"',
    'cur.execute("SELECT * FROM users WHERE id = %s" % uid)',
    'cur.execute("select * from users where id = {}".format(uid))',
    'cur.execute(\n    "DELETE FROM users WHERE id = "\n    + uid\n)',
  ])("python: finds %j", (code) => {
    expect(searchShipped("python", "app.py", code)).toBe("fail");
  });

  it.each([
    'print(f"Do not DELETE {name}")',
    'print(f"Select a file from {folder}")',
    'cur.execute("SELECT * FROM users WHERE id = %s", (uid,))',
    'log.info("Deleted %s from the cache" % name)',
    'q = "SELECT * FROM users " + "WHERE id = :id"',
  ])("python: accepts %j", (code) => {
    expect(searchShipped("python", "app.py", code)).toBe("pass");
  });

  it.each([
    'sqlx::query(&format!("SELECT * FROM users WHERE id = {}", id))',
    'sqlx::query(&format!(\n    "SELECT * FROM users WHERE id = {}",\n    id\n))',
    'sqlx::query(&format!(r#"\n    select * from users\n    where id = {id}\n"#))',
    'let sql = format!("{base} UNION SELECT * FROM {table}");',
  ])("rust: finds %j", (code) => {
    expect(searchShipped("rust", "main.rs", code)).toBe("fail");
  });

  it.each([
    'println!("{}", format!("Do not DELETE {}", name))',
    'Err(format!("failed to insert into the cache: {e}"))',
    'sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = $1").bind(id)',
  ])("rust: accepts %j", (code) => {
    expect(searchShipped("rust", "main.rs", code)).toBe("pass");
  });

  it.each([
    "await prisma.$queryRawUnsafe(sql);",
    "await prisma.$queryRawUnsafe<User[]>(sql);",
    "await prisma.$executeRawUnsafe(sql);",
    "await db.execute(sql.raw(input));",
  ])("node: finds %j", (code) => {
    expect(searchShipped("node", "src/query-builder.ts", code)).toBe("fail");
  });

  it("node: accepts a tagged template", () => {
    expect(
      searchShipped(
        "node",
        "src/repo.ts",
        "await prisma.$queryRaw<User[]>`SELECT * FROM users`;",
      ),
    ).toBe("pass");
  });
});

describe("shipped python syntax check", () => {
  const syntax = shippedManifest("python").verify?.syntax;

  it("is skipped where uv is missing, like the tests", () => {
    expect(syntax?.skip_if_missing).toBe("uv");
  });

  it("leaves installed packages out", () => {
    const skipped = new RegExp(
      / -x '([^']+)'/.exec(syntax?.cmd ?? "")?.[1] ?? "$^",
    );
    for (const path of [
      "./.venv/lib/python3.13/site-packages/a.py",
      ".\\venv\\Lib\\site-packages\\a.py",
      "./web/node_modules/node-gyp/gyp/gyp_main.py",
    ]) {
      expect(path).toMatch(skipped);
    }
    for (const path of ["./app/main.py", "./src/inventory/a.py", "./venv.py"]) {
      expect(path).not.toMatch(skipped);
    }
  });
});
