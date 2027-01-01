import { readdirSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join } from "node:path";
import { hookAndRoleHosts } from "../constants/vendors.js";
import type { CliVendor } from "../types/index.js";
import { isDefinition } from "../utils/definition-link.js";
import { isLink } from "../utils/fs-utils.js";
import { hostPath, sameFolder } from "../utils/host-folder.js";
import { installCommand } from "../utils/install-mode-text.js";
import { vendorAgentsTarget } from "./agent-composer.js";
import { safeGetInstallMode } from "./install-context.js";
import { entryLabel } from "./old-host-entries.js";

/** One note per host folder, even when several individual files are links. */
export function definitionLinkNotes(
  root: string,
  hosts: readonly CliVendor[],
): Map<string, string> {
  const global = safeGetInstallMode() === "global";
  const native = global ? homedir() : root;
  const notes = new Map<string, string>();
  const check = (dir: string, folder: "agents" | "rules", suffix: string) => {
    const source = join(root, ".agents", folder);
    let files: string[];
    try {
      files = readdirSync(source)
        .filter((name) => name.endsWith(".md"))
        .flatMap((name) => {
          const path = join(dir, name.slice(0, -3) + suffix);
          return isDefinition(root, path, join(source, name)) ? [path] : [];
        });
    } catch {
      return;
    }
    const [first] = files;
    if (!first) return;
    const whole = sameFolder(dir, source);
    const many = !whole && files.length > 1;
    const parent =
      whole && !isLink(dir) && isLink(dirname(dir))
        ? ` (via ${entryLabel(root, dirname(dir))})`
        : "";
    const subject = many
      ? `Files in ${entryLabel(root, dir)}`
      : entryLabel(root, whole ? dir : first) + parent;
    const action =
      folder === "agents"
        ? "use separate role settings"
        : "limit rules by path";
    notes.set(
      dir,
      `${subject} ${many ? "link" : "links"} to OMA's definitions. To ${action}, remove the ${many ? "links" : "link"} and rerun \`${installCommand("oma link")}\`.`,
    );
  };
  for (const host of hookAndRoleHosts(hosts)) {
    const roles = vendorAgentsTarget(root, native, host);
    if (roles) check(roles.dir, "agents", host === "codex" ? ".toml" : ".md");
    if (host === "claude" || host === "cursor")
      check(
        hostPath(native, `.${host}/rules`, global),
        "rules",
        host === "cursor" ? ".mdc" : ".md",
      );
  }
  return notes;
}
