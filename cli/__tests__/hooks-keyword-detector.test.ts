import * as fs from "node:fs";
import { join } from "node:path";
import {
  afterEach,
  assert,
  beforeEach,
  describe,
  expect,
  it,
  vi,
} from "vitest";

vi.mock("node:fs", () => ({
  existsSync: vi.fn(),
  mkdirSync: vi.fn(),
  readFileSync: vi.fn(),
  writeFileSync: vi.fn(),
  unlinkSync: vi.fn(),
  readdirSync: vi.fn(),
  // state-core.ts (reached via keyword-detector L1 activation) performs an
  // atomic write that fsyncs the file and parent dir. Without these the
  // activation throws and fail-opens, logging "L1 session activation failed".
  openSync: vi.fn(() => 0),
  closeSync: vi.fn(),
  fsyncSync: vi.fn(),
  renameSync: vi.fn(),
  statSync: vi.fn(),
  appendFileSync: vi.fn(),
}));

const {
  escapeRegex,
  buildPatterns,
  buildInformationalPatterns,
  isInformationalContext,
  isAnalyticalQuestion,
  isPastedContent,
  isTechnicalReference,
  stripCodeBlocks,
  stripSystemEchoes,
  startsWithSlashCommand,
  isDeactivationRequest,
  deactivateAllPersistentModes,
  DEACTIVATION_PHRASES,
  // Guard: relayed inter-agent messages
  isRelayedAgentMessage,
  // Task 3 — CLI invocation guard
  CLI_INVOCATION_AT_START,
  shouldSkipAllWorkflows,
  normalizeForMatching,
  run,
  collectLangEntries,
} = await import("../../.agents/hooks/core/keyword-detector.ts");

const { normalizePromptInput } = await import(
  "../../.agents/hooks/core/prompt-input.ts"
);

