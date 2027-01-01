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
import { afterEach, describe, expect, it } from "vitest";
import { generateOmaHookWrapper } from "../../platform/hooks-composer/oma-hook-wrapper.js";
import {
  _resetInstallContext,
  setInstallContext,
} from "../../platform/install-context.js";
import {
  applyKiroOmaHooksAgent,
  KIRO_PROJECT_OMA_HOOKS_AGENT_PATH,
  needsKiroOmaHooksAgentUpdate,
} from "./settings.js";

/**
 * diagnostic-feedback (every edit tool) plus one skill-route
 * entry per read/shell/skill tool id.
 */
function kiroPostToolUse(wrapper: string) {
  return [
    "fs_write",
    "str_replace",
    "fs_append",
    "fs_read",
    "read_file",
    "execute_bash",
    "disclose_context",
  ].map((matcher) => ({
    matcher,
    command: `${wrapper} --vendor kiro --event postToolUse --matcher ${matcher}`,
  }));
}

describe("kiro settings", () => {
  const roots: string[] = [];

  afterEach(() => {
    _resetInstallContext();
    for (const root of roots.splice(0)) {
      rmSync(root, { recursive: true, force: true });
    }
  });

  function tempRoot(): string {
    const root = mkdtempSync(join(tmpdir(), "oma-kiro-settings-"));
    roots.push(root);
    return root;
  }

  // Regression: the entries went to cli.json, where Kiro never reads them.

  it("installs the edit and skill hooks and remains idempotent", () => {
    const root = tempRoot();

    applyKiroOmaHooksAgent(root);

    const path = join(root, KIRO_PROJECT_OMA_HOOKS_AGENT_PATH);
    const installedText = readFileSync(path, "utf-8");
    const installed = JSON.parse(installedText);
    for (const tool of ["fs_write", "str_replace", "fs_append"]) {
      expect(installed.hooks.preToolUse).toContainEqual({
        matcher: tool,
        command: `bash .kiro/hooks/oma-hook.sh --vendor kiro --event preToolUse --matcher ${tool}`,
      });
    }
    expect(installed.hooks.postToolUse).toEqual(
      kiroPostToolUse("bash .kiro/hooks/oma-hook.sh"),
    );
    expect(needsKiroOmaHooksAgentUpdate(root)).toBe(false);

    applyKiroOmaHooksAgent(root);
    expect(readFileSync(path, "utf-8")).toBe(installedText);
  });

  it("repairs an existing agent that omits the post-tool hook", () => {
    const root = tempRoot();
    applyKiroOmaHooksAgent(root);

    const path = join(root, KIRO_PROJECT_OMA_HOOKS_AGENT_PATH);
    const outdated = JSON.parse(readFileSync(path, "utf-8"));
    delete outdated.hooks.postToolUse;
    writeFileSync(path, `${JSON.stringify(outdated)}\n`);

    expect(needsKiroOmaHooksAgentUpdate(root)).toBe(true);
    applyKiroOmaHooksAgent(root);

    const repairedText = readFileSync(path, "utf-8");
    const repaired = JSON.parse(repairedText);
    expect(repaired.hooks.postToolUse).toEqual(
      kiroPostToolUse("bash .kiro/hooks/oma-hook.sh"),
    );
    expect(needsKiroOmaHooksAgentUpdate(root)).toBe(false);

    applyKiroOmaHooksAgent(root);
    expect(readFileSync(path, "utf-8")).toBe(repairedText);
  });

  it("uses the single OMA_HOME wrapper path for global installs and cleans up old vendor copies", () => {
    const root = tempRoot();
    const omaHome = join(root, "oma-home");
    mkdirSync(omaHome, { recursive: true });
    setInstallContext({ installRoot: omaHome, mode: "global" });

    // Seed an old OMA-managed duplicate inside .kiro/hooks/
    const oldHooksDir = join(root, ".kiro", "hooks");
    mkdirSync(oldHooksDir, { recursive: true });
    writeFileSync(
      join(oldHooksDir, "oma-hook.sh"),
      generateOmaHookWrapper(omaHome),
    );

    applyKiroOmaHooksAgent(root, omaHome);

    const sharedWrapper = join(omaHome, "hooks", "oma-hook.sh");
    const agent = JSON.parse(
      readFileSync(join(root, KIRO_PROJECT_OMA_HOOKS_AGENT_PATH), "utf-8"),
    );
    expect(agent.hooks.postToolUse).toEqual(
      kiroPostToolUse(`bash '${sharedWrapper}'`),
    );
    expect(existsSync(sharedWrapper)).toBe(true);
    expect(existsSync(join(oldHooksDir, "oma-hook.sh"))).toBe(false);
    expect(needsKiroOmaHooksAgentUpdate(root, omaHome)).toBe(false);
  });

  it("preserves a user-modified .kiro/hooks/oma-hook.sh during global cleanup", () => {
    const root = tempRoot();
    const omaHome = join(root, "oma-home");
    mkdirSync(omaHome, { recursive: true });
    setInstallContext({ installRoot: omaHome, mode: "global" });

    const oldHooksDir = join(root, ".kiro", "hooks");
    mkdirSync(oldHooksDir, { recursive: true });
    const modified = `${generateOmaHookWrapper(omaHome)}# my custom tweak\n`;
    writeFileSync(join(oldHooksDir, "oma-hook.sh"), modified);

    applyKiroOmaHooksAgent(root, omaHome);

    expect(readFileSync(join(oldHooksDir, "oma-hook.sh"), "utf-8")).toBe(
      modified,
    );
  });
});
