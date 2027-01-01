import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

function readJson(path: URL) {
  return JSON.parse(readFileSync(path, "utf-8")) as Record<string, unknown>;
}

describe("package metadata", () => {
  it("should publish the renamed CLI package metadata", () => {
    const cliPackage = readJson(new URL("../package.json", import.meta.url));

    expect(cliPackage.files).toEqual(["bin"]);
    expect(cliPackage.name).toBe("oh-my-agent");
    expect(cliPackage.repository).toEqual({
      type: "git",
      url: "https://github.com/first-fluke/oh-my-agent",
    });
    expect(cliPackage.keywords).toEqual(
      expect.arrayContaining([
        "oh-my-agent",
        "claude",
        "claude-code",
        "codex",
        "cursor",
        "chatgpt",
      ]),
    );
  });

  it("should keep the workspace package aligned with the renamed project", () => {
    const workspacePackage = readJson(
      new URL("../../../package.json", import.meta.url),
    );

    expect(workspacePackage.name).toBe("oh-my-agent-workspace");
    const cliPackage = readJson(new URL("../package.json", import.meta.url));
    expect(workspacePackage.version).toBe(cliPackage.version);
  });
});
