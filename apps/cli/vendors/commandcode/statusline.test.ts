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
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  COMMANDCODE_MODS_GROUP_ID,
  COMMANDCODE_STATUSELINE_ITEM_IDS,
  COMMANDCODE_STATUSELINE_KEY,
  installCommandCodeStatusline,
  OMA_HUD_TO_BUILTIN,
  omaCommandcodeStatusline,
  planCommandcodeStatuslineRemoval,
  planCommandcodeStatuslineSeed,
  removeInstalledCommandCodeStatusline,
} from "./statusline.js";

const SETTINGS_REL = join(".commandcode", "settings.json");

describe("omaCommandcodeStatusline seed", () => {
  it("is a valid v1 config with every catalog item and the mods group", () => {
    const seed = omaCommandcodeStatusline();
    expect(seed.version).toBe(1);
    expect(seed.enabled).toBe(true);

    const ids = seed.items.map((item) => item.id);
    expect(ids).toEqual([
      ...COMMANDCODE_STATUSELINE_ITEM_IDS,
      COMMANDCODE_MODS_GROUP_ID,
    ]);
    expect(new Set(ids).size).toBe(ids.length);

    // OMA HUD-mapped segments + host-default-on badges/phase/mods are enabled.
    for (const id of [
      "model",
      "context-used",
      "git-branch",
      "background-tasks",
      "permission-mode",
      "phase-model",
      COMMANDCODE_MODS_GROUP_ID,
    ]) {
      expect(seed.items.find((item) => item.id === id)?.enabled).toBe(true);
    }

    // Host-default-off segments OMA does not map stay off.
    for (const id of [
      "model-reasoning",
      "reasoning",
      "context-remaining",
      "auto-compact",
      "cwd",
      "session-name",
      "version",
    ]) {
      expect(seed.items.find((item) => item.id === id)?.enabled).toBe(false);
    }
  });

  it("maps every OMA HUD builtin field to a known statusline item id", () => {
    const known = new Set<string>([
      ...COMMANDCODE_STATUSELINE_ITEM_IDS,
      COMMANDCODE_MODS_GROUP_ID,
    ]);
    const mapped = Object.values(OMA_HUD_TO_BUILTIN);
    expect(mapped.length).toBeGreaterThan(0);
    expect(mapped.filter((id) => !known.has(id))).toEqual([]);
  });
});

describe("planCommandcodeStatuslineSeed", () => {
  it("seeds when the key is absent and preserves unrelated keys", () => {
    const input = { model: "gpt-x", theme: "dark" };
    const { settings, action } = planCommandcodeStatuslineSeed(input);

    expect(action).toBe("seeded");
    expect(settings.model).toBe("gpt-x");
    expect(settings.theme).toBe("dark");
    expect(settings[COMMANDCODE_STATUSELINE_KEY]).toEqual(
      omaCommandcodeStatusline(),
    );
    // The caller's object is not mutated.
    expect(input).not.toHaveProperty(COMMANDCODE_STATUSELINE_KEY);
  });

  it("keeps an existing user statusline untouched", () => {
    const userStatusline = {
      version: 1,
      enabled: false,
      items: [{ id: "model", enabled: true }],
    };
    const input = { model: "x", [COMMANDCODE_STATUSELINE_KEY]: userStatusline };
    const { settings, action } = planCommandcodeStatuslineSeed(input);

    expect(action).toBe("kept-existing");
    expect(settings).toBe(input);
    expect(settings[COMMANDCODE_STATUSELINE_KEY]).toBe(userStatusline);
  });

  it("does not clobber a null/invalid statusline (the host owns that error)", () => {
    const input = { [COMMANDCODE_STATUSELINE_KEY]: null };
    const { settings, action } = planCommandcodeStatuslineSeed(input);

    expect(action).toBe("kept-existing");
    expect(settings[COMMANDCODE_STATUSELINE_KEY]).toBeNull();
  });
});

describe("planCommandcodeStatuslineRemoval", () => {
  it("removes exactly the OMA seed and preserves other keys", () => {
    const input = {
      model: "x",
      keepMe: 1,
      [COMMANDCODE_STATUSELINE_KEY]: omaCommandcodeStatusline(),
    };
    const { settings, action } = planCommandcodeStatuslineRemoval(input);

    expect(action).toBe("removed");
    expect(settings).not.toHaveProperty(COMMANDCODE_STATUSELINE_KEY);
    expect(settings.model).toBe("x");
    expect(settings.keepMe).toBe(1);
    // Input is not mutated.
    expect(input).toHaveProperty(COMMANDCODE_STATUSELINE_KEY);
  });

  it("keeps an OMA seed the user customized", () => {
    const modified = omaCommandcodeStatusline();
    const modelItem = modified.items.find((item) => item.id === "model");
    if (modelItem) modelItem.enabled = false;

    const input = { [COMMANDCODE_STATUSELINE_KEY]: modified };
    const { settings, action } = planCommandcodeStatuslineRemoval(input);

    expect(action).toBe("kept-user");
    expect(settings[COMMANDCODE_STATUSELINE_KEY]).toBe(modified);
  });

  it("keeps a user-owned statusline that is not the OMA seed", () => {
    const userStatusline = {
      version: 1,
      enabled: true,
      items: [{ id: "cwd", enabled: true }],
    };
    const { settings, action } = planCommandcodeStatuslineRemoval({
      [COMMANDCODE_STATUSELINE_KEY]: userStatusline,
    });

    expect(action).toBe("kept-user");
    expect(settings[COMMANDCODE_STATUSELINE_KEY]).toEqual(userStatusline);
  });

  it("reports absent when there is no statusline key", () => {
    const { settings, action } = planCommandcodeStatuslineRemoval({
      model: "x",
    });
    expect(action).toBe("absent");
    expect(settings).toEqual({ model: "x" });
  });
});

