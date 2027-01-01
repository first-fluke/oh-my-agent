import * as fs from "node:fs";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import triggerConfig from "../../../.agents/hooks/core/triggers.json";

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
  isPersistentWorkflowActive,
  formatContext,
  discoverSkills,
  run,
} = await import("../../../.agents/hooks/core/skill-injector.ts");

const { claimForSession } = await import(
  "../../../.agents/hooks/core/session-once.ts"
);

const { normalizePromptInput } = await import(
  "../../../.agents/hooks/core/prompt-input.ts"
);

describe("skill-injector", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  afterEach(() => {
    vi.restoreAllMocks();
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

    it("keeps the boundary where a mixed trigger begins with ASCII", () => {
      const [api] = buildTriggerPatterns(["API 추가"]);
      expect(api?.test("주문 api 추가해줘")).toBe(true);
      expect(api?.test("OpenAPI 추가해줘")).toBe(false);
    });

    it("matches a trigger that ends in a sign", () => {
      const [pat] = buildTriggerPatterns(["TypeError:"]);
      expect(pat?.test("TypeError: x is not a function")).toBe(true);
      expect(pat?.test("Throw a TypeError when x is empty")).toBe(false);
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
      ["Since yesterday the checkout crashes with a 500.", "oma-debug"],
      ["저장 버튼을 누르면 에러가 나요", "oma-debug"],
      ["There is a bug in the date picker", "oma-debug"],
      ["Commit this and push it.", "oma-scm"],
      ["지금까지 바꾼 거 커밋하고 올려줘.", "oma-scm"],
      ["Look over my changes before I ship them.", "oma-qa"],
      ["배포하기 전에 바꾼 부분 한번 봐줘.", "oma-qa"],
      ["코드 리뷰해줘", "oma-qa"],
      ["Run a lighthouse audit on the start page.", "oma-qa"],
      ["이 요구사항을 작업 단위로 쪼개줘.", "oma-pm"],
      ["이 저장소에 비밀 키가 유출됐는지 확인해줘", "oma-security"],
      ["Are there security issues in this file?", "oma-security"],
      ["FastAPI 서비스에 로그 추가해줘", "oma-observability"],
      ["Set up Grafana Tempo for the traces", "oma-observability"],
      ["모놀리스를 서비스로 나눠야 할까?", "oma-architecture"],
      ["Add push notifications to the React Native app", "oma-mobile"],
      ["Look up the latest Next.js caching docs", "oma-search"],
      ["Build a Next.js page for the pricing.", "oma-frontend"],
      ["Make a short video about the release", "oma-video"],
      ["경쟁사 가격 조사해줘", "oma-market"],
      ["논문 초록 다듬어줘", "oma-academic-writing"],
      ["로그인하면 하얀 화면만 나와", "oma-debug"],
      ["After the login the page is blank", "oma-debug"],
      ["TypeError: Cannot read properties of undefined", "oma-debug"],
      ["회원가입 화면 만들어줘", "oma-frontend"],
      ["Build a settings page with a form", "oma-frontend"],
      ["Add an index for the orders table", "oma-db"],
      ["리뷰 부탁해", "oma-qa"],
      ["PR 하나 만들어서 올려줘", "oma-scm"],
      ["Draw an icon for the app", "oma-image"],
      ["아이콘 그려줘", "oma-image"],
      ["update README to match the new options", "oma-docs"],
      ["지난주에 뭐 했는지 알려줘", "oma-recap"],
      ["기획안 써줘", "oma-pm"],
    ])("recommends the owning skill for %s", (prompt, expected) => {
      expect(matchSkills(prompt, installedSkills, triggerConfig)[0]?.name).toBe(
        expected,
      );
    });

    it.each([
      ["설정 페이지 열면 앱이 죽어 원인 찾아줘", "oma-debug"],
      ["I need a hero picture of a lighthouse at dusk, 16:9.", "oma-image"],
      ["커밋 전에 린트 돌게 해줘", "oma-dev-workflow"],
      ["read this docx and list the headings", "oma-hwp"],
      ["report.xlsx 내용 정리해줘", "oma-hwp"],
      ["convert pptx to markdown", "oma-hwp"],
      ["이 파워포인트 읽어줘", "oma-hwp"],
      ["convert pptx", "oma-slide"],
    ])("recommends one skill only for %s", (prompt, expected) => {
      expect(
        matchSkills(prompt, installedSkills, triggerConfig).map(
          ({ name }) => name,
        ),
      ).toEqual([expected]);
    });

    it.each([
      "주문 테이블 몇 개야?",
      "이 앱 이름이 뭐야?",
      "내 작업 목록 보여줘",
      "Explain how markdown links work",
      "음성 메모 파일 이름만 바꿔줘",
      "이 노래 Tempo가 너무 빨라",
      "Next.js 앱에 구글 OIDC 로그인 붙여줘",
      "add a rum cake recipe page",
      "melt animation for the hero title",
      "The APM report from accounting is late",
      "IAM what I am, write a poem",
      "디버그 모드로 빌드해줘",
      "크레딧 차감 로직 바꿔줘",
      "회의록을 워드 파일로 만들어줘",
    ])("ignores generic nouns in %s", (prompt) => {
      expect(matchSkills(prompt, installedSkills, triggerConfig)).toEqual([]);
    });

    it.each([
      "도커 이미지 만들어줘",
      "도커이미지 생성해줘",
      "컨테이너 이미지를 뽑아줘",
      "베이스 이미지 생성해",
      "show the docker image of the service",
      "what is the size of the base image of this app",
    ])("asks for no picture in %s", (prompt) => {
      expect(
        matchSkills(prompt, installedSkills, triggerConfig).map(
          ({ name }) => name,
        ),
      ).not.toContain("oma-image");
    });

    it.each([
      "도커 로고 만들어줘",
      "블로그 표지 이미지 만들어줘",
      "도커 이미지 만들고 표지 이미지도 만들어줘",
      "make an image of a whale carrying containers",
      "create an image of docker's whale",
    ])("still asks for a picture in %s", (prompt) => {
      expect(
        matchSkills(prompt, installedSkills, triggerConfig).map(
          ({ name }) => name,
        ),
      ).toContain("oma-image");
    });

    it.each([
      [".deepsec 폴더 설정 확인해줘", "oma-security", ".deepsec"],
      ["check the .deepsec folder", "oma-security", ".deepsec"],
      ["report.pdf 요약해줘", "oma-pdf", ".pdf"],
      ["read the .pdf files", "oma-pdf", ".pdf"],
    ])("finds a trigger that begins with a dot in %s", (prompt, name, kw) => {
      expect(matchSkills(prompt, installedSkills, triggerConfig)[0]).toEqual(
        expect.objectContaining({ name, matchedTriggers: [kw] }),
      );
    });

    it.each([
      "a.deepsecond 값을 확인해줘",
      "the .pdfx format",
      "rename the field to deepsecond",
    ])("finds none inside a longer word in %s", (prompt) => {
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

    it("does not count a trigger that is part of a longer one", () => {
      const config = {
        skills: {
          "oma-search": { keywords: { en: ["the docs", "read the docs"] } },
          "oma-translation": { keywords: { en: ["docs"] } },
        },
      };
      expect(matchSkills("read the docs", [skillA, skillB], config)).toEqual([
        {
          name: "oma-search",
          relPath: skillA.relPath,
          score: 10,
          matchedTriggers: ["read the docs"],
        },
      ]);
      expect(
        matchSkills("read the docs, then docs", [skillA, skillB], config).map(
          ({ name }) => name,
        ),
      ).toEqual(["oma-search", "oma-translation"]);
    });

    it("puts the skill with the longer phrase first when the scores tie", () => {
      const config = {
        skills: {
          "oma-search": { keywords: { en: ["docs"] } },
          "oma-translation": { keywords: { en: ["translate strings"] } },
        },
      };
      expect(
        matchSkills(
          "translate strings in the docs",
          [skillA, skillB],
          config,
        ).map(({ name }) => name),
      ).toEqual(["oma-translation", "oma-search"]);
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

  describe("claimForSession", () => {
    const now = Date.now();
    const stored = (injected: string[], timestamp: number) =>
      (fs.readFileSync as unknown as ReturnType<typeof vi.fn>).mockReturnValue(
        JSON.stringify({ sessions: { "sess-1": { injected, timestamp } } }),
      );

    it("returns every key of a new session and records them", () => {
      stored([], now);
      expect(claimForSession("/repo", "sess-2", ["a", "b"], now)).toEqual([
        "a",
        "b",
      ]);
      const [, written] = vi.mocked(fs.writeFileSync).mock.calls[0] ?? [];
      expect(JSON.parse(String(written)).sessions["sess-2"]).toEqual({
        injected: ["a", "b"],
        timestamp: now,
      });
    });

    it("leaves out keys the session already holds", () => {
      stored(["a"], now - 1000);
      expect(claimForSession("/repo", "sess-1", ["a", "b"], now)).toEqual([
        "b",
      ]);
      expect(claimForSession("/repo", "sess-1", ["a"], now)).toEqual([]);
    });

    it("forgets a session after an hour", () => {
      stored(["a"], now - 2 * 60 * 60 * 1000);
      expect(claimForSession("/repo", "sess-1", ["a"], now)).toEqual(["a"]);
    });

    it("survives a corrupted state file", () => {
      (fs.readFileSync as unknown as ReturnType<typeof vi.fn>).mockReturnValue(
        "not json",
      );
      expect(claimForSession("/repo", "sess-1", ["a"], now)).toEqual(["a"]);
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
      (fs.existsSync as unknown as ReturnType<typeof vi.fn>).mockImplementation(
        (p: string) => !p.includes("workflows"),
      );
      (
        fs.readdirSync as unknown as ReturnType<typeof vi.fn>
      ).mockImplementation((_dir: string, options?: unknown) =>
        options ? [{ name: "oma-translation", isDirectory: () => true }] : [],
      );
      const prompt = "translate this page";
      const viaArray = await run(
        {
          kind: "prompt",
          prompt: normalizePromptInput([{ type: "text", text: prompt }]),
          cwd: "/repo",
        },
        ctx,
      );
      const viaString = await run(
        { kind: "prompt", prompt, cwd: "/repo" },
        ctx,
      );
      if (viaArray?.type !== "context") {
        throw new Error("expected a context result");
      }
      expect(viaArray.additionalContext).toContain(
        "[OMA SKILLS DETECTED: oma-translation]",
      );
      expect(viaArray).toEqual(viaString);
    });
  });
});
