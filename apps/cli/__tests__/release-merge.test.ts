import { spawnSync } from "node:child_process";
import {
  chmodSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { delimiter, join } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, beforeEach, describe, expect, it } from "vitest";

const SCRIPT = fileURLToPath(
  new URL("../../../.github/scripts/merge-release-prs.py", import.meta.url),
);
const RUN_SHA = "a".repeat(40);
const MOVED_SHA = "b".repeat(40);

/** A `gh` that answers from a JSON file and records every call. */
const STAND_IN = `#!/usr/bin/env python3
import json, os, sys
args = sys.argv[1:]
with open(os.environ["GH_STAND_IN_CALLS"], "a") as log:
    log.write(json.dumps(args) + "\\n")
path = os.environ["GH_STAND_IN_STATE"]
prs = json.load(open(path))
if args[0] == "api":
    print(prs[args[1].split("/")[-2]]["parent"])
elif args[:2] == ["pr", "list"]:
    print("\\n".join(n for n, pr in prs.items() if pr["state"] == "OPEN"))
else:
    command, pr = args[1], prs[args[2]]
    if command == "view":
        print(json.dumps({"state": pr["state"], "mergeable": pr["mergeable"], "headRefOid": "head" + args[2]}))
    elif command == "diff":
        sys.stdout.write(pr["diff"])
    elif command == "close":
        pr["state"] = "CLOSED"
    elif command == "merge":
        if pr.get("conflictsAtMerge"):
            pr["mergeable"] = "CONFLICTING"
            json.dump(prs, open(path, "w"))
            sys.exit("not mergeable")
        pr["state"] = "MERGED"
    json.dump(prs, open(path, "w"))
`;

const file = (path: string, lines: string[]) =>
  [
    `diff --git a/${path} b/${path}`,
    `--- a/${path}`,
    `+++ b/${path}`,
    "@@ -1,3 +1,3 @@",
    ...lines,
    "",
  ].join("\n");

const GOOD = [
  file("plugin.json", [
    '-  "version": "1.2.3",',
    '+  "version": "1.3.0-beta.1",',
  ]),
  // Two versions on one line, of which the release changes one.
  file("marketplace.json", [
    '-  "version": "1.2.3", "engine": "20.0.0",',
    '+  "version": "1.3.0-beta.1", "engine": "20.0.0",',
  ]),
  file("CITATION.cff", [
    '-date-released: "2026-01-31"',
    '+date-released: "2026-02-01"',
  ]),
  file("apps/cli/CHANGELOG.md", [
    "+## 1.3.0",
    "+* anything may be written here",
  ]),
].join("");

const DAMAGED = file("plugin.json", [
  '-  "version": "1.2.3",',
  '+  "version": "1.3.0",',
  '-  "commands": ["./commands/plan.md"],',
]);

/** Every line reads as a release line, but a dependency is taken back. */
const TAKEN_BACK = file("apps/cli/package.json", [
  '-  "version": "1.2.3",',
  '+  "version": "1.3.0",',
  '-    "typescript": "5.9.4",',
  '+    "typescript": "5.9.3",',
]);

interface PullRequest {
  diff: string;
  parent?: string;
  mergeable?: string;
  state?: string;
  conflictsAtMerge?: boolean;
}

