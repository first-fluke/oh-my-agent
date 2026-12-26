import { once } from "node:events";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import type { AddressInfo } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
  afterAll,
  afterEach,
  beforeAll,
  beforeEach,
  describe,
  expect,
  it,
} from "vitest";
import { sha256Hex } from "../utils/hash.js";
import { describeRelease } from "./write-oma-code-release.js";

describe("describeRelease", () => {
  // Every file consists of its own address.
  const server = createServer((request, reply) => reply.end(request.url));
  let address: string;
  let programs: string;

  beforeAll(async () => {
    server.listen(0, "127.0.0.1");
    await once(server, "listening");
    address = `http://127.0.0.1:${(server.address() as AddressInfo).port}`;
  });
  beforeEach(() => {
    programs = mkdtempSync(join(tmpdir(), "oma-code-release-"));
    for (const file of ["oma-code-win32-x64.exe", "oma-code-linux-x64"])
      writeFileSync(join(programs, file), `/v0.1.0/${file}`);
  });
  afterEach(() => {
    rmSync(programs, { recursive: true, force: true });
  });
  afterAll(() => {
    server.close();
  });

  const describeIt = () => describeRelease("0.1.0", programs, `${address}/v`);

  it("names address and hash of each program", async () => {
    const program = (file: string) => {
      const path = `/v0.1.0/${file}`;
      return { "oma-code": { url: address + path, sha256: sha256Hex(path) } };
    };
    await expect(describeIt()).resolves.toEqual({
      versions: { "oma-code": "0.1.0" },
      platforms: {
        "linux-x64": program("oma-code-linux-x64"),
        "linux-x64-musl": program("oma-code-linux-x64"),
        "win32-x64": program("oma-code-win32-x64.exe"),
      },
    });
  });

  it("refuses a published program that is not the one that was tried", async () => {
    writeFileSync(join(programs, "oma-code-linux-x64"), "another build");
    await expect(describeIt()).rejects.toThrow(
      "/v0.1.0/oma-code-linux-x64 is not the file that was tried",
    );
  });
});
