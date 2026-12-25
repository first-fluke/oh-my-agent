import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, expect, it, vi } from "vitest";
import { placeOmaCode } from "../../__tests__/fake-oma-code.js";
import { runHookDispatch } from "./dispatch.js";

const roots: string[] = [];
afterEach(() => {
  vi.unstubAllEnvs();
  for (const root of roots.splice(0))
    rmSync(root, { recursive: true, force: true });
});

it.each([
  ["oma-code", "[OMA CODE PRIMER]"],
  ["gortex", "[OMA GORTEX PRIMER]"],
])(
  "routes prompt hooks for %s without a conflicting primer",
  async (provider, primer) => {
    const root = mkdtempSync(join(tmpdir(), "oma-provider-dispatch-"));
    roots.push(root);
    mkdirSync(join(root, ".agents"));
    vi.stubEnv("OMA_HOME", join(root, "oma-home"));
    placeOmaCode(join(root, "oma-home"));
    writeFileSync(
      join(root, ".agents/oma-config.yaml"),
      `providers:\n  code_intelligence: ${provider}\n  semantic_memory: none\n`,
    );
    const result = await runHookDispatch({
      vendor: "claude",
      nativeEvent: "UserPromptSubmit",
      rawStdin: JSON.stringify({
        cwd: root,
        prompt: "hello",
        session_id: "provider-test",
      }),
      cwd: root,
      sid: "provider-test",
    });
    const { additionalContext } = JSON.parse(result.output).hookSpecificOutput;
    expect(additionalContext.match(/\[OMA \w+ PRIMER\]/g)).toEqual([primer]);
  },
);
