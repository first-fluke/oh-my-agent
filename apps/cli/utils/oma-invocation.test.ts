import { expect, it } from "vitest";
import { resolveOmaInvocation } from "./oma-invocation.js";

it.each([
  ["/opt/oma/bin/cli-hook.js", "/opt/oma/bin/cli.js"],
  ["C:\\project\\cli\\cli-hook.ts", "C:\\project\\cli\\cli.ts"],
  ["cli/cli.ts", "cli/cli.ts"],
])("dispatches from %s through the full CLI", (entry, full) => {
  expect(resolveOmaInvocation("runtime", entry)).toEqual({
    command: "runtime",
    prefixArgs: [full],
  });
});

it("does not run a similarly named host script as the CLI", () => {
  expect(resolveOmaInvocation("runtime", "/vendor/my-cli-hook.js")).toEqual({
    command: "oma",
    prefixArgs: [],
  });
});