describe("keyword-detector", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  describe("escapeRegex", () => {
    it("should escape special regex characters", () => {
      expect(escapeRegex("foo.bar")).toBe("foo\\.bar");
      expect(escapeRegex("a+b*c?")).toBe("a\\+b\\*c\\?");
      expect(escapeRegex("(test)")).toBe("\\(test\\)");
      expect(escapeRegex("[abc]")).toBe("\\[abc\\]");
    });

    it("should not modify plain strings", () => {
      expect(escapeRegex("hello")).toBe("hello");
      expect(escapeRegex("workflow done")).toBe("workflow done");
    });
  });

  describe("buildPatterns", () => {
    it("should combine wildcard and language-specific keywords", () => {
      const keywords = {
        "*": ["orchestrate"],
        en: ["parallel"],
        ko: ["병렬 실행"],
      };
      const patterns = buildPatterns(keywords);
      // Should include *, en, and ko keywords
      expect(patterns).toHaveLength(3);
    });

    it("matches exactly the keyword, without its neighbours", () => {
      const [workMode] = buildPatterns({ "*": ["work mode"] });
      expect(workMode?.exec("이 버그 work mode로 고쳐줘")).toMatchObject({
        0: "work mode",
        index: 5,
      });
    });

    it("should not use word boundaries for non-ASCII (CJK) keywords", () => {
      const [debug] = buildPatterns({ ko: ["디버그"] });
      expect(debug?.test("재디버그해줘")).toBe(true);
    });

    it("keeps the boundary where a mixed keyword begins with ASCII", () => {
      const [workMode] = buildPatterns({ ko: ["work 모드"] });
      expect(workMode?.test("work 모드로 해줘")).toBe(true);
      expect(workMode?.test("network 모드로 바꿔줘")).toBe(false);
    });

    it("rejects hyphen-suffixed false positives (code-review-bot)", () => {
      const keywords = { "*": ["code-review"] };
      const patterns = buildPatterns(keywords);
      const re = patterns[0];
      expect(re?.test("please do a code-review")).toBe(true);
      expect(re?.test("code-review-bot ran")).toBe(false);
      expect(re?.test("code-review-cleanup")).toBe(false);
    });

    it("keeps ASCII boundaries regardless of the project language (language: ko regression)", () => {
      // The boundary choice used to be gated on `language: ko|ja|zh`, which
      // dropped the boundaries from every ASCII keyword in CJK projects.
      const [work] = buildPatterns({ "*": ["work"] });
      expect(work?.test("network 설정 고쳐줘")).toBe(false);
      expect(work?.test("fix the network timeout")).toBe(false);
      const [review] = buildPatterns({ "*": ["review"] });
      expect(review?.test("preview 페이지 레이아웃 고쳐줘")).toBe(false);
      const [plan] = buildPatterns({ "*": ["plan"] });
      expect(plan?.test("explanation 문구 수정해줘")).toBe(false);
      // A Hangul particle right after the keyword is still a boundary.
      const [ralph] = buildPatterns({ "*": ["ralph"] });
      expect(ralph?.test("ralph로 끝까지 해줘")).toBe(true);
    });
  });

  describe("normalizeForMatching (NFKC)", () => {
    it("collapses fullwidth Latin to ASCII", async () => {
      const { normalizeForMatching } = await import(
        "../../.agents/hooks/core/keyword-detector.ts"
      );
      expect(normalizeForMatching("ｐａｒａｌｌｅｌ")).toBe("parallel");
      expect(normalizeForMatching("ｏｒｃｈｅｓｔｒａｔｅ")).toBe(
        "orchestrate",
      );
    });

    it("preserves native CJK characters", async () => {
      const { normalizeForMatching } = await import(
        "../../.agents/hooks/core/keyword-detector.ts"
      );
      expect(normalizeForMatching("자동 실행")).toBe("자동 실행");
      expect(normalizeForMatching("オーケストレート")).toBe("オーケストレート");
      expect(normalizeForMatching("自动执行")).toBe("自动执行");
    });

    it("lowercases ASCII", async () => {
      const { normalizeForMatching } = await import(
        "../../.agents/hooks/core/keyword-detector.ts"
      );
      expect(normalizeForMatching("ORCHESTRATE")).toBe("orchestrate");
    });
  });

  // ── Task 3 — CLI Invocation Guard ───────────────────────────

  describe("CLI_INVOCATION_AT_START", () => {
    it("recognizes canonical resource actions without treating prose as a command", () => {
      for (const prompt of [
        'oma schedule create qa "brainstorm a feature"',
        "oma state emit decision.made",
        "oma model probe review-model",
        "oma skill eval --help",
        "oma hook run --vendor codex --event Stop",
      ])
        expect(CLI_INVOCATION_AT_START.test(prompt)).toBe(true);
      expect(
        CLI_INVOCATION_AT_START.test("oma schedule 설명을 brainstorm 해줘"),
      ).toBe(false);
    });
    // Positive cases — these prompts ARE CLI invocations and must match the regex
    it("matches: oma agent:spawn brainstorm", () => {
      expect(
        CLI_INVOCATION_AT_START.test('oma agent:spawn brainstorm "X"'),
      ).toBe(true);
    });

    it("does NOT match: 'omc auto' (omc is a separate harness, not an Oma host CLI)", () => {
      expect(CLI_INVOCATION_AT_START.test("omc auto")).toBe(false);
    });

    it("matches: cursor exec (host LLM CLI)", () => {
      expect(CLI_INVOCATION_AT_START.test("cursor exec --help")).toBe(true);
    });

    it("matches: /cursor:agent (slash form)", () => {
      expect(CLI_INVOCATION_AT_START.test("/cursor:agent")).toBe(true);
    });

    it("matches: claude agent test (explicit CLI verb)", () => {
      expect(CLI_INVOCATION_AT_START.test("claude agent test")).toBe(true);
    });

    it("matches: claude --help (flag-prefixed)", () => {
      expect(CLI_INVOCATION_AT_START.test("claude --help")).toBe(true);
    });

    it("does NOT match: claude code review (natural-language addressee)", () => {
      expect(CLI_INVOCATION_AT_START.test("claude code review")).toBe(false);
    });

    it("does NOT match: claude review this code", () => {
      expect(CLI_INVOCATION_AT_START.test("claude review this code")).toBe(
        false,
      );
    });

    it("does NOT match: codex output looks wrong", () => {
      expect(CLI_INVOCATION_AT_START.test("codex output looks wrong")).toBe(
        false,
      );
    });

    it("does NOT match: 'opencode run' (opencode is not an Oma vendor)", () => {
      expect(CLI_INVOCATION_AT_START.test("opencode run")).toBe(false);
    });

    it("matches: codex exec --workflow ralph", () => {
      expect(CLI_INVOCATION_AT_START.test("codex exec --workflow ralph")).toBe(
        true,
      );
    });

    it("matches: qwen run (host LLM CLI)", () => {
      expect(CLI_INVOCATION_AT_START.test("qwen run")).toBe(true);
    });

    it("matches: /qwen:agent (slash form)", () => {
      expect(CLI_INVOCATION_AT_START.test("/qwen:agent")).toBe(true);
    });

    it("matches: /oma:brainstorm (leading slash form)", () => {
      expect(CLI_INVOCATION_AT_START.test("/oma:brainstorm")).toBe(true);
    });

    it("does NOT match: 'omx spawn' (omx is a separate harness, not an Oma vendor)", () => {
      expect(CLI_INVOCATION_AT_START.test("omx spawn")).toBe(false);
    });

    it("does NOT match: 'omo run' (omo is a separate harness, not an Oma vendor)", () => {
      expect(CLI_INVOCATION_AT_START.test("omo run")).toBe(false);
    });

    // Negative cases: conversational usage of brand names must NOT match
    it("does NOT match: 'oma is cool' (conversational usage of project name)", () => {
      expect(CLI_INVOCATION_AT_START.test("oma is cool")).toBe(false);
    });

    it("does NOT match: 'omx looks great' (omx not in vendor list)", () => {
      expect(CLI_INVOCATION_AT_START.test("omx looks great")).toBe(false);
    });

    it("does NOT match: 'oma 프로젝트의 brainstorm 알려줘' (Korean conversational)", () => {
      expect(
        CLI_INVOCATION_AT_START.test("oma 프로젝트의 brainstorm 알려줘"),
      ).toBe(false);
    });

    // Negative cases — these prompts contain brand names mid-sentence and must NOT match
    it("does NOT match: brand appears mid-sentence (compare claude and codex)", () => {
      expect(
        CLI_INVOCATION_AT_START.test("compare claude and codex briefly"),
      ).toBe(false);
    });

    it("does NOT match: natural language starting with 'please'", () => {
      expect(
        CLI_INVOCATION_AT_START.test("please help me brainstorm a feature"),
      ).toBe(false);
    });

    it("does NOT match: plain keyword with no brand prefix", () => {
      expect(CLI_INVOCATION_AT_START.test("orchestrate the deployment")).toBe(
        false,
      );
    });

    it("does NOT match: partial brand prefix substring (omitted)", () => {
      // 'omaha' starts with 'oma' but the \b word-boundary stops it
      expect(CLI_INVOCATION_AT_START.test("omaha brainstorm")).toBe(false);
    });
  });

  describe("shouldSkipAllWorkflows", () => {
    it("returns true for oma CLI invocation", () => {
      expect(shouldSkipAllWorkflows('oma agent:spawn brainstorm "X"')).toBe(
        true,
      );
    });

    it("returns true for claude CLI invocation (verb-followed)", () => {
      expect(shouldSkipAllWorkflows("claude agent test")).toBe(true);
    });

    it("returns false for natural-language claude addressee", () => {
      expect(shouldSkipAllWorkflows("claude review this code")).toBe(false);
    });

    it("returns true for codex CLI invocation", () => {
      expect(shouldSkipAllWorkflows("codex exec --workflow ralph")).toBe(true);
    });

    it("returns true for qwen CLI invocation", () => {
      expect(shouldSkipAllWorkflows("qwen run")).toBe(true);
    });

    it("returns true for /oma:brainstorm slash form", () => {
      expect(shouldSkipAllWorkflows("/oma:brainstorm")).toBe(true);
    });

    it("returns false for natural language starting with 'please'", () => {
      expect(
        shouldSkipAllWorkflows("please help me brainstorm a feature"),
      ).toBe(false);
    });

    it("returns false when brand name appears mid-sentence", () => {
      expect(shouldSkipAllWorkflows("compare claude and codex briefly")).toBe(
        false,
      );
    });

    it("returns false for plain workflow keyword", () => {
      expect(shouldSkipAllWorkflows("ultrawork this task")).toBe(false);
    });
  });

  describe("CLI invocation guard — integration (matching loop)", () => {
    // Verify end-to-end: the matching loop skips workflow detection when the
    // cleaned prompt starts with a CLI brand, and fires normally otherwise.
    // We drive this through the exported helpers rather than spawning main().

    it("shouldSkipAllWorkflows blocks before patterns run — positive case", () => {
      // A prompt starting with 'oma' would match 'oma' in 'oma agent:spawn orchestrate'
      // but shouldSkipAllWorkflows must return true, preventing any trigger.
      const cleaned = normalizeForMatching("oma agent:spawn orchestrate");
      expect(shouldSkipAllWorkflows(cleaned)).toBe(true);
    });

    it("shouldSkipAllWorkflows does NOT block natural language — negative case", () => {
      // 'orchestrate the build system' starts with 'orchestrate', not a CLI brand.
      const cleaned = normalizeForMatching("orchestrate the build system");
      expect(shouldSkipAllWorkflows(cleaned)).toBe(false);
    });

    it("NFKC normalization does not prevent CLI brand detection", () => {
      // Fullwidth 'oma' would be collapsed by normalizeForMatching before the regex runs.
      // Note: ｏｍａ in fullwidth NFKC collapses to 'oma'.
      const cleaned = normalizeForMatching("ｏｍａ agent:spawn brainstorm");
      // After normalization the string starts with 'oma'
      expect(cleaned.startsWith("oma")).toBe(true);
      expect(shouldSkipAllWorkflows(cleaned)).toBe(true);
    });
  });

  describe("buildPatterns (cross-language banks)", () => {
    it("compiles every language's keywords regardless of config language", () => {
      // Regression: non-en banks used to be dropped for `language: en`
      // projects, silently disabling all localized triggers.
      const keywords = { fr: ["débogueur"] };
      const patterns = buildPatterns(keywords);
      expect(patterns).toHaveLength(1);
      expect(patterns[0]?.test("lance le débogueur")).toBe(true);
    });
  });

  describe("isInformationalContext", () => {
    const infoPatterns = [/\bwhat is\b/i, /\bexplain\b/i];

    it("should detect informational patterns near match", () => {
      const prompt = "what is orchestrate";
      expect(isInformationalContext(prompt, 8, infoPatterns)).toBe(true);
    });

    it("should not flag action prompts", () => {
      const prompt = "orchestrate the deployment";
      expect(isInformationalContext(prompt, 0, infoPatterns)).toBe(false);
    });

    it("should not flag requests ending with question mark", () => {
      const prompt = "can you orchestrate the deployment?";
      expect(isInformationalContext(prompt, 12, infoPatterns)).toBe(false);
    });

    it("should detect meta-discussion with 'keyword' near match", () => {
      const metaPatterns = [/\bkeyword\b/i, /키워드/i];
      const prompt = "keyword-detector가 orchestrate 키워드를 감지";
      const matchIndex = prompt.indexOf("orchestrate");
      expect(isInformationalContext(prompt, matchIndex, metaPatterns)).toBe(
        true,
      );
    });

    it("should detect meta-discussion with 'false positive' near match", () => {
      const metaPatterns = [/\bfalse positive\b/i];
      const prompt = "orchestrate false positive issue";
      expect(isInformationalContext(prompt, 0, metaPatterns)).toBe(true);
    });

    it("should not flag when meta terms are far from match", () => {
      const metaPatterns = [/\bkeyword\b/i];
      const padding = "x".repeat(200);
      const prompt = `keyword issue ${padding} orchestrate the deploy`;
      const matchIndex = prompt.indexOf("orchestrate");
      expect(isInformationalContext(prompt, matchIndex, metaPatterns)).toBe(
        false,
      );
    });
  });

  describe("stripCodeBlocks", () => {
    it("should remove fenced code blocks", () => {
      const text = "before ```code here``` after";
      expect(stripCodeBlocks(text)).toBe("before  after");
    });

    it("should remove inline code", () => {
      const text = "run `orchestrate` command";
      expect(stripCodeBlocks(text)).toBe("run  command");
    });

    it("should handle multiline code blocks", () => {
      const text = "before\n```\nconst x = 1;\n```\nafter";
      expect(stripCodeBlocks(text)).toBe("before\n\nafter");
    });

    it("should remove double-quoted strings", () => {
      const text = 'detected "orchestrate" keyword';
      expect(stripCodeBlocks(text)).toBe("detected  keyword");
    });

    it("should not strip across newlines", () => {
      const text = 'first "line\nsecond" line';
      expect(stripCodeBlocks(text)).toBe('first "line\nsecond" line');
    });
  });

  describe("stripSystemEchoes", () => {
    it("strips OMA workflow echo lines", () => {
      const text =
        "user question\n[OMA WORKFLOW: ULTRAWORK]\nUser intent matches the /ultrawork workflow.\nmore text";
      const result = stripSystemEchoes(text);
      expect(result).not.toMatch(/\[OMA WORKFLOW:/);
      expect(result).toContain("user question");
      expect(result).toContain("more text");
    });

    it("strips OMA persistent mode banner", () => {
      const text = "before\n[OMA PERSISTENT MODE: ULTRAWORK]\nafter";
      const result = stripSystemEchoes(text);
      expect(result).not.toMatch(/\[OMA PERSISTENT MODE:/);
    });

    it("strips Stop hook feedback lines", () => {
      const text =
        "Stop hook feedback:\nThe /ultrawork workflow is still active (reinforcement 1/5).\nuser typed something";
      const result = stripSystemEchoes(text);
      expect(result).not.toMatch(/Stop hook/);
      expect(result).not.toMatch(/workflow is still active/);
      expect(result).toContain("user typed something");
    });

    it("strips MAGIC KEYWORD echo from omc-style paste-back", () => {
      const text = "context: [MAGIC KEYWORD: AUTOPILOT] details";
      const result = stripSystemEchoes(text);
      expect(result).not.toMatch(/MAGIC KEYWORD/);
    });

    it("strips OMA AGENT HINT lines", () => {
      const text = "request body\n[OMA AGENT HINT: backend]\nresponse body";
      const result = stripSystemEchoes(text);
      expect(result).not.toMatch(/AGENT HINT/);
      expect(result).toContain("request body");
      expect(result).toContain("response body");
    });

    it("preserves text without echo blocks", () => {
      const text = "plain user prompt about something";
      expect(stripSystemEchoes(text)).toBe(text);
    });
  });

  describe("isInformationalContext (universal section)", () => {
    it("treats Korean meta-discussion as informational under lang=en", () => {
      const trigger = "ultrawork";
      const prompt = `그럼 우리도 그냥 키워드 나오면 ${trigger} 트리거 해주면 되는거네요?`;
      const matchIndex = prompt.indexOf(trigger);
      // Manually construct universal-only patterns to mirror what
      // buildInformationalPatterns produces with lang="en".
      const universalMeta = ["트리거", "키워드", "키워드 나오면"].map(
        (p) => new RegExp(p, "i"),
      );
      expect(isInformationalContext(prompt, matchIndex, universalMeta)).toBe(
        true,
      );
    });
  });

  describe("ralph false-positive regression (AS-IS vs TO-BE)", () => {
    // These three prompts arose during a live discussion *about* ralph (not a
    // request to run it). The original keyword detector would have flagged
    // them as workflow activations (false positive) — see the AS-IS block.
    // The TO-BE block proves the patched patterns now suppress them.

    // Frozen snapshot of informationalPatterns.ko BEFORE this fix
    // (.agents/hooks/core/triggers.json, ko array as of pre-patch).
    const PRE_FIX_KO_INFORMATIONAL = [
      "뭐야",
      "뭐임",
      "무엇",
      "어떻게",
      "설명해",
      "알려줘",
      "키워드",
      "감지",
      "오탐",
      "트리거",
      "발동",
      "메타",
      "트리거하면",
      "트리거 해주면",
      "트리거해야",
      "키워드 나오면",
      "왜 만들",
      "어떻게 만들",
      "어떨까",
      "하면 좋을",
      "한다면",
      "할까요",
    ].map((p) => new RegExp(p, "i"));

    // Frozen snapshot of post-fix informationalPatterns.ko additions
    // (kept inline so the contract survives later config edits).
    const POST_FIX_KO_INFORMATIONAL = [
      ...PRE_FIX_KO_INFORMATIONAL,
      ...[
        "보강할",
        "에 대해",
        "에 대한",
        // "한번 봐" was removed from the live config: it is a substring of the
        // review keyword "한번 봐줘", so it silently suppressed every genuine
        // Korean review request. The meta-discussion prompt it targeted stays
        // covered by "깊게 봐" and "코드를 한번" (see regression block below).
        "깊게 봐",
        "코드를 한번",
        "그 워크플로우",
        "이 워크플로우",
        "워크플로우 자체",
      ].map((p) => new RegExp(p, "i")),
    ];

    // Frozen snapshot of QUESTION_PATTERNS that existed BEFORE this fix
    // (keyword-detector.ts, evaluated against first line of the prompt).
    const PRE_FIX_QUESTION_PATTERNS: RegExp[] = [
      /^.*참고할/,
      /^.*비교해/,
      /^.*분석해/,
      /^.*있냐/,
      /^.*있나\?/,
      /^.*있는지/,
      /^.*있을까/,
      /^.*볼만한/,
      /^.*쓸만한/,
      /^.*뭐가\s*있/,
      /^.*어떤\s*(게|것|거)\s*있/,
      /^.*차이가?\s*뭐/,
      /^.*\bis there\b/i,
      /^.*\bare there\b/i,
      /^.*\banything worth\b/i,
      /^.*\bwhat.*(feature|difference|reference)/i,
      /^.*\bcompare\b/i,
    ];

    function preFixAnalytical(prompt: string): boolean {
      const firstLine = (prompt.split("\n")[0] ?? "").trim();
      return PRE_FIX_QUESTION_PATTERNS.some((p) => p.test(firstLine));
    }

    const cases: Array<{ name: string; prompt: string; keyword: string }> = [
      {
        name: "discussion via '보강할게 있음?'",
        prompt: "그럼 oma ralph 에 보강할게 있음?",
        keyword: "ralph",
      },
      {
        name: "discussion via '코드를 한번 깊게 봐'",
        prompt: "그 랄프 코드를 한번 깊게 봐볼래?",
        keyword: "랄프",
      },
      {
        name: "discussion via '그것도 ... 분석도'",
        prompt: "그것도 막고 랄프 분석도 해야겠네요",
        keyword: "랄프",
      },
    ];

    for (const { name, prompt, keyword } of cases) {
      it(`[AS-IS] would have triggered: ${name}`, () => {
        const matchIndex = prompt.indexOf(keyword);
        // Pre-fix: neither layer suppresses → ralph would activate.
        expect(
          isInformationalContext(prompt, matchIndex, PRE_FIX_KO_INFORMATIONAL),
        ).toBe(false);
        expect(preFixAnalytical(prompt)).toBe(false);
      });

      it(`[TO-BE] now suppressed: ${name}`, () => {
        const matchIndex = prompt.indexOf(keyword);
        // Post-fix: at least one of the two layers must suppress.
        const blockedByWindow = isInformationalContext(
          prompt,
          matchIndex,
          POST_FIX_KO_INFORMATIONAL,
        );
        const blockedByFirstLine = isAnalyticalQuestion(prompt);
        expect(blockedByWindow || blockedByFirstLine).toBe(true);
      });
    }

    // Regression for the "한번 봐" over-suppression: the informational pattern
    // was a substring of review's own "한번 봐줘" keyword, so genuine Korean
    // review requests were silently suppressed.
    it("does not suppress a genuine '한번 봐줘' review request", () => {
      const prompt = "이 PR 한번 봐줘";
      const matchIndex = prompt.indexOf("한번 봐줘");
      const blockedByWindow = isInformationalContext(
        prompt,
        matchIndex,
        POST_FIX_KO_INFORMATIONAL,
      );
      expect(blockedByWindow).toBe(false);
      expect(isAnalyticalQuestion(prompt)).toBe(false);
    });

    it("still suppresses the meta-discussion prompt without '한번 봐'", () => {
      const prompt = "그 랄프 코드를 한번 깊게 봐볼래?";
      const matchIndex = prompt.indexOf("랄프");
      expect(
        isInformationalContext(prompt, matchIndex, POST_FIX_KO_INFORMATIONAL),
      ).toBe(true);
    });

    // Prompts that genuinely request the ralph workflow must NOT be
    // suppressed. Both layers must let them through.
    it.each(["랄프로 끝까지 해줘", "ralph this task", "멈추지말고 끝까지 해"])(
      "[TO-BE] still allows the genuine ralph request %s to trigger",
      (prompt) => {
        expect(isAnalyticalQuestion(prompt)).toBe(false);
        const keyword = prompt.includes("랄프")
          ? "랄프"
          : prompt.includes("ralph")
            ? "ralph"
            : prompt;
        const matchIndex = prompt.indexOf(keyword);
        expect(matchIndex).toBeGreaterThanOrEqual(0);
        expect(
          isInformationalContext(prompt, matchIndex, POST_FIX_KO_INFORMATIONAL),
        ).toBe(false);
      },
    );
  });

  describe("meta-discussion false-positive regression (ultrawork/ralph)", () => {
    // Live incident: a multi-turn discussion ABOUT the ultrawork/ralph
    // workflows repeatedly activated those persistent workflows. Root cause:
    // a workflow-name keyword is matched as a bare substring, with no
    // distinction between "run ultrawork" and "why is ultrawork designed
    // this way". Two ROOT-CAUSE fixes (no per-incident word lists):
    //   RC1 — grammatical interrogative detection (isAnalyticalQuestion):
    //         a first line that leads with an interrogative AND ends with '?'
    //         is a question about a topic, not a command.
    //   RC2 — the position guard (isPastedContent) is computed on the
    //         ORIGINAL prompt, not the content-stripped text, which
    //         stripCodeBlocks shrinks (pulling deep keywords under the limit).

    // RC1 — grammatical interrogative: questions naming a workflow are
    // suppressed regardless of topic words.
    const questionDiscussions = [
      "그리고 max_iterations = 5 (ralph 안전장치). 이걸 왜 지멋대로 설계하는거지?",
      "왜 ralph 가 자꾸 트리거되는거야?",
      "ralph랑 ultrawork 차이가 뭐야?",
      "why is ultrawork triggering here?",
      "what's wrong with the ralph workflow?",
    ];
    for (const prompt of questionDiscussions) {
      it(`RC1 suppresses interrogative discussion: ${prompt.slice(0, 26)}…`, () => {
        expect(isAnalyticalQuestion(prompt), prompt).toBe(true);
      });
    }

    it("RC1 does NOT fire on commands that merely contain '?' mid-prompt", () => {
      // A leading question followed by a real command must still activate:
      // the first line does not END with '?'.
      expect(
        isAnalyticalQuestion("왜 안 고쳐져? ultrawork로 끝까지 고쳐줘"),
      ).toBe(false);
    });

    it("RC2 suppresses a long declarative discussion via ORIGINAL position", () => {
      // Faithful long meta-discussion: the keyword sits genuinely deep
      // (>200 chars) in the user's prompt, but quoted/code spans before it
      // get stripped, shrinking the text and pulling the keyword forward.
      const longDiscussion =
        '핵심부터: **prose로 쓰인 워크플로우는 본질적으로 "권고"라 에이전트가 ' +
        "합리화로 우회할 수 있습니다.** 그래서 방어는 ① 행동 규칙으로 우회를 " +
        '"막고", ② 기계적/검증가능 장치로 우회를 "탐지·차단"하는 두 축으로 ' +
        '가야 합니다.\n## 1. 가장 강력 — "이탈 전 강제 질문" 룰\n이번 실패의 ' +
        '본질은 *"환경이 불안정하다 → 내가 워크플로우를 축약한다"* 였습니다. ' +
        "이걸 봉쇄하는 룰을 `CLAUDE.md` 또는 ralph/ultrawork 문서 최상단에 명시.";

      const origIdx = normalizeForMatching(longDiscussion).indexOf("ralph");
      const cleanedIdx = normalizeForMatching(
        stripSystemEchoes(stripCodeBlocks(longDiscussion)),
      ).indexOf("ralph");

      // The bug: stripping pulls the keyword forward, past the 200 limit.
      expect(origIdx).toBeGreaterThan(200);
      expect(cleanedIdx).toBeLessThan(origIdx);
      expect(cleanedIdx).toBeLessThan(200); // would have leaked pre-fix

      // Post-fix run() evaluates the ORIGINAL position → suppressed.
      expect(isPastedContent(origIdx)).toBe(true);
      // Pre-fix behaviour (cleaned index) would NOT have suppressed it.
      expect(isPastedContent(cleanedIdx)).toBe(false);
    });

    // Real run requests put the workflow keyword near the START (command
    // position) and are not interrogative — neither RC1 nor RC2 fires.
    it.each([
      "랄프로 끝까지 해줘",
      "ralph this task",
      "ultrawork로 로그인 기능 구현해줘",
      "ulw 이 버그 끝까지 고쳐줘",
      "왜 안 고쳐져? ultrawork로 끝까지 고쳐줘",
      "정리해서 ultrawork로 리팩토링 해줘",
      "ralph 돌려서 테스트 다 통과시켜",
      "ultrawork 시작",
      "이거 ralph로 끝까지 해줘",
    ])("still allows the genuine persistent-workflow request %s", (prompt) => {
      expect(isAnalyticalQuestion(prompt), prompt).toBe(false);
      const orig = normalizeForMatching(prompt);
      const hits = ["ultrawork", "ralph", "ulw", "랄프"]
        .map((kw) => ({ kw, idx: orig.indexOf(kw) }))
        .filter(({ idx }) => idx >= 0);
      expect(hits.length, prompt).toBeGreaterThan(0);
      const suppressed = hits
        .filter(({ idx }) => isPastedContent(idx))
        .map(({ kw }) => kw);
      expect(suppressed, prompt).toEqual([]);
    });
  });

  describe("RC3 — technical-reference false-positive regression (ralph)", () => {
    // Live incident: a session DEVELOPING the ralph workflow (editing
    // ralph.md, adding `oma ralph:verify`) re-triggered ralph persistent mode
    // on every prompt that named those artifacts in plain text. Root cause:
    // a workflow keyword inside a compound technical token (CLI subcommand,
    // filename, path segment) is a reference to an artifact, not a request to
    // run the workflow — but the word-boundary patterns treat ':', '.', '/'
    // as boundaries, so `ralph:verify` and `ralph.md` matched like prose.

    const [ralph] = buildPatterns({ "*": ["ralph"] });

    function findMatch(text: string): { index: number; matchText: string } {
      const m = ralph?.exec(text);
      if (!m) throw new Error(`no ralph match in: ${text}`);
      return { index: m.index, matchText: m[0] };
    }

    const technical = [
      "확장해서 oma ralph:verify 같은 결정적 CLI 명령으로 내리세요",
      "ralph.md 수정해줘",
      "ralph.exec-tier 체크포인트를 등록해야 해요",
      ".agents/workflows/ralph 파일 구조를 바꾸자",
    ];
    for (const prompt of technical) {
      it(`suppresses technical reference: ${prompt.slice(0, 32)}…`, () => {
        const { index, matchText } = findMatch(prompt);
        expect(isTechnicalReference(prompt, index, matchText), prompt).toBe(
          true,
        );
      });
    }

    const genuine = [
      "ralph 돌려서 테스트 다 통과시켜", // plain keyword + space
      "run ralph.", // sentence-ending period is not a file extension
      "ralph: do this until done", // colon followed by space is prose
      "이거 ralph로 끝까지 해줘", // CJK particle after keyword
      "run /ralph now", // mid-text slash invocation (space before /)
    ];
    for (const prompt of genuine) {
      it(`still allows genuine request: ${prompt.slice(0, 32)}…`, () => {
        const { index, matchText } = findMatch(prompt);
        expect(isTechnicalReference(prompt, index, matchText), prompt).toBe(
          false,
        );
      });
    }

    it("[live incident] dev-work prompt is suppressed by RC3 + informational window", () => {
      // Faithful reproduction of the prompt that re-triggered ralph
      // (2026-06-09T22:57Z): first keyword occurrence is "ralph 아티팩트",
      // which RC3 alone cannot catch (plain space after the keyword) — the
      // informational window must catch it via 아티팩트; the second
      // occurrence (ralph:verify) is caught by RC3.
      const prompt =
        "우선순위: 높음, 항목: prose 규율 → 기계적 강제로 이동. " +
        "oma state:verify가 좋은 방향이니 확장해서 ralph 아티팩트 체크(Step 1.3) " +
        "같은 것도 oma ralph:verify 같은 결정적 CLI 명령으로 내리세요";

      const postFixInfo = ["아티팩트", "고도화", "artifact"].map(
        (p) => new RegExp(p, "i"),
      );

      const first = findMatch(prompt);
      expect(isTechnicalReference(prompt, first.index, first.matchText)).toBe(
        false,
      );
      expect(isInformationalContext(prompt, first.index, postFixInfo)).toBe(
        true,
      );

      const secondIdx = prompt.indexOf("ralph:verify");
      expect(isTechnicalReference(prompt, secondIdx, "ralph")).toBe(true);
    });

    it("hyphenated tokens never match at the pattern level (ralph-state)", () => {
      // The word-boundary regex excludes '-' so `ralph-state-*.json` cannot
      // match at all — no RC3 needed for hyphen compounds.
      expect(ralph?.test("rm .agents/state/ralph-state-5666c801.json")).toBe(
        false,
      );
    });

    it("[live incident] enhancement request is suppressed via 고도화", () => {
      const prompt = "ralph 를 고도화할 부분이 있는지 확인해줘";
      const postFixInfo = ["아티팩트", "고도화"].map((p) => new RegExp(p, "i"));
      const { index } = findMatch(prompt);
      expect(isInformationalContext(prompt, index, postFixInfo)).toBe(true);
    });
  });

  describe("RC4 — informational patterns must not be gated by config language", () => {
    // Live incident root cause: every prior ko suppression pattern (보강할,
    // 에 대해, 아티팩트, …) was silently DEAD in projects configured with
    // `language: en` (this repo included), because buildInformationalPatterns
    // only loaded `*` + en + configLang. Users prompt in whichever language
    // they think in — the config `language` controls the response language,
    // not the prompt language. Suppression patterns are now merged across all
    // languages: a Korean pattern can only ever match Korean text, so
    // cross-language loading cannot over-suppress.
    const rawPatterns = {
      "*": ["artifact"],
      en: ["what is"],
      ko: ["아티팩트", "고도화"],
      ja: ["とは"],
    };
    const config = {
      informationalPatterns: rawPatterns,
    } as unknown as Parameters<typeof buildInformationalPatterns>[0];

    it("[AS-IS] config-language gating dropped ko patterns under language:en", () => {
      // Frozen pre-fix behaviour: `*` + en only (lang === "en").
      const preFix = [...rawPatterns["*"], ...rawPatterns.en].map(
        (p) => new RegExp(escapeRegex(p), "i"),
      );
      const prompt = "확장해서 ralph 아티팩트 체크 같은 것도 만들어줘";
      const idx = prompt.indexOf("ralph");
      expect(isInformationalContext(prompt, idx, preFix)).toBe(false); // leaked
    });

    it("[TO-BE] all-language merge suppresses Korean dev-context under language:en", () => {
      const patterns = buildInformationalPatterns(config);
      const prompt = "확장해서 ralph 아티팩트 체크 같은 것도 만들어줘";
      const idx = prompt.indexOf("ralph");
      expect(isInformationalContext(prompt, idx, patterns)).toBe(true);
    });

    it("[TO-BE] cross-language load does not suppress unrelated prompts", () => {
      const patterns = buildInformationalPatterns(config);
      const prompt = "ralph 돌려서 테스트 다 통과시켜";
      const idx = prompt.indexOf("ralph");
      expect(isInformationalContext(prompt, idx, patterns)).toBe(false);
    });
  });

  describe("startsWithSlashCommand", () => {
    it("should detect slash commands", () => {
      expect(startsWithSlashCommand("/orchestrate")).toBe(true);
      expect(startsWithSlashCommand("/scm")).toBe(true);
      expect(startsWithSlashCommand("  /debug something")).toBe(true);
    });

    it("should not match non-commands", () => {
      expect(startsWithSlashCommand("run orchestrate")).toBe(false);
      expect(startsWithSlashCommand("// comment")).toBe(false);
      expect(startsWithSlashCommand("")).toBe(false);
    });
  });

  describe("isDeactivationRequest", () => {
    it("should detect English deactivation phrases", () => {
      expect(isDeactivationRequest("workflow done")).toBe(true);
      expect(isDeactivationRequest("workflow complete")).toBe(true);
      expect(isDeactivationRequest("workflow finished")).toBe(true);
    });

    it("should detect Korean deactivation phrases", () => {
      expect(isDeactivationRequest("워크플로우 완료")).toBe(true);
      expect(isDeactivationRequest("워크플로우 종료")).toBe(true);
      expect(isDeactivationRequest("워크플로우 끝")).toBe(true);
    });

    it("should detect Japanese deactivation phrases", () => {
      expect(isDeactivationRequest("ワークフロー完了")).toBe(true);
      expect(isDeactivationRequest("ワークフロー終了")).toBe(true);
    });

    it("should detect Chinese deactivation phrases", () => {
      expect(isDeactivationRequest("工作流完成")).toBe(true);
      expect(isDeactivationRequest("工作流结束")).toBe(true);
    });

    it("should be case insensitive", () => {
      expect(isDeactivationRequest("Workflow Done")).toBe(true);
      expect(isDeactivationRequest("WORKFLOW DONE")).toBe(true);
    });

    it("ends the workflow for the words people stop with", () => {
      const missed = [
        "stop",
        "STOP!!",
        "please stop",
        "stop, cancel the workflow",
        "cancel it",
        "that's enough",
        "stop ultrawork",
        "exit work mode",
        "could you stop please?",
        "workflow done, thanks",
        "그만",
        "그만해",
        "그만해 취소",
        "이제 그만하자",
        "취소",
        "중단해줘",
        "여기서 멈춰",
        "ultrawork 꺼줘",
        "work 모드 종료해줘",
        "그만해줄래?",
        "좋아, 워크플로우 완료",
        "やめて",
        "ワークフローを終了して",
        "停止",
        "取消工作流",
        "cancela el flujo",
        "arrête tout",
        "beende den workflow",
        "cancele o fluxo",
        "останови это",
        "stop ermee",
        "zatrzymaj to",
      ].filter((prompt) => !isDeactivationRequest(prompt));
      expect(missed).toEqual([]);
    });

    it("leaves the workflow on when the message asks for something else", () => {
      const ended = [
        "run the workflow",
        "워크플로우 실행",
        "hello world",
        "Stop the dev server",
        "stop the server and commit",
        "Add a stop button",
        "cancel the subscription endpoint",
        "When the approval workflow completes, send a mail",
        "The workflow completed successfully",
        "Is the workflow done?",
        "don't stop",
        "never stop until tests pass",
        "finish the workflow",
        "취소 버튼 추가해줘",
        "개발 서버를 멈춰줘",
        "워크플로우 완료 화면을 추가해줘",
        "멈추지 마",
        "이거 취소하지 마",
        "알림 꺼줘",
        "이제 작업 끝까지 다 해줘",
        "停止ボタンを追加して",
        "不要停",
        "取消按钮不工作",
        "no pares",
        "nicht aufhören",
        "",
        "ultrawork",
        `stop ${"stop ".repeat(50)}`,
      ].filter((prompt) => isDeactivationRequest(prompt));
      expect(ended).toEqual([]);
    });

    it("detects every language's phrases regardless of config language", () => {
      // Regression: phrases used to be gated by the config `language`, which
      // silently disabled e.g. Korean deactivation for `language: en` projects.
      expect(isDeactivationRequest("워크플로우 완료")).toBe(true);
      expect(isDeactivationRequest("flujo completado")).toBe(true);
      expect(isDeactivationRequest("workflow abgeschlossen")).toBe(true);
    });
  });

  describe("deactivateAllPersistentModes", () => {
    it("should delete session-scoped state files matching sessionId", () => {
      (fs.existsSync as unknown as ReturnType<typeof vi.fn>).mockReturnValue(
        true,
      );
      (fs.readdirSync as unknown as ReturnType<typeof vi.fn>).mockReturnValue([
        "orchestrate-state-sess1.json",
        "ralph-state-sess1.json",
        "work-state-sess2.json",
      ]);

      deactivateAllPersistentModes("/tmp/project", "sess1");

      expect(fs.unlinkSync).toHaveBeenCalledTimes(2);
      expect(fs.unlinkSync).toHaveBeenCalledWith(
        join(
          "/tmp/project",
          ".agents",
          "state",
          "orchestrate-state-sess1.json",
        ),
      );
      expect(fs.unlinkSync).toHaveBeenCalledWith(
        join("/tmp/project", ".agents", "state", "ralph-state-sess1.json"),
      );
    });

    it("should skip non-state files", () => {
      (fs.existsSync as unknown as ReturnType<typeof vi.fn>).mockReturnValue(
        true,
      );
      (fs.readdirSync as unknown as ReturnType<typeof vi.fn>).mockReturnValue([
        "orchestrate-state-sess1.json",
        "other-file.txt",
        ".gitkeep",
      ]);

      deactivateAllPersistentModes("/tmp/project", "sess1");

      expect(fs.unlinkSync).toHaveBeenCalledTimes(1);
      expect(fs.unlinkSync).toHaveBeenCalledWith(
        join(
          "/tmp/project",
          ".agents",
          "state",
          "orchestrate-state-sess1.json",
        ),
      );
    });

    it("should do nothing if state directory does not exist", () => {
      (fs.existsSync as unknown as ReturnType<typeof vi.fn>).mockReturnValue(
        false,
      );

      deactivateAllPersistentModes("/tmp/project", "sess1");

      expect(fs.readdirSync).not.toHaveBeenCalled();
      expect(fs.unlinkSync).not.toHaveBeenCalled();
    });

    it("should handle errors gracefully", () => {
      (fs.existsSync as unknown as ReturnType<typeof vi.fn>).mockReturnValue(
        true,
      );
      (
        fs.readdirSync as unknown as ReturnType<typeof vi.fn>
      ).mockImplementation(() => {
        throw new Error("permission denied");
      });

      expect(() =>
        deactivateAllPersistentModes("/tmp/project", "sess1"),
      ).not.toThrow();
    });
  });

  describe("DEACTIVATION_PHRASES", () => {
    it("should have English phrases", () => {
      expect(DEACTIVATION_PHRASES.en).toBeDefined();
      expect(DEACTIVATION_PHRASES.en?.length).toBeGreaterThan(0);
    });

    it("should have Korean phrases", () => {
      expect(DEACTIVATION_PHRASES.ko).toBeDefined();
      expect(DEACTIVATION_PHRASES.ko?.length).toBeGreaterThan(0);
    });

    it.each(["en", "ko", "ja", "zh", "es", "fr", "de", "pt", "ru", "nl", "pl"])(
      "should cover the supported language %s",
      (lang) => {
        expect(DEACTIVATION_PHRASES[lang]).toBeDefined();
        expect(DEACTIVATION_PHRASES[lang]?.length).toBeGreaterThan(0);
      },
    );
  });

  // ── Guard 2: Code-block keyword skip ─────────────────────────
  // stripCodeBlocks is already tested above. These tests verify the composite
  // behavior — keywords inside code blocks must NOT survive stripping.

  describe("Guard 2 — code-block keyword composite scenarios", () => {
    it("triple-backtick fence strips ultrawork keyword", () => {
      const raw = "agent writes ```\nultrawork keywords here\n``` in a block";
      const stripped = stripCodeBlocks(raw);
      expect(stripped).not.toMatch(/ultrawork/);
    });

    it("inline backtick strips ultrawork keyword", () => {
      const raw = "user quotes `ultrawork` inline — should not trigger";
      const stripped = stripCodeBlocks(raw);
      expect(stripped).not.toMatch(/ultrawork/);
    });

    it("bare ultrawork keyword outside code block survives stripping", () => {
      const raw = "remember how ultrawork works?";
      const stripped = stripCodeBlocks(raw);
      expect(stripped).toMatch(/ultrawork/);
    });

    it("keyword in triple-backtick fence with language specifier is stripped", () => {
      const raw = "```typescript\nconst workflow = 'ultrawork';\n```";
      const stripped = stripCodeBlocks(raw);
      expect(stripped).not.toMatch(/ultrawork/);
    });
  });

  // ── Regression: ultrawork loop scenario ──────────────────────

  describe("ultrawork loop regression (R17)", () => {
    it("ultrawork keyword inside triple-backtick does not survive stripping", () => {
      // Guard 2: agent writes ultrawork in a code block while narrating steps
      const agentCodeOutput =
        "The workflow name is:\n```\nultrawork\n```\nExecuting now.";
      const stripped = stripCodeBlocks(agentCodeOutput);
      expect(stripped).not.toMatch(/\bultrawork\b/);
    });
  });

  it("starts a workflow every time it is named, also for other sessions", async () => {
    (fs.existsSync as ReturnType<typeof vi.fn>).mockReturnValue(false);
    for (const sid of ["s1", "s2", "s3"]) {
      const result = await run(
        { kind: "prompt", prompt: "ultrawork fix it", cwd: "/tmp/project" },
        { vendor: "claude", cwd: "/tmp/project", sid },
      );
      expect(result?.type, sid).toBe("context");
    }
  });

  describe("unknown-session persistence guard (activateMode)", () => {
    // Regression: when the vendor session id cannot be resolved it falls back
    // to "unknown". A persistent-mode state file keyed to that fallback cannot
    // be isolated per session, so activateMode must NOT write one — otherwise a
    // later unrelated session inherits a stale persistent block.
    const stateWrites = () =>
      (fs.writeFileSync as ReturnType<typeof vi.fn>).mock.calls
        .map((c) => String(c[0]))
        .filter((p) => /-state-[^/]+\.json$/.test(p));

    it("does not write a persistent-state file for the unknown session", async () => {
      (fs.existsSync as ReturnType<typeof vi.fn>).mockReturnValue(false);
      await run(
        { kind: "prompt", prompt: "ultrawork the whole thing", cwd: "/tmp" },
        { vendor: "claude", cwd: "/tmp", sid: "unknown" },
      );
      expect(stateWrites().some((p) => p.endsWith("-state-unknown.json"))).toBe(
        false,
      );
    });

    it("still writes a persistent-state file for a resolvable session", async () => {
      (fs.existsSync as ReturnType<typeof vi.fn>).mockReturnValue(false);
      await run(
        { kind: "prompt", prompt: "ultrawork the whole thing", cwd: "/tmp" },
        { vendor: "claude", cwd: "/tmp", sid: "real-sess" },
      );
      expect(
        stateWrites().some((p) => p.endsWith("ultrawork-state-real-sess.json")),
      ).toBe(true);
    });
  });

  // ── FINDING 1: ContentPart[] prompt normalization (Kimi Code CLI) ──
  // Kimi's UserPromptSubmit payload delivers `prompt` as a ContentPart[] array
  // like [{ type: "text", text: "..." }], not a string. The old
  // `(input.prompt as string)` cast passed the array straight through, so the
  // first `.trim()` threw and the top-level catch silently no-op'd every hook.

  describe("normalizePromptInput", () => {
    it("passes a plain string through unchanged", () => {
      expect(normalizePromptInput("orchestrate the deployment")).toBe(
        "orchestrate the deployment",
      );
    });

    it("joins the text parts of a Kimi ContentPart[] payload", () => {
      expect(
        normalizePromptInput([
          { type: "text", text: "orchestrate" },
          { type: "text", text: "the deployment" },
        ]),
      ).toBe("orchestrate the deployment");
    });

    it("ignores non-text parts and malformed entries", () => {
      expect(
        normalizePromptInput([
          { type: "image", url: "x" },
          null,
          { type: "text", text: "review this" },
          { type: "text" },
        ]),
      ).toBe("review this");
    });

    it("returns empty string for missing / non-array / non-string input", () => {
      expect(normalizePromptInput(undefined)).toBe("");
      expect(normalizePromptInput(null)).toBe("");
      expect(normalizePromptInput({ prompt: "x" })).toBe("");
    });
  });

  describe("ContentPart[] payload drives the same detection as a string", () => {
    const ctx = { vendor: "claude" as const, cwd: "/tmp", sid: "unknown" };

    it("normalized ContentPart[] and the equivalent string yield identical run() results", async () => {
      (fs.existsSync as ReturnType<typeof vi.fn>).mockReturnValue(false);
      const parts = [{ type: "text", text: "ultrawork the whole thing" }];
      const viaArray = await run(
        {
          kind: "prompt",
          prompt: normalizePromptInput(parts),
          cwd: "/tmp",
        },
        ctx,
      );
      const viaString = await run(
        { kind: "prompt", prompt: "ultrawork the whole thing", cwd: "/tmp" },
        ctx,
      );
      expect(viaArray?.type).toBe("context");
      expect(viaArray).toEqual(viaString);
    });
  });

  // ── FINDING 2: relayed inter-agent messages must not activate workflows ──

  describe("isRelayedAgentMessage", () => {
    it("flags <teammate-message> envelopes", () => {
      expect(
        isRelayedAgentMessage(
          "<teammate-message from=lead># Review report\nplease review\n</teammate-message>",
        ),
      ).toBe(true);
    });

    it("flags <agent-message> and <task-notification> envelopes", () => {
      expect(
        isRelayedAgentMessage('<agent-message from="x">hi</agent-message>'),
      ).toBe(true);
      expect(
        isRelayedAgentMessage("<task-notification>done</task-notification>"),
      ).toBe(true);
    });

    it("flags leading-whitespace envelopes", () => {
      expect(
        isRelayedAgentMessage("\n  <teammate-message>x</teammate-message>"),
      ).toBe(true);
    });

    it("flags idle_notification JSON in the first 200 chars", () => {
      expect(
        isRelayedAgentMessage('{"type":"idle_notification","agent":"x"}'),
      ).toBe(true);
    });

    it("flags cross-session messages, with or without a host preamble", () => {
      const envelope =
        '<cross-session-message from="uds:/tmp/cc-socks/1.sock" from-name="peer">If you plan more locale edits, tell me which files.</cross-session-message>';
      expect(isRelayedAgentMessage(envelope)).toBe(true);
      expect(
        isRelayedAgentMessage(
          `Another Claude session sent a message while you were working:\n${envelope}`,
        ),
      ).toBe(true);
    });

    it("does not start a workflow from a cross-session message", async () => {
      const result = await run(
        {
          kind: "prompt",
          prompt:
            '<cross-session-message from="uds:/tmp/cc-socks/1.sock">If you plan more locale edits, tell me which files.</cross-session-message>',
          cwd: "/tmp",
        },
        { vendor: "claude", cwd: "/tmp", sid: "relay-test" },
      );
      expect(result).toBeNull();
    });

    it("does not flag a normal user prompt", () => {
      expect(isRelayedAgentMessage("please review this")).toBe(false);
      expect(isRelayedAgentMessage("orchestrate the deployment")).toBe(false);
    });
  });

  describe("relayed-message guard in run()", () => {
    const ctx = { vendor: "claude" as const, cwd: "/tmp", sid: "unknown" };

    it("does NOT activate the review workflow for a relayed agent report", async () => {
      (fs.existsSync as ReturnType<typeof vi.fn>).mockReturnValue(false);
      const relayed =
        "<teammate-message from=lead>\n# Review report\nThe review found three issues; please review the findings.\n</teammate-message>";
      const result = await run(
        { kind: "prompt", prompt: relayed, cwd: "/tmp" },
        ctx,
      );
      expect(result).toBeNull();
    });

    it("still activates an explicit workflow for a genuine user request", async () => {
      (fs.existsSync as ReturnType<typeof vi.fn>).mockReturnValue(false);
      const result = await run(
        { kind: "prompt", prompt: "ultrawork the deployment", cwd: "/tmp" },
        ctx,
      );
      if (result?.type !== "context") {
        throw new Error("expected a context result");
      }
      expect(result.additionalContext).toContain("ULTRAWORK");
      expect(result.additionalContext).toContain(
        ".agents/workflows/ultrawork.md",
      );
      expect(result.additionalContext).not.toContain("the deployment");
    });
  });

  describe("collectLangEntries", () => {
    it("merges universal + en + every other language bank", () => {
      const bank = { "*": ["a"], en: ["b"], ko: ["c"], ja: ["d"] };
      expect(collectLangEntries(bank)).toEqual(["a", "b", "c", "d"]);
    });

    it("includes non-en banks regardless of config language (regression)", () => {
      // Keyword banks used to be gated by the config `language`, which
      // silently disabled every Korean trigger for `language: en` projects
      // even though the user was prompting in Korean.
      const bank = { "*": [], en: ["debug this"], ko: ["버그 찾아줘"] };
      expect(collectLangEntries(bank)).toContain("버그 찾아줘");
    });

    it("dedupes case-insensitively across banks, keeping first occurrence", () => {
      const bank = { "*": ["a"], en: ["B"], ko: ["b", "c"] };
      expect(collectLangEntries(bank)).toEqual(["a", "B", "c"]);
    });

    it("handles a bank with only non-en keys", () => {
      expect(collectLangEntries({ fr: ["x"] })).toEqual(["x"]);
    });

    it("handles an empty bank", () => {
      expect(collectLangEntries({})).toEqual([]);
    });
  });

  describe("specificity ranking — run() integration", () => {
    const ctx = { vendor: "claude" as const, cwd: "/tmp", sid: "unknown" };

    beforeEach(() => {
      (fs.existsSync as ReturnType<typeof vi.fn>).mockReturnValue(false);
    });

    it.each([
      ["ulw the build in work mode", "WORK"],
      ["ultrawork, not work mode", "ULTRAWORK"],
      ["work mode, not ultrawork", "WORK"],
    ])(
      "picks the longest name, then the earliest: %s",
      async (prompt, name) => {
        const result = await run({ kind: "prompt", prompt, cwd: "/tmp" }, ctx);
        assert(result?.type === "context");
        expect(result.additionalContext).toContain(`[OMA WORKFLOW: ${name}]`);
        expect(result.additionalContext).toContain(
          "Do not ask for confirmation",
        );
      },
    );

    it("does not force a workflow for 'deepsec pr review'", async () => {
      const result = await run(
        {
          kind: "prompt",
          prompt: "Kick off a deepsec pr review for this branch.",
          cwd: "/tmp",
        },
        ctx,
      );
      expect(result).toBeNull();
    });

    it("does not force a workflow for 'check docs'", async () => {
      const result = await run(
        {
          kind: "prompt",
          prompt: "Check docs for any broken links after the restructuring.",
          cwd: "/tmp",
        },
        ctx,
      );
      expect(result).toBeNull();
    });

    it("does not force a workflow for a 'what if' exploration", async () => {
      const result = await run(
        {
          kind: "prompt",
          prompt: "What if we explored a completely different pricing model?",
          cwd: "/tmp",
        },
        ctx,
      );
      expect(result).toBeNull();
    });

    it("meta question using the same 'what if' phrasing stays suppressed", async () => {
      // 'what if' was removed from informationalPatterns.* (it was
      // self-suppressing brainstorm's own keyword), but this hard negative
      // must remain non-triggering via the still-present 'detector' pattern.
      const result = await run(
        {
          kind: "prompt",
          prompt: "What if the detector fires twice?",
          cwd: "/tmp",
        },
        ctx,
      );
      expect(result).toBeNull();
    });

    it("does not force a workflow for a review request after a security question", async () => {
      const result = await run(
        {
          kind: "prompt",
          prompt:
            "What is the security workflow for, out of curiosity? Separately and unrelated to that question, please review this PR today.",
          cwd: "/tmp",
        },
        ctx,
      );
      expect(result).toBeNull();
    });
  });

  describe("brainstorm collision fix — informationalPatterns.ko data checks", () => {
    // Live config checks (no fs mocking needed): confirms the narrowed
    // '하면 좋을지' / '어떻게 동작' etc. entries no longer self-suppress
    // brainstorm's own '어떻게 하면 좋을까' / '구상' keywords, while genuine
    // Korean meta-discussion prompts stay suppressed.
    let liveConfig: Parameters<typeof buildInformationalPatterns>[0];

    beforeEach(async () => {
      const mod = await import("../../.agents/hooks/core/triggers.json", {
        with: { type: "json" },
      });
      liveConfig = mod.default as unknown as Parameters<
        typeof buildInformationalPatterns
      >[0];
    });

    it("no longer suppresses '어떻게 하면 좋을까 구상해보자' via bare '어떻게' or '하면 좋을'", () => {
      const patterns = buildInformationalPatterns(liveConfig);
      const prompt = normalizeForMatching(
        "가격 모델을 완전히 다르게 하면 어떻게 하면 좋을까 구상해보자.",
      );
      const idx = prompt.indexOf("구상");
      expect(isInformationalContext(prompt, idx, patterns)).toBe(false);
    });

    it("still suppresses a genuine 'how does it work' meta-question via '어떻게 동작'", () => {
      const patterns = buildInformationalPatterns(liveConfig);
      const prompt = normalizeForMatching(
        "이 워크플로우가 어떻게 동작하는지 설명해줘.",
      );
      const idx = prompt.indexOf("설명해");
      expect(isInformationalContext(prompt, idx, patterns)).toBe(true);
    });

    it("still suppresses '어떨까'/'할까요' family meta-discussion unchanged", () => {
      const patterns = buildInformationalPatterns(liveConfig);
      const promptA = normalizeForMatching("이 방식이 어떨까 라고 생각했어");
      const promptB = normalizeForMatching("이렇게 처리할까요?");
      expect(
        isInformationalContext(promptA, promptA.indexOf("어떨까"), patterns),
      ).toBe(true);
      expect(
        isInformationalContext(promptB, promptB.indexOf("할까요"), patterns),
      ).toBe(true);
    });

    it("suppresses workflow trigger on multiline log paste ending with bug inquiry ('이거도 버그임?')", async () => {
      const prompt = `Both reviews found the plan itself complete
and appropriately simple, but correctly failed the gate because the Ralph session
memory was written by Serena into its internal store.
이거도 버그임?`;
      const result = await run(
        {
          kind: "prompt",
          prompt,
          cwd: "/tmp",
        },
        { vendor: "claude", cwd: "/tmp", sid: "test-session" },
      );
      expect(result).toBeNull();
    });
  });

  // ── Persistent-workflow precision ─────────────────────────────
  // Only a workflow's own name writes the persistent-mode state file the Stop
  // hook enforces.

  describe("persistent-workflow precision", () => {
    const stateWrites = () =>
      (fs.writeFileSync as ReturnType<typeof vi.fn>).mock.calls
        .map((c) => String(c[0]))
        .filter((p) => /-state-[^/]+\.json$/.test(p));

    async function runPrompt(prompt: string) {
      return run(
        { kind: "prompt", prompt, cwd: "/tmp" },
        { vendor: "claude", cwd: "/tmp", sid: "precision-sess" },
      );
    }

    function contextOf(result: Awaited<ReturnType<typeof run>>): string {
      return result?.type === "context" ? result.additionalContext : "";
    }

    beforeEach(() => {
      (fs.existsSync as ReturnType<typeof vi.fn>).mockReturnValue(false);
      // Earlier blocks leave readFileSync implementations behind (vi.fn
      // implementations survive clearAllMocks); start from a clean read.
      (fs.readFileSync as ReturnType<typeof vi.fn>).mockReset();
    });

    // Reproduced false positives: each one used to activate (or, under
    // `language: ko`, mis-route) a workflow.
    const falsePositives = [
      "Does this work on Windows?",
      "make the retry logic work with the new queue",
      "implement the login feature",
      "create the settings feature for admins",
      "run the tests in parallel",
      "automate the release notes",
      "keep going",
      "carry on",
      "계속해",
      "fix the network timeout",
      "Can you keep going until the tests pass?",
    ];
    for (const prompt of falsePositives) {
      it(`does not fire any workflow: ${prompt}`, async () => {
        expect(await runPrompt(prompt)).toBeNull();
        expect(stateWrites()).toEqual([]);
      });
    }

    const cjkConfigCases = [
      "network 설정 고쳐줘",
      "preview 페이지 레이아웃 고쳐줘",
      "explanation 문구 수정해줘",
    ];
    for (const prompt of cjkConfigCases) {
      it(`does not keyword-start a workflow for '${prompt}'`, async () => {
        // language is irrelevant now; the oma-config read is never consulted.
        (fs.readFileSync as ReturnType<typeof vi.fn>).mockReturnValue(
          "language: ko\n",
        );
        expect(await runPrompt(prompt)).toBeNull();
        expect(stateWrites()).toEqual([]);
      });
    }

    it("a natural-language orchestration request starts no workflow", async () => {
      expect(
        await runPrompt("Please handle everything for this deployment."),
      ).toBeNull();
      expect(stateWrites()).toEqual([]);
    });

    it("natural-language completion phrasing starts no workflow", async () => {
      expect(await runPrompt("테스트 다 통과할때까지 계속해줘.")).toBeNull();
      expect(stateWrites()).toEqual([]);
    });

    const explicitInvocations: Array<[string, string]> = [
      ["ultrawork로 로그인 기능 구현해줘", "ultrawork"],
      ["ulw 이 버그 끝까지 고쳐줘", "ultrawork"],
      ["Switch to work mode for this refactor.", "work"],
      // Polite question form: the question gate exempts explicit invocations.
      ["ultrawork로 해줄래?", "ultrawork"],
    ];
    for (const [prompt, workflow] of explicitInvocations) {
      it(`explicit invocation persists: ${prompt}`, async () => {
        const context = contextOf(await runPrompt(prompt));
        expect(context).toContain(`[OMA WORKFLOW: ${workflow.toUpperCase()}]`);
        expect(context).toContain("Do not ask for confirmation");
        expect(
          stateWrites().some((p) =>
            p.endsWith(`${workflow}-state-precision-sess.json`),
          ),
        ).toBe(true);
      });
    }

    // Regression: a question whose '?' was not the last character of the
    // line lost its question status, so asking about a workflow started it.
    const questionsAboutAMode = [
      "문서에서 왜 orchestrate 를 전면에 내세우는거임? 참나",
      "Why does the README lead with orchestrate? That seems odd to me",
      "ultrawork는 뭐가 다른 거야? 궁금하네",
      "How is ralph different from ultrawork? Asking before I pick one",
      "랄프 베리파이가 뭘 베리파이하는데",
      "ultrawork는 뭐가 다른 거야",
      "그럼 oma-mode 는 이제 초보자용으로 아무생각없이 쓸수있는거죠?",
      "그럼 oma-mode 는 이제 초보자용으로 아무생각없이 쓸수있는거죠",
      "ralph는 이제 안 써도 되나요?",
      "oma-mode가 기본 진입점 맞죠?",
    ];
    for (const prompt of questionsAboutAMode) {
      it(`a question about a mode does not start it: ${prompt}`, async () => {
        expect(await runPrompt(prompt)).toBeNull();
        expect(stateWrites()).toEqual([]);
      });
    }

    it("a command after a question still starts the named mode", async () => {
      const context = contextOf(
        await runPrompt("Why is CI red? ultrawork a fix for the login test"),
      );
      expect(context).toContain("[OMA WORKFLOW: ULTRAWORK]");
    });

    it("a Korean imperative with a question clause still starts the named mode", async () => {
      const context = contextOf(
        await runPrompt("왜 실패하는지 ultrawork로 고쳐줘"),
      );
      expect(context).toContain("[OMA WORKFLOW: ULTRAWORK]");
    });

    // Regression: a typed slash command returned before activation, so
    // `/ultrawork …` never wrote the state file the Stop hook enforces.
    const slashInvocations: Array<[string, string]> = [
      ["/oma-mode add login to this app", "oma-mode"],
      ["/ultrawork add rate limiting to POST /login", "ultrawork"],
      ["/work build the settings page", "work"],
      ["/oma:ultrawork add rate limiting", "ultrawork"],
    ];
    for (const [prompt, workflow] of slashInvocations) {
      it(`slash invocation persists: ${prompt}`, async () => {
        expect(await runPrompt(prompt)).toBeNull();
        expect(
          stateWrites().some((p) =>
            p.endsWith(`${workflow}-state-precision-sess.json`),
          ),
        ).toBe(true);
      });
    }

    it("other slash commands still write no state", async () => {
      for (const prompt of ["/plan add login", "/review", "/workflows"]) {
        expect(await runPrompt(prompt)).toBeNull();
      }
      expect(stateWrites()).toEqual([]);
    });

    // `/orchestrate` and `/ralph` were retired in favor of `/work` and
    // `/oma-mode`; their names no longer start or persist anything.
    for (const prompt of [
      "Orchestrate this refactor step by step.",
      "ralph this task",
      "랄프로 끝까지 해줘",
      "/orchestrate",
      "/ralph fix the flaky tests",
    ]) {
      it(`a retired alias starts nothing: ${prompt}`, async () => {
        expect(await runPrompt(prompt)).toBeNull();
        expect(stateWrites()).toEqual([]);
      });
    }

    it("still answers analytical questions about a workflow with nothing", async () => {
      expect(await runPrompt("What is ultrawork?")).toBeNull();
      expect(stateWrites()).toEqual([]);
    });
  });

  describe("triggers.json explicit-invocation integrity", () => {
    let liveConfig: {
      workflows: Record<
        string,
        {
          persistent: boolean;
          keywords: Record<string, string[]>;
        }
      >;
    };

    beforeEach(async () => {
      const mod = await import("../../.agents/hooks/core/triggers.json", {
        with: { type: "json" },
      });
      liveConfig = mod.default as unknown as typeof liveConfig;
    });

    it("routes only the three persistent modes, each by its own names", () => {
      expect(
        Object.fromEntries(
          Object.entries(liveConfig.workflows).map(([name, def]) => [
            name,
            [def.persistent, ...collectLangEntries(def.keywords)],
          ]),
        ),
      ).toEqual({
        ultrawork: [true, "ultrawork", "ulw"],
        work: [
          true,
          "work mode",
          "work workflow",
          "work 모드",
          "work모드",
          "work 워크플로우",
        ],
        "oma-mode": [true, "oma-mode", "oma mode", "oma 모드", "oma모드"],
      });
    });

    it("no longer carries the over-generic triggers", () => {
      const all = (name: string) =>
        collectLangEntries(liveConfig.workflows[name]?.keywords ?? {});
      expect(all("work")).not.toContain("work");
      const everyBank = Object.keys(liveConfig.workflows).flatMap(all);
      for (const phrase of [
        "parallel",
        "automate",
        "keep going",
        "carry on",
        "계속해",
        "계속 해줘",
      ]) {
        expect(everyBank).not.toContain(phrase);
      }
    });
  });

  describe("M14 — persistent-bank distinctiveness", () => {
    // Upstream removed every everyday-word trigger from persistent workflows:
    // work fires only on "work mode"/"work workflow". collectLangEntries
    // merges all language banks, so a bare Latin-script word like "continue"
    // or "work" would match ordinary prompts in any language — assert no
    // persistent bank reintroduces one.
    let liveTriggers: {
      workflows: Record<
        string,
        { persistent: boolean; keywords: Record<string, string[]> }
      >;
    };

    beforeEach(async () => {
      const mod = await import("../../.agents/hooks/core/triggers.json", {
        with: { type: "json" },
      });
      liveTriggers = mod.default as unknown as typeof liveTriggers;
    });

    it("no persistent workflow bank contains a bare everyday word", () => {
      const persistent = Object.entries(liveTriggers.workflows).filter(
        ([, workflow]) => workflow.persistent,
      );
      expect(persistent.length).toBeGreaterThan(0);
      for (const [name, workflow] of persistent) {
        const all = Object.values(workflow.keywords).flat();
        expect(all, `/${name} must not fire on bare "continue"`).not.toContain(
          "continue",
        );
        expect(all, `/${name} must not fire on bare "work"`).not.toContain(
          "work",
        );
      }
    });

    it("English 'continue' activates no persistent workflow", async () => {
      (fs.existsSync as ReturnType<typeof vi.fn>).mockReturnValue(false);
      const result = await run(
        { kind: "prompt", prompt: "continue", cwd: "/tmp" },
        { vendor: "claude", cwd: "/tmp", sid: "m14-sess" },
      );
      expect(result).toBeNull();
    });

    it("French 'continue' activates no persistent workflow", async () => {
      (fs.existsSync as ReturnType<typeof vi.fn>).mockReturnValue(false);
      const result = await run(
        { kind: "prompt", prompt: "continue avec cette tâche", cwd: "/tmp" },
        { vendor: "claude", cwd: "/tmp", sid: "m14-sess" },
      );
      expect(result).toBeNull();
    });

    it("oma-mode still fires on its explicit name", async () => {
      (fs.existsSync as ReturnType<typeof vi.fn>).mockReturnValue(false);
      const result = await run(
        { kind: "prompt", prompt: "oma-mode", cwd: "/tmp" },
        { vendor: "claude", cwd: "/tmp", sid: "m14-sess" },
      );
      expect(result?.type).toBe("context");
      assert(result?.type === "context");
      expect(result.additionalContext).toContain("[OMA WORKFLOW: OMA-MODE]");
    });

    it("work still fires on its explicit workflow phrase", async () => {
      (fs.existsSync as ReturnType<typeof vi.fn>).mockReturnValue(false);
      const result = await run(
        { kind: "prompt", prompt: "work workflow", cwd: "/tmp" },
        { vendor: "claude", cwd: "/tmp", sid: "m14-sess" },
      );
      expect(result?.type).toBe("context");
      assert(result?.type === "context");
      expect(result.additionalContext).toContain("[OMA WORKFLOW: WORK]");
    });
  });
});
