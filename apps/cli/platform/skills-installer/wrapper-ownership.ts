import { normalizeLineEndings, sha256Hex } from "../../utils/hash.js";

/**
 * Every description that oma's workflows had up to 29.0.4, the last release
 * that wrote wrappers, as the first 16 characters of its hash. A wrapper keeps
 * the one of the release that wrote it. Nothing is added to this list.
 */
const SHIPPED_DESCRIPTIONS = new Map(
  Object.entries({
    architecture: "4002568db08a7944 877c906acca10fb1",
    brainstorm: "34d4b91a7469032c 4b2a27ed0cb8f3f6 baeb75276eb64aaa",
    commit: "849dd87868bfa3d3",
    convert: "e630456bac98a4c8 e7069095e34d9320",
    coordinate: "338b97d6f9ad3ece 535f85977ddc1829",
    "coordinate-pro": "664294831b87a419",
    debug: "0f952e56a216d439 1b8338afb1ab4550 2ba9b8ff09ab6ed0",
    deepinit:
      "135b93fdba000012 360d44fa10a204f9 cb4394c106d32a0f ded622f8cf428e21 ed651ceef7f71616",
    deepsec: "4ba21287e508572f a1d3b1fda9e9ff05",
    design:
      "1067f894327dab6b 63e78a3543717408 6f6cc6b1ad3ec895 9cb6287322e52053",
    docs: "3619f1c56ec083d0 3cd5a6ba07351682 426471e1d0424301 c77124c650e9812c e1038f4becfe8d63",
    "exec-plan": "98d3876ef1151885 ff896faf95ad351d",
    explain:
      "09550e7bc501f3f5 0f84cae02f64cd40 e6163cc07f418052 f0ae68e1a1b33417",
    "oma-mode": "0c508d243ab8839b",
    orchestrate:
      "22fdbf8f026db0f5 7bc7abeb4337c8cd 83bd719c42c7eb46 a950c174fc4b61d2 ae18adc96d9b8f85 aeb188859e7d3097 f69ad226c7ec7fd8",
    pdf: "1c5411c4f724ad6f 745db35580ab1857 7b8f960a92713d28",
    plan: "1b81122b32982e3c 2223097bc1bb238b 812e452798f05ef8 f3b31910cb8b24a0",
    ralph:
      "29824136f9b44828 95f67d64e022b742 ab7fe22077bc2628 cd02643b91516105",
    recap: "bc89eef2d820b47d dbf2e18f5d24ba3f",
    review:
      "122e4da6e068f22f 2b0384815e8c30fb 68d92856e1e34d21 7ba78ab2578a9ae0 b93ec60e49e23556",
    schedule: "c6b9620af19057f0 d4f635cb06e288cc",
    scm: "a526630578853965",
    security: "a4f8753b77fc38f3",
    setup: "b47d329e846c4510 eaac9f9c1f1e9590",
    "stack-set": "43188a507e430bad 891b145a3bd3eb8d",
    tools: "0eee1cea778ab22e 7eb0a2a81eb23b04 a27cea3530b2a1c0",
    ultrawork:
      "43c42589f639ec86 5bd0fadd208ea823 9316b828b2c001fd 9bffa69cd12c6e1d bd61e3a4f694995a",
    unslop: "2bbe9cd19acaf0ef",
    video: "4253f804ebfeb5fe 76d6f7dee5026b87 b7d44604b2c2c2e8",
    work: "28d839b0e15ff06d 338b97d6f9ad3ece 535f85977ddc1829",
  }),
);

const MARKER = "<!-- oma:generated -->\\n\\n";
const WORKFLOW_NAME = "(?<name>[A-Za-z0-9][A-Za-z0-9._-]*)";
const SLASH = String.raw`[/\\]`;
/** As the workflow has it, or folded and quoted as YAML. */
const DESCRIPTION = String.raw`description: (?<description>.+(?:\n {2}.+)*)\n`;
const USER_ONLY = "disable-model-invocation: true\\n";
const follow = (name: string): string =>
  `Read and follow \`(?<ref>(?:[^\`\\n]*${SLASH})?\\.agents${SLASH}workflows${SLASH}${name}\\.md)\` step by step\\.`;

/**
 * Every form in which oma has written a workflow wrapper. Each is matched
 * whole: any other key, line or word makes the file the user's.
 */
const WRAPPERS: readonly RegExp[] = [
  // Claude router skill.
  `name: ${WORKFLOW_NAME}\\n${DESCRIPTION}${USER_ONLY}---\\n\\s*# /\\k<name>\\n\\n${follow("\\k<name>")}`,
  // Marked skill wrapper.
  `name: ${WORKFLOW_NAME}\\n${DESCRIPTION}(?:${USER_ONLY})?---\\n\\s*${MARKER}${follow("\\k<name>")}`,
  // Pi prompt template.
  `${DESCRIPTION}---\\n\\s*${MARKER}${follow(WORKFLOW_NAME)}\\n\\nUser request:\\n\\$ARGUMENTS`,
  // Copilot prompt file (link text and link target name the same workflow).
  `${DESCRIPTION}mode: agent\\n---\\n\\s*${MARKER}Read and follow \\[\\.agents/workflows/${WORKFLOW_NAME}\\.md\\]\\(\\.\\./\\.\\./\\.agents/workflows/\\k<name>\\.md\\) step by step\\.`,
].map((wrapper) => new RegExp(`^---\\n${wrapper}\\s*$`));

/**
 * The workflow file that `content` leads to, when oma generated it and nobody
 * changed it since. `isGone` says whether that file is missing: only then an
 * older description counts, because a file that is there can be the user's.
 */
export function generatedWrapperWorkflow(
  content: string,
  sourceDescription?: string | null,
  isGone: (workflow: string) => boolean = () => true,
): string | undefined {
  // The stamp covers LF-normalized content, so a CRLF checkout (Windows
  // core.autocrlf) of a generated wrapper still verifies.
  const normalized = normalizeLineEndings(content);
  const stamp = normalized.match(
    /\n<!-- oma:wrapper-sha256=([a-f0-9]{64}) -->\n$/,
  );
  const text = stamp ? normalized.slice(0, stamp.index) : normalized;
  if (stamp && sha256Hex(text) !== stamp[1]) return undefined;
  for (const wrapper of WRAPPERS) {
    const groups = wrapper.exec(text)?.groups;
    if (!groups?.name || !groups.description) continue;
    const { name, description, ref = `.agents/workflows/${name}.md` } = groups;
    if (stamp) return ref;
    // Without a stored fingerprint we cannot tell a changed description from
    // an old generated one. Only accept those that oma wrote.
    if (
      description === `Workflow: ${name}` ||
      description === sourceDescription
    )
      return ref;
    const plain = description.replaceAll("\n  ", " ").replace(/^"(.*)"$/, "$1");
    return SHIPPED_DESCRIPTIONS.get(name)?.includes(
      sha256Hex(plain).slice(0, 16),
    ) && isGone(ref)
      ? ref
      : undefined;
  }
  return undefined;
}
