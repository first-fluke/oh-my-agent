/**
 * Command Code native commit trailer.
 *
 * Command Code (`command-code` / `cmd`; configurable since 1.15.0, verified on
 * 1.100.0) tells its model, in the system prompt, to end every commit message
 * with `Co-authored-by: CommandCodeBot <noreply@commandcode.ai>`. The trailer
 * comes from `resolveCommitAttribution` in `dist/cli.mjs`, which reads three
 * settings layers in this order:
 *
 *   .commandcode/settings.local.json   project-local (personal, gitignored)
 *   .commandcode/settings.json         project-shared (committed)
 *   ~/.commandcode/settings.json       user
 *
 * The first layer whose `attribution.commit` is a valid string wins: `""`
 * drops the trailer instruction, a single `Co-authored-by: Name <email>` line
 * replaces it. Only when no layer sets that key does the deprecated boolean
 * `includeCoAuthoredBy` decide, and with neither key the bot trailer is the
 * default. Each layer is parsed as strict JSON; a file that does not parse is
 * skipped by the host.
 *
 * OMA writes `attribution.commit: ""` into the `.commandcode/settings.json`
 * under the link's native root — the committed project layer for a project
 * link, the user layer for a global one — independently of OMA's own
 * `scm.co_author` policy, as it does for Copilot's `includeCoAuthoredBy`. A
 * value of `""` in any layer also outranks `includeCoAuthoredBy` in every
 * layer, so the deprecated key is left as it is.
 */

import { isRecord } from "../../utils/type-guards.js";

/** True when the settings already turn the native commit trailer off. */
export function isCommandCodeCommitTrailerDisabled(
  settings: Record<string, unknown>,
): boolean {
  return isRecord(settings.attribution) && settings.attribution.commit === "";
}

/**
 * Return NEW settings with `attribution.commit` set to `""`. Other
 * `attribution` fields and every other key are kept, in their original order.
 * The input is not mutated.
 */
export function disableCommandCodeCommitTrailer(
  settings: Record<string, unknown>,
): Record<string, unknown> {
  const attribution = isRecord(settings.attribution)
    ? settings.attribution
    : {};
  return { ...settings, attribution: { ...attribution, commit: "" } };
}