describe.skipIf(process.platform === "win32")("merge-release-prs.py", () => {
  let dir = "";

  beforeEach(() => {
    dir = mkdtempSync(join(tmpdir(), "oma-release-merge-"));
    writeFileSync(join(dir, "gh"), STAND_IN);
    chmodSync(join(dir, "gh"), 0o755);
  });

  afterEach(() => rmSync(dir, { recursive: true, force: true }));

  function run(prs: Record<string, PullRequest>, ...args: string[]) {
    const state = join(dir, "state.json");
    const calls = join(dir, "calls");
    const output = join(dir, "output");
    writeFileSync(calls, "");
    writeFileSync(output, "");
    writeFileSync(
      state,
      JSON.stringify(
        Object.fromEntries(
          Object.entries(prs).map(([number, pr]) => [
            number,
            { parent: RUN_SHA, mergeable: "MERGEABLE", state: "OPEN", ...pr },
          ]),
        ),
      ),
    );
    const result = spawnSync("python3", [SCRIPT, ...args], {
      encoding: "utf8",
      env: {
        ...process.env,
        PATH: `${dir}${delimiter}${process.env.PATH}`,
        GH_REPO: "owner/repo",
        GITHUB_SHA: RUN_SHA,
        GITHUB_OUTPUT: output,
        GH_STAND_IN_STATE: state,
        GH_STAND_IN_CALLS: calls,
        MERGEABLE_WAIT_SECONDS: "0",
      },
    });
    const log = readFileSync(calls, "utf8")
      .trim()
      .split("\n")
      .filter(Boolean)
      .map((line) => JSON.parse(line) as string[]);
    return {
      status: result.status,
      stdout: result.stdout,
      output: readFileSync(output, "utf8"),
      log,
      did: (command: string) =>
        log
          .filter((call) => call[0] === "pr" && call[1] === command)
          .map((call) => call[2]),
    };
  }

  it("merges a release of its version, date and changelog only", () => {
    const result = run({ 1: { diff: GOOD } });

    expect(result.status).toBe(0);
    expect(result.did("merge")).toEqual(["1"]);
    expect(result.did("close")).toEqual([]);
    expect(result.output).toBe("dispatch=true\n");
    for (const call of result.log.filter((call) => call[0] === "pr")) {
      expect(call).toContain("--repo");
    }
  });

  it("makes a damaged release again when main moved", () => {
    const result = run({ 1: { diff: DAMAGED, parent: MOVED_SHA } });

    expect(result.status).toBe(0);
    expect(result.did("merge")).toEqual([]);
    const close = result.log.find((call) => call[1] === "close");
    expect(close).toContain("--delete-branch");
    expect(close).toContain("--comment");
    expect(result.output).toBe("dispatch=true\n");
  });

  it("makes a release again that takes a dependency version back", () => {
    const result = run({ 1: { diff: TAKEN_BACK, parent: MOVED_SHA } });

    expect(result.status).toBe(0);
    expect(result.did("merge")).toEqual([]);
    expect(result.did("close")).toEqual(["1"]);
    expect(result.output).toBe("dispatch=true\n");
  });

  it("catches the other version of a line when both change", () => {
    const both = file("marketplace.json", [
      '-  "version": "1.2.3", "engine": "20.0.0",',
      '+  "version": "1.3.0", "engine": "19.0.0",',
    ]);
    const result = run({ 1: { diff: GOOD + both } }, "--check", "1");

    expect(result.status).toBe(1);
    expect(result.stdout).toContain('"engine": "19.0.0"');
  });

  it("fails on a damaged release when main did not move", () => {
    const result = run({ 1: { diff: DAMAGED } });

    expect(result.status).toBe(1);
    expect(result.did("merge")).toEqual([]);
    expect(result.did("close")).toEqual([]);
    expect(result.stdout).toContain('"commands": ["./commands/plan.md"],');
    expect(result.output).toBe("dispatch=false\n");
  });

  it.each([
    ["before the merge", { mergeable: "CONFLICTING" }],
    ["only at the merge", { conflictsAtMerge: true }],
  ])("makes a release again that conflicts %s", (_, conflict) => {
    const result = run({ 1: { diff: GOOD, ...conflict } });

    expect(result.status).toBe(0);
    expect(result.did("close")).toEqual(["1"]);
    expect(result.output).toBe("dispatch=true\n");
  });

  it("merges the other release when one is made again", () => {
    const result = run({
      1: { diff: DAMAGED, parent: MOVED_SHA },
      2: { diff: GOOD, parent: MOVED_SHA },
    });

    expect(result.status).toBe(0);
    expect(result.did("close")).toEqual(["1"]);
    expect(result.did("merge")).toEqual(["2"]);
    expect(result.output).toBe("dispatch=true\n");
  });

  it("merges and dispatches the other release when one needs a person", () => {
    const result = run({ 1: { diff: DAMAGED }, 2: { diff: GOOD } });

    expect(result.status).toBe(1);
    expect(result.did("merge")).toEqual(["2"]);
    expect(result.output).toBe("dispatch=true\n");
  });

  it("only reports with --check", () => {
    const result = run(
      { 1: { diff: DAMAGED }, 2: { diff: GOOD } },
      "--check",
      "1",
      "2",
    );

    expect(result.status).toBe(1);
    expect(result.stdout).toContain("PR #1: changes more than");
    expect(result.stdout).toContain("PR #2: changes only");
    expect(new Set(result.log.map((call) => call[1]))).toEqual(
      new Set(["diff"]),
    );
  });
});
