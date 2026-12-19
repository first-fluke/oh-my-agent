import { beforeEach, expect, it, vi } from "vitest";
import { ensureSerenaAdapter } from "../../io/serena-adapter.js";
import { daemonKey, readRegistry } from "../../io/serena-daemon.js";
import {
  projectUsesDart,
  serenaContextHasRepl,
  serenaRuntimeRevision,
} from "../../io/serena-managed-runtime.js";
import { collectSerenaAdapterCheck } from "./serena-adapter.js";

vi.mock("../../io/serena-adapter.js", () => ({ ensureSerenaAdapter: vi.fn() }));
vi.mock("../../io/serena-daemon.js", async (importOriginal) => ({
  ...(await importOriginal<typeof import("../../io/serena-daemon.js")>()),
  readRegistry: vi.fn(),
}));
vi.mock("../../io/serena-managed-runtime.js", () => ({
  projectUsesDart: vi.fn(),
  serenaContextHasRepl: vi.fn(),
  serenaRuntimeRevision: vi.fn(),
}));
beforeEach(() => {
  vi.resetAllMocks();
  vi.mocked(projectUsesDart).mockReturnValue(true);
  vi.mocked(serenaContextHasRepl).mockReturnValue(true);
  vi.mocked(ensureSerenaAdapter).mockReturnValue({
    status: "ready",
    revision: "v1",
  });
  vi.mocked(serenaRuntimeRevision).mockReturnValue("v1");
  vi.mocked(readRegistry).mockReturnValue({});
});
it("does not probe or repair an adapter for non-Dart projects", () => {
  vi.mocked(projectUsesDart).mockReturnValue(false);
  expect(collectSerenaAdapterCheck("/repo").applicable).toBe(false);
  expect(ensureSerenaAdapter).not.toHaveBeenCalled();
});
it("reports lost installation and context without repairing either", () => {
  vi.mocked(ensureSerenaAdapter).mockReturnValue({ status: "missing" });
  vi.mocked(serenaContextHasRepl).mockReturnValue(false);
  const result = collectSerenaAdapterCheck("/repo");
  expect(result.issues).toHaveLength(2);
  expect(ensureSerenaAdapter).toHaveBeenCalledExactlyOnceWith(true);
});
it("reports pending runtime revision on existing daemon", () => {
  vi.mocked(readRegistry).mockReturnValue({
    [daemonKey("/repo", "oma", "repl")]: {
      root: "/repo",
      context: "oma",
      agentInterface: "repl",
      port: 12341,
      pid: 42,
      startedAt: "now",
      runtimeRevision: "old",
    },
  });
  expect(collectSerenaAdapterCheck("/repo").pendingRestart).toBe(true);
  vi.mocked(serenaRuntimeRevision).mockReturnValue("old");
  expect(collectSerenaAdapterCheck("/repo").issues).toEqual([]);
});
it("reports a degraded adapter as advisory, not as an issue", () => {
  vi.mocked(ensureSerenaAdapter).mockReturnValue({
    status: "ready",
    revision: "v1",
    degraded:
      "OMA dart adapter disabled: upstream renamed get_dart_project_diagnostics",
    disabled: [
      { part: "dart", reason: "upstream renamed get_dart_project_diagnostics" },
    ],
  });
  const result = collectSerenaAdapterCheck("/repo");
  expect(result.issues).toEqual([]);
  expect(result.advisories).toEqual([
    "OMA dart adapter disabled: upstream renamed get_dart_project_diagnostics",
  ]);
});
