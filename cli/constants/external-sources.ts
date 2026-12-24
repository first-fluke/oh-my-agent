/**
 * The one version of each outside skill and tool that OMA fetches. A maintainer
 * has read it: the instructions, the scripts, what they download and send.
 *
 * The texts under `.agents/` carry the same version in the command that an
 * agent runs, and `external-sources.test.ts` names every place that differs.
 * To move one forward, read what changed between the two versions
 * (`git diff <old> <new>` in a clone), then replace the old one everywhere
 * (`git grep -lF <old>`) and emit again.
 */

/** Repository of a skill on GitHub → commit. */
export const EXTERNAL_SKILLS = {
  "greensock/gsap-skills": "aed9cfd3277740755f6bfc1155c7aa645403b760",
  "oso95/scroll-world": "71cc36d3bb150248ae36a2c552f9cbf88802a79c",
} as const;

/** Package in a registry → version. */
export const EXTERNAL_PACKAGES = {
  /** npm: loads the skills above. Refuses one that its audit rates critical. */
  skills: "1.12.2",
} as const;
