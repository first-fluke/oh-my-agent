import { normalizeLineEndings, sha256Hex } from "../utils/hash.js";

/** A prompt file as older releases wrote it: signed with the hash of its text. */
export function stampWorkflowWrapper(content: string): string {
  return `${content}\n<!-- oma:wrapper-sha256=${sha256Hex(normalizeLineEndings(content))} -->\n`;
}
