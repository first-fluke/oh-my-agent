import { mkdirSync, mkdtempSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { projectDart } from "../../io/dart-sdk.js";
import { checkDart } from "./check.js";
import { checkDartPackage } from "./dart-package.js";

vi.mock("../../io/dart-sdk.js", () => ({ projectDart: vi.fn() }));
vi.mock("./dart-package.js", () => ({ checkDartPackage: vi.fn() }));

let root: string;

beforeEach(() => {
  root = realpathSync(mkdtempSync(join(tmpdir(), "oma-dart-check-")));
  mkdirSync(join(root, ".git"));
  mkdirSync(join(root, "apps/mobile"), { recursive: true });
  vi.spyOn(process, "cwd").mockReturnValue(join(root, "apps"));
  vi.spyOn(console, "error").mockImplementation(() => {});
  vi.mocked(checkDartPackage).mockResolvedValue(1);
  vi.mocked(projectDart).mockReturnValue("/sdk/dart");
});

afterEach(() => {
  vi.restoreAllMocks();
  rmSync(root, { recursive: true, force: true });
});

it("checks a package of the repository with the project's SDK", async () => {
  const options = { project: "apps/mobile", timeout: "5", staged: true };

  expect(await checkDart(options)).toBe(1);
  const asked = { root, folder: "apps/mobile", seconds: 5, staged: true };
  expect(checkDartPackage).toHaveBeenLastCalledWith({
    ...asked,
    dart: "/sdk/dart",
  });

  // The folder stands in for another SDK.
  await checkDart({ ...options, dartSdk: root });
  expect(checkDartPackage).toHaveBeenLastCalledWith({ ...asked, dart: root });
});

it.each([
  [{ timeout: "0" }, "--timeout must be between 1 and 120"],
  [{ project: ".." }, "--project must be inside the repository"],
])("refuses %j", async (options, reason) => {
  expect(await checkDart({ project: ".", timeout: "5", ...options })).toBe(2);
  expect(console.error).toHaveBeenLastCalledWith(
    `Serena Dart check incomplete: ${reason}`,
  );
  expect(checkDartPackage).not.toHaveBeenCalled();
});

it("says why a check is incomplete", async () => {
  vi.mocked(projectDart).mockReturnValue(undefined);
  expect(await checkDart({ project: ".", timeout: "5" })).toBe(2);
  expect(console.error).toHaveBeenLastCalledWith(
    expect.stringContaining("A project Dart SDK is required"),
  );

  vi.mocked(projectDart).mockReturnValue("/sdk/dart");
  vi.mocked(checkDartPackage).mockRejectedValue(new Error("run pub get"));
  expect(await checkDart({ project: ".", timeout: "5" })).toBe(2);
  expect(console.error).toHaveBeenLastCalledWith(
    "Serena Dart check incomplete: run pub get",
  );
});
