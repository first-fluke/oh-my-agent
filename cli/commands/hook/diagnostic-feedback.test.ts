import {
  mkdirSync,
  mkdtempSync,
  realpathSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { answeringOmaCode } from "../../__tests__/fake-oma-code.js";
import { diagnosticFeedbackOptions, run } from "./diagnostic-feedback.js";
import { resolveHookConfig } from "./hook-config.js";
import type { HandlerCtx } from "./types.js";

it("respects local config overrides and environment limits", async () => {
  const root = mkdtempSync(join(tmpdir(), "oma-diagnostic-feedback-"));
  try {
    vi.stubEnv("OMA_HOME", join(root, "empty-global"));
    mkdirSync(join(root, ".agents"));
    writeFileSync(
      join(root, ".agents/oma-config.yaml"),
      "providers:\n  code_intelligence: oma-code\ndiagnostic_feedback:\n  enabled: true\n",
    );
    writeFileSync(
      join(root, ".agents/oma-config.local.yaml"),
      "diagnostic_feedback:\n  enabled: false\n  timeout_ms: 500\n",
    );
    const local: HandlerCtx = {
      vendor: "codex",
      cwd: root,
      sid: "session",
      config: resolveHookConfig(root).config,
    };
    expect(await diagnosticFeedbackOptions(local)).toEqual({
      enabled: false,
      timeoutMs: 500,
    });
    expect(
      await diagnosticFeedbackOptions(local, {
        OMA_DIAGNOSTIC_FEEDBACK: "true",
        OMA_DIAGNOSTIC_FEEDBACK_TIMEOUT_MS: "99999",
      }),
    ).toEqual({ enabled: true, timeoutMs: 10_000 });
  } finally {
    vi.unstubAllEnvs();
    rmSync(root, { recursive: true, force: true });
  }
});

it.each(["gortex", "serena"])(
  "skips oma-code diagnostics when %s is selected, even with feedback enabled",
  async (provider) => {
    const options = await diagnosticFeedbackOptions(
      {
        vendor: "codex",
        cwd: tmpdir(),
        config: { providers: { code_intelligence: provider } },
      },
      { OMA_DIAGNOSTIC_FEEDBACK: "true" },
    );
    expect(options.enabled).toBe(false);
  },
);

// Windows starts no script by its first line.
describe.skipIf(process.platform === "win32")(
  "after-edit feedback from oma-code",
  () => {
    const finding = {
      path: "sample.ts",
      line: 4,
      column: 3,
      severity: "error",
      code: "2322",
      message: "Type 'string' is not assignable to type 'number'.",
    };
    const complete = { status: "complete", result: [finding] };
    let folder: string;
    let root: string;
    let ctx: HandlerCtx;

    const write = (path: string, text: string) =>
      writeFileSync(join(root, path), text);
    const call = (
      kind: "pre_tool" | "post_tool",
      path: string,
      options: { toolInput?: object; toolName?: string; sid?: string } = {},
    ) => {
      const { toolInput, toolName = "Write", sid = ctx.sid } = options;
      return run(
        {
          kind,
          toolName,
          toolInput: { file_path: path, ...toolInput },
          cwd: root,
        },
        { ...ctx, sid },
      );
    };
    /** Change a file with the hook around it. Returns what the agent gets to read. */
    async function edit(path: string, text = "after\n") {
      await call("pre_tool", path);
      write(path, text);
      const result = await call("post_tool", path);
      return result?.type === "context" ? result.additionalContext : null;
    }

    beforeEach(() => {
      folder = realpathSync(mkdtempSync(join(tmpdir(), "oma-code-feedback-")));
      root = join(folder, "shop");
      mkdirSync(join(root, ".agents"), { recursive: true });
      write("sample.ts", "before\n");
      ctx = {
        vendor: "claude",
        cwd: root,
        sid: "session",
        config: {
          providers: { code_intelligence: "oma-code" },
          diagnostic_feedback: { timeout_ms: 10_000 },
        },
      };
    });
    afterEach(() => {
      vi.unstubAllEnvs();
      vi.useRealTimers();
      rmSync(folder, { recursive: true, force: true });
    });

    it("asks once, after the edit, and gives the text before it along", async () => {
      const asked = answeringOmaCode(folder, { diagnostics: complete });

      expect(await edit("sample.ts")).toMatch(
        /oma-code.*\nsample\.ts:4:3: error 2322: Type 'string' is not assignable to type 'number'\.$/,
      );
      expect(await call("post_tool", "sample.ts")).toBeNull();
      expect(asked()).toMatchObject([
        {
          args: ["ask", "--project", root],
          question: {
            operation: "diagnostics",
            paths: ["sample.ts"],
            baseline: [{ path: "sample.ts", text: "before\n" }],
            severity: "warning",
            limit: 8,
          },
        },
      ]);
    });

    it("has no earlier text of a new file", async () => {
      const asked = answeringOmaCode(folder, { diagnostics: complete });

      expect(await edit("new.ts")).toContain("error 2322");
      expect(asked()[0]?.question.baseline).toEqual([]);
    });

    it("says how many findings are left out", async () => {
      answeringOmaCode(folder, {
        diagnostics: {
          status: "incomplete",
          partial: [finding],
          open: [],
          omitted: 3,
        },
      });

      expect(await edit("sample.ts")).toMatch(
        /error 2322: .*\n3 more diagnostic\(s\) omitted\.$/,
      );
    });

    it("asks nothing about unchanged files and those without a compiler", async () => {
      const asked = answeringOmaCode(folder, { diagnostics: complete });

      expect(await edit("sample.ts", "before\n")).toBeNull();
      expect(await edit("main.rs")).toBeNull();
      expect(asked()).toEqual([]);
    });

    it("is silent when nothing is new", async () => {
      answeringOmaCode(folder, {
        diagnostics: { status: "complete", result: [] },
      });

      expect(await edit("sample.ts")).toBeNull();
    });

    it.each([
      { status: "refused", reason: "busy", message: "no memory left" },
      undefined,
    ])("asks nothing for a while after the reply %j", async (reply) => {
      const asked = answeringOmaCode(folder, { diagnostics: reply });

      expect(await edit("sample.ts")).toBeNull();
      expect(await edit("sample.ts", "third\n")).toBeNull();
      expect(asked()).toHaveLength(1);
    });

    it("gives up at the time limit", async () => {
      ctx.config = { ...ctx.config, diagnostic_feedback: { timeout_ms: 100 } };
      answeringOmaCode(folder, { diagnostics: "never" });

      const started = Date.now();
      expect(await edit("sample.ts")).toBeNull();
      expect(Date.now() - started).toBeLessThan(5000);
    });

    it("keeps sessions and edits apart", async () => {
      const asked = answeringOmaCode(folder, { diagnostics: complete });
      await call("pre_tool", "sample.ts");
      write("sample.ts", "after\n");

      expect(await call("post_tool", "sample.ts", { sid: "other" })).toBeNull();
      expect(
        await call("post_tool", "sample.ts", { toolInput: { content: "x" } }),
      ).toBeNull();
      expect(asked()).toEqual([]);
    });

    it("does not compare with a text from two minutes ago", async () => {
      vi.useFakeTimers({ toFake: ["Date"] });
      const asked = answeringOmaCode(folder, { diagnostics: complete });
      await call("pre_tool", "sample.ts");
      write("sample.ts", "after\n");
      vi.setSystemTime(Date.now() + 121_000);

      expect(await call("post_tool", "sample.ts")).toBeNull();
      expect(asked()).toEqual([]);
    });

    it("asks about three files of one edit at most", async () => {
      const asked = answeringOmaCode(folder, { diagnostics: complete });
      const paths = ["one.ts", "two.ts", "three.ts", "four.ts"];
      const patch = paths.map((path) => `*** Update File: ${path}`).join("\n");
      const both = { toolName: "apply_patch", toolInput: { patch } };
      for (const path of paths) write(path, "before");
      await call("pre_tool", "", both);
      for (const path of paths) write(path, "after");
      await call("post_tool", "", both);

      expect(asked().map(({ question }) => question.paths)).toEqual([
        ["one.ts", "two.ts", "three.ts"],
      ]);
    });

    it("asks nothing about files outside the project, also behind a link", async () => {
      const asked = answeringOmaCode(folder, { diagnostics: complete });
      symlinkSync(folder, join(root, "outside"), "junction");
      mkdirSync(join(root, "node_modules"));

      for (const path of [
        "../outside.ts",
        "outside/no-such-file.ts",
        "node_modules/example.ts",
      ])
        expect(await edit(path)).toBeNull();
      expect(asked()).toEqual([]);
    });

    it.each([
      {},
      { diagnostic_feedback: { enabled: true } },
      { providers: { web: "native" } },
    ])("asks oma-code by default, as for %j", async (config) => {
      const asked = answeringOmaCode(folder, { diagnostics: complete });
      ctx.config = {
        ...config,
        diagnostic_feedback: {
          ...config.diagnostic_feedback,
          timeout_ms: 9_000,
        },
      };

      expect(await edit("sample.ts")).toContain("error 2322");
      expect(asked()).toHaveLength(1);
    });

    it.each([
      { diagnostic_feedback: { enabled: false } },
      { diagnostic_feedback: { host_diagnostics: true } },
      ...[
        { code_intelligence: "gortex" },
        { code_intelligence: "serena" },
        { code_intelligence: "none" },
        { code_intelligence: null },
        null,
        "oma-code",
      ].map((providers) => ({
        providers,
        diagnostic_feedback: { enabled: true },
      })),
    ])("asks nothing with the config %j", async (config) => {
      const asked = answeringOmaCode(folder, { diagnostics: complete });
      ctx.config = config;

      expect(await edit("sample.ts")).toBeNull();
      expect(asked()).toEqual([]);
    });

    it("leaves a host that shows its own diagnostics alone", async () => {
      const asked = answeringOmaCode(folder, { diagnostics: complete });
      ctx.vendor = "cursor";

      expect(await edit("sample.ts")).toBeNull();
      expect(asked()).toEqual([]);
    });

    it("drops findings about a text that is gone", async () => {
      const asked = answeringOmaCode(folder, { diagnostics: complete });
      const meanwhile = join(folder, "meanwhile");
      writeFileSync(
        meanwhile,
        `#!/bin/sh\necho other > '${join(root, "sample.ts")}'\nexec '${process.env.OMA_CODE_BIN}' "$@"\n`,
        { mode: 0o755 },
      );
      vi.stubEnv("OMA_CODE_BIN", meanwhile);

      expect(await edit("sample.ts")).toBeNull();
      expect(asked()).toHaveLength(1);
    });
  },
);
