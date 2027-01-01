import { mkdirSync, mkdtempSync, rmSync, symlinkSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import { foreignHomeReason } from "./account-home.js";

const account = vi.hoisted(() => ({ homedir: "" }));
vi.mock("node:os", async (original) => ({
  ...(await original<typeof import("node:os")>()),
  userInfo: () => account,
}));

let root: string;
beforeAll(() => {
  root = mkdtempSync(join(tmpdir(), "oma-account-home-"));
  account.homedir = join(root, "account");
  mkdirSync(account.homedir);
  mkdirSync(join(root, "scratch"));
  symlinkSync(account.homedir, join(root, "link"), "junction");
});
afterAll(() => rmSync(root, { recursive: true, force: true }));

describe("foreignHomeReason", () => {
  it("accepts the home folder of the account, also through a link", () => {
    expect(foreignHomeReason(account.homedir)).toBeUndefined();
    expect(foreignHomeReason(join(root, "link"))).toBeUndefined();
  });

  it("names both folders for any other home", () => {
    const reason = foreignHomeReason(join(root, "scratch"));
    expect(reason).toContain(join(root, "scratch"));
    expect(reason).toContain(account.homedir);
  });
});
