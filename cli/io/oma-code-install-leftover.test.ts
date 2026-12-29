import { rmSync } from "node:fs";
import { join } from "node:path";
import { expect, it, vi } from "vitest";
import { omaCodeVersions } from "../../.agents/hooks/core/oma-code.js";
import { installOmaCode } from "./oma-code-install.js";

// The program is there already, and nothing is removed for real.
vi.mock("node:fs", async (importOriginal) => ({
  ...(await importOriginal<typeof import("node:fs")>()),
  existsSync: () => true,
  readdirSync: () => [],
  rmSync: vi.fn(),
}));

it("removes hook-v1, and does not fail when it cannot", async () => {
  await installOmaCode();
  expect(rmSync).toHaveBeenCalledExactlyOnceWith(
    join(omaCodeVersions(), "hook-v1"),
    { force: true },
  );

  vi.mocked(rmSync).mockImplementation(() => {
    throw new Error("EPERM");
  });
  await expect(installOmaCode()).resolves.toBeUndefined();
});
