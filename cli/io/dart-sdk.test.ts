import { execFileSync } from "node:child_process";
import {
  mkdirSync,
  mkdtempSync,
  realpathSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { projectDart, resolveDartExecutable } from "./dart-sdk.js";

vi.mock("node:child_process", () => ({ execFileSync: vi.fn() }));

let root: string;

beforeEach(() => {
  root = realpathSync(mkdtempSync(join(tmpdir(), "oma-dart-sdk-")));
});
afterEach(() => {
  rmSync(root, { recursive: true, force: true });
  vi.resetAllMocks();
});

it("resolves the SDK binary, which is dart.exe on Windows", () => {
  const flutter = join(root, "other/bin");
  const bin = join(flutter, "cache/dart-sdk/bin");
  mkdirSync(bin, { recursive: true });
  // Flutter's own launcher script, which Windows cannot start.
  writeFileSync(join(flutter, "dart"), "#!/bin/sh\n");
  vi.mocked(execFileSync).mockImplementation((_command, args) =>
    join(flutter, String(args?.[1])),
  );

  // No SDK downloaded yet.
  expect(() => resolveDartExecutable(root, "mise", "win32")).toThrow(
    "not the Dart SDK's dart.exe",
  );
  expect(resolveDartExecutable(root, "mise", "linux")).toBe(
    join(flutter, "dart"),
  );

  for (const name of ["dart", "dart.exe"]) writeFileSync(join(bin, name), "");
  expect(resolveDartExecutable(root, "mise", "win32")).toBe(
    join(bin, "dart.exe"),
  );
  expect(resolveDartExecutable(root, "mise", "darwin")).toBe(join(bin, "dart"));
});

it("uses a standalone Dart SDK from mise on Windows", () => {
  const dart = join(root, "dart.exe");
  writeFileSync(dart, "");
  vi.mocked(execFileSync).mockImplementation((_command, args) => {
    if (args?.[1] === "flutter") throw new Error("flutter is not active");
    return dart;
  });
  expect(resolveDartExecutable(root, undefined, "win32")).toBe(dart);
});

it("takes the SDK that the project configures, and else what mise has", () => {
  const dart = join(root, "dart");
  writeFileSync(dart, "");
  vi.mocked(execFileSync).mockImplementation(() => {
    throw new Error("mise has no Dart");
  });
  expect(projectDart(root)).toBeUndefined();

  mkdirSync(join(root, ".serena"));
  const configure = (path: string) =>
    writeFileSync(
      join(root, ".serena/project.yml"),
      `ls_specific_settings:\n  dart:\n    dart_executable: ${JSON.stringify(path)}\n`,
    );
  configure(dart);
  expect(projectDart(root)).toBe(dart);

  configure(join(root, "gone"));
  expect(() => projectDart(root)).toThrow("ENOENT");
});
