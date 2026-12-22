import { describe, expect, it } from "vitest";
import { editTomlTables } from "./toml-table-edit.js";

const ORIGINAL = `# user comment kept verbatim
model = "gpt-5"

[projects."/work/a"]
trust_level = "trusted"

[hooks.state."/work/a/.codex/hooks.json:stop:0:0"]
enabled = true
trusted_hash = "sha256:old" # reviewed
`;

describe("editTomlTables", () => {
  it("replaces a field in place and appends a missing table", () => {
    const result = editTomlTables(ORIGINAL, [
      {
        prefix: "hooks.state",
        key: "/work/a/.codex/hooks.json:stop:0:0",
        fields: [{ name: "trusted_hash", value: "sha256:new" }],
      },
      {
        prefix: "projects",
        key: "/work/b",
        fields: [{ name: "trust_level", value: "trusted" }],
      },
    ]);

    expect(result).toEqual({
      ok: true,
      outcomes: ["changed", "changed"],
      text: `# user comment kept verbatim
model = "gpt-5"

[projects."/work/a"]
trust_level = "trusted"

[hooks.state."/work/a/.codex/hooks.json:stop:0:0"]
enabled = true
trusted_hash = "sha256:new"

[projects."/work/b"]
trust_level = "trusted"
`,
    });
  });

  it("returns the original text when every value already matches", () => {
    const result = editTomlTables(ORIGINAL, [
      {
        prefix: "projects",
        key: "/work/a",
        fields: [{ name: "trust_level", value: "trusted" }],
      },
    ]);

    expect(result).toEqual({
      ok: true,
      outcomes: ["unchanged"],
      text: ORIGINAL,
    });
  });

  it("honours skip and onlyIfMissing", () => {
    const original = `[folders."/w"]\ntrusted = false\n\n[folders."/x"]\ntrusted = true\ndecided_at = 1\n`;
    const result = editTomlTables(original, [
      {
        prefix: "folders",
        key: "/w",
        fields: [{ name: "trusted", value: true }],
        skip: (current) => current.trusted === false,
      },
      {
        prefix: "folders",
        key: "/x",
        fields: [
          { name: "trusted", value: true },
          { name: "decided_at", value: 99, onlyIfMissing: true },
        ],
      },
    ]);

    expect(result).toEqual({
      ok: true,
      outcomes: ["skipped", "unchanged"],
      text: original,
    });
  });

  it("refuses an edit that would not round-trip", () => {
    // The table already exists as a dotted key, so appending a header would
    // define it twice.
    const original = `projects."/w".trust_level = "untrusted"\n`;
    const result = editTomlTables(original, [
      {
        prefix: "projects",
        key: "/w",
        fields: [{ name: "trust_level", value: "trusted" }],
      },
    ]);

    expect(result.ok).toBe(false);
  });

  it("refuses a document that does not parse", () => {
    expect(editTomlTables("[broken", []).ok).toBe(false);
  });

  it("does not mistake multiline nested array lines starting with '[' for table headers", () => {
    const original = [
      '[projects."/work/a"]',
      "nested = [",
      '  ["--flag"],',
      "]",
      'trust_level = "untrusted"',
      "",
      '[projects."/work/b"]',
      'trust_level = "trusted"',
      "",
    ].join("\n");

    const result = editTomlTables(original, [
      {
        prefix: "projects",
        key: "/work/a",
        fields: [{ name: "trust_level", value: "trusted" }],
      },
    ]);

    expect(result.ok).toBe(true);
    if (!result.ok) return;
    expect(result.outcomes).toEqual(["changed"]);
    expect(result.text).toContain('trust_level = "trusted"');
    expect(result.text).not.toContain('trust_level = "untrusted"');
    expect(result.text).toContain('  ["--flag"],');
  });

  // Regression: such a header was not seen as the end of the table before it,
  // so its fields were taken for that table's own.
  it("ends a table at a header whose key has brackets", () => {
    const original =
      '[projects."/a"]\n\n[projects."/app/[id]"]\ntrust_level = "trusted"\n';
    const result = editTomlTables(original, [
      {
        prefix: "projects",
        key: "/a",
        fields: [{ name: "trust_level", value: "trusted" }],
      },
    ]);

    expect(result).toEqual({
      ok: true,
      outcomes: ["changed"],
      text: original.replace("]\n\n", ']\ntrust_level = "trusted"\n\n'),
    });
  });

  it("preserves CRLF line endings when editing Windows TOML files", () => {
    const original = [
      '[projects."/work/a"]',
      'trust_level = "untrusted"',
      "",
    ].join("\r\n");

    const result = editTomlTables(original, [
      {
        prefix: "projects",
        key: "/work/a",
        fields: [{ name: "trust_level", value: "trusted" }],
      },
    ]);

    expect(result).toEqual({
      ok: true,
      outcomes: ["changed"],
      text: '[projects."/work/a"]\r\ntrust_level = "trusted"\r\n',
    });
  });
});
