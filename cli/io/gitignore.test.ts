import { execFileSync } from "node:child_process";
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
  AGENTS_BACKUP_GITIGNORE,
  AGENTS_RESULTS_GITIGNORE,
  AGENTS_STATE_GITIGNORE,
  ANTIGRAVITYCLI_GITIGNORE,
  COMMANDCODE_LOCAL_SETTINGS,
  DOCS_PLANS_GITIGNORE,
  MIGRATION_BACKUP_GITIGNORE,
  QWEN_TMP_GITIGNORE,
} from "../constants/paths.js";
import {
  ensureGitignored,
  ensureOmaProjectGitignore,
  isGitRepo,
  isInIgnoredSet,
  isPathGitIgnored,
  listGitIgnoredPaths,
} from "./gitignore.js";

function makeRepo(prefix: string): string {
  const dir = mkdtempSync(join(tmpdir(), prefix));
  execFileSync("git", ["init", "--quiet", "-b", "main"], {
    cwd: dir,
    stdio: ["ignore", "ignore", "ignore"],
  });
  return dir;
}

describe("isGitRepo", () => {
  let repo: string;
  let plain: string;

  beforeEach(() => {
    repo = makeRepo("oma-gitignore-isrepo-");
    plain = mkdtempSync(join(tmpdir(), "oma-gitignore-plain-"));
  });

  afterEach(() => {
    rmSync(repo, { recursive: true, force: true });
    rmSync(plain, { recursive: true, force: true });
  });

  it("returns true inside a git work tree", () => {
    expect(isGitRepo(repo)).toBe(true);
  });

  it("returns false in a plain directory", () => {
    expect(isGitRepo(plain)).toBe(false);
  });
});

describe("ensureGitignored", () => {
  let repo: string;
  const read = () => readFileSync(join(repo, ".gitignore"), "utf-8");

  beforeEach(() => {
    repo = makeRepo("oma-gitignore-ensure-");
  });

  afterEach(() => {
    rmSync(repo, { recursive: true, force: true });
  });

  it("creates .gitignore when missing and writes the patterns", () => {
    ensureGitignored(repo, ["docs/generated/"]);
    expect(read()).toBe("docs/generated/\n");
  });

  it("appends after existing lines, with or without a trailing newline", () => {
    for (const existing of ["node_modules\n", "node_modules"]) {
      writeFileSync(join(repo, ".gitignore"), existing);
      ensureGitignored(repo, ["docs/generated/"]);
      expect(read()).toBe("node_modules\n\ndocs/generated/\n");
    }
  });

  it("leaves the file alone when every pattern is listed", () => {
    const existing = "# generated artifacts\n\ndocs/generated/\n";
    writeFileSync(join(repo, ".gitignore"), existing);
    ensureGitignored(repo, ["docs/generated/", "  docs/generated/  "]);
    expect(read()).toBe(existing);
  });

  it("writes header once and skips it on the second run", () => {
    const opts = { header: "# oma docs generated" };
    ensureGitignored(repo, ["docs/generated/"], opts);
    ensureGitignored(repo, ["other/path/"], opts);
    expect(read()).toBe(
      "# oma docs generated\ndocs/generated/\n\nother/path/\n",
    );
  });

  it("writes nothing outside a git repo", () => {
    const plain = mkdtempSync(join(tmpdir(), "oma-gitignore-noop-"));
    try {
      ensureGitignored(plain, ["docs/generated/"]);
      expect(existsSync(join(plain, ".gitignore"))).toBe(false);
    } finally {
      rmSync(plain, { recursive: true, force: true });
    }
  });
});

describe("ensureOmaProjectGitignore", () => {
  const HEADER = "# oh-my-agent runtime (local artifacts — do not commit)";
  const MANAGED = [
    ".agents/oma-config.local.yaml",
    ANTIGRAVITYCLI_GITIGNORE,
    AGENTS_RESULTS_GITIGNORE,
    AGENTS_STATE_GITIGNORE,
    AGENTS_BACKUP_GITIGNORE,
    DOCS_PLANS_GITIGNORE,
    MIGRATION_BACKUP_GITIGNORE,
    QWEN_TMP_GITIGNORE,
    COMMANDCODE_LOCAL_SETTINGS,
  ];
  let repo: string;
  const read = () => readFileSync(join(repo, ".gitignore"), "utf-8");

  beforeEach(() => {
    repo = makeRepo("oma-gitignore-oma-project-");
  });

  afterEach(() => {
    rmSync(repo, { recursive: true, force: true });
  });

  it("adds managed patterns when missing", () => {
    ensureOmaProjectGitignore(repo);
    expect(read()).toBe(`${[HEADER, ...MANAGED].join("\n")}\n`);
  });

  it("adds only missing patterns when one entry already exists", () => {
    writeFileSync(join(repo, ".gitignore"), ".antigravitycli/\n");
    ensureOmaProjectGitignore(repo);
    const missing = MANAGED.filter((line) => line !== ANTIGRAVITYCLI_GITIGNORE);
    expect(read()).toBe(
      `.antigravitycli/\n\n${[HEADER, ...missing].join("\n")}\n`,
    );
  });

  it("does not duplicate existing entries", () => {
    const existing = `${MANAGED.join("\n")}\n`;
    writeFileSync(join(repo, ".gitignore"), existing);
    ensureOmaProjectGitignore(repo);
    expect(read()).toBe(existing);
  });

  it("appends slash patterns when only a different line shape exists", () => {
    writeFileSync(join(repo, ".gitignore"), ".agents/results\n");
    ensureOmaProjectGitignore(repo);
    expect(read().split("\n")).toContain(AGENTS_RESULTS_GITIGNORE);
  });
});

