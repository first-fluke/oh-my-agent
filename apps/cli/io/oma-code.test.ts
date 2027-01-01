import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { answeringOmaCode } from "../__tests__/fake-oma-code.js";
import { askOmaCode } from "./oma-code.js";

/** A question and its reply that the tests of the program itself hold it to. */
const example = (name: string) =>
  JSON.parse(
    readFileSync(
      new URL(
        `../../../crates/oma-code-core/tests/json/${name}.json`,
        import.meta.url,
      ),
      "utf8",
    ),
  );

// Windows starts no script by its first line.
describe.skipIf(process.platform === "win32")("askOmaCode", () => {
  let folder: string;

  beforeEach(() => {
    folder = mkdtempSync(join(tmpdir(), "oma-code-"));
  });
  afterEach(() => {
    vi.unstubAllEnvs();
    rmSync(folder, { recursive: true, force: true });
  });

  const diagnose = (options?: Parameters<typeof askOmaCode>[2]) =>
    askOmaCode(
      folder,
      { operation: "diagnostics", paths: ["src/a.ts"], severity: "warning" },
      options,
    );

  it.each(["diagnostics", "files", "status"])(
    "asks and reads %s in the form of the program",
    async (operation) => {
      const { question, reply } = example(operation);
      const asked = answeringOmaCode(folder, { [operation]: reply });

      expect(await askOmaCode("/work/shop", question)).toEqual(reply);
      expect(asked()).toMatchObject([
        { args: ["ask", "--project", "/work/shop"], question },
      ]);
    },
  );

  it("passes the time limit and the Dart SDK on", async () => {
    const { reply } = example("diagnostics");
    const asked = answeringOmaCode(folder, { diagnostics: reply });

    await diagnose({ seconds: 90, dart: "/sdk/bin/dart" });

    expect(asked()).toMatchObject([
      {
        args: ["ask", "--project", folder, "--timeout", "90"],
        dart: "/sdk/bin/dart",
      },
    ]);
  });

  it("passes a refusal on as a reply", async () => {
    const { reply } = example("references-refused");
    answeringOmaCode(folder, { diagnostics: reply });

    expect(await diagnose()).toEqual(reply);
  });

  it("reads a long reply", async () => {
    // Longer than what a pipe holds, with a character that ends lines elsewhere.
    const result = Array.from(
      { length: 9_000 },
      (_, at) => `src/${at}\u2028.ts`,
    );
    answeringOmaCode(folder, { files: { status: "complete", result } });

    expect(await askOmaCode(folder, { operation: "files" })).toEqual({
      status: "complete",
      result,
    });
  });

  it("does not wait for the end of the program", async () => {
    const { reply } = example("diagnostics");
    const asked = answeringOmaCode(
      folder,
      { diagnostics: reply },
      { stays: true },
    );

    expect(await diagnose()).toEqual(reply);
    // It is still there, or this would throw.
    process.kill(asked()[0]?.pid ?? Number.NaN);
  });

  it("fails with the program's own words when it gives no reply", async () => {
    answeringOmaCode(folder, {});

    await expect(diagnose()).rejects.toThrow("no reply for diagnostics");
  });

  it("ends the program when it is told to, and says why", async () => {
    const asked = answeringOmaCode(folder, { diagnostics: "never" });
    const controller = new AbortController();
    const answer = diagnose({ signal: controller.signal });
    await vi.waitFor(() => expect(asked()).toHaveLength(1), 30_000);
    controller.abort(new Error("no more time"));

    await expect(answer).rejects.toThrow("no more time");
    const pid = asked()[0]?.pid ?? 0;
    await vi.waitFor(() => expect(() => process.kill(pid, 0)).toThrow("ESRCH"));
  });

  it("says when the program is not installed", async () => {
    vi.stubEnv("OMA_CODE_BIN", join(folder, "gone"));

    await expect(diagnose()).rejects.toThrow("not installed");
  });
});