describe("Command Code statusline file IO", () => {
  let home: string;

  beforeEach(() => {
    home = mkdtempSync(join(tmpdir(), "oma-cc-statusline-"));
  });

  afterEach(() => {
    rmSync(home, { recursive: true, force: true });
  });

  function settingsPath(): string {
    return join(home, SETTINGS_REL);
  }

  function initCommandCodeDir(): void {
    mkdirSync(join(home, ".commandcode"), { recursive: true });
  }

  describe("installCommandCodeStatusline", () => {
    it("skips when Command Code has never been initialized", () => {
      const result = installCommandCodeStatusline(home);

      expect(result.changed).toBe(false);
      expect(result.action).toBe("skipped-no-host");
      expect(existsSync(settingsPath())).toBe(false);
    });

    it("seeds an existing settings file and preserves unrelated keys", () => {
      initCommandCodeDir();
      writeFileSync(
        settingsPath(),
        JSON.stringify({ model: "m1", theme: "t" }),
      );

      const result = installCommandCodeStatusline(home);

      expect(result.changed).toBe(true);
      expect(result.action).toBe("seeded");
      const onDisk = JSON.parse(readFileSync(settingsPath(), "utf8"));
      expect(onDisk.model).toBe("m1");
      expect(onDisk.theme).toBe("t");
      expect(onDisk[COMMANDCODE_STATUSELINE_KEY]).toEqual(
        omaCommandcodeStatusline(),
      );
    });

    it("creates settings.json when the host dir exists but the file is missing", () => {
      initCommandCodeDir();

      const result = installCommandCodeStatusline(home);

      expect(result.changed).toBe(true);
      expect(result.action).toBe("seeded");
      expect(existsSync(settingsPath())).toBe(true);
    });

    it("never rewrites a file that already has a user statusline", () => {
      initCommandCodeDir();
      const before = JSON.stringify(
        {
          model: "m",
          [COMMANDCODE_STATUSELINE_KEY]: {
            version: 1,
            enabled: false,
            items: [],
          },
        },
        null,
        2,
      );
      writeFileSync(settingsPath(), before);

      const result = installCommandCodeStatusline(home);

      expect(result.changed).toBe(false);
      expect(result.action).toBe("kept-existing");
      expect(readFileSync(settingsPath(), "utf8")).toBe(before);
    });

    it("leaves an unparseable settings file untouched", () => {
      const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
      initCommandCodeDir();
      const before = "{ this is not valid json ";
      writeFileSync(settingsPath(), before);

      const result = installCommandCodeStatusline(home);

      expect(result.changed).toBe(false);
      expect(result.action).toBe("kept-invalid");
      expect(readFileSync(settingsPath(), "utf8")).toBe(before);
      warn.mockRestore();
    });
  });

  describe("removeInstalledCommandCodeStatusline", () => {
    it("is absent when there is no settings file", () => {
      expect(removeInstalledCommandCodeStatusline(home).action).toBe("absent");
    });

    it("removes an untouched OMA seed and keeps other keys", () => {
      initCommandCodeDir();
      writeFileSync(
        settingsPath(),
        JSON.stringify(
          {
            model: "m",
            [COMMANDCODE_STATUSELINE_KEY]: omaCommandcodeStatusline(),
          },
          null,
          2,
        ),
      );

      const result = removeInstalledCommandCodeStatusline(home);

      expect(result.changed).toBe(true);
      expect(result.action).toBe("removed");
      const onDisk = JSON.parse(readFileSync(settingsPath(), "utf8"));
      expect(onDisk).not.toHaveProperty(COMMANDCODE_STATUSELINE_KEY);
      expect(onDisk.model).toBe("m");
    });

    it("preserves a user-modified statusline on disk", () => {
      initCommandCodeDir();
      const modified = omaCommandcodeStatusline();
      const modelItem = modified.items.find((item) => item.id === "model");
      if (modelItem) modelItem.enabled = false;
      const before = JSON.stringify(
        { [COMMANDCODE_STATUSELINE_KEY]: modified },
        null,
        2,
      );
      writeFileSync(settingsPath(), before);

      const result = removeInstalledCommandCodeStatusline(home);

      expect(result.changed).toBe(false);
      expect(result.action).toBe("kept-user");
      expect(readFileSync(settingsPath(), "utf8")).toBe(before);
    });

    it("is a no-op on an unparseable file", () => {
      const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
      initCommandCodeDir();
      writeFileSync(settingsPath(), "{ broken ");

      const result = removeInstalledCommandCodeStatusline(home);

      expect(result.changed).toBe(false);
      expect(result.action).toBe("kept-invalid");
      warn.mockRestore();
    });
  });
});
