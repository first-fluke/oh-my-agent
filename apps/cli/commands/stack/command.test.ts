import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { Command } from "commander";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { registerStack } from "./command.js";

let root: string;

beforeEach(() => {
  root = mkdtempSync(join(tmpdir(), "oma-stack-command-"));
});

afterEach(() => {
  vi.restoreAllMocks();
  rmSync(root, { recursive: true, force: true });
});

describe("oma stack detect", () => {
  it("prints the detection of a folder as JSON", async () => {
    writeFileSync(join(root, "go.mod"), "module example.com/api\n");
    const log = vi.spyOn(console, "log").mockImplementation(() => {});
    const program = new Command();
    registerStack(program);
    await program.parseAsync(["stack", "detect", root, "--json"], {
      from: "user",
    });
    expect(JSON.parse(String(log.mock.calls[0]?.[0]))).toMatchObject({
      backend: [{ path: ".", language: "go", from: ["go.mod"] }],
    });
  });
});
