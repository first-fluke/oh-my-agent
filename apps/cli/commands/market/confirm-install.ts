import * as p from "@clack/prompts";
import { EXTERNAL_SKILLS } from "../../constants/external-sources.js";
import { resolveJsonMode } from "../../utils/cli-framework.js";
import { isUnattended } from "../../utils/unattended.js";
import { type EngineInstall, LAST30DAYS_REPO } from "./resolve.js";

const ABOUT_ENGINE = `last30days is another author's program. Its Python scripts run on this computer and send the research topics to the sites that they search.
The version that OMA has reviewed: https://github.com/${LAST30DAYS_REPO}/tree/${EXTERNAL_SKILLS[LAST30DAYS_REPO]}`;

/**
 * Whether the user wants that program. Where nobody can answer, this stops, so
 * that an agent asks its user instead of deciding alone.
 */
export async function confirmInstall(
  opts: { json?: boolean; yes?: boolean },
  installed?: EngineInstall,
): Promise<boolean> {
  if (opts.yes) return true;
  if (resolveJsonMode(opts) || isUnattended())
    throw new Error(
      `${ABOUT_ENGINE}\nNothing was installed. Ask the user, then run \`oma market update --yes\`.`,
    );
  const question = installed
    ? `Replace ${installed.version ?? "the unknown version"} in ${installed.root}?`
    : "Install it for every agent on this computer?";
  const answer = await p.confirm({
    message: `${ABOUT_ENGINE}\n${question}`,
    initialValue: false,
  });
  return answer === true;
}
