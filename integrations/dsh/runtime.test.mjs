import assert from "node:assert/strict";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { installedOmaVersion, resolveOmaRuntime } from "./runtime.mjs";

test("default runtime executes the installed CLI with the current Node executable", () => {
  const cli = "/plugin/node_modules/oh-my-agent/bin/cli.js";
  const runtime = resolveOmaRuntime({ commandArgs: ["--verbose"] }, (id) => {
    assert.equal(id, "oh-my-agent/bin/cli.js");
    return cli;
  });
  assert.deepEqual(runtime, {
    command: process.execPath,
    commandArgs: [cli, "--verbose"],
  });
});

test("explicit commands bypass dependency resolution and retain their arguments", () => {
  const runtime = resolveOmaRuntime(
    { command: "/custom/oma", commandArgs: ["--custom"] },
    () => assert.fail("explicit commands must not resolve the OMA dependency"),
  );
  assert.deepEqual(runtime, {
    command: "/custom/oma",
    commandArgs: ["--custom"],
  });
});

test("missing dependencies report a reinstall action and preserve the resolver error", () => {
  const cause = new Error("Cannot find module oh-my-agent/bin/cli.js");
  assert.throws(
    () =>
      resolveOmaRuntime({}, () => {
        throw cause;
      }),
    (error) => {
      assert.match(error.message, /Reinstall dsh-plugin-oma/);
      assert.equal(error.cause, cause);
      return true;
    },
  );
});

test("project assets follow whichever CLI release is installed", async (t) => {
  const root = await mkdtemp(join(tmpdir(), "oma-dsh-version-"));
  t.after(() => rm(root, { recursive: true, force: true }));
  const manifest = join(root, "package.json");
  await writeFile(manifest, JSON.stringify({ version: "99.1.2" }));
  const version = installedOmaVersion((id) => {
    assert.equal(id, "oh-my-agent/package.json");
    return manifest;
  });
  assert.equal(version, "99.1.2");
});

// Regression: an exact pin left the plugin on 20.4.1 for seven major versions.
test("the CLI dependency accepts newer releases", async () => {
  const { dependencies } = JSON.parse(
    await readFile(new URL("./package.json", import.meta.url), "utf8"),
  );
  assert.match(dependencies["oh-my-agent"], /^>=\d+\.\d+\.\d+$/);
});
