// Embedded hook variants. These JSON imports are INLINED into the bundle
// by `bun build`, so the route config travels with the oma binary — it does NOT
// read `<project>/.agents/hooks/variants/`.
import antigravityVariant from "../../../../.agents/hooks/variants/antigravity.json" with {
  type: "json",
};
import claudeVariant from "../../../../.agents/hooks/variants/claude.json" with {
  type: "json",
};
import codexVariant from "../../../../.agents/hooks/variants/codex.json" with {
  type: "json",
};
import commandcodeVariant from "../../../../.agents/hooks/variants/commandcode.json" with {
  type: "json",
};
import copilotVariant from "../../../../.agents/hooks/variants/copilot.json" with {
  type: "json",
};
import cursorVariant from "../../../../.agents/hooks/variants/cursor.json" with {
  type: "json",
};
import grokVariant from "../../../../.agents/hooks/variants/grok.json" with {
  type: "json",
};
import kimiVariant from "../../../../.agents/hooks/variants/kimi.json" with {
  type: "json",
};
import kiroVariant from "../../../../.agents/hooks/variants/kiro.json" with {
  type: "json",
};
import minimaxVariant from "../../../../.agents/hooks/variants/minimax.json" with {
  type: "json",
};
import qoderVariant from "../../../../.agents/hooks/variants/qoder.json" with {
  type: "json",
};
import qwenVariant from "../../../../.agents/hooks/variants/qwen.json" with {
  type: "json",
};
import type { VendorType } from "../../types/vendors.js";
import type { HookVariant } from "./variant-types.js";

/** Hook registration of every hook vendor, for the installer and the router. */
export const HOOK_VARIANTS = {
  antigravity: antigravityVariant,
  claude: claudeVariant,
  codex: codexVariant,
  commandcode: commandcodeVariant,
  copilot: copilotVariant,
  cursor: cursorVariant,
  grok: grokVariant,
  kimi: kimiVariant,
  kiro: kiroVariant,
  minimax: minimaxVariant,
  qoder: qoderVariant,
  qwen: qwenVariant,
} as Readonly<Record<VendorType, HookVariant>>;
