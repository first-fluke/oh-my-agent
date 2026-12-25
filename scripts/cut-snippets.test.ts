import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { cutIntoCode, cutIntoMarkdown, findMisplaced } from "./cut-snippets.js";

let project: string;

beforeAll(() => {
  project = mkdtempSync(join(tmpdir(), "oma-snippets-"));
  mkdirSync(join(project, "src"));
  writeFileSync(join(project, "src/a.ts"), "// Adds.\nexport const a = 1;\n");
  writeFileSync(join(project, "src/b.ts"), "\nexport const b = 2;\n\n");
  writeFileSync(join(project, "schema.sql"), "SELECT 1;\n");
});
afterAll(() => rmSync(project, { recursive: true, force: true }));

const markdown = (code: string, sql: string) => `# Snippets

Text with \`// src/a.ts\` stays.

\`\`\`typescript
${code}\`\`\`

\`\`\`bash
# deploy.sh
./deploy.sh
\`\`\`

\`\`\`sql
${sql}\`\`\`
`;
const TODAY = markdown(
  `// src/a.ts
// Adds.
export const a = 1;

// src/b.ts

export const b = 2;
`,
  `-- schema.sql
SELECT 1;
`,
);

describe("cutIntoMarkdown", () => {
  it("fills in the files whose paths a code block names", () => {
    const paths = markdown("// src/a.ts\n// src/b.ts\n", "-- schema.sql\n");

    expect(cutIntoMarkdown(paths, project)).toEqual({
      text: TODAY,
      files: ["src/a.ts", "src/b.ts", "schema.sql"],
      old: ["src/a.ts", "src/b.ts", "schema.sql"],
    });
  });

  it("changes nothing in a text of today", () => {
    expect(cutIntoMarkdown(TODAY, project)).toMatchObject({
      text: TODAY,
      old: [],
    });
  });

  it("names the file whose copy was edited by hand", () => {
    const edited = TODAY.replace("a = 1", "a = 3");

    expect(cutIntoMarkdown(edited, project)).toMatchObject({
      text: TODAY,
      old: ["src/a.ts"],
    });
  });

  it("refuses code that is in no file, because nothing tests it", () => {
    expect(() =>
      cutIntoMarkdown(markdown("const c = 3;\n", ""), project),
    ).toThrow("const c = 3;");
  });
});

describe("cutIntoCode", () => {
  it("keeps what stands before the first file", () => {
    const template = "/** One endpoint. */\n\n// src/a.ts\nold\n";

    expect(cutIntoCode(template, project)).toEqual({
      text: "/** One endpoint. */\n\n// src/a.ts\n// Adds.\nexport const a = 1;\n",
      files: ["src/a.ts"],
      old: ["src/a.ts"],
    });
  });

  it("refuses a path that the project does not have", () => {
    expect(() => cutIntoCode("// src/gone.ts\n", project)).toThrow("gone.ts");
  });
});

describe("findMisplaced", () => {
  const template = { path: "template.ts", text: "", files: ["src/a.ts"] };
  const snippets = (text: string, ...files: string[]) => [
    { path: "snippets.md", text, files },
    template,
  ];

  it("accepts a file that one text shows and the other one names", () => {
    const texts = snippets("- `// src/a.ts`: adds", "src/b.ts");

    expect(findMisplaced(texts)).toEqual([]);
  });

  it("finds a file that stands in two texts", () => {
    expect(findMisplaced(snippets("", "src/a.ts", "src/b.ts"))).toEqual([
      "snippets.md and template.ts both show src/a.ts.",
    ]);
  });

  it.each(["// src/gone.ts", "# app/gone.py", "-- gone.sql"])(
    "finds the name `%s`, which no text shows",
    (name) => {
      expect(findMisplaced(snippets(`See \`${name}\`.`))).toEqual([
        `snippets.md names ${name.split(" ")[1]}, which no text shows.`,
      ]);
    },
  );
});
