import * as fs from "node:fs";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import triggerConfig from "../../.agents/hooks/core/triggers.json";

vi.mock("node:fs", () => ({
  readFileSync: vi.fn(),
  writeFileSync: vi.fn(),
  readdirSync: vi.fn(),
  existsSync: vi.fn(),
  mkdirSync: vi.fn(),
}));

const {
  buildTriggerPatterns,
  matchSkills,
  filterFreshMatches,
  isPersistentWorkflowActive,
  formatContext,
  escapeRegex,
  startsWithSlashCommand,
  stripCodeBlocks,
  discoverSkills,
  parseExplicitSlash,
  parseSkillFrontmatter,
  findClaudeSlashSkill,
  formatClaudeSlashSkillContext,
  run,
} = await import("../../.agents/hooks/core/skill-injector.ts");

const { normalizePromptInput } = await import(
  "../../.agents/hooks/core/prompt-input.ts"
);

describe("skill-injector", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  describe("escapeRegex", () => {
    it("escapes regex metacharacters", () => {
      expect(escapeRegex("a.b*c")).toBe("a\\.b\\*c");
      expect(escapeRegex("(group)")).toBe("\\(group\\)");
    });
  });

  describe("buildTriggerPatterns", () => {
    it("uses word boundaries for ASCII triggers", () => {
      const [pat] = buildTriggerPatterns(["search docs"]);
      expect(pat?.test("I want to search docs today")).toBe(true);
      expect(pat?.test("researchdocs")).toBe(false);
    });

    it("drops word boundaries for Korean triggers", () => {
      const [pat] = buildTriggerPatterns(["번역해줘"]);
      expect(pat?.test("이거 번역해줘요")).toBe(true);
    });

    it("drops word boundaries for non-ASCII triggers", () => {
      const [pat] = buildTriggerPatterns(["翻訳"]);
      expect(pat?.test("早く翻訳してほしい")).toBe(true);
    });

    it("keeps ASCII boundaries regardless of the project language (language: ko regression)", () => {
      // Boundaries used to be dropped for every trigger when `language` was
      // ko/ja/zh, so "review" matched "preview" in CJK projects.
      const [review] = buildTriggerPatterns(["review"]);
      expect(review?.test("preview 페이지 고쳐줘")).toBe(false);
      expect(review?.test("review 해줘")).toBe(true);
    });

    it("is case-insensitive", () => {
      const [pat] = buildTriggerPatterns(["React Component"]);
      expect(pat?.test("build a react component")).toBe(true);
    });
  });

  describe("matchSkills", () => {
    const skillA = {
      name: "oma-search",
      absolutePath: "/repo/.agents/skills/oma-search/SKILL.md",
      relPath: ".agents/skills/oma-search/SKILL.md",
    };
    const skillB = {
      name: "oma-translation",
      absolutePath: "/repo/.agents/skills/oma-translation/SKILL.md",
      relPath: ".agents/skills/oma-translation/SKILL.md",
    };

    const installedSkills = Object.keys(triggerConfig.skills).map((name) => ({
      name,
      absolutePath: `/repo/.agents/skills/${name}/SKILL.md`,
      relPath: `.agents/skills/${name}/SKILL.md`,
    }));

    it.each([
      ["주문 목록 화면 만들어줘", "oma-frontend"],
      ["주문 목록에 테이블 만들어줘", "oma-frontend"],
      ["주문 데이터테이블 만들어줘", "oma-frontend"],
      ["회원 탈퇴 API 만들어줘", "oma-backend"],
      ["주문 테이블에 인덱스 추가해줘", "oma-db"],
      ["결제 버튼 누르면 앱이 죽어", "oma-debug"],
      ["문서에서 깨진 링크 찾아줘", "oma-docs"],
      ["앱 홈 화면에 위젯 추가해줘", "oma-mobile"],
      ["요구사항을 작업 단위로 쪼개줘", "oma-pm"],
      ["이 PR 접근성 검토해줘", "oma-qa"],
      ["중복 로직을 함수로 추출해줘", "oma-refactor"],
      ["이 모듈 경계가 적절한지 봐줘", "oma-architecture"],
      ["관련 논문 찾아줘", "oma-scholar"],
      ["Please review landing page copy before launch", "oma-unslop"],
      ["이 랜딩 페이지 문구 검토 부탁해", "oma-unslop"],
      ["Terraform 플랜 검토해줘", "oma-tf-infra"],
    ])("recommends the owning skill for %s", (prompt, expected) => {
      expect(matchSkills(prompt, installedSkills, triggerConfig)[0]?.name).toBe(
        expected,
      );
    });

    it.each([
      "주문 테이블 몇 개야?",
      "이 앱 이름이 뭐야?",
      "내 작업 목록 보여줘",
      "Explain how markdown links work",
    ])("ignores generic nouns in %s", (prompt) => {
      expect(matchSkills(prompt, installedSkills, triggerConfig)).toEqual([]);
    });

    it("matches English triggers and scores by hit count", () => {
      const config = {
        skills: {
          "oma-search": {
            keywords: { en: ["search docs", "find library"] },
          },
          "oma-translation": {
            keywords: { en: ["translate strings"] },
          },
        },
      };
      const matches = matchSkills(
        "I want to search docs and find library references",
        [skillA, skillB],
        config,
      );
      expect(matches).toHaveLength(1);
      expect(matches[0]?.name).toBe("oma-search");
      expect(matches[0]?.score).toBe(20);
      expect(matches[0]?.matchedTriggers).toEqual([
        "search docs",
        "find library",
      ]);
    });

    it("merges multilingual triggers from triggers.json by language", () => {
      const config = {
        skills: {
          "oma-translation": {
            keywords: {
              "*": [],
              en: [],
              ko: ["번역해줘"],
            },
          },
        },
      };
      const matches = matchSkills("이거 번역해줘 빨리", [skillB], config);
      expect(matches).toHaveLength(1);
      expect(matches[0]?.matchedTriggers).toContain("번역해줘");
    });

    it("matches every language's triggers; config language plays no part (regression)", () => {
      // Triggers used to be gated by the config `language`, so a Korean
      // prompt in a `language: en` project never matched its own ko keywords.
      const config = {
        skills: {
          "oma-translation": {
            keywords: { "*": [], en: ["translate strings"], ko: ["번역해줘"] },
          },
        },
      };
      const matches = matchSkills("이거 번역해줘 빨리", [skillB], config);
      expect(matches).toHaveLength(1);
      expect(matches[0]?.matchedTriggers).toContain("번역해줘");
    });

    it("returns multiple skills sorted by score desc", () => {
      const config = {
        skills: {
          "oma-search": {
            keywords: { en: ["search docs", "find library"] },
          },
          "oma-translation": {
            keywords: { en: ["translate strings"] },
          },
        },
      };
      const multiHitPrompt = "search docs translate strings find library";
      const matches = matchSkills(multiHitPrompt, [skillA, skillB], config);
      expect(matches.map((m) => m.name)).toEqual([
        "oma-search",
        "oma-translation",
      ]);
      const [first, second] = matches;
      if (!first || !second) throw new Error("expected two matches");
      expect(first.score).toBeGreaterThan(second.score);
    });

    it("caps results at top 3", () => {
      const manySkills = Array.from({ length: 5 }, (_, i) => ({
        name: `oma-s${i}`,
        absolutePath: `/p/oma-s${i}/SKILL.md`,
        relPath: `.agents/skills/oma-s${i}/SKILL.md`,
      }));
      const config = {
        skills: Object.fromEntries(
          manySkills.map((s, i) => [
            s.name,
            { keywords: { en: [`trigger${i}`] } },
          ]),
        ),
      };
      const prompt = "trigger0 trigger1 trigger2 trigger3 trigger4";
      const matches = matchSkills(prompt, manySkills, config);
      expect(matches).toHaveLength(3);
    });

    it("returns empty when no triggers match", () => {
      const config = {
        skills: {
          "oma-search": { keywords: { en: ["search docs"] } },
        },
      };
      const matches = matchSkills("totally unrelated text", [skillA], config);
      expect(matches).toEqual([]);
    });

    it("skips skills with no triggers.json entry", () => {
      const config = { skills: {} };
      const matches = matchSkills("search docs please", [skillA], config);
      expect(matches).toEqual([]);
    });

    it("reuses compiled triggers across calls with the same config object", () => {
      const config = {
        skills: { "oma-search": { keywords: { en: ["search docs"] } } },
      };
      const first = matchSkills("search docs", [skillA], config);
      // Mutating the bank after the first call has no effect: the compiled
      // patterns for this config object are cached (the embedded config is
      // read-only, so per-prompt recompilation was pure overhead).
      config.skills["oma-search"].keywords.en = ["something else"];
      const second = matchSkills("search docs", [skillA], config);
      expect(second).toEqual(first);
    });
  });

  describe("filterFreshMatches", () => {
    const makeMatch = (name: string) => ({
      name,
      relPath: `.agents/skills/${name}/SKILL.md`,
      score: 10,
      matchedTriggers: ["x"],
    });

    it("returns all matches on fresh session", () => {
      (fs.existsSync as unknown as ReturnType<typeof vi.fn>).mockReturnValue(
        false,
      );
      const { fresh, nextState } = filterFreshMatches(
        [makeMatch("a"), makeMatch("b")],
        "/repo",
        "sess-1",
        Date.now(),
      );
      expect(fresh).toHaveLength(2);
      expect(nextState.sessions["sess-1"]?.injected).toHaveLength(2);
    });

    it("filters out skills already injected in session", () => {
      const now = Date.now();
      (fs.existsSync as unknown as ReturnType<typeof vi.fn>).mockReturnValue(
        true,
      );
      (fs.readFileSync as unknown as ReturnType<typeof vi.fn>).mockReturnValue(
        JSON.stringify({
          sessions: {
            "sess-1": {
              injected: [".agents/skills/a/SKILL.md"],
              timestamp: now - 1000,
            },
          },
        }),
      );
      const { fresh } = filterFreshMatches(
        [makeMatch("a"), makeMatch("b")],
        "/repo",
        "sess-1",
        now,
      );
      expect(fresh.map((m) => m.name)).toEqual(["b"]);
    });

    it("treats expired sessions as fresh", () => {
      const now = Date.now();
      const twoHoursAgo = now - 2 * 60 * 60 * 1000;
      (fs.existsSync as unknown as ReturnType<typeof vi.fn>).mockReturnValue(
        true,
      );
      (fs.readFileSync as unknown as ReturnType<typeof vi.fn>).mockReturnValue(
        JSON.stringify({
          sessions: {
            "sess-1": {
              injected: [".agents/skills/a/SKILL.md"],
              timestamp: twoHoursAgo,
            },
          },
        }),
      );
      const { fresh } = filterFreshMatches(
        [makeMatch("a")],
        "/repo",
        "sess-1",
        now,
      );
      expect(fresh).toHaveLength(1);
    });

    it("survives corrupted state file", () => {
      (fs.existsSync as unknown as ReturnType<typeof vi.fn>).mockReturnValue(
        true,
      );
      (fs.readFileSync as unknown as ReturnType<typeof vi.fn>).mockReturnValue(
        "not json",
      );
      const { fresh } = filterFreshMatches([makeMatch("a")], "/repo", "sess-1");
      expect(fresh).toHaveLength(1);
    });
  });

  describe("isPersistentWorkflowActive", () => {
    it("returns true when a workflow state file matches session", () => {
      (fs.existsSync as unknown as ReturnType<typeof vi.fn>).mockReturnValue(
        true,
      );
      (fs.readdirSync as unknown as ReturnType<typeof vi.fn>).mockReturnValue([
        "orchestrate-state-sess-1.json",
        "skill-sessions.json",
      ]);
      expect(isPersistentWorkflowActive("/repo", "sess-1")).toBe(true);
    });

    it("returns false when only skill-sessions.json exists", () => {
      (fs.existsSync as unknown as ReturnType<typeof vi.fn>).mockReturnValue(
        true,
      );
      (fs.readdirSync as unknown as ReturnType<typeof vi.fn>).mockReturnValue([
        "skill-sessions.json",
      ]);
      expect(isPersistentWorkflowActive("/repo", "sess-1")).toBe(false);
    });

    it("returns false when state file is for a different session", () => {
      (fs.existsSync as unknown as ReturnType<typeof vi.fn>).mockReturnValue(
        true,
      );
      (fs.readdirSync as unknown as ReturnType<typeof vi.fn>).mockReturnValue([
        "orchestrate-state-other-session.json",
      ]);
      expect(isPersistentWorkflowActive("/repo", "sess-1")).toBe(false);
    });

    it("returns false when state dir missing", () => {
      (fs.existsSync as unknown as ReturnType<typeof vi.fn>).mockReturnValue(
        false,
      );
      expect(isPersistentWorkflowActive("/repo", "sess-1")).toBe(false);
    });
  });

  describe("startsWithSlashCommand", () => {
    it("detects slash commands", () => {
      expect(startsWithSlashCommand("/search query")).toBe(true);
      expect(startsWithSlashCommand("  /oma-search ")).toBe(true);
      expect(startsWithSlashCommand("not a command")).toBe(false);
      expect(startsWithSlashCommand("/")).toBe(false);
    });
  });

  describe("stripCodeBlocks", () => {
    it("removes fenced code blocks", () => {
      const input = "before\n```ts\nconst x = 1;\n```\nafter";
      expect(stripCodeBlocks(input).includes("const x")).toBe(false);
    });

    it("removes inline code and quoted strings", () => {
      const input = 'use `backtick` and "quoted" text';
      const out = stripCodeBlocks(input);
      expect(out.includes("backtick")).toBe(false);
      expect(out.includes("quoted")).toBe(false);
    });
  });

  describe("formatContext", () => {
    it("emits OMA SKILLS DETECTED header and skill list", () => {
      const ctx = formatContext([
        {
          name: "oma-search",
          relPath: ".agents/skills/oma-search/SKILL.md",
          score: 10,
          matchedTriggers: ["search docs"],
        },
      ]);
      expect(ctx).toContain("[OMA SKILLS DETECTED: oma-search]");
      expect(ctx).toContain(".agents/skills/oma-search/SKILL.md");
      expect(ctx).not.toContain("search docs");
    });
  });

  describe("discoverSkills", () => {
    it("derives names from directory names and skips underscore dirs", () => {
      (fs.existsSync as unknown as ReturnType<typeof vi.fn>).mockImplementation(
        (p: string) => {
          const norm = p.replace(/\\/g, "/");
          return (
            norm.endsWith("/skills") ||
            norm.endsWith("/oma-search/SKILL.md") ||
            norm.endsWith("/oma-translation/SKILL.md")
          );
        },
      );
      (fs.readdirSync as unknown as ReturnType<typeof vi.fn>).mockReturnValue([
        { name: "_shared", isDirectory: () => true },
        { name: "oma-search", isDirectory: () => true },
        { name: "oma-translation", isDirectory: () => true },
        { name: "stray.txt", isDirectory: () => false },
      ]);
      (fs.readFileSync as unknown as ReturnType<typeof vi.fn>).mockReturnValue(
        "",
      );
      const skills = discoverSkills("/repo");
      expect(skills.map((s) => s.name).sort()).toEqual([
        "oma-search",
        "oma-translation",
      ]);
    });

    it("returns empty when skills dir missing", () => {
      (fs.existsSync as unknown as ReturnType<typeof vi.fn>).mockReturnValue(
        false,
      );
      expect(discoverSkills("/repo")).toEqual([]);
    });

    it("adds a global install's skills by absolute path; project shadows global", () => {
      (fs.existsSync as unknown as ReturnType<typeof vi.fn>).mockImplementation(
        (p: string) => {
          const norm = p.replace(/\\/g, "/");
          return (
            norm === "/repo/.agents/skills" ||
            norm === "/repo/.agents/skills/oma-search/SKILL.md" ||
            norm === "/home/.oma/.agents/skills" ||
            norm.startsWith("/home/.oma/.agents/skills/oma-")
          );
        },
      );
      (
        fs.readdirSync as unknown as ReturnType<typeof vi.fn>
      ).mockImplementation((dir: string) =>
        dir.replace(/\\/g, "/") === "/repo/.agents/skills"
          ? [{ name: "oma-search", isDirectory: () => true }]
          : [
              { name: "oma-search", isDirectory: () => true },
              {
                name: "oma-video",
                isDirectory: () => false,
                isSymbolicLink: () => true,
              },
            ],
      );
      const skills = discoverSkills("/repo", "/home/.oma");
      expect(
        skills.map((s) => [s.name, s.relPath.replace(/\\/g, "/")]),
      ).toEqual([
        ["oma-search", ".agents/skills/oma-search/SKILL.md"],
        ["oma-video", "/home/.oma/.agents/skills/oma-video/SKILL.md"],
      ]);
    });
  });

  describe("parseExplicitSlash", () => {
    it("extracts a leading slash command name", () => {
      expect(parseExplicitSlash("/ralph")).toBe("ralph");
      expect(parseExplicitSlash("  /oma-image generate cat")).toBe("oma-image");
    });

    it("extracts a slash command after whitespace anywhere in the prompt", () => {
      expect(parseExplicitSlash("플랜 B까지 하세요 /ralph")).toBe("ralph");
      expect(parseExplicitSlash("run /loop /foo")).toBe("loop");
    });

    it("ignores slashes in URLs and paths", () => {
      expect(parseExplicitSlash("see https://example.com/foo")).toBe(null);
      expect(parseExplicitSlash("path/to/file")).toBe(null);
    });

    it("returns null when no slash command is present", () => {
      expect(parseExplicitSlash("just regular text")).toBe(null);
      expect(parseExplicitSlash("")).toBe(null);
    });

    it("requires a name to start with a letter", () => {
      expect(parseExplicitSlash("/123abc")).toBe(null);
    });
  });

  describe("parseSkillFrontmatter", () => {
    it("parses scalar values, booleans, and quotes", () => {
      const content = [
        "---",
        "name: ralph",
        "description: Ralph loop",
        "disable-model-invocation: true",
        'aliases: "r"',
        "---",
        "",
        "# /ralph",
        "Body text.",
      ].join("\n");
      const { frontmatter, body } = parseSkillFrontmatter(content);
      expect(frontmatter.name).toBe("ralph");
      expect(frontmatter["disable-model-invocation"]).toBe(true);
      expect(frontmatter.aliases).toBe("r");
      expect(body.trim().startsWith("# /ralph")).toBe(true);
    });

    it("returns the whole content as body when no frontmatter", () => {
      const { frontmatter, body } = parseSkillFrontmatter("just body");
      expect(frontmatter).toEqual({});
      expect(body).toBe("just body");
    });
  });

  describe("findClaudeSlashSkill", () => {
    it("returns the skill when .claude/skills has disable-model-invocation: true", () => {
      const skillContent = [
        "---",
        "name: ralph",
        "disable-model-invocation: true",
        "---",
        "",
        "# /ralph",
        "Read and follow `.agents/workflows/ralph.md`.",
      ].join("\n");

      (fs.existsSync as unknown as ReturnType<typeof vi.fn>).mockImplementation(
        (p: string) =>
          p.replace(/\\/g, "/").endsWith("/.claude/skills/ralph/SKILL.md"),
      );
      (fs.readFileSync as unknown as ReturnType<typeof vi.fn>).mockReturnValue(
        skillContent,
      );

      const entry = findClaudeSlashSkill("ralph", "/repo");
      expect(entry).not.toBe(null);
      expect(entry?.name).toBe("ralph");
      expect(entry?.skillRelPath).toContain(".claude/skills/ralph/SKILL.md");
      expect(entry?.body).toContain("Read and follow");
    });

    it("returns null when frontmatter lacks disable-model-invocation", () => {
      (fs.existsSync as unknown as ReturnType<typeof vi.fn>).mockReturnValue(
        true,
      );
      (fs.readFileSync as unknown as ReturnType<typeof vi.fn>).mockReturnValue(
        "---\nname: foo\n---\n\nbody",
      );
      expect(findClaudeSlashSkill("foo", "/repo")).toBe(null);
    });

    it("returns null when SKILL.md is missing in both candidate paths", () => {
      (fs.existsSync as unknown as ReturnType<typeof vi.fn>).mockReturnValue(
        false,
      );
      expect(findClaudeSlashSkill("nope", "/repo")).toBe(null);
    });

    it("normalizes backslash paths to forward slashes (Windows)", () => {
      const skillContent =
        "---\nname: ralph\ndisable-model-invocation: true\n---\nbody";
      (fs.existsSync as unknown as ReturnType<typeof vi.fn>).mockReturnValue(
        true,
      );
      (fs.readFileSync as unknown as ReturnType<typeof vi.fn>).mockReturnValue(
        skillContent,
      );

      const entry = findClaudeSlashSkill("ralph", "C:\\repo");
      expect(entry?.skillRelPath).not.toContain("\\");
      expect(entry?.skillRelPath).toBe(".claude/skills/ralph/SKILL.md");
    });

    it("falls back to .agents/skills when .claude/skills lacks the skill", () => {
      const skillContent =
        "---\nname: shared\ndisable-model-invocation: true\n---\nshared body";
      (fs.existsSync as unknown as ReturnType<typeof vi.fn>).mockImplementation(
        (p: string) =>
          p.replace(/\\/g, "/").endsWith("/.agents/skills/shared/SKILL.md"),
      );
      (fs.readFileSync as unknown as ReturnType<typeof vi.fn>).mockReturnValue(
        skillContent,
      );

      const entry = findClaudeSlashSkill("shared", "/repo");
      expect(entry?.skillRelPath).toContain(".agents/skills/shared/SKILL.md");
    });
  });

  describe("formatClaudeSlashSkillContext", () => {
    it("emits the OMA SLASH SKILL INVOKED header and the SKILL.md body", () => {
      const ctx = formatClaudeSlashSkillContext({
        name: "ralph",
        skillRelPath: ".claude/skills/ralph/SKILL.md",
        body: "# /ralph\nRead and follow `.agents/workflows/ralph.md`.",
      });
      expect(ctx).toContain("[OMA SLASH SKILL INVOKED: ralph]");
      expect(ctx).toContain(".claude/skills/ralph/SKILL.md");
      expect(ctx).toContain("Read and follow `.agents/workflows/ralph.md`");
      expect(ctx).toContain("The user explicitly invoked /ralph.");
    });
  });

  // ── FINDING 1: ContentPart[] prompt normalization (Kimi Code CLI) ──
  // skill-injector's stdin read runs the raw `prompt` through
  // normalizePromptInput before delegating to run(). A Kimi ContentPart[]
  // payload must collapse to the same string a native string payload carries,
  // so detection/injection is identical across vendors.

  describe("relayed inter-agent messages are skipped", () => {
    const ctx = { vendor: "claude" as const, cwd: "/repo", sid: "sess-relay" };

    it("does not suggest skills for a relayed teammate report containing trigger words", async () => {
      (fs.existsSync as unknown as ReturnType<typeof vi.fn>).mockReturnValue(
        false,
      );
      const result = await run(
        {
          kind: "prompt",
          prompt:
            '<teammate-message teammate_id="x"># i18n report: translate the UI strings</teammate-message>',
          cwd: "/repo",
        },
        ctx,
      );
      expect(result).toBeNull();
    });
  });

  describe("normalizePromptInput (ContentPart[] payloads)", () => {
    it("collapses a Kimi ContentPart[] to the equivalent string", () => {
      expect(normalizePromptInput([{ type: "text", text: "/ralph" }])).toBe(
        "/ralph",
      );
    });

    it("passes a plain string through unchanged", () => {
      expect(normalizePromptInput("/ralph")).toBe("/ralph");
    });
  });

  describe("ContentPart[] payload drives the same injection as a string", () => {
    const ctx = { vendor: "claude" as const, cwd: "/repo", sid: "sess-1" };

    it("normalized ContentPart[] and the equivalent string yield identical run() results", async () => {
      const skillContent = [
        "---",
        "name: ralph",
        "disable-model-invocation: true",
        "---",
        "",
        "# /ralph",
        "Read and follow `.agents/workflows/ralph.md`.",
      ].join("\n");
      (fs.existsSync as unknown as ReturnType<typeof vi.fn>).mockImplementation(
        (p: string) =>
          p.replace(/\\/g, "/").endsWith("/.claude/skills/ralph/SKILL.md"),
      );
      (fs.readFileSync as unknown as ReturnType<typeof vi.fn>).mockReturnValue(
        skillContent,
      );

      const viaArray = await run(
        {
          kind: "prompt",
          prompt: normalizePromptInput([{ type: "text", text: "/ralph" }]),
          cwd: "/repo",
        },
        ctx,
      );
      const viaString = await run(
        { kind: "prompt", prompt: "/ralph", cwd: "/repo" },
        ctx,
      );
      if (viaArray?.type !== "context") {
        throw new Error("expected a context result");
      }
      expect(viaArray.additionalContext).toContain(
        "[OMA SLASH SKILL INVOKED: ralph]",
      );
      expect(viaArray).toEqual(viaString);
    });
  });
});
