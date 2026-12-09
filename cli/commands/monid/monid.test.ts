import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  buildDiscoverArgs,
  buildInspectArgs,
  buildRunArgs,
  buildRunsGetArgs,
  buildSetupArgs,
} from "./command.js";
import {
  DEFAULT_MONID_CONFIG,
  loadMonidConfig,
  MONID_PACKAGE,
  type MonidSpawn,
  monidCommandLine,
  monidConfigFrom,
  runMonidCli,
} from "./resolve.js";

describe("oma monid wrapper (bunx @monid-ai/cli)", () => {
  let cwd: string;
  beforeEach(() => {
    cwd = fs.mkdtempSync(path.join(os.tmpdir(), "oma-monid-cwd-"));
  });
  afterEach(() => {
    fs.rmSync(cwd, { recursive: true, force: true });
    vi.restoreAllMocks();
  });

  it("defaults keep the oma client label and the @latest package spec", () => {
    expect(monidConfigFrom(undefined)).toEqual({
      client: "oma",
      package: "@monid-ai/cli@latest",
    });
    expect(monidConfigFrom({ client: "  ", package: 42 })).toEqual(
      DEFAULT_MONID_CONFIG,
    );
    expect(monidCommandLine(MONID_PACKAGE, ["discover", "--query", "x"])).toBe(
      "bunx @monid-ai/cli@latest discover --query x",
    );
  });

  it("reads the monid section from .agents/oma-config.yaml", () => {
    fs.mkdirSync(path.join(cwd, ".agents"), { recursive: true });
    fs.writeFileSync(
      path.join(cwd, ".agents", "oma-config.yaml"),
      "language: en\nmonid:\n  client: my-agent\n  package: '@monid-ai/cli@0.1.9'\n",
    );
    expect(loadMonidConfig(cwd)).toEqual({
      client: "my-agent",
      package: "@monid-ai/cli@0.1.9",
    });
  });

  it("setup defaults --client to oma and passes --email only when given", () => {
    const cfg = monidConfigFrom(undefined);
    expect(buildSetupArgs({}, cfg)).toEqual(["setup", "--client", "oma"]);
    expect(buildSetupArgs({ email: "user@example.com" }, cfg)).toEqual([
      "setup",
      "--client",
      "oma",
      "--email",
      "user@example.com",
    ]);
    // flag beats config; blank flag falls back to config
    const custom = monidConfigFrom({ client: "my-agent" });
    expect(buildSetupArgs({ client: "flag-agent" }, custom)).toEqual([
      "setup",
      "--client",
      "flag-agent",
    ]);
    expect(buildSetupArgs({ client: "  " }, custom)).toEqual([
      "setup",
      "--client",
      "my-agent",
    ]);
    expect(buildSetupArgs({ email: " " }, cfg)).toEqual([
      "setup",
      "--client",
      "oma",
    ]);
  });

  it("builds discover/inspect argv in the upstream flag spellings", () => {
    expect(buildDiscoverArgs("amazon product prices", {})).toEqual([
      "discover",
      "--query",
      "amazon product prices",
    ]);
    expect(
      buildDiscoverArgs("twitter posts", {
        limit: "5",
        minScore: "0.7",
        includeUnavailable: true,
        tags: "free,promotion",
        excludeTags: "promotion",
        json: true,
      }),
    ).toEqual([
      "discover",
      "--query",
      "twitter posts",
      "--limit",
      "5",
      "--min-score",
      "0.7",
      "--include-unavailable",
      "--tags",
      "free,promotion",
      "--exclude-tags",
      "promotion",
      "--json",
    ]);
    expect(
      buildInspectArgs({
        provider: "apify",
        endpoint: "/apidojo/tweet-scraper",
      }),
    ).toEqual([
      "inspect",
      "--provider",
      "apify",
      "--endpoint",
      "/apidojo/tweet-scraper",
    ]);
  });

  it("builds run argv, including the optional -w value forms", () => {
    expect(
      buildRunArgs({
        provider: "apify",
        endpoint: "/apidojo/tweet-scraper",
        input: '{"searchTerms":["AI"]}',
      }),
    ).toEqual([
      "run",
      "--provider",
      "apify",
      "--endpoint",
      "/apidojo/tweet-scraper",
      "--input",
      '{"searchTerms":["AI"]}',
    ]);
    expect(buildRunArgs({ provider: "p", endpoint: "e", wait: true })).toEqual([
      "run",
      "--provider",
      "p",
      "--endpoint",
      "e",
      "--wait",
    ]);
    expect(
      buildRunArgs({
        provider: "p",
        endpoint: "e",
        inputFile: "in.json",
        query: '{"lang":"en"}',
        path: '{"id":"1"}',
        wait: "30",
        output: "out.json",
        save: "run.json",
        json: true,
      }),
    ).toEqual([
      "run",
      "--provider",
      "p",
      "--endpoint",
      "e",
      "--input-file",
      "in.json",
      "--query",
      '{"lang":"en"}',
      "--path",
      '{"id":"1"}',
      "--wait",
      "30",
      "--output",
      "out.json",
      "--save",
      "run.json",
      "--json",
    ]);
    expect(
      buildRunsGetArgs({ runId: "run_1", wait: true, output: "out.json" }),
    ).toEqual(["runs", "get", "run_1", "--wait", "--output", "out.json"]);
    expect(buildRunsGetArgs({ runIdOption: "run_2", json: true })).toEqual([
      "runs",
      "get",
      "--run-id",
      "run_2",
      "--json",
    ]);
  });

  it("spawns bunx with the configured package and propagates the exit code", async () => {
    const calls: Array<{ file: string; args: string[] }> = [];
    const spawn: MonidSpawn = (file, args) => {
      calls.push({ file, args });
      return { status: 3 };
    };
    const code = await runMonidCli(["whoami"], {
      cwd,
      config: monidConfigFrom({ package: "@monid-ai/cli@0.1.9" }),
      spawn,
    });
    expect(code).toBe(3);
    expect(calls).toEqual([
      { file: "bunx", args: ["@monid-ai/cli@0.1.9", "whoami"] },
    ]);
  });

  it("reports a missing bunx with an install hint and exit 1", async () => {
    const err = vi.spyOn(console, "error").mockImplementation(() => {});
    const missing = Object.assign(new Error("spawn bunx ENOENT"), {
      code: "ENOENT",
    });
    const code = await runMonidCli(["whoami"], {
      cwd,
      spawn: () => ({ status: null, error: missing }),
    });
    expect(code).toBe(1);
    expect(err).toHaveBeenCalledWith(expect.stringContaining("bunx not found"));
  });
});
