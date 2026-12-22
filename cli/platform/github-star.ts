import { execFileSync } from "node:child_process";
import * as p from "@clack/prompts";
import pc from "picocolors";
import { REPO } from "../constants/vendors.js";
import {
  isAlreadyStarred,
  isGhAuthenticated,
  isGhInstalled,
} from "../io/github.js";

/**
 * Offer to star the repository. `yes` (an explicit `--yes`) stars without
 * asking. Any other unattended run stays silent, so a build runner that
 * happens to have gh credentials never stars.
 */
export async function maybePromptGitHubStar(
  nonInteractive: boolean,
  yes = false,
): Promise<void> {
  if (nonInteractive && !yes) return;
  if (!isGhInstalled() || !isGhAuthenticated()) {
    // No authenticated gh means no one-step star, so leave the link instead.
    p.log.info(
      `${pc.yellow("⭐")} Enjoying oh-my-agent? Star it on GitHub: ${pc.cyan(`https://github.com/${REPO}`)}`,
    );
    return;
  }
  if (isAlreadyStarred()) return;
  const shouldStar =
    yes ||
    (await p.confirm({
      message: `${pc.yellow("⭐")} Star ${pc.cyan(REPO)} on GitHub? It helps a lot!`,
    }));
  if (shouldStar !== true) return;
  try {
    execFileSync("gh", ["api", "-X", "PUT", `/user/starred/${REPO}`], {
      stdio: "ignore",
    });
    p.log.success(`Starred ${pc.cyan(REPO)}! Thank you! 🌟`);
  } catch {
    p.log.warn(
      `Could not star automatically. Try: ${pc.dim(`gh api --method PUT /user/starred/${REPO}`)}`,
    );
  }
}
