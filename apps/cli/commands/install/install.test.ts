import {
  mkdirSync,
  mkdtempSync,
  readdirSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { isExplicitYes, isNonInteractive } from "./environment.js";
import {
  detectSystemLanguage,
  getExistingLanguage,
  README_LANGUAGES,
  resolveInstallLanguage,
} from "./preferences.js";

describe("detectSystemLanguage", () => {
  it.each([
    ["ko_KR.UTF-8", "ko"],
    ["ja-JP", "ja"],
    ["zh-Hant-TW", "zh"],
    ["pt_BR.UTF-8", "pt"],
    ["DE_de@euro", "de"],
    ["fr_FR", "fr"],
    ["C", "en"],
    ["C.UTF-8", "en"],
    ["POSIX", "en"],
    ["unsupported", "en"],
  ])("maps host locale %s to %s", (locale, language) => {
    expect(detectSystemLanguage({ LANG: locale })).toBe(language);
  });

  it("honors LC_ALL over LC_MESSAGES and LANG", () => {
    expect(
      detectSystemLanguage({
        LC_ALL: "ko_KR.UTF-8",
        LC_MESSAGES: "ja_JP.UTF-8",
        LANG: "en_US.UTF-8",
      }),
    ).toBe("ko");
  });

  it("honors LC_MESSAGES over LANG when LC_ALL is empty", () => {
    expect(
      detectSystemLanguage({
        LC_ALL: " ",
        LC_MESSAGES: "ja_JP.UTF-8",
        LANG: "en_US.UTF-8",
      }),
    ).toBe("ja");
  });

  it("uses the runtime locale when environment locales are absent", () => {
    expect(detectSystemLanguage({}, () => "ko-KR")).toBe("ko");
    expect(detectSystemLanguage({}, () => "unsupported")).toBe("en");
  });
});

describe("README_LANGUAGES", () => {
  it("keeps README_LANGUAGES in sync with the repository's docs/README.*.md", () => {
    const docsDir = fileURLToPath(new URL("../../../../docs", import.meta.url));
    const translated = readdirSync(docsDir)
      .map((file) => file.match(/^README\.(.+)\.md$/)?.[1])
      .filter((code): code is string => Boolean(code))
      .sort();

    expect([...README_LANGUAGES]).toEqual(["en", ...translated]);
  });
});

describe("getExistingLanguage", () => {
  const tempRoots: string[] = [];

  afterEach(() => {
    for (const root of tempRoots) {
      rmSync(root, { recursive: true, force: true });
    }
    tempRoots.length = 0;
    vi.unstubAllEnvs();
  });

  it("reads the current language from oma-config.yaml", () => {
    const root = mkdtempSync(join(tmpdir(), "oma-language-"));
    tempRoots.push(root);

    const agentsDir = join(root, ".agents");
    mkdirSync(agentsDir, { recursive: true });
    writeFileSync(
      join(agentsDir, "oma-config.yaml"),
      "language: ko\ntimezone: Asia/Seoul\n",
      "utf-8",
    );

    expect(getExistingLanguage(root)).toBe("ko");
  });

  it("returns null when the preferences file is missing", () => {
    const root = mkdtempSync(join(tmpdir(), "oma-language-"));
    tempRoots.push(root);

    expect(getExistingLanguage(root)).toBeNull();
  });

  it("uses the system language for a fresh installation", () => {
    const root = mkdtempSync(join(tmpdir(), "oma-language-"));
    tempRoots.push(root);
    vi.stubEnv("LC_ALL", "ko_KR.UTF-8");

    expect(resolveInstallLanguage(root)).toBe("ko");
  });

  it("preserves a saved language outside the README translation list", () => {
    const root = mkdtempSync(join(tmpdir(), "oma-language-"));
    tempRoots.push(root);
    mkdirSync(join(root, ".agents"), { recursive: true });
    writeFileSync(join(root, ".agents", "oma-config.yaml"), "language: it\n");
    vi.stubEnv("LC_ALL", "ko_KR.UTF-8");

    expect(resolveInstallLanguage(root)).toBe("it");
  });

  it("preserves the saved local language over shared and system defaults", () => {
    const root = mkdtempSync(join(tmpdir(), "oma-language-"));
    tempRoots.push(root);
    mkdirSync(join(root, ".agents"), { recursive: true });
    writeFileSync(join(root, ".agents", "oma-config.yaml"), "language: en\n");
    writeFileSync(
      join(root, ".agents", "oma-config.local.yaml"),
      "language: zh-TW\n",
    );
    vi.stubEnv("LC_ALL", "ko_KR.UTF-8");

    expect(resolveInstallLanguage(root)).toBe("zh-TW");
  });
});

describe("non-interactive mode", () => {
  const originalEnv = { ...process.env };

  beforeEach(() => {
    process.env.OMA_YES = undefined;
    process.env.CI = undefined;
    delete process.env.OMA_YES;
    delete process.env.CI;
  });

  afterEach(() => {
    delete process.env.OMA_YES;
    delete process.env.CI;
    if (originalEnv.OMA_YES) process.env.OMA_YES = originalEnv.OMA_YES;
    if (originalEnv.CI) process.env.CI = originalEnv.CI;
  });

  it("isExplicitYes is false by default", () => {
    expect(isExplicitYes()).toBe(false);
    expect(isExplicitYes({})).toBe(false);
    expect(isExplicitYes({ yes: false })).toBe(false);
  });

  it("isExplicitYes is true when --yes flag is set", () => {
    expect(isExplicitYes({ yes: true })).toBe(true);
  });

  it("isExplicitYes is true when OMA_YES=1", () => {
    process.env.OMA_YES = "1";
    expect(isExplicitYes()).toBe(true);
  });

  it("isExplicitYes is true when OMA_YES=true", () => {
    process.env.OMA_YES = "true";
    expect(isExplicitYes()).toBe(true);
  });

  it("isExplicitYes is false when CI=true (env-only auto-detect does not count as explicit)", () => {
    process.env.CI = "true";
    expect(isExplicitYes()).toBe(false);
  });

  it("isNonInteractive is true on explicit yes", () => {
    expect(isNonInteractive({ yes: true })).toBe(true);
  });

  it("isNonInteractive is true when CI=true", () => {
    process.env.CI = "true";
    expect(isNonInteractive()).toBe(true);
  });

  it("isNonInteractive is true when CI=1", () => {
    process.env.CI = "1";
    expect(isNonInteractive()).toBe(true);
  });

  it("isNonInteractive is false when no signal is set", () => {
    expect(isNonInteractive()).toBe(false);
  });
});
