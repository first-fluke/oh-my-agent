import { spawnSync } from "node:child_process";
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { generateOmaHookWrapper } from "../../platform/hooks-composer/oma-hook-wrapper.js";
import {
  buildMiniMaxHookGroups,
  installMiniMaxHooks,
  isOmaManagedMiniMaxGroup,
  MINIMAX_HOOKS_FILE,
  MINIMAX_MAX_TIMEOUT_S,
  miniMaxHooksPath,
  planMiniMaxHookMerge,
  planMiniMaxHookRemoval,
  removeMiniMaxHooks,
} from "./hooks.js";

const REPO_ROOT = join(__dirname, "..", "..", "..", "..");

function readHooks(
  targetDir: string,
  userScope = false,
): Record<string, unknown> {
  return JSON.parse(
    readFileSync(miniMaxHooksPath(targetDir, userScope), "utf-8"),
  ) as Record<string, unknown>;
}

/** An oma-managed group, the shape `buildMiniMaxHookGroups` writes. */
function omaGroup(eventName: string): unknown {
  return { hooks: [{ name: `oma-hook-${eventName}`, command: "oma" }] };
}

describe("buildMiniMaxHookGroups", () => {
  const { groups, clampedEvents } = buildMiniMaxHookGroups();

  it("keeps every handler timeout inside mcode's 1-10s window", () => {
    for (const eventGroups of Object.values(groups)) {
      for (const group of eventGroups as Array<{
        hooks: Array<{ timeout: number }>;
      }>) {
        for (const handler of group.hooks) {
          expect(handler.timeout).toBeGreaterThanOrEqual(1);
          expect(handler.timeout).toBeLessThanOrEqual(MINIMAX_MAX_TIMEOUT_S);
        }
      }
    }
    expect(clampedEvents).toEqual([]);
  });

  it("registers the oma wrapper through MINIMAX_HOOKS_DIR", () => {
    const preTool = groups.PreToolUse?.[0] as
      | { matcher?: string; hooks?: Array<Record<string, unknown>> }
      | undefined;
    expect(preTool?.matcher).toBe("bash");
    const handler = preTool?.hooks?.[0];
    expect(handler?.type).toBe("command");
    expect(handler?.name).toBe("oma-hook-PreToolUse");
    const args = "--vendor 'minimax' --event 'PreToolUse' --matcher 'bash'";
    expect(handler?.command).toBe(`"$MINIMAX_HOOKS_DIR/oma-hook.sh" ${args}`);
    expect(handler?.commandWindows).toBe(
      `bash "%MINIMAX_HOOKS_DIR%\\oma-hook.sh" ${args}`,
    );
  });

  it("omits the matcher on events mcode ignores it for", () => {
    for (const event of ["UserPromptSubmit", "Stop"]) {
      const group = groups[event]?.[0] as { matcher?: string };
      expect(group.matcher).toBeUndefined();
    }
  });
});

