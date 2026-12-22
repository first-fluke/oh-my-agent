/**
 * AST-level reference extraction for oma-docs extract.
 *
 * Design: docs/plans/designs/008-oma-docs.md § Extractor
 */

import type { Html, Image, InlineCode, Link, Node, Root } from "mdast";
import type { DocRef, RefKind } from "../../../types/docs.js";
import { type IgnoreRange, isLineIgnored } from "./ignore-ranges.js";
import {
  extractScripts,
  extractUrls,
  looksLikeFilePath,
  looksLikeInlineFileRef,
} from "./ref-patterns.js";

const isUrl = (text: string): boolean => /^https?:\/\//.test(text);

/**
 * Code blocks are not read: they often carry examples (`npm test`,
 * `cargo build`) that make no claim about this project. To assert a real
 * script, use inline code in prose: "run `bun run test`".
 */
export function extractRefsFromAst(
  tree: Root,
  ignoreRanges: IgnoreRange[],
): DocRef[] {
  const refs: DocRef[] = [];

  function addRef(kind: RefKind, target: string, line: number): void {
    if (!target.trim() || isLineIgnored(line, ignoreRanges)) return;
    refs.push({ kind, target: target.trim(), line });
  }

  function visitNode(node: Node): void {
    const line = node.position?.start.line ?? 1;

    if (node.type === "link" || node.type === "image") {
      // `commands.md#doctor` refers to the file. A pure anchor (`#section`)
      // becomes empty, which is not a file path.
      const target = (node as Link | Image).url.replace(/#.*$/, "");
      if (isUrl(target)) addRef("url", target, line);
      else if (looksLikeFilePath(target)) addRef("file", target, line);
    } else if (node.type === "inlineCode") {
      const text = (node as InlineCode).value;
      if (isUrl(text)) addRef("url", text.replace(/#.*$/, ""), line);
      else if (looksLikeInlineFileRef(text)) addRef("file", text, line);
      else for (const s of extractScripts(text)) addRef("script", s, line);
    } else if (node.type === "html") {
      for (const u of extractUrls((node as Html).value)) addRef("url", u, line);
    } else {
      const { children = [] } = node as { children?: Node[] };
      for (const child of children) visitNode(child);
    }
  }

  visitNode(tree);
  return refs;
}