// A project install raises Command Code's turn cap in the personal
// settings.local.json; the managed patterns must keep it out of commits while
// the committed settings.json stays visible.
describe("Command Code local settings", () => {
  let repo: string;

  beforeEach(() => {
    repo = makeRepo("oma-gitignore-commandcode-");
  });

  afterEach(() => {
    rmSync(repo, { recursive: true, force: true });
  });

  it("ignores settings.local.json and not settings.json", () => {
    ensureOmaProjectGitignore(repo);
    mkdirSync(join(repo, ".commandcode"), { recursive: true });
    writeFileSync(join(repo, COMMANDCODE_LOCAL_SETTINGS), "{}\n");
    writeFileSync(join(repo, ".commandcode", "settings.json"), "{}\n");

    expect(isPathGitIgnored(join(repo, COMMANDCODE_LOCAL_SETTINGS), repo)).toBe(
      true,
    );
    expect(
      isPathGitIgnored(join(repo, ".commandcode", "settings.json"), repo),
    ).toBe(false);
  });
});

describe("isPathGitIgnored", () => {
  let repo: string;

  beforeEach(() => {
    repo = makeRepo("oma-gitignore-check-");
    writeFileSync(join(repo, ".gitignore"), "build/\n*.log\n");
    mkdirSync(join(repo, "build"), { recursive: true });
    writeFileSync(join(repo, "build", "out.txt"), "x");
    writeFileSync(join(repo, "app.log"), "y");
    writeFileSync(join(repo, "src.ts"), "z");
  });

  afterEach(() => {
    rmSync(repo, { recursive: true, force: true });
  });

  it("returns true for a path covered by .gitignore", () => {
    expect(isPathGitIgnored(join(repo, "build", "out.txt"), repo)).toBe(true);
    expect(isPathGitIgnored(join(repo, "app.log"), repo)).toBe(true);
  });

  it("returns false for a tracked-eligible path", () => {
    expect(isPathGitIgnored(join(repo, "src.ts"), repo)).toBe(false);
  });

  it("returns false outside a git repo", () => {
    const plain = mkdtempSync(join(tmpdir(), "oma-gitignore-plain-"));
    try {
      expect(isPathGitIgnored(join(plain, "anything.log"), plain)).toBe(false);
    } finally {
      rmSync(plain, { recursive: true, force: true });
    }
  });
});

describe("listGitIgnoredPaths + isInIgnoredSet", () => {
  let repo: string;

  beforeEach(() => {
    repo = makeRepo("oma-gitignore-list-");
    writeFileSync(join(repo, ".gitignore"), "build/\n*.log\n");
    mkdirSync(join(repo, "build"), { recursive: true });
    writeFileSync(join(repo, "build", "out.txt"), "x");
    writeFileSync(join(repo, "build", "nested.log"), "x");
    writeFileSync(join(repo, "root.log"), "y");
    writeFileSync(join(repo, "src.ts"), "z");
  });

  afterEach(() => {
    rmSync(repo, { recursive: true, force: true });
  });

  it("collects ignored entries with absolute paths", () => {
    const set = listGitIgnoredPaths(repo);

    expect(isInIgnoredSet(join(repo, "root.log"), set)).toBe(true);
    expect(isInIgnoredSet(join(repo, "build", "out.txt"), set)).toBe(true);
    expect(isInIgnoredSet(join(repo, "src.ts"), set)).toBe(false);
  });

  it("returns an empty Set outside a git repo", () => {
    const plain = mkdtempSync(join(tmpdir(), "oma-gitignore-list-noop-"));
    try {
      expect(listGitIgnoredPaths(plain).size).toBe(0);
    } finally {
      rmSync(plain, { recursive: true, force: true });
    }
  });
});