describe("planMiniMaxHookMerge", () => {
  it("replaces oma groups and preserves user groups and keys", () => {
    const existing = {
      description: "user file",
      hooks: {
        PreToolUse: [
          { matcher: "bash", hooks: [{ type: "command", command: "mine.sh" }] },
          {
            matcher: "bash",
            hooks: [
              { name: "oma-hook-PreToolUse", type: "command", command: "old" },
            ],
          },
        ],
        SessionEnd: [{ hooks: [{ type: "command", command: "bye.sh" }] }],
      },
    };
    const plan = planMiniMaxHookMerge(
      existing,
      { PreToolUse: [omaGroup("PreToolUse")] },
      { userScope: false },
    );
    const hooks = plan.document.hooks as Record<string, unknown[]>;
    expect(plan.document.description).toBe("user file");
    const preTool = hooks.PreToolUse ?? [];
    expect(preTool).toHaveLength(2);
    expect(isOmaManagedMiniMaxGroup(preTool[0])).toBe(false);
    expect(isOmaManagedMiniMaxGroup(preTool[1])).toBe(true);
    expect(hooks.SessionEnd).toHaveLength(1);
    expect(plan.hasUserHooks).toBe(true);
    expect(plan.activationRequired).toBe(true);
  });

  it("enables the user-scope switch only when oma owns the whole file", () => {
    const own = planMiniMaxHookMerge(
      {},
      { Stop: [omaGroup("Stop")] },
      { userScope: true },
    );
    expect(own.document.enabled).toBe(true);
    expect(own.enabledWritten).toBe(true);
    expect(own.activationRequired).toBe(false);

    const withUserHooks = planMiniMaxHookMerge(
      {
        hooks: {
          Stop: [{ hooks: [{ type: "command", command: "mine.sh" }] }],
        },
      },
      { Stop: [omaGroup("Stop")] },
      { userScope: true },
    );
    expect("enabled" in withUserHooks.document).toBe(false);
    expect(withUserHooks.activationRequired).toBe(true);
  });

  it("never flips a switch the user already set", () => {
    const off = planMiniMaxHookMerge(
      { enabled: false },
      { Stop: [] },
      { userScope: true },
    );
    expect(off.document.enabled).toBe(false);
    expect(off.enabledWritten).toBe(false);
    expect(off.activationRequired).toBe(true);
  });
});

describe("planMiniMaxHookRemoval", () => {
  it("drops only oma groups and prunes emptied events", () => {
    const plan = planMiniMaxHookRemoval({
      enabled: true,
      hooks: {
        PreToolUse: [
          { matcher: "bash", hooks: [{ type: "command", command: "mine.sh" }] },
          { hooks: [{ name: "oma-hook-PreToolUse", command: "x" }] },
        ],
        Stop: [
          {
            hooks: [
              { command: "$MINIMAX_HOOKS_DIR/oma-hook.sh --vendor minimax" },
            ],
          },
        ],
      },
    });
    const hooks = plan.document.hooks as Record<string, unknown[]>;
    expect(plan.removed).toBe(true);
    expect(hooks.PreToolUse).toHaveLength(1);
    expect(hooks.Stop).toBeUndefined();
    expect(plan.document.enabled).toBe(true);
    expect(plan.empty).toBe(false);
  });

  it("keeps an empty hooks object when another key survives", () => {
    const plan = planMiniMaxHookRemoval({
      enabled: true,
      hooks: { Stop: [{ hooks: [{ name: "oma-hook-Stop" }] }] },
    });
    expect(plan.removed).toBe(true);
    expect(plan.empty).toBe(false);
    expect(plan.document.hooks).toEqual({});
  });

  it("reports an empty document when only oma content was there", () => {
    const plan = planMiniMaxHookRemoval({
      hooks: { Stop: [{ hooks: [{ name: "oma-hook-Stop" }] }] },
    });
    expect(plan.empty).toBe(true);
    expect("hooks" in plan.document).toBe(false);
  });

  it("leaves a document whose hooks field is not an object alone", () => {
    const plan = planMiniMaxHookRemoval({ hooks: [] });
    expect(plan.removed).toBe(false);
    expect(plan.document.hooks).toEqual([]);
  });
});

