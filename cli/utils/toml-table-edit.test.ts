import { describe, expect, it } from "vitest";
import { editTomlTable, editTomlTables } from "./toml-table-edit.js";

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

describe("editTomlTable", () => {
  const CONFIG = `# my settings
model = "gpt-5"

# the browser
[mcp_servers."chrome-devtools"]
command = "npx"
# why this flag
args = [
  "-y",
  "--isolated",
]

# the other one
[mcp_servers.other]
command = "other"

# a note at the end
`;
  const path = ["mcp_servers", "chrome-devtools"];

  it("keeps comments above, between and at the end, and only takes out those inside of the replaced table", () => {
    const result = editTomlTable(CONFIG, {
      path,
      table: { command: "npx", args: ["--headless"] },
    });

    expect(result).toEqual({
      ok: true,
      outcomes: ["changed"],
      text: `# my settings
model = "gpt-5"

# the browser
[mcp_servers.chrome-devtools]
command = "npx"
args = [ "--headless" ]

# the other one
[mcp_servers.other]
command = "other"

# a note at the end
`,
    });
  });

  it("takes out the comment above the table and those inside it, and keeps the others", () => {
    const result = editTomlTable(CONFIG, { path });

    expect(result).toEqual({
      ok: true,
      outcomes: ["changed"],
      text: `# my settings
model = "gpt-5"

# the other one
[mcp_servers.other]
command = "other"

# a note at the end
`,
    });
  });

  it("sets one field and leaves the other lines of the table as they are", () => {
    const added = editTomlTable(CONFIG, {
      path,
      field: { name: "startup_timeout_sec", value: 30 },
    });
    const replaced = editTomlTable(CONFIG, {
      path,
      field: { name: "command", value: "node" },
    });

    expect(added).toEqual({
      ok: true,
      outcomes: ["changed"],
      text: CONFIG.replace(
        '[mcp_servers."chrome-devtools"]\n',
        '[mcp_servers."chrome-devtools"]\nstartup_timeout_sec = 30\n',
      ),
    });
    expect(replaced).toEqual({
      ok: true,
      outcomes: ["changed"],
      text: CONFIG.replace('command = "npx"', 'command = "node"'),
    });
  });

  it("keeps a list over several lines in a table that stays", () => {
    const original = `[mcp_servers.a]
args = [
  ["--flag"],
]
command = "x"

[mcp_servers.b]
command = "y"
`;
    const result = editTomlTable(original, { path: ["mcp_servers", "b"] });

    expect(result).toEqual({
      ok: true,
      outcomes: ["changed"],
      text: `[mcp_servers.a]
args = [
  ["--flag"],
]
command = "x"
`,
    });
  });

  it("takes out the last table with its sub-tables", () => {
    const original = `[mcp_servers.a]
command = "x"

# b and its environment
[mcp_servers.b]
command = "y"

[mcp_servers.b.env]
A = "1"
`;
    const result = editTomlTable(original, { path: ["mcp_servers", "b"] });

    expect(result).toEqual({
      ok: true,
      outcomes: ["changed"],
      text: `[mcp_servers.a]
command = "x"
`,
    });
  });

  it("adds a table to an empty file", () => {
    const result = editTomlTable("", {
      path: ["mcp_servers", "aside"],
      table: { command: "aside", args: ["mcp"] },
    });

    expect(result).toEqual({
      ok: true,
      outcomes: ["changed"],
      text: `[mcp_servers.aside]
command = "aside"
args = [ "mcp" ]
`,
    });
  });

  it("preserves CRLF line endings", () => {
    const original = [
      "[mcp_servers.a]",
      'command = "x"',
      "",
      "# b",
      "[mcp_servers.b]",
      'command = "y"',
      "",
    ].join("\r\n");

    const result = editTomlTable(original, {
      path: ["mcp_servers", "b"],
      table: { command: "z" },
    });

    expect(result).toEqual({
      ok: true,
      outcomes: ["changed"],
      text: '[mcp_servers.a]\r\ncommand = "x"\r\n\r\n# b\r\n[mcp_servers.b]\r\ncommand = "z"\r\n',
    });
  });

  it("returns the original text when the data already matches", () => {
    const found = [
      editTomlTable(CONFIG, {
        path,
        table: { command: "npx", args: ["-y", "--isolated"] },
      }),
      editTomlTable(CONFIG, { path: ["mcp_servers", "missing"] }),
      editTomlTable(CONFIG, { path, field: { name: "command", value: "npx" } }),
    ];

    expect(found).toEqual([
      { ok: true, outcomes: ["unchanged"], text: CONFIG },
      { ok: true, outcomes: ["unchanged"], text: CONFIG },
      { ok: true, outcomes: ["unchanged"], text: CONFIG },
    ]);
  });

  it("refuses a table written as an inline table or with dotted keys", () => {
    const originals = [
      'mcp_servers = { x = { command = "npx" } }\n',
      'mcp_servers.x.command = "npx"\n',
    ];
    const changes = [
      { path: ["mcp_servers", "x"], table: { command: "node" } },
      { path: ["mcp_servers", "x"] },
      { path: ["mcp_servers", "x"], field: { name: "type", value: "http" } },
    ];
    const found = originals.flatMap((original) =>
      changes.map((change) => editTomlTable(original, change).ok),
    );

    expect(found).toEqual([false, false, false, false, false, false]);
  });

  it("refuses a document that does not parse or names no table", () => {
    const found = [
      editTomlTable("[broken", { path: ["mcp_servers", "x"] }).ok,
      editTomlTable("", { path: [] }).ok,
    ];

    expect(found).toEqual([false, false]);
  });
});
