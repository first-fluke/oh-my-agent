/**
 * Copies files of the projects under examples/ into the texts for agents. CI
 * builds and tests those projects (.github/workflows/examples.yml), so the code
 * that an agent takes from a text works.
 *
 * A comment line with nothing but a path, such as "// src/app.module.ts", starts
 * the copy of that file. The copy ends at the next such line, or with the code
 * block or the text.
 *
 *   bun scripts/cut-snippets.ts           write the copies
 *   bun scripts/cut-snippets.ts --check   only name those that are old
 */
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const BACKEND = ".agents/skills/oma-backend/variants";

/** Which texts show files of a project. */
const TEXTS: Record<string, string[]> = {
  "examples/backend-node": [
    `${BACKEND}/node/snippets.md`,
    `${BACKEND}/node/api-template.ts`,
  ],
  "examples/backend-python": [
    `${BACKEND}/python/snippets.md`,
    `${BACKEND}/python/api-template.py`,
  ],
  "examples/backend-rust": [
    `${BACKEND}/rust/snippets.md`,
    `${BACKEND}/rust/api-template.rs`,
  ],
};

const PATH_LINE = /^(?:\/\/|#|--) ([\w@./-]+\.\w+)\n/;
const NEXT_COPY = /^(?=(?:\/\/|#|--) [\w@./-]+\.\w+$)/m;
const CODE_BLOCK = /^```(\w*)\n(.*?)^```$/gms;

export interface Cut {
  text: string;
  /** The files that the text shows. */
  files: string[];
  /** Those among them whose copy was old. */
  old: string[];
}

/** Puts the files of `project`, a directory, into a source file. */
export function cutIntoCode(code: string, project: string): Cut {
  const files: string[] = [];
  const old: string[] = [];
  const parts = code.split(NEXT_COPY).map((part, index, { length }) => {
    const [line, path] = PATH_LINE.exec(part) ?? [];
    if (!line || !path) return part;
    const file = join(project, path);
    if (!existsSync(file)) throw new Error(`There is no ${file}.`);
    const end = index < length - 1 ? "\n\n" : "\n";
    const copy = line + readFileSync(file, "utf8").trimEnd() + end;
    files.push(path);
    if (copy !== part) old.push(path);
    return copy;
  });
  return { text: parts.join(""), files, old };
}

/** Puts them into the code blocks of a Markdown text. */
export function cutIntoMarkdown(markdown: string, project: string): Cut {
  const files: string[] = [];
  const old: string[] = [];
  const text = markdown.replace(
    CODE_BLOCK,
    (block: string, language: string, code: string) => {
      if (language === "bash") return block;
      if (!PATH_LINE.test(code))
        throw new Error(`Nothing tests this code, it is no file:\n${block}`);
      const cut = cutIntoCode(code, project);
      files.push(...cut.files);
      old.push(...cut.old);
      return `\`\`\`${language}\n${cut.text}\`\`\``;
    },
  );
  return { text, files, old };
}

if (import.meta.main) {
  const root = fileURLToPath(new URL("..", import.meta.url));
  const check = process.argv.includes("--check");
  for (const [project, texts] of Object.entries(TEXTS)) {
    for (const path of texts) {
      const cutInto = path.endsWith(".md") ? cutIntoMarkdown : cutIntoCode;
      const { text, files, old } = cutInto(
        readFileSync(join(root, path), "utf8"),
        join(root, project),
      );
      if (!check) {
        writeFileSync(join(root, path), text);
        console.log(`${path}   ${files.length} files from ${project}`);
      } else if (old.length > 0) {
        console.error(`${path} differs from ${project}: ${old.join(", ")}`);
        process.exitCode = 1;
      }
    }
  }
  if (process.exitCode)
    console.error(
      "Change the files there, then run `bun scripts/cut-snippets.ts`.",
    );
}
