import { normalizeLineEndings, sha256Hex } from "../../utils/hash.js";

const digest = (text: string): string => sha256Hex(text);

/** Hash the entire emitted prompt so later cleanup can distinguish edits. */
export function stampWorkflowWrapper(content: string): string {
  return `${content}\n<!-- oma:wrapper-sha256=${digest(normalizeLineEndings(content))} -->\n`;
}

// The two retired aliases also shipped router files with YAML-wrapped descriptions.
const LEGACY_DESCRIPTIONS = new Map<string, string[]>([
  [
    "ralph",
    [
      "Deprecated alias of oma-mode. Repeats work until an independent judge passes every completion criterion",
      "Ralph - persistent self-referential execution loop wrapping\n  ultrawork with independent verifier verification",
    ],
  ],
  [
    "orchestrate",
    [
      "Deprecated alias of work. Plans or loads tasks, dispatches parallel specialist agents, and verifies results",
      "Automated CLI-based parallel agent execution that spawns subagents\n  via Gemini CLI, coordinates through MCP Memory, monitors progress, and runs\n  verification",
    ],
  ],
]);

const MARKER = "<!-- oma:generated -->";
const FRONTMATTER_RE = /^---\n[\s\S]*?\n---\n/;
const WORKFLOW_NAME = "[A-Za-z0-9][A-Za-z0-9._-]*";
const SLASH = String.raw`[/\\]`;
const WORKFLOW_REF = `(?<ref>(?:[^\`\\n]*${SLASH})?\\.agents${SLASH}workflows${SLASH}(?<name>${WORKFLOW_NAME})\\.md)`;
const escapeRe = (text: string): string =>
  text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

/**
 * Every body oma has generated for a workflow wrapper, matched whole (after
 * the frontmatter, trimmed). Frontmatter is verified separately against the emitter or known shipped metadata.
 */
const GENERATED_BODIES: readonly RegExp[] = [
  // Claude router skill.
  new RegExp(
    `^# /(?<heading>${WORKFLOW_NAME})\\n\\nRead and follow \`${WORKFLOW_REF}\` step by step\\.$`,
  ),
  // Marked skill wrapper.
  new RegExp(
    `^${escapeRe(MARKER)}\\n\\nRead and follow \`${WORKFLOW_REF}\` step by step\\.$`,
  ),
  // Pi prompt template.
  new RegExp(
    `^${escapeRe(MARKER)}\\n\\nRead and follow \`${WORKFLOW_REF}\` step by step\\.\\n\\nUser request:\\n\\$ARGUMENTS$`,
  ),
  // Copilot prompt file (link text and link target name the same workflow).
  new RegExp(
    `^${escapeRe(MARKER)}\\n\\nRead and follow \\[\\.agents/workflows/(?<name>${WORKFLOW_NAME})\\.md\\]\\(\\.\\./\\.\\./\\.agents/workflows/\\k<name>\\.md\\) step by step\\.$`,
  ),
];

export function generatedWrapperWorkflow(
  content: string,
  sourceDescription?: string | null,
): string | undefined {
  // The stamp covers LF-normalized content, so a CRLF checkout (Windows
  // core.autocrlf) of a generated wrapper still verifies.
  const normalized = normalizeLineEndings(content);
  const stamp = normalized.match(
    /\n<!-- oma:wrapper-sha256=([a-f0-9]{64}) -->\n$/,
  );
  const text = stamp ? normalized.slice(0, stamp.index) : normalized;
  if (stamp && digest(text) !== stamp[1]) return undefined;
  const frontmatter = text.match(FRONTMATTER_RE)?.[0];
  if (!frontmatter) return undefined;
  const body = text.slice(frontmatter.length).trim();
  for (const pattern of GENERATED_BODIES) {
    const groups = pattern.exec(body)?.groups;
    if (!groups?.name) continue;
    if (groups.heading !== undefined && groups.heading !== groups.name)
      return undefined;
    if (!stamp) {
      // Without a stored fingerprint we cannot tell a changed description
      // from an old generated one. Only accept complete known headers.
      const name = groups.name;
      const descriptions = [
        `Workflow: ${name}`,
        ...(sourceDescription ? [sourceDescription] : []),
        ...(LEGACY_DESCRIPTIONS.get(name) ?? []),
      ];
      const skill =
        body.startsWith("# /") ||
        (!body.includes("User request:") &&
          !body.includes("Read and follow ["));
      const router = body.startsWith("# /");
      const copilot = body.includes("Read and follow [");
      if (
        !descriptions.some((description) => {
          const fields = [
            ...(skill ? [`name: ${name}`] : []),
            `description: ${description}`,
            ...(router ? ["disable-model-invocation: true"] : []),
            ...(copilot ? ["mode: agent"] : []),
          ];
          return frontmatter === ["---", ...fields, "---", ""].join("\n");
        })
      )
        return undefined;
    }
    return groups.ref ?? `.agents/workflows/${groups.name}.md`;
  }
  return undefined;
}
