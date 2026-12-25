import { join } from "node:path";
import { hostFolder } from "../../utils/host-folder.js";
import { safeReadJson } from "../../utils/safe-json.js";

export function isQwenAuthenticated(): boolean {
  const settings = safeReadJson<{
    security?: { auth?: { selectedType?: unknown } };
  }>(join(hostFolder("qwen").read, "settings.json"));
  return !!settings?.security?.auth?.selectedType;
}
