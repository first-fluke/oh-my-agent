/**
 * The one version of each outside skill and tool that OMA fetches. A maintainer
 * has read it: the instructions, the scripts, what they download and send.
 *
 * The texts under `.agents/` carry the same version in the command that an
 * agent runs, and `external-sources.test.ts` names every place that differs.
 * HyperFrames is missing on purpose: it follows its newest release.
 *
 * To move one forward, read what changed between the two versions
 * (`git diff <old> <new>` in a clone), then replace the old one everywhere
 * (`git grep -lF <old>`) and emit again. The weekly run of
 * `scripts/check-skill-versions.ts` tells when a repository has a newer commit.
 */

/** Repository of a skill on GitHub → commit; the comment is its release. */
export const EXTERNAL_SKILLS = {
  "blader/humanizer": "772ddef05eaca885ea74a24eb3ff56c96a200a3b", // v5.0.2
  "caru-ini/stack-diagram": "26a1b747afa04571d7a58e15d769a09b90cf92b3", // v0.12.0
  // Newer than its last release, which has no `design-review` command.
  "dammyjay93/interface-design": "2f9be3206855bcb2d1d0af262c8bae25cba6658d",
  "debpalash/VoiceStudio": "ff6506738292e7e176636712f827606db72f66bd", // v0.6.3
  "epoko77-ai/im-not-ai": "06e8c3d63007343b04bc2640420b551dce3d27c0", // v2.5.4
  "greensock/gsap-skills": "aed9cfd3277740755f6bfc1155c7aa645403b760",
  "hugohe3/ppt-master": "11f13e3fc85c9367130f9bb0d48e72d5509a1a02", // v8.1.0
  "kajisho5/ffmpeg-skill": "6e452fe4f3f1d15787a02c061e4a7736bf1fa2b6", // v4.40.44
  "KnowifyLab/Understand-Anything": "526d0b2a29bb4d63855e4f11e1bb2d9f6d219370", // v2.10.6
  "Leonxlnx/earshot": "7a7f7c5c70d4a763a1eca4b3666af7c77e313f97", // v1.0.0
  "Leonxlnx/taste-skill": "7de35f0ae302b709f3d3e402d637288bd0298632", // v2.6.0
  "mvanhorn/last30days-skill": "d95277f2d684b4004383158cd71772e82dfd5cdb", // v5.1.2
  "oso95/scroll-world": "71cc36d3bb150248ae36a2c552f9cbf88802a79c",
  "pbakaus/impeccable": "d2467a4db581015a38ace64c73ed188ce4e1fd00", // skill-v4.13.20
  "tt-a1i/archify": "50e924bcff4a9c89feb831b3ba94539e9cd84f72", // v3.4.0
} as const;

/** Package in a registry → version. */
export const EXTERNAL_PACKAGES = {
  /** npm: reads a .pptx for `oma slide import pptx`, which knows its answer. */
  officeparser: "8.9.1",
  /** npm: loads the skills above. Refuses one that its audit rates critical. */
  skills: "1.12.2",
} as const;
