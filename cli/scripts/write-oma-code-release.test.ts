import { createHash } from "node:crypto";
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
import { type Compilers, describeRelease } from "./write-oma-code-release.js";

describe("describeRelease", () => {
  // Every file consists of its own address.
  const server = createServer((request, reply) => reply.end(request.url));
  let address: string;
  let programs: string;
  let compilers: Compilers;

  beforeAll(async () => {
    server.listen(0, "127.0.0.1");
    await once(server, "listening");
    address = `http://127.0.0.1:${(server.address() as AddressInfo).port}`;
  });
  beforeEach(() => {
    programs = mkdtempSync(join(tmpdir(), "oma-code-release-"));
    for (const file of ["oma-code-win32-x64.exe", "oma-code-linux-x64"])
      writeFileSync(join(programs, file), `/v0.1.0/${file}`);
    const pins = {
      tsrs: {
        url: `${address}/tsrs.tgz`,
        sha512: createHash("sha512").update("/tsrs.tgz").digest("base64"),
      },
      ty: { url: `${address}/ty.whl`, sha256: sha256Hex("/ty.whl") },
    };
    compilers = {
      versions: { tsrs: "7.1.0", ty: "1.5.0" },
      platforms: {
        "linux-x64": pins,
        "linux-x64-musl": {
          ...pins,
          ty: {
            url: `${address}/ty-musl.whl`,
            sha256: sha256Hex("/ty-musl.whl"),
          },
        },
        "linux-arm64": pins,
        "win32-x64": pins,
      },
    };
  });
  afterEach(() => {
    rmSync(programs, { recursive: true, force: true });
  });
  afterAll(() => {
    server.close();
  });

  const describeIt = () =>
    describeRelease("0.1.0", programs, compilers, `${address}/v`);

  it("names address and hash of each program and of its compilers", async () => {
    const file = (path: string) => ({
      url: address + path,
      sha256: sha256Hex(path),
    });
    const compiled = { tsrs: file("/tsrs.tgz"), ty: file("/ty.whl") };
    await expect(describeIt()).resolves.toEqual({
      versions: { "oma-code": "0.1.0", tsrs: "7.1.0", ty: "1.5.0" },
      platforms: {
        "linux-x64": {
          "oma-code": file("/v0.1.0/oma-code-linux-x64"),
          ...compiled,
        },
        "linux-x64-musl": {
          "oma-code": file("/v0.1.0/oma-code-linux-x64"),
          tsrs: compiled.tsrs,
          ty: file("/ty-musl.whl"),
        },
        "win32-x64": {
          "oma-code": file("/v0.1.0/oma-code-win32-x64.exe"),
          ...compiled,
        },
      },
    });
  });

  it("refuses a published program that is not the one that was tried", async () => {
    writeFileSync(join(programs, "oma-code-linux-x64"), "another build");
    await expect(describeIt()).rejects.toThrow(
      "/v0.1.0/oma-code-linux-x64 is not the file that was tried",
    );
  });

  it.each(["tsrs", "ty"] as const)("refuses another %s", async (name) => {
    const pins = compilers.platforms["linux-x64"];
    if (pins) pins[name].url += "?other";
    await expect(describeIt()).rejects.toThrow(
      "?other is not the file that was tried",
    );
  });
});
