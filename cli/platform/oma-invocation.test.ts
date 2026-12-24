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
import {
  currentOmaInvocation,
  pinnedServicePath,
  startOmaDetached,
  systemdExecStart,
  windowsTaskExec,
} from "./oma-invocation.js";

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
    const child = startOmaDetached(["serena", "handshake"], root, [oma]);
    expect(await once(child, "exit")).toEqual([0, null]);
    expect(said()).toEqual([root, "serena", "handshake"]);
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

describe("storage root argument escaping", () => {
  it("keeps systemd percent specifiers and variable-like path segments literal", () => {
    expect(
      systemdExecStart(["/bin/oma"], ["--oma-home", "/data/100%/$cache"]),
    ).toBe('"/bin/oma" "--oma-home" "/data/100%%/$$cache"');
  });
  it("quotes Windows storage roots containing spaces without a shell", () => {
    expect(
      windowsTaskExec(["C:\\oma.exe"], ["--oma-home", "C:\\OMA Data\\"])
        .arguments,
    ).toBe(
      "--headless &quot;C:\\oma.exe&quot; --oma-home &quot;C:\\OMA Data\\\\&quot;",
    );
  });
});

describe("pinnedServicePath", () => {
  it("puts the pinned runtime's directory first", () => {
    expect(pinnedServicePath(["/opt/node/bin/node", "/x"], "/usr/bin")).toBe(
      "/opt/node/bin:/usr/bin",
    );
    expect(pinnedServicePath(["oma"], "/usr/bin")).toBe("/usr/bin");
  });
});

describe("stable Node in service invocations", () => {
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

  it("lists the stable dir, not the patch folder, in the service PATH", () => {
    // Looked up by folder, where a Windows host expects node.exe.
    writeFileSync(join(mise, "shims", "node.exe"), "");
    const path = pinnedServicePath([versioned, "/x"], "/usr/bin");
    expect(path).toBe(`${join(mise, "shims")}:/usr/bin`);
    expect(path).not.toContain("26.13.0");
  });
});
