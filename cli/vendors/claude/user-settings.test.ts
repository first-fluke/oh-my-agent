import {
  chmodSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  checkClaudeFeedbackDraftsSetting,
  claudeUserSettingsPath,
} from "./user-settings.js";

let home: string;

function settingsPath(): string {
  return join(home, ".claude", "settings.json");
}

function writeUserSettings(content: string): void {
  mkdirSync(join(home, ".claude"), { recursive: true });
  writeFileSync(settingsPath(), content);
}

function readRaw(): string {
  return readFileSync(settingsPath(), "utf-8");
}

beforeEach(() => {
  home = mkdtempSync(join(tmpdir(), "oma-claude-home-"));
});

afterEach(() => {
  vi.unstubAllEnvs();
  rmSync(home, { recursive: true, force: true });
});

describe("claudeUserSettingsPath", () => {
  it("is the HOME file, whatever CLAUDE_CONFIG_DIR says", () => {
    vi.stubEnv("CLAUDE_CONFIG_DIR", join(home, "profile"));
    expect(claudeUserSettingsPath(home)).toBe(settingsPath());
  });
});

describe("checkClaudeFeedbackDraftsSetting", () => {
  it("returns reason when the ~/.claude dir does not exist", () => {
    const result = checkClaudeFeedbackDraftsSetting(home);
    expect(result).toEqual({
      changed: false,
      warned: false,
      reason: "claude not initialized",
    });
    // Nothing was created under HOME.
    expect(readdirSync(home)).toEqual([]);
  });

  it("returns reason and does not create the file when settings.json does not exist", () => {
    mkdirSync(join(home, ".claude"), { recursive: true });
    const result = checkClaudeFeedbackDraftsSetting(home);
    expect(result).toEqual({
      changed: false,
      warned: false,
      reason: "settings file absent",
    });
    expect(readdirSync(join(home, ".claude"))).toEqual([]);
  });

  it("returns reason and does not write when the file is not valid JSON", () => {
    writeUserSettings("{ not json }");
    const result = checkClaudeFeedbackDraftsSetting(home);
    expect(result).toEqual({
      changed: false,
      warned: false,
      reason: "could not parse settings.json",
    });
    // File must not have been touched — still the original bad content.
    expect(readRaw()).toBe("{ not json }");
    expect(readdirSync(join(home, ".claude"))).toEqual(["settings.json"]);
  });

  it("skips JSON with comments instead of rewriting it", () => {
    const original = '{\n  // my note\n  "model": "opus"\n}\n';
    writeUserSettings(original);
    const result = checkClaudeFeedbackDraftsSetting(home);
    expect(result).toEqual({
      changed: false,
      warned: false,
      reason: "could not parse settings.json",
    });
    expect(readRaw()).toBe(original);
  });

  it("skips an empty file and a top-level value that is not an object", () => {
    for (const original of ["", '["feedbackDrafts"]', '"off"', "null"]) {
      writeUserSettings(original);
      expect(checkClaudeFeedbackDraftsSetting(home)).toEqual({
        changed: false,
        warned: false,
        reason: "could not parse settings.json",
      });
      expect(readRaw()).toBe(original);
    }
  });

  it("returns reason when the settings path cannot be read as a file", () => {
    // A directory in the file's place: reading it fails on every platform.
    mkdirSync(settingsPath(), { recursive: true });
    const result = checkClaudeFeedbackDraftsSetting(home);
    expect(result).toEqual({
      changed: false,
      warned: false,
      reason: "could not parse settings.json",
    });
    expect(statSync(settingsPath()).isDirectory()).toBe(true);
  });

  it('writes feedbackDrafts "off" when the key is absent', () => {
    writeUserSettings(JSON.stringify({ model: "opus" }));
    const result = checkClaudeFeedbackDraftsSetting(home);
    expect(result).toEqual({ changed: true, warned: false });
    expect(JSON.parse(readRaw())).toEqual({
      model: "opus",
      feedbackDrafts: "off",
    });
    // No temp file or backup copy of the settings is left behind.
    expect(readdirSync(join(home, ".claude"))).toEqual(["settings.json"]);
  });

  it('writes feedbackDrafts "off" into an empty settings object', () => {
    writeUserSettings("{}\n");
    const result = checkClaudeFeedbackDraftsSetting(home);
    expect(result).toEqual({ changed: true, warned: false });
    expect(readRaw()).toBe('{\n  "feedbackDrafts": "off"\n}\n');
  });

  it("preserves every other key, its value and the key order", () => {
    const before = {
      zeta: 1,
      env: { ANTHROPIC_API_KEY: "sk-secret", B: "2", A: "1" },
      permissions: { allow: ["Bash(ls:*)"], deny: [] },
      hooks: { Stop: [{ hooks: [{ type: "command", command: "x" }] }] },
      alpha: null,
      nested: { deep: { flag: false, list: [3, 1, 2] } },
    };
    writeUserSettings(`${JSON.stringify(before, null, 2)}\n`);

    const result = checkClaudeFeedbackDraftsSetting(home);

    expect(result).toEqual({ changed: true, warned: false });
    const written = JSON.parse(readRaw()) as Record<string, unknown>;
    expect(written).toEqual({ ...before, feedbackDrafts: "off" });
    // toEqual ignores key order; the serialized forms do not.
    expect(Object.keys(written)).toEqual([
      ...Object.keys(before),
      "feedbackDrafts",
    ]);
    expect(JSON.stringify(written)).toBe(
      JSON.stringify({ ...before, feedbackDrafts: "off" }),
    );
  });

  it("leaves the existing text byte-for-byte, only appending the key", () => {
    // Four-space indent, an inline array and no trailing newline: a
    // parse-and-reserialize write would reformat all three.
    const original =
      '{\n    "model": "opus",\n    "list": [1, 2, 3],\n    "env": {\n        "K": "v"\n    }\n}';
    writeUserSettings(original);

    const result = checkClaudeFeedbackDraftsSetting(home);

    expect(result).toEqual({ changed: true, warned: false });
    expect(readRaw()).toBe(
      '{\n    "model": "opus",\n    "list": [1, 2, 3],\n    "env": {\n        "K": "v"\n    },\n    "feedbackDrafts": "off"\n}',
    );
  });

  it("keeps tab indentation", () => {
    writeUserSettings(
      '{\n\t"model": "opus",\n\t"env": {\n\t\t"K": "v"\n\t}\n}\n',
    );

    const result = checkClaudeFeedbackDraftsSetting(home);

    expect(result).toEqual({ changed: true, warned: false });
    expect(readRaw()).toBe(
      '{\n\t"model": "opus",\n\t"env": {\n\t\t"K": "v"\n\t},\n\t"feedbackDrafts": "off"\n}\n',
    );
  });

  it('returns changed=false and warned=false when already "off"', () => {
    const original = '{"feedbackDrafts":"off","model":"opus"}';
    writeUserSettings(original);
    const result = checkClaudeFeedbackDraftsSetting(home);
    expect(result).toEqual({ changed: false, warned: false });
    // No rewrite, not even a reformat.
    expect(readRaw()).toBe(original);
    expect(readdirSync(join(home, ".claude"))).toEqual(["settings.json"]);
  });

  it("returns warned=true without writing when set to a different value", () => {
    for (const value of ["on", "ask", "OFF", "", true, false, null, 0, {}]) {
      const original = JSON.stringify({ feedbackDrafts: value, model: "opus" });
      writeUserSettings(original);
      const result = checkClaudeFeedbackDraftsSetting(home);
      expect(result).toEqual({ changed: false, warned: true });
      // File must be unchanged.
      expect(readRaw()).toBe(original);
    }
  });

  it("is idempotent: a second pass has nothing to do", () => {
    writeUserSettings(JSON.stringify({ model: "opus" }, null, 2));
    expect(checkClaudeFeedbackDraftsSetting(home).changed).toBe(true);
    const afterFirst = readRaw();
    expect(checkClaudeFeedbackDraftsSetting(home)).toEqual({
      changed: false,
      warned: false,
    });
    expect(readRaw()).toBe(afterFirst);
  });

  it("never puts the file's contents in the result", () => {
    expect.hasAssertions();
    const secret = "sk-ant-do-not-leak";
    const cases = [
      JSON.stringify({ env: { ANTHROPIC_API_KEY: secret } }),
      JSON.stringify({
        env: { ANTHROPIC_API_KEY: secret },
        feedbackDrafts: secret,
      }),
      JSON.stringify({
        env: { ANTHROPIC_API_KEY: secret },
        feedbackDrafts: "off",
      }),
      `{ "env": { "ANTHROPIC_API_KEY": "${secret}" `,
    ];
    for (const content of cases) {
      writeUserSettings(content);
      const result = checkClaudeFeedbackDraftsSetting(home);
      expect(JSON.stringify(result)).not.toContain(secret);
    }
  });

  describe("dryRun", () => {
    it("reports the pending change without writing", () => {
      const original = JSON.stringify({ model: "opus" });
      writeUserSettings(original);
      const result = checkClaudeFeedbackDraftsSetting(home, { dryRun: true });
      expect(result).toEqual({ changed: true, warned: false });
      expect(readRaw()).toBe(original);
      expect(readdirSync(join(home, ".claude"))).toEqual(["settings.json"]);
    });

    it("reports the same skips and warning as a real pass", () => {
      expect(checkClaudeFeedbackDraftsSetting(home, { dryRun: true })).toEqual({
        changed: false,
        warned: false,
        reason: "claude not initialized",
      });
      writeUserSettings(JSON.stringify({ feedbackDrafts: "on" }));
      expect(checkClaudeFeedbackDraftsSetting(home, { dryRun: true })).toEqual({
        changed: false,
        warned: true,
      });
      writeUserSettings(JSON.stringify({ feedbackDrafts: "off" }));
      expect(checkClaudeFeedbackDraftsSetting(home, { dryRun: true })).toEqual({
        changed: false,
        warned: false,
      });
    });
  });

  // Windows has no POSIX permission bits; chmod modes are not observable.
  it.skipIf(process.platform === "win32")(
    "keeps a locked-down file mode across the write",
    () => {
      writeUserSettings(JSON.stringify({ model: "opus" }));
      chmodSync(settingsPath(), 0o600);

      const result = checkClaudeFeedbackDraftsSetting(home);

      expect(result).toEqual({ changed: true, warned: false });
      expect(statSync(settingsPath()).mode & 0o777).toBe(0o600);
    },
  );

  // A read-only directory blocks the write; root ignores the permission.
  it.skipIf(process.platform === "win32" || process.getuid?.() === 0)(
    "returns reason and keeps the file when it cannot be written",
    () => {
      const original = JSON.stringify({ model: "opus" });
      writeUserSettings(original);
      chmodSync(join(home, ".claude"), 0o500);
      try {
        const result = checkClaudeFeedbackDraftsSetting(home);
        expect(result).toEqual({
          changed: false,
          warned: false,
          reason: "could not write settings.json",
        });
        expect(readRaw()).toBe(original);
      } finally {
        chmodSync(join(home, ".claude"), 0o700);
      }
    },
  );
});
