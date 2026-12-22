import { SKILLS } from "../constants/index.js";
import type { SkillInfo } from "../types/index.js";

export * from "../constants/index.js";
export type { CliTool, CliVendor, SkillInfo } from "../types/index.js";
export * from "../utils/fs-utils.js";
export * from "./fs-link.js";
export {
  applyCursorMcpConfig,
  applyCursorMcpSymlink,
} from "./skills-installer/cursor-mcp.js";
export {
  createGlobalSkillDiscoveryLinks,
  createVendorSymlinks,
  detectExistingCliSymlinkDirs,
  getInstalledSkillNames,
} from "./skills-installer/skill-symlinks.js";
export {
  installAgents,
  installClaudeSkills,
  installConfigs,
  installGlobalWorkflows,
  installHooks,
  installRules,
  installShared,
  installSkill,
  installWorkflows,
} from "./skills-installer/ssot-install.js";
export {
  readVendorsFromConfig,
  writeVendorsToConfig,
} from "./skills-installer/vendor-config.js";
export {
  getVendorDisplayPath,
  isExtensionVendor,
  isHookVendor,
  vendorRequiresHomeConsent,
  vendorSkillsDir,
} from "./skills-installer/vendor-dirs.js";
export {
  createVendorWorkflowSymlinks,
  getInstalledWorkflowNames,
  installCopilotWorkflowPrompts,
  installPiPromptTemplates,
  installZcodeWorkflowCommands,
} from "./skills-installer/workflow-links.js";

export function getAllSkills(): SkillInfo[] {
  return [
    ...SKILLS.domain,
    ...SKILLS.design,
    ...SKILLS.coordination,
    ...SKILLS.utility,
    ...SKILLS.infrastructure,
  ];
}
