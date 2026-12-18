import { describe, expect, it, vi } from "vitest";

vi.mock("../../utils/stable-node.js", () => ({
  resolveStableNode: (p: string) => ({
    command: p.replace(/installs\/node\/[\d.]+\/bin/, "shims"),
    pathDirs: [],
  }),
}));

import { persistentScheduleCommand, stabilizeLauncher } from "./invocation.js";
import { isStaleScheduleCommand } from "./port.js";

const MISE = "/Users/u/.local/share/mise";
const VERSIONED = `${MISE}/installs/node/26.13.0/bin/node`;

describe("stable launcher in persisted schedule commands", () => {
  it("stabilizes the node launcher but keeps oma and the arguments", () => {
    expect(stabilizeLauncher("oma")).toBe("oma");
    expect(
      persistentScheduleCommand([
        VERSIONED,
        "/opt/oma/cli.ts",
        "schedule",
        "run",
        "sch_1",
      ]),
    ).toEqual([
      `${MISE}/shims/node`,
      "/opt/oma/cli.ts",
      "schedule",
      "run",
      "sch_1",
    ]);
  });

  it("keeps a plain system node", () => {
    expect(
      persistentScheduleCommand([
        "/usr/local/bin/node",
        "/opt/oma/cli.ts",
        "schedule",
        "run",
        "sch_1",
      ]),
    ).toEqual([
      "/usr/local/bin/node",
      "/opt/oma/cli.ts",
      "schedule",
      "run",
      "sch_1",
    ]);
  });

  it("flags a registration whose launcher is a per-patch node as stale", () => {
    const tail = [
      "schedule",
      "run",
      "sch_1",
      "--oma-home",
      "/h",
      "--registration",
      "x",
    ];
    expect(isStaleScheduleCommand([VERSIONED, ...tail], "sch_1")).toBe(true);
  });
});
