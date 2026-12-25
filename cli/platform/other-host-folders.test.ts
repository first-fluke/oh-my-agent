import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  realpathSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { generateOmaHookWrapper } from "./hooks-composer.js";
import { _resetInstallContext, setInstallContext } from "./install-context.js";
import {
  HOST_FOLDERS_PATH,
  otherHostFolders,
  otherInstallations,
  recordHostFolders,
} from "./other-host-folders.js";

const fixture = vi.hoisted(() => ({ home: "/nonexistent-oma-folders-home" }));
vi.mock("node:os", async (original) => ({
  ...(await original<typeof import("node:os")>()),
  homedir: () => fixture.home,
}));

let root: string;
let oma: string;
let standard: string;
let work: string;

beforeEach(() => {
  root = realpathSync(mkdtempSync(join(tmpdir(), "oma-other-folders-")));
  fixture.home = join(root, "home");
  oma = join(fixture.home, ".oma");
  standard = join(fixture.home, ".claude");
  work = join(root, "work claude");
  for (const dir of [join(oma, ".agents"), standard, work])
    mkdirSync(dir, { recursive: true });
  setInstallContext({ mode: "global", installRoot: oma });
});

afterEach(() => {
  _resetInstallContext();
  vi.unstubAllEnvs();
  rmSync(root, { recursive: true, force: true });
});

function write(path: string, content = "mine"): void {
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, content);
}
const record = join(".agents", "state", "host-folders.json");
/** Remember `folder` as one that Claude Code had, and set no variable. */
function remember(folder: string): void {
  vi.stubEnv("CLAUDE_CONFIG_DIR", folder);
  recordHostFolders(oma);
  vi.unstubAllEnvs();
}
const others = () =>
  otherHostFolders(oma).map(({ host, folder }) => [host, folder]);

describe("the record of folders that a variable named", () => {
  it("holds each of them once, and nothing about standard folders", () => {
    recordHostFolders(oma);
    vi.stubEnv("CODEX_HOME", " ");
    vi.stubEnv("CLAUDE_CONFIG_DIR", standard);
    recordHostFolders(oma);
    expect(existsSync(join(oma, HOST_FOLDERS_PATH))).toBe(false);

    const codex = join(root, "codex");
    const priv = join(root, "private");
    remember(work);
    remember(work);
    vi.stubEnv("CODEX_HOME", codex);
    remember(priv);
    recordHostFolders(oma);
    expect(JSON.parse(readFileSync(join(oma, record), "utf8"))).toEqual({
      schemaVersion: 1,
      folders: { claude: [work, priv], codex: [codex] },
    });
  });

  it("has no mirror in it", () => {
    mkdirSync(join(standard, "skills"));
    symlinkSync(join(standard, "skills"), join(work, "skills"), "junction");
    remember(work);
    expect(existsSync(join(oma, record))).toBe(false);
  });

  it.each([
    "no JSON",
    "[]",
    '{"folders":["/x"]}',
    '{"folders":{"claude":["work",3,null]}}',
  ])("names no folder when it is damaged: %s", (content) => {
    write(join(oma, record), content);
    expect(others()).toEqual([]);
    remember(work);
    expect(others()).toEqual([["claude", work]]);
  });
});

