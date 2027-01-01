import { OMA_CODE_VERSION } from "../../../.agents/hooks/core/oma-code.js";
import manifest from "../package.json" with { type: "json" };

/** Protocol 2 first shipped in 0.3.6. Keep older installs byte-for-byte
 * unchanged and require another compatibility check for the next minor. */
export function supportsHookFront(version = OMA_CODE_VERSION) {
  return (
    manifest.omaHookProtocol === 2 &&
    version === manifest.omaHookCodeVersion &&
    version === OMA_CODE_VERSION &&
    /^0\.3\.(?:[6-9]|[1-9]\d+)$/.test(version)
  );
}
