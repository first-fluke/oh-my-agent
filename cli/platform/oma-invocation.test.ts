import { once } from "node:events";
import {
  mkdirSync,
  mkdtempSync,
  readFileSync,
  realpathSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { afterAll, describe, expect, it } from "vitest";
import { writeLauncher } from "../test/launcher.js";
import { currentOmaInvocation, startOmaDetached } from "./oma-invocation.js";

describe("currentOmaInvocation", () => {
  it("pins the running runtime and an absolute entry script", () => {
    expect(currentOmaInvocation("/opt/node/bin/node", "bin/cli.js")).toEqual([
      "/opt/node/bin/node",
      resolve("bin/cli.js"),
    ]);
  });

  it("falls back to a PATH lookup without an entry script", () => {
    expect(currentOmaInvocation("/opt/node/bin/node", "")).toEqual(["oma"]);
  });
});

describe("startOmaDetached", () => {
  const root = realpathSync(mkdtempSync(join(tmpdir(), "oma start ")));
  afterAll(() => rmSync(root, { recursive: true, force: true }));
  const report = `
    const said = [process.cwd(), ...process.argv.slice(2)];
    require("node:fs").writeFileSync("said.json", JSON.stringify(said));
  `;
  const said = () => JSON.parse(readFileSync(join(root, "said.json"), "utf8"));

  it("starts the launcher that npm installs, on Windows a .cmd", async () => {
    const oma = writeLauncher(join(root, "oma"), "node", report);
    const child = startOmaDetached(["code", "install"], root, [oma]);
    expect(await once(child, "exit")).toEqual([0, null]);
    expect(said()).toEqual([root, "code", "install"]);
  });

  it("starts Node with the script of an oma without a launcher", async () => {
    const script = join(root, "cli.cjs");
    writeFileSync(script, report);
    const child = startOmaDetached(["code", "install"], root, [
      process.execPath,
      script,
    ]);
    expect(await once(child, "exit")).toEqual([0, null]);
    expect(said()).toEqual([root, "code", "install"]);
  });
});

describe("stable Node in invocations", () => {
  const root = mkdtempSync(join(tmpdir(), "oma-stable-node-"));
  afterAll(() => rmSync(root, { recursive: true, force: true }));
  const mise = join(root, "mise");
  mkdirSync(join(mise, "shims"), { recursive: true });
  writeFileSync(join(mise, "shims", "node"), "");
  const versioned = join(mise, "installs", "node", "26.13.0", "bin", "node");

  it("replaces a per-patch mise node with the shim", () => {
    expect(currentOmaInvocation(versioned, "bin/cli.js")).toEqual([
      join(mise, "shims", "node"),
      resolve("bin/cli.js"),
    ]);
  });

  it("invokes the oma shim instead of node + a versioned entry", () => {
    writeFileSync(join(mise, "shims", "oma"), "");
    const entry = join(
      mise,
      "installs",
      "node",
      "26.13.0",
      "lib",
      "node_modules",
      "oh-my-agent",
      "dist",
      "cli.js",
    );
    expect(currentOmaInvocation(versioned, entry)).toEqual([
      join(mise, "shims", "oma"),
    ]);
  });
});
