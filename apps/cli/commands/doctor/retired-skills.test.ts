import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { recordManagedSkills } from "../../platform/managed-skill-ownership.js";
import { collectRetiredSkills } from "./retired-skills.js";

const roots: string[] = [];
const CLI_VERSION = "99.0.0";

afterEach(() => {
  for (const root of roots.splice(0))
    rmSync(root, { recursive: true, force: true });
});

function skill(root: string, name: string): void {
  const dir = join(root, ".agents", "skills", name);
  mkdirSync(dir, { recursive: true });
  writeFileSync(join(dir, "SKILL.md"), `---\nname: ${name}\n---\n`);
}

/** An install at `version` holding the given skills; `managed` are oma's. */
function setup(
  skills: string[],
  managed: string[],
  version: string = CLI_VERSION,
): string {
  const root = mkdtempSync(join(tmpdir(), "oma-retired-skills-"));
  roots.push(root);
  for (const name of skills) skill(root, name);
  writeFileSync(
    join(root, ".agents", "skills", "_version.json"),
    `${JSON.stringify({ version })}\n`,
  );
  recordManagedSkills(root, managed);
  return root;
}

const collect = (root: string) =>
  collectRetiredSkills(root, { cliVersion: CLI_VERSION });

describe("collectRetiredSkills", () => {
  it("names a skill oma installed that this release no longer ships, with how to remove it", () => {
    const root = setup(
      ["oma-backend", "oma-deepsec", "_shared"],
      ["oma-backend", "oma-deepsec", "_shared"],
    );

    const notices = collect(root);

    expect(notices.map((notice) => notice.name)).toEqual(["oma-deepsec"]);
    expect(notices[0]?.path).toBe(".agents/skills/oma-deepsec");
    expect(notices[0]?.message).toContain(
      "rm -r .agents/skills/oma-deepsec && oma link",
    );
  });

  it("never names a skill oma has no ownership record for", () => {
    // The user's own skill, even under an oma-looking name.
    const root = setup(["oma-deepsec", "my-skill"], []);

    expect(collect(root)).toEqual([]);
  });

  it("does not name a recorded skill that is already gone", () => {
    const root = setup(["oma-backend"], ["oma-backend", "oma-deepsec"]);

    expect(collect(root)).toEqual([]);
  });

  it("stays silent when the installed assets are not this CLI's release", () => {
    // A newer payload may ship skills this CLI has never heard of.
    const root = setup(["oma-newer"], ["oma-newer"], "100.0.0");

    expect(collect(root)).toEqual([]);
  });
});
