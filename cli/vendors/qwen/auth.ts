import { homedir } from "node:os";
import { join } from "node:path";
import { safeReadJson } from "../../utils/safe-json.js";

export function isQwenAuthenticated(): boolean {
  const settings = safeReadJson<{
    security?: { auth?: { selectedType?: unknown } };
  }>(join(homedir(), ".qwen", "settings.json"));
  return !!settings?.security?.auth?.selectedType;
}
