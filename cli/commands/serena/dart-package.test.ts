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
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { answeringOmaCode } from "../../__tests__/fake-oma-code.js";
import { checkDartPackage } from "./dart-package.js";

const VERSION = 'Dart SDK version: 3.13.4 (stable) on "macos_arm64"';

// Windows starts no script by its first line.
describe.skipIf(process.platform === "win32")("checkDartPackage", () => {
  let folder: string;
  let root: string;
  let dart: string;
  let printed: string[];

  const git = (...args: string[]) => execFileSync("git", args, { cwd: root });
  const check = (options: { staged?: boolean } = {}) =>
    checkDartPackage({
      root,
      folder: "apps/mobile",
      dart,
      seconds: 60,
      ...options,
    });
  /** The program finds these files in the package and says this about them. */
  const answer = (diagnostics: unknown, files = ["lib/cart.dart"]) =>
    answeringOmaCode(folder, {
      files: {
        status: "complete",
        result: files.map((path) => `apps/mobile/${path}`),
      },
      diagnostics,
    });

  beforeEach(() => {
    folder = realpathSync(mkdtempSync(join(tmpdir(), "oma-dart-package-")));
    root = join(folder, "shop");
    mkdirSync(join(root, "apps/mobile/lib"), { recursive: true });
    writeFileSync(join(root, "apps/mobile/pubspec.yaml"), "name: mobile\n");
    writeFileSync(join(root, "apps/mobile/lib/cart.dart"), "class Cart {}\n");
    dart = join(folder, "dart");
    writeFileSync(dart, `#!/bin/sh\necho '${VERSION}'\n`, { mode: 0o755 });
    printed = [];
    vi.spyOn(console, "log").mockImplementation((line) => printed.push(line));
  });
  afterEach(() => {
    vi.restoreAllMocks();
    vi.unstubAllEnvs();
    rmSync(folder, { recursive: true, force: true });
  });

  it("prints what the project's SDK finds in the files that it analyzes", async () => {
    const asked = answer(
      {
        status: "complete",
        result: [
          {
            path: "apps/mobile/lib/cart.dart",
            line: 3,
            column: 5,
            severity: "error",
            code: "undefined_identifier",
            message: "Undefined name 'total'.",
          },
          {
            path: "apps/mobile/pubspec.yaml",
            line: 1,
            column: 1,
            severity: "info",
            message: "No description.",
          },
        ],
        excluded: ["apps/mobile/lib/cart.g.dart"],
      },
      [
        ".dart_tool/build/generated.dart",
        "lib/cart.dart",
        "lib/cart.g.dart",
        "pubspec.yaml",
      ],
    );

    expect(await check()).toBe(1);
    expect(printed).toEqual([
      "apps/mobile/lib/cart.dart:3: undefined_identifier: Undefined name 'total'.",
      "apps/mobile/pubspec.yaml:1: diagnostic: No description.",
      `Serena Dart: analysis complete, 2 issue(s); ${VERSION}`,
    ]);
    expect(asked()).toMatchObject([
      {
        args: ["ask", "--project", root, "--timeout", "60"],
        dart,
        question: {
          operation: "files",
          globs: ["*.dart", "pubspec.yaml", "analysis_options.yaml"],
          paths: ["apps/mobile"],
          ignored: true,
        },
      },
      {
        args: ["ask", "--project", root, "--timeout", "60"],
        dart,
        question: {
          operation: "diagnostics",
          paths: [
            "apps/mobile/lib/cart.dart",
            "apps/mobile/lib/cart.g.dart",
            "apps/mobile/pubspec.yaml",
          ],
          severity: "info",
        },
      },
    ]);
  });

  it("returns 0 for a package without findings", async () => {
    answer({ status: "complete", result: [] });

    expect(await check()).toBe(0);
    expect(printed).toEqual([
      `Serena Dart: analysis complete, 0 issue(s); ${VERSION}`,
    ]);
  });

  const incomplete = (why: string) => ({
    status: "incomplete",
    partial: [],
    open: [{ why, message: `${why}: apps/mobile/lib/cart.dart` }],
    omitted: 0,
  });
  it.each([
    [incomplete("unread"), "unread: apps/mobile/lib/cart.dart"],
    [incomplete("changed"), "Project changed during analysis; retry"],
    [{ status: "refused", message: "run pub get" }, "run pub get"],
  ])("never takes %j for a clean package", async (reply, message) => {
    answer(reply);

    await expect(check()).rejects.toThrow(message);
    expect(printed).toEqual([]);
  });

  it("needs a package with Dart files", async () => {
    answer({ status: "complete", result: [] }, ["pubspec.yaml"]);
    await expect(check()).rejects.toThrow("No Dart source files");

    rmSync(join(root, "apps/mobile/pubspec.yaml"));
    await expect(check()).rejects.toThrow("Expected a pub package");
  });

  it("checks the index only while the files on the disk agree with it", async () => {
    answer({ status: "complete", result: [] });
    git("init", "--quiet");
    git("add", ".");
    expect(await check({ staged: true })).toBe(0);

    writeFileSync(join(root, "apps/mobile/lib/new.dart"), "");
    writeFileSync(join(root, "apps/mobile/pubspec.yaml"), "name: changed\n");
    await expect(check({ staged: true })).rejects.toThrow(
      "Mobile analysis inputs differ from the index: apps/mobile/pubspec.yaml, apps/mobile/lib/new.dart",
    );

    git("add", ".");
    writeFileSync(join(root, "apps/mobile/notes.txt"), "not read by Dart");
    expect(await check({ staged: true })).toBe(0);
  });

  it("notices when the index changes during the analysis", async () => {
    answer({ status: "complete", result: [] });
    git("init", "--quiet");
    git("add", ".");
    const file = "apps/mobile/lib/cart.dart";
    writeFileSync(dart, `#!/bin/sh\necho >> ${file}\ngit add ${file}\n`);

    await expect(check({ staged: true })).rejects.toThrow(
      "Git index changed during analysis; retry",
    );
  });
});
