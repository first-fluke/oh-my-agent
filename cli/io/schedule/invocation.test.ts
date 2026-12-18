import { describe, expect, it, vi } from "vitest";

vi.mock("../../utils/stable-node.js", async (importOriginal) => {
  const original =
    await importOriginal<typeof import("../../utils/stable-node.js")>();
  const exists = (p: string) =>
    p === "/Users/u/.local/share/mise/shims/node" ||
    p === "/Users/u/.local/share/mise/shims/oma";
  return {
    ...original,
    stabilizeArgv: (argv: readonly string[], markers?: readonly string[]) =>
      original.stabilizeArgv(argv, markers, { exists }),
    stabilizeLaunch: (launch: { command: string; prefixArgs: string[] }) =>
      original.stabilizeLaunch(launch, { exists }),
  };
});

import {
  hasVersionedLauncher,
  persistentScheduleCommand,
} from "./invocation.js";
import { isStaleScheduleCommand } from "./port.js";

const MISE = "/Users/u/.local/share/mise";
const NODE = `${MISE}/installs/node/26.13.0/bin/node`;
const ENTRY = `${MISE}/installs/node/26.13.0/lib/node_modules/oh-my-agent/dist/cli.js`;
const TAIL = [
  "schedule",
  "run",
  "sch_1",
  "--oma-home",
  "/h",
  "--registration",
  "x",
];

describe("stable launcher in persisted schedule commands", () => {
  it("collapses node + versioned entry to the oma shim", () => {
    expect(persistentScheduleCommand([NODE, ENTRY, ...TAIL])).toEqual([
      `${MISE}/shims/oma`,
      ...TAIL,
    ]);
  });

  it("stabilizes a bare per-patch node used with a source entry", () => {
    expect(
      persistentScheduleCommand([
        NODE,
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
    const argv = [
      "/usr/local/bin/node",
      "/opt/oma/cli.ts",
      "schedule",
      "run",
      "sch_1",
    ];
    expect(persistentScheduleCommand(argv)).toEqual(argv);
  });

  it("flags a registration whose launcher is per-patch as stale", () => {
    expect(hasVersionedLauncher([NODE, ENTRY, ...TAIL])).toBe(true);
    expect(hasVersionedLauncher([`${MISE}/shims/oma`, ...TAIL])).toBe(false);
    expect(isStaleScheduleCommand([NODE, ENTRY, ...TAIL], "sch_1")).toBe(true);
  });
});
