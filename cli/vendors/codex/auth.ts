import { join } from "node:path";
import { hostFolder } from "../../utils/host-folder.js";
import { safeReadJson } from "../../utils/safe-json.js";

export function isCodexAuthenticated(): boolean {
  const auth = safeReadJson<{ tokens?: { access_token?: unknown } }>(
    join(hostFolder("codex").read, "auth.json"),
  );
  return !!auth?.tokens?.access_token;
}
