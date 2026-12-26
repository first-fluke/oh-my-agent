import { describe, expect, it } from "vitest";
import { NPM_PACKAGE, TY_WHEEL } from "../__tests__/oma-code-packages.js";
import { type PackedFile, readTarGz, readZip } from "./archives.js";

const texts = (files: PackedFile[]) =>
  files.map(([path, data]) => [path, data.toString()]);

describe("readTarGz", () => {
  it("gives the files, also with a long path, and no folders", () => {
    expect(texts(readTarGz(NPM_PACKAGE))).toEqual([
      ["package/package.json", "{}"],
      ["package/tsrs", "tsrs"],
      ["package/tsrs.exe", "tsrs"],
      ["package/tsgo.exe", "tsrs"],
      ["package/lib/tsc", "tsc"],
      ["package/lib/tsc.exe", "tsc"],
      [
        `package/${"deep/".repeat(20)}lib.d.ts`,
        "declare const a: 1;\n".repeat(40),
      ],
    ]);
  });
});

describe("readZip", () => {
  it("gives the files, packed or not", () => {
    expect(texts(readZip(TY_WHEEL))).toEqual([
      ["ty/__init__.py", ""],
      ["ty-1.5.0.data/scripts/ty", "ty ".repeat(30)],
      ["ty-1.5.0.data/scripts/ty.exe", "ty ".repeat(30)],
    ]);
  });

  it("refuses what is none", () => {
    expect(() => readZip(NPM_PACKAGE)).toThrow("this is no ZIP archive");
  });
});
