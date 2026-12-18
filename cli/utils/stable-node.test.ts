import { describe, expect, it } from "vitest";
import {
  resolveStableNode,
  stableExecutable,
  stablePathEntries,
  stablePathList,
} from "./stable-node.js";

const present = (...files: string[]) => ({
  exists: (p: string) => files.includes(p),
});

const MISE = "/Users/u/.local/share/mise";

describe("resolveStableNode", () => {
  it("maps a mise install path to the shims dir, then the major symlink", () => {
    const result = resolveStableNode(
      `${MISE}/installs/node/26.13.0/bin/node`,
      present(`${MISE}/shims/node`, `${MISE}/installs/node/26/bin/node`),
    );
    expect(result.command).toBe(`${MISE}/shims/node`);
    expect(result.pathDirs).toEqual([
      `${MISE}/shims`,
      `${MISE}/installs/node/26/bin`,
    ]);
  });

  it("uses the mise major symlink when there are no shims", () => {
    const result = resolveStableNode(
      `${MISE}/installs/node/26.13.0/bin/node`,
      present(`${MISE}/installs/node/26/bin/node`),
    );
    expect(result.command).toBe(`${MISE}/installs/node/26/bin/node`);
    expect(result.pathDirs).toEqual([`${MISE}/installs/node/26/bin`]);
  });

  it("never returns the input patch folder when a stable entry exists", () => {
    const input = `${MISE}/installs/node/26.13.0/bin/node`;
    const result = resolveStableNode(input, present(`${MISE}/shims/node`));
    expect(result.command).not.toContain("26.13.0");
  });

  it("maps asdf, volta, nodenv, fnm and nvm to their stable entries", () => {
    expect(
      resolveStableNode(
        "/h/.asdf/installs/nodejs/22.1.0/bin/node",
        present("/h/.asdf/shims/node"),
      ).command,
    ).toBe("/h/.asdf/shims/node");
    expect(
      resolveStableNode(
        "/h/.volta/tools/image/node/22.1.0/bin/node",
        present("/h/.volta/bin/node"),
      ).command,
    ).toBe("/h/.volta/bin/node");
    expect(
      resolveStableNode(
        "/h/.nodenv/versions/22.1.0/bin/node",
        present("/h/.nodenv/shims/node"),
      ).command,
    ).toBe("/h/.nodenv/shims/node");
    expect(
      resolveStableNode(
        "/h/.local/share/fnm/node-versions/v22.1.0/installation/bin/node",
        present("/h/.local/share/fnm/aliases/default/bin/node"),
      ).command,
    ).toBe("/h/.local/share/fnm/aliases/default/bin/node");
    expect(
      resolveStableNode(
        "/h/.nvm/versions/node/v22.1.0/bin/node",
        present("/h/.nvm/current/bin/node"),
      ).command,
    ).toBe("/h/.nvm/current/bin/node");
  });

  it("maps scoop and mise Windows paths", () => {
    expect(
      resolveStableNode(
        "C:\\Users\\u\\scoop\\apps\\nodejs\\22.1.0\\node.exe",
        present("C:\\Users\\u\\scoop\\apps\\nodejs\\current\\node.exe"),
      ),
    ).toEqual({
      command: "C:\\Users\\u\\scoop\\apps\\nodejs\\current\\node.exe",
      pathDirs: ["C:\\Users\\u\\scoop\\apps\\nodejs\\current"],
    });
    expect(
      resolveStableNode(
        "C:\\Users\\u\\scoop\\apps\\nodejs-lts\\22.1.0\\node.exe",
        present("C:\\Users\\u\\scoop\\apps\\nodejs-lts\\current\\node.exe"),
      ).command,
    ).toBe("C:\\Users\\u\\scoop\\apps\\nodejs-lts\\current\\node.exe");
    expect(
      resolveStableNode(
        "C:\\Users\\u\\AppData\\Local\\mise\\installs\\node\\26.13.0\\node.exe",
        present("C:\\Users\\u\\AppData\\Local\\mise\\shims\\node.exe"),
      ).command,
    ).toBe("C:\\Users\\u\\AppData\\Local\\mise\\shims\\node.exe");
  });

  it("falls back to a system node when no stable manager entry exists", () => {
    expect(
      resolveStableNode(
        `${MISE}/installs/node/26.13.0/bin/node`,
        present("/opt/homebrew/bin/node"),
      ),
    ).toEqual({
      command: "/opt/homebrew/bin/node",
      pathDirs: ["/opt/homebrew/bin"],
    });
  });

  it("keeps the input when nothing stable exists", () => {
    const input = `${MISE}/installs/node/26.13.0/bin/node`;
    expect(resolveStableNode(input, present())).toEqual({
      command: input,
      pathDirs: [],
    });
  });

  it("keeps a plain system node untouched", () => {
    expect(
      resolveStableNode("/usr/local/bin/node", present("/usr/local/bin/node")),
    ).toEqual({ command: "/usr/local/bin/node", pathDirs: [] });
    expect(
      resolveStableNode("C:\\Program Files\\nodejs\\node.exe", present()),
    ).toEqual({
      command: "C:\\Program Files\\nodejs\\node.exe",
      pathDirs: [],
    });
  });

  it("keeps an already-stable mise path", () => {
    const shim = `${MISE}/shims/node`;
    expect(resolveStableNode(shim, present(shim)).command).toBe(shim);
    const major = `${MISE}/installs/node/26/bin/node`;
    expect(resolveStableNode(major, present(major)).command).toBe(major);
  });
});

describe("stablePathEntries / stablePathList", () => {
  it("replaces a versioned bin dir with the stable dirs", () => {
    expect(
      stablePathEntries(
        `${MISE}/installs/node/26.13.0/bin`,
        present(`${MISE}/shims/node`, `${MISE}/installs/node/26/bin/node`),
      ),
    ).toEqual([`${MISE}/shims`, `${MISE}/installs/node/26/bin`]);
  });

  it("leaves unrelated entries and unresolved versioned dirs alone", () => {
    expect(stablePathEntries("/usr/bin", present())).toEqual(["/usr/bin"]);
    const versioned = `${MISE}/installs/node/26.13.0/bin`;
    expect(stablePathEntries(versioned, present())).toEqual([versioned]);
  });

  it("dedupes a list", () => {
    expect(
      stablePathList(
        [
          `${MISE}/installs/node/26.13.0/bin`,
          `${MISE}/installs/node/26.12.0/bin`,
          "/usr/bin",
        ],
        present(`${MISE}/shims/node`),
      ),
    ).toEqual([`${MISE}/shims`, "/usr/bin"]);
  });
});

describe("stableExecutable", () => {
  it("maps a global npm binary to its shim by file name", () => {
    expect(
      stableExecutable(
        `${MISE}/installs/node/26.13.0/bin/agentmemory`,
        present(`${MISE}/shims/agentmemory`),
      ),
    ).toBe(`${MISE}/shims/agentmemory`);
  });

  it("keeps the binary when no shim exists", () => {
    const input = `${MISE}/installs/node/26.13.0/bin/agentmemory`;
    expect(stableExecutable(input, present())).toBe(input);
  });
});
