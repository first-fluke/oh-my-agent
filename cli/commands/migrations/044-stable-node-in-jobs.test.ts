import {
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
  rewriteJobFiles,
  rewriteVersionedNodePaths,
} from "./044-stable-node-in-jobs.js";

const roots: string[] = [];
afterEach(() => {
  for (const r of roots) rmSync(r, { recursive: true, force: true });
  roots.length = 0;
});

function home(): string {
  const dir = mkdtempSync(join(tmpdir(), "oma-migrate-044-"));
  roots.push(dir);
  return dir;
}

const stableOptions = (mise: string) => ({
  exists: (p: string) => p === `${mise}/shims/node`,
});

describe("044 stable node in jobs", () => {
  it("rewrites the program and PATH of a launchd plist and reloads it", () => {
    const h = home();
    const mise = `${h}/.local/share/mise`;
    const dir = join(h, "Library", "LaunchAgents");
    mkdirSync(dir, { recursive: true });
    const file = join(dir, "dev.oma.sch_abc.plist");
    writeFileSync(
      file,
      `<array><string>${mise}/installs/node/26.13.0/bin/node</string><string>/x/cli.ts</string></array>` +
        `<key>PATH</key><string>${mise}/installs/node/26.13.0/bin:/usr/bin</string>`,
    );
    const other = join(dir, "com.other.plist");
    writeFileSync(
      other,
      `<string>${mise}/installs/node/26.13.0/bin/node</string>`,
    );
    const reload = vi.fn();

    const actions = rewriteJobFiles({
      homeDir: h,
      platform: "darwin",
      options: stableOptions(mise),
      reload,
    });

    const out = readFileSync(file, "utf8");
    expect(actions).toHaveLength(1);
    expect(out).toContain(`<string>${mise}/shims/node</string>`);
    expect(out).toContain(`<string>${mise}/shims:/usr/bin</string>`);
    expect(out).not.toContain("26.13.0");
    expect(reload).toHaveBeenCalledWith({
      kind: "launchd",
      label: "dev.oma.sch_abc",
      file,
    });
    expect(readFileSync(other, "utf8")).toContain("26.13.0");
  });

  it("rewrites systemd units and is idempotent", () => {
    const h = home();
    const mise = `${h}/.local/share/mise`;
    const dir = join(h, ".config", "systemd", "user");
    mkdirSync(dir, { recursive: true });
    const file = join(dir, "oma-agentmemory.service");
    writeFileSync(
      file,
      `Environment=PATH=${mise}/installs/node/26.13.0/bin:/usr/bin\nExecStart="${mise}/installs/node/26.13.0/bin/node" "/x/cli.ts"\n`,
    );
    const args = {
      homeDir: h,
      platform: "linux" as const,
      options: stableOptions(mise),
      reload: vi.fn(),
    };
    expect(rewriteJobFiles(args)).toHaveLength(1);
    expect(readFileSync(file, "utf8")).toBe(
      `Environment=PATH=${mise}/shims:/usr/bin\nExecStart="${mise}/shims/node" "/x/cli.ts"\n`,
    );
    expect(rewriteJobFiles(args)).toHaveLength(0);
  });

  it("leaves text without a stable replacement untouched", () => {
    const text =
      "<string>/h/.local/share/mise/installs/node/26.13.0/bin/node</string>";
    expect(rewriteVersionedNodePaths(text, { exists: () => false })).toBe(text);
  });

  it("collapses node + versioned entry to the oma shim in plist and unit files", () => {
    const mise = "/h/.local/share/mise";
    const exists = (p: string) =>
      p === `${mise}/shims/node` || p === `${mise}/shims/oma`;
    const entry = `${mise}/installs/node/26.13.0/lib/node_modules/oh-my-agent/dist/cli.js`;
    const node = `${mise}/installs/node/26.13.0/bin/node`;
    expect(
      rewriteVersionedNodePaths(
        `<array><string>${node}</string>\n  <string>${entry}</string><string>schedule</string></array>`,
        { exists },
      ),
    ).toBe(
      `<array><string>${mise}/shims/oma</string><string>schedule</string></array>`,
    );
    expect(
      rewriteVersionedNodePaths(`ExecStart="${node}" "${entry}" "serena"`, {
        exists,
      }),
    ).toBe(`ExecStart="${mise}/shims/oma" "serena"`);
  });

  it("repoints the entry through the major symlink when there is no oma shim", () => {
    const mise = "/h/.local/share/mise";
    const script = `${mise}/installs/node/26/lib/node_modules/oh-my-agent/dist/cli.js`;
    const exists = (p: string) => p === `${mise}/shims/node` || p === script;
    expect(
      rewriteVersionedNodePaths(
        `<string>${mise}/installs/node/26.13.0/bin/node</string><string>${mise}/installs/node/26.13.0/lib/node_modules/oh-my-agent/dist/cli.js</string>`,
        { exists },
      ),
    ).toBe(`<string>${mise}/shims/node</string><string>${script}</string>`);
  });

  it("re-registers Windows tasks instead of editing text", () => {
    const repairWindows = vi.fn(() => ["task re-registered"]);
    expect(
      rewriteJobFiles({ homeDir: home(), platform: "win32", repairWindows }),
    ).toEqual(["task re-registered"]);
    expect(repairWindows).toHaveBeenCalledOnce();
  });
});
