import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { lookAtCommand } from "../../../.agents/hooks/core/native-search.ts";

// Git Bash writes C:\\logs as /c/logs, and /tmp for the folder of temporary files.
describe.runIf(process.platform === "win32")("paths of Git Bash", () => {
  it.each([
    ["rg total /c/logs", "C:\\logs"],
    ["rg total C:/logs", "C:\\logs"],
    ["cd /d/other && rg total", "D:\\other"],
    ["grep -rn total /tmp/app", join(tmpdir(), "app")],
    ["rg total", "C:\\shop"],
  ])("%s looks in %s", (command, folder) => {
    const [search] = lookAtCommand(command, "C:\\shop").searches;
    expect(search?.roots?.map((root) => root.toLowerCase())).toEqual([
      folder.toLowerCase(),
    ]);
  });
});
