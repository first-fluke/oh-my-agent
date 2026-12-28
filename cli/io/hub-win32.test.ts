import { win32 } from "node:path";
import { beforeEach, expect, it, vi } from "vitest";
import { accountSid, descriptor, otherSid } from "../test/hub-security.js";
import { checkWindowsHubPath } from "./hub-win32.js";

const api = vi.hoisted(() => ({
  fixedDrive: vi.fn(),
  attributes: vi.fn(),
  descriptor: vi.fn(),
}));
vi.mock("./hub-win32-native.js", () => ({
  windowsSecurityApi: () => ({ account: accountSid, ...api }),
}));
const home = "C:\\Users\\client";
const root = win32.join(home, ".oma-hub");
const file = win32.join(root, "client.json");
const check = () => checkWindowsHubPath(home, file, "file");

beforeEach(() => {
  api.fixedDrive.mockReset().mockReturnValue(true);
  api.attributes
    .mockReset()
    .mockImplementation((path: string) => (path === file ? 0x80 : 0x10));
  api.descriptor.mockReset().mockImplementation((path: string) => {
    if (path !== file) return descriptor();
    const inherited = descriptor(accountSid, [accountSid], 0x10);
    inherited.writeUInt16LE(0x8404, 2);
    return inherited;
  });
});

it("accepts a user-only protected root and user-only inherited file ACL", () => {
  expect(check).not.toThrow();
  expect(api.fixedDrive).toHaveBeenCalledWith("C:\\");
  expect(api.descriptor.mock.calls.map(([path]) => path)).toEqual([
    home,
    root,
    file,
  ]);
});

it("requires an inheritable protected root and a verifiable owner and DACL", () => {
  const unprotected = descriptor();
  unprotected.writeUInt16LE(0x8004, 2);
  const nullDacl = descriptor();
  nullDacl.writeUInt32LE(0, 16);
  const unknownAce = descriptor();
  unknownAce[20 + accountSid.length + 8] = 11;
  const truncatedSid = descriptor();
  truncatedSid[21] = 15;
  const shortAce = descriptor();
  shortAce.writeUInt16LE(4, 20 + accountSid.length + 10);
  for (const bad of [
    unprotected,
    nullDacl,
    unknownAce,
    truncatedSid,
    shortAce,
    Buffer.alloc(0),
    descriptor(otherSid),
    descriptor(accountSid, []),
    descriptor(accountSid, [accountSid, otherSid]),
    descriptor(accountSid, [accountSid], 0),
    descriptor(accountSid, [accountSid], 0x0b),
  ]) {
    api.descriptor.mockImplementation((path: string) =>
      path === root ? bad : descriptor(),
    );
    expect(check).toThrow("Unverifiable Windows hub access");
  }
  api.descriptor.mockImplementation(() => {
    throw new Error("Cannot verify ACL");
  });
  expect(check).toThrow("Cannot verify ACL");
});

it("rejects redirected trees, remote drives, alternate streams and every type of reparse point", () => {
  const unc = "\\\\host\\share\\client";
  expect(() =>
    checkWindowsHubPath(unc, win32.join(unc, ".oma-hub"), "root"),
  ).toThrow("Unverifiable Windows hub access");
  expect(() => checkWindowsHubPath(home, `${file}:data`, "file")).toThrow(
    "Unverifiable Windows hub access",
  );
  expect(() =>
    checkWindowsHubPath(home, "D:\\repo\\client.json", "file"),
  ).toThrow("Unverifiable Windows hub access");
  expect(api.attributes).not.toHaveBeenCalled();
  api.fixedDrive.mockReturnValueOnce(false);
  expect(check).toThrow("Unverifiable Windows hub access");
  for (const unsafe of ["C:\\Users", home, root, file]) {
    api.attributes.mockImplementation((path: string) =>
      path === unsafe ? 0x400 | (path === file ? 0x80 : 0x10) : 0x10,
    );
    expect(check).toThrow("Unverifiable Windows hub access");
  }
  api.attributes.mockReturnValue(0xffffffff);
  expect(check).toThrow("Unverifiable Windows hub access");
});