describe("the other folders of a host", () => {
  it("are the standard one, and the ones that had their turn", () => {
    expect(others()).toEqual([]);
    vi.stubEnv("CLAUDE_CONFIG_DIR", work);
    expect(others()).toEqual([["claude", standard]]);
    remember(work);
    expect(others()).toEqual([["claude", work]]);
    vi.stubEnv("CLAUDE_CONFIG_DIR", join(root, "third"));
    expect(others()).toEqual([
      ["claude", standard],
      ["claude", work],
    ]);
  });

  it("change the place of that host only", () => {
    remember(work);
    vi.stubEnv("CODEX_HOME", join(root, "codex"));
    const [other] = otherHostFolders(oma);
    expect(other?.folders("claude")).toBe(work);
    expect(other?.folders("codex")).toBe(join(root, "codex"));
    expect(other?.folders("grok")).toBe(join(fixture.home, ".grok"));
  });

  it("leave out what is gone, the same folder, and a mirror", () => {
    remember(join(root, "gone"));
    expect(others()).toEqual([]);

    remember(work);
    const alias = join(root, "alias");
    symlinkSync(work, alias, "junction");
    vi.stubEnv("CLAUDE_CONFIG_DIR", alias);
    expect(others()).toEqual([["claude", standard]]);
    vi.unstubAllEnvs();

    mkdirSync(join(standard, "skills"));
    symlinkSync(join(standard, "skills"), join(work, "skills"), "junction");
    expect(others()).toEqual([]);
  });
});

describe("other installations", () => {
  beforeEach(() => {
    vi.stubEnv("CLAUDE_CONFIG_DIR", work);
    write(join(oma, ".agents", "skills", "oma-pm", "SKILL.md"));
    // The user's own files say nothing about oma.
    write(join(standard, "skills", "mine", "SKILL.md"));
    write(join(standard, "agents", "planner.md"));
    write(join(standard, "settings.json"), '{"hooks":{"Stop":[]}}');
  });

  it("are not seen in a folder that holds only the user's files", () => {
    expect(otherInstallations(oma)).toEqual([]);
  });

  it.each<[string, () => void]>([
    [
      "a skill",
      () =>
        symlinkSync(
          join(oma, ".agents", "skills", "oma-pm"),
          join(standard, "skills", "oma-pm"),
          "junction",
        ),
    ],
    [
      "an agent",
      () =>
        write(
          join(standard, "agents", "pm.md"),
          "<!-- Generated by oh-my-agent CLI. Source: .agents/agents/pm.md -->",
        ),
    ],
    [
      "a hook",
      () =>
        write(
          join(standard, "hooks", "oma-hook.sh"),
          generateOmaHookWrapper(oma),
        ),
    ],
    [
      "a registration",
      () =>
        write(
          join(standard, "settings.json"),
          '{"hooks":{"Stop":[{"hooks":[{"command":"/x/oma-hook.sh --event Stop"}]}]}}',
        ),
    ],
  ])("are seen by %s of oma", (_what, seed) => {
    seed();
    expect(otherInstallations(oma)).toEqual([standard]);
  });

  it("are seen in the folder of a host with an installer of its own", () => {
    vi.stubEnv("MINIMAX_DATA_DIR", join(root, "minimax"));
    const minimax = join(fixture.home, ".minimax");
    write(join(minimax, "oma-hook.sh"), generateOmaHookWrapper(oma));
    expect(otherInstallations(oma)).toEqual([minimax]);
  });

  it("are seen in MiniMax and Qoder folders via hook registrations without a local wrapper copy", () => {
    vi.stubEnv("MINIMAX_DATA_DIR", join(root, "minimax"));
    vi.stubEnv("QODER_CONFIG_DIR", join(root, "qoder"));
    const minimax = join(fixture.home, ".minimax");
    const qoder = join(fixture.home, ".qoder");
    write(
      join(minimax, "hooks.json"),
      JSON.stringify({
        enabled: true,
        hooks: {
          Stop: [
            {
              hooks: [
                {
                  name: "oma-hook-Stop",
                  type: "command",
                  command: `'${join(oma, "hooks", "oma-hook.sh")}' --vendor 'minimax' --event 'Stop'`,
                },
              ],
            },
          ],
        },
      }),
    );
    write(
      join(qoder, "settings.json"),
      JSON.stringify({
        hooks: {
          Stop: [
            {
              hooks: [
                {
                  type: "command",
                  command: `'${join(oma, "hooks")}/oma-hook.sh' --vendor 'qoder' --event 'Stop'`,
                },
              ],
            },
          ],
        },
      }),
    );
    expect(otherInstallations(oma)).toEqual([minimax, qoder]);
  });
});
