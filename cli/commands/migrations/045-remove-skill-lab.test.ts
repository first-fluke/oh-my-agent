import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  readlinkSync,
  realpathSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { toPosixPath } from "../../utils/fs-utils.js";
import {
  migrateRemoveSkillLab,
  removeEvolutionJobs,
} from "./045-remove-skill-lab.js";

const OVERLAY = ".agents/evolution/skills/oma-docs/versions/0123456789abcdef";

let root: string;
beforeEach(() => {
  root = realpathSync(mkdtempSync(join(tmpdir(), "oma-migrate-045-")));
  vi.stubEnv("OMA_HOME", join(root, "home"));
});
afterEach(() => {
  vi.unstubAllEnvs();
  rmSync(root, { recursive: true, force: true });
});

function write(path: string, text: string): void {
  mkdirSync(join(root, path, ".."), { recursive: true });
  writeFileSync(join(root, path), text);
}

function overlaidLink(): string {
  write(".agents/skills/oma-docs/SKILL.md", "shipped");
  write(`${OVERLAY}/SKILL.md`, "overlay");
  mkdirSync(join(root, ".cursor/skills"), { recursive: true });
  const link = join(root, ".cursor/skills/oma-docs");
  symlinkSync(join(root, OVERLAY), link, "junction");
  return link;
}

describe("045 remove skill lab", () => {
  it("deletes only the nightly evolution jobs", () => {
    const job = {
      cron: "0 3 * * *",
      agentId: "__builtin__",
      workspace: "/a",
      osBackend: "launchd",
      osJobLabel: "dev.oma.job",
    };
    write(
      "home/schedule/schedules.json",
      JSON.stringify({
        version: 1,
        jobs: [
          { ...job, id: "sch_agent" },
          { ...job, id: "sch_nightly", builtin: "harness-evolution" },
        ],
      }),
    );
    const deleteJob = vi.fn((_id: string) => true);

    expect(removeEvolutionJobs(deleteJob)).toEqual([
      expect.stringContaining("schedule sch_nightly"),
    ]);
    expect(deleteJob.mock.calls).toEqual([["sch_nightly"]]);
    expect(removeEvolutionJobs(() => false)).toEqual([]);
  });

  it("does not create a schedule manifest", () => {
    expect(migrateRemoveSkillLab.up(root)).toEqual([]);
    expect(existsSync(join(root, "home"))).toBe(false);
  });

  it("moves an overlaid link back to the installed skill and keeps the overlay", () => {
    const link = overlaidLink();

    expect(
      migrateRemoveSkillLab.up(root, { vendors: ["cursor"] }).map(toPosixPath),
    ).toEqual([expect.stringContaining(".cursor/skills/oma-docs")]);
    expect(resolve(link, "..", readlinkSync(link))).toBe(
      join(root, ".agents/skills/oma-docs"),
    );
    expect(readFileSync(join(root, OVERLAY, "SKILL.md"), "utf8")).toBe(
      "overlay",
    );
    expect(migrateRemoveSkillLab.up(root, { vendors: ["cursor"] })).toEqual([]);
  });

  it("leaves the links of a vendor outside the selection alone", () => {
    const link = overlaidLink();
    expect(migrateRemoveSkillLab.up(root, { vendors: ["claude"] })).toEqual([]);
    expect(readFileSync(join(link, "SKILL.md"), "utf8")).toBe("overlay");
  });

  it("removes the shipped notice hook once nothing imports it", () => {
    const notice = ".agents/hooks/core/evolution-notice.ts";
    const boundary = ".agents/hooks/core/state-boundary.ts";
    write(
      notice,
      "/**\n * Session-start notice for the self-improvement loop.\n */\n",
    );
    write(boundary, 'import "./evolution-notice.ts";\n');
    expect(migrateRemoveSkillLab.up(root)).toEqual([]);

    write(boundary, "export {};\n");
    expect(migrateRemoveSkillLab.up(root)).toHaveLength(1);
    expect(existsSync(join(root, notice))).toBe(false);

    write(notice, "// my own file\n");
    expect(migrateRemoveSkillLab.up(root)).toEqual([]);
  });
});
