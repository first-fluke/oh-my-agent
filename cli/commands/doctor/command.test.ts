import { afterEach, describe, expect, it, vi } from "vitest";
import { doctor } from "./command.js";
import type { ProfileReport } from "./profile.js";

vi.mock("./profile.js", async (importOriginal) => ({
  ...(await importOriginal<typeof import("./profile.js")>()),
  collectProfileReport: vi.fn(
    async (): Promise<Partial<ProfileReport>> => ({
      profileName: "auto",
      rows: [],
      qwenOAuth: { hasLegacySession: false, migrationNeeded: false },
    }),
  ),
}));

describe("oma doctor --profile", () => {
  afterEach(() => vi.restoreAllMocks());

  it("prints only the profile as JSON with --json", async () => {
    const log = vi.spyOn(console, "log").mockImplementation(() => {});
    await doctor(true, true);
    expect(log).toHaveBeenCalledOnce();
    expect(JSON.parse(String(log.mock.calls[0]?.[0]))).toMatchObject({
      profileName: "auto",
      rows: [],
    });
  });
});