describe("installMiniMaxHooks / removeMiniMaxHooks", () => {
  let targetDir: string;

  beforeEach(() => {
    targetDir = mkdtempSync(join(tmpdir(), "oma-minimax-hooks-"));
  });

  afterEach(() => {
    rmSync(targetDir, { recursive: true, force: true });
  });

  it("writes the project wrapper and hooks.json, idempotently", () => {
    const first = installMiniMaxHooks(REPO_ROOT, targetDir);
    expect(first.action).toBe("installed");
    expect(first.activationRequired).toBe(true);
    expect(first.path).toBe(join(targetDir, ".minimax", MINIMAX_HOOKS_FILE));
    expect(existsSync(join(targetDir, ".minimax", "oma-hook.sh"))).toBe(true);
    const document = readHooks(targetDir);
    expect(Object.keys(document.hooks as Record<string, unknown>)).toContain(
      "UserPromptSubmit",
    );

    const second = installMiniMaxHooks(REPO_ROOT, targetDir);
    expect(second.action).toBe("unchanged");
    expect(second.changed).toBe(false);
  });

  it("writes the user-scope file pointing at OMA_HOME/hooks/oma-hook.sh and cleans up old duplicates", () => {
    const omaHome = join(targetDir, "oma-home");
    const dataDir = join(targetDir, "minimax-data");
    mkdirSync(omaHome, { recursive: true });
    mkdirSync(dataDir, { recursive: true });
    // Seed an old OMA-managed duplicate inside the data dir.
    writeFileSync(
      join(dataDir, "oma-hook.sh"),
      generateOmaHookWrapper(omaHome),
    );

    const result = installMiniMaxHooks(omaHome, dataDir, {
      userScope: true,
    });
    expect(result.action).toBe("installed");
    expect(result.activationRequired).toBe(false);
    expect(result.path).toBe(join(dataDir, MINIMAX_HOOKS_FILE));
    expect(existsSync(join(omaHome, "hooks", "oma-hook.sh"))).toBe(true);
    expect(existsSync(join(dataDir, "oma-hook.sh"))).toBe(false);
    expect(existsSync(join(dataDir, ".minimax"))).toBe(false);
    const doc = readHooks(dataDir, true);
    expect(doc.enabled).toBe(true);
    const hooks = doc.hooks as Record<
      string,
      Array<{ hooks: Array<{ command: string; commandWindows: string }> }>
    >;
    const preTool = hooks.PreToolUse?.[0]?.hooks[0];
    expect(preTool?.command).toContain(join(omaHome, "hooks", "oma-hook.sh"));
    expect(preTool?.commandWindows).toContain(
      join(omaHome, "hooks", "oma-hook.sh").replaceAll("\\", "/"),
    );
  });

  it("preserves a user-modified oma-hook.sh in the MiniMax data dir during user-scope install", () => {
    const omaHome = join(targetDir, "oma-home");
    const dataDir = join(targetDir, "minimax-data");
    mkdirSync(omaHome, { recursive: true });
    mkdirSync(dataDir, { recursive: true });
    const modified = `${generateOmaHookWrapper(omaHome)}# custom line\n`;
    writeFileSync(join(dataDir, "oma-hook.sh"), modified);

    installMiniMaxHooks(omaHome, dataDir, { userScope: true });

    expect(readFileSync(join(dataDir, "oma-hook.sh"), "utf-8")).toBe(modified);
  });

  it("writes a command that starts the wrapper in a shell", {
    skip: process.platform === "win32",
  }, () => {
    const { path } = installMiniMaxHooks(
      REPO_ROOT,
      join(targetDir, "my project"),
    );
    const wrapper = join(dirname(path), "oma-hook.sh");
    // Written over, so the file keeps the mode that the installation gave it.
    writeFileSync(wrapper, '#!/bin/sh\necho "$0" "$@"\n');
    const { hooks } = JSON.parse(readFileSync(path, "utf-8"));

    // As mcode does it: through the shell, with the folder in the variable.
    const { stdout, stderr } = spawnSync(
      hooks.PostToolUse[0].hooks[0].command,
      {
        shell: true,
        encoding: "utf-8",
        env: { ...process.env, MINIMAX_HOOKS_DIR: dirname(path) },
      },
    );

    expect({ stdout, stderr }).toEqual({
      stdout: `${wrapper} --vendor minimax --event PostToolUse --matcher read|bash\n`,
      stderr: "",
    });
  });

  // Every release from 27.3.0 to 28.7.2 wrote `$$`.
  it.each([
    ["project", false],
    ["user", true],
  ])(
    "repairs the command of earlier releases in the %s file",
    (_, userScope) => {
      const omaHome = join(targetDir, "oma-home");
      const scopeTarget = join(targetDir, userScope ? "user-data" : "project");
      mkdirSync(omaHome, { recursive: true });
      mkdirSync(scopeTarget, { recursive: true });
      const install = () =>
        installMiniMaxHooks(userScope ? omaHome : REPO_ROOT, scopeTarget, {
          userScope,
        });
      const { path } = install();
      const right = readFileSync(path, "utf-8");
      const escapedWrapper = JSON.stringify(
        `'${join(omaHome, "hooks", "oma-hook.sh")}'`,
      ).slice(1, -1);
      const broken = userScope
        ? right.replaceAll(
            escapedWrapper,
            '\\"$MINIMAX_HOOKS_DIR/oma-hook.sh\\"',
          )
        : right.replaceAll("$MINIMAX", () => "$$MINIMAX");
      writeFileSync(path, broken);

      expect(install().action).toBe("installed");

      expect(readFileSync(path, "utf-8")).toBe(right);
    },
  );

  it("keeps a user handler across a re-install", () => {
    mkdirSync(join(targetDir, ".minimax"), { recursive: true });
    writeFileSync(
      miniMaxHooksPath(targetDir, false),
      JSON.stringify({
        hooks: { Stop: [{ hooks: [{ type: "command", command: "mine.sh" }] }] },
      }),
    );
    installMiniMaxHooks(REPO_ROOT, targetDir);
    const hooks = readHooks(targetDir).hooks as Record<string, unknown[]>;
    expect(hooks.Stop).toHaveLength(2);
  });

  it("leaves an unparseable file untouched", () => {
    mkdirSync(join(targetDir, ".minimax"), { recursive: true });
    writeFileSync(miniMaxHooksPath(targetDir, false), "{ not json");
    const result = installMiniMaxHooks(REPO_ROOT, targetDir);
    expect(result.action).toBe("kept-invalid");
    expect(readFileSync(miniMaxHooksPath(targetDir, false), "utf-8")).toBe(
      "{ not json",
    );
  });

  it("leaves a file mcode would reject untouched", () => {
    mkdirSync(join(targetDir, ".minimax"), { recursive: true });
    const rejected = JSON.stringify({ enabled: "yes", hooks: {} });
    writeFileSync(miniMaxHooksPath(targetDir, false), rejected);
    const result = installMiniMaxHooks(REPO_ROOT, targetDir);
    expect(result.action).toBe("kept-invalid");
    expect(readFileSync(miniMaxHooksPath(targetDir, false), "utf-8")).toBe(
      rejected,
    );
  });

  it("removes only oma entries and deletes an oma-only project file", () => {
    installMiniMaxHooks(REPO_ROOT, targetDir);
    const removed = removeMiniMaxHooks(targetDir);
    expect(removed.action).toBe("removed");
    expect(removed.changed).toBe(true);
    expect(existsSync(join(targetDir, ".minimax"))).toBe(false);
    expect(removeMiniMaxHooks(targetDir).action).toBe("absent");
  });

  it("keeps a user file and a wrapper oma did not write", () => {
    const omaHome = join(targetDir, "oma-home");
    const dataDir = join(targetDir, "minimax-data");
    mkdirSync(omaHome, { recursive: true });
    mkdirSync(dataDir, { recursive: true });
    installMiniMaxHooks(omaHome, dataDir, { userScope: true });
    const hooksPath = miniMaxHooksPath(dataDir, true);
    const document = readHooks(dataDir, true);
    const hooks = document.hooks as Record<string, unknown[]>;
    hooks.Stop = [
      ...(hooks.Stop ?? []),
      { hooks: [{ type: "command", command: "mine.sh" }] },
    ];
    writeFileSync(hooksPath, JSON.stringify(document));
    writeFileSync(join(dataDir, "oma-hook.sh"), "#!/bin/sh\necho mine\n");

    const removed = removeMiniMaxHooks(dataDir, { userScope: true });
    expect(removed.action).toBe("removed");
    const after = readHooks(dataDir, true).hooks as Record<string, unknown[]>;
    expect(after.Stop).toHaveLength(1);
    expect(readFileSync(join(dataDir, "oma-hook.sh"), "utf-8")).toContain(
      "echo mine",
    );
    expect(existsSync(dataDir)).toBe(true);
  });
});
