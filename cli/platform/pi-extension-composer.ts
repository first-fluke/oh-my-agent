import { join } from "node:path";
import {
  installBridge,
  removeHookCopies,
} from "./hooks-composer/script-copy.js";
import { safeGetInstallMode } from "./install-context.js";

/**
 * Install path for the pi (Earendil pi-coding-agent) hook bridge.
 *
 * Unlike the other vendors, pi does not register settings-file hooks; it
 * auto-loads in-process TypeScript extensions and dispatches
 * `pi.on(event, handler)`. So pi is NOT handled by `installHooksFromVariant`.
 * Instead it gets this forked path, invoked from `link()` whenever `pi` is in
 * the configured vendor set.
 *
 * See `.agents/hooks/variants/pi/README.md` and the bridge source at
 * `.agents/hooks/variants/pi/index.ts`.
 */

/** Directory (relative to the install root) of the pi directory-extension. */
export const PI_EXTENSION_DIR = join(".pi", "extensions", "oma");

/** Install the pi bridge as `<targetDir>/.pi/extensions/oma/index.ts`. */
export function installPiExtension(sourceDir: string, targetDir: string): void {
  const global = safeGetInstallMode() === "global";
  const extDir = global
    ? join(targetDir, ".pi", "agent", "extensions", "oma")
    : join(targetDir, PI_EXTENSION_DIR);

  removeHookCopies(extDir);
  installBridge(
    join(sourceDir, ".agents", "hooks", "variants", "pi", "index.ts"),
    join(extDir, "index.ts"),
    global ? sourceDir : undefined,
  );
}
