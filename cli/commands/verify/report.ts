import { existsSync } from "node:fs";
import { join } from "node:path";
import type { VerifyCheck, VerifyResult } from "../../types/index.js";
import type { AgentType } from "./agent-types.js";
import { createCheck } from "./check-utils.js";
import {
  checkFrontendTests,
  checkHardcodedSecrets,
  checkPythonTests,
  checkTodoComments,
} from "./codebase-checks.js";
import { DOMAIN_CHECKS, engineerChecks } from "./domain-checks.js";
import {
  checkDeclaredOutputs,
  checkPmPlan,
  checkScopeViolation,
  checkTddEvidence,
  taskChanges,
} from "./plan-checks.js";
import {
  checkDecisionFiles,
  checkDocReferences,
  checkExistingTests,
  checkMigrations,
  checkQaReport,
  checkTerraform,
} from "./role-checks.js";
import {
  resolveVerifySelection,
  type VerifySelection,
} from "./run-selection.js";
import { checkTestSmells } from "./test-smells.js";

export type { AgentType } from "./agent-types.js";
export { parseAgent, VALID_AGENTS } from "./agent-types.js";
export {
  checkPmPlan,
  checkScopeViolation,
  checkTddEvidence,
  TEST_APPROACHES,
  validateTestApproach,
} from "./plan-checks.js";
export { hasBinary, runManifestCmd } from "./stack-checks.js";

async function runAgentChecks(
  agentType: AgentType,
  workspace: string,
  selection: VerifySelection = {},
): Promise<VerifyCheck[]> {
  const checks: VerifyCheck[] = [];
  const changes = () => taskChanges(workspace, agentType, selection);
  switch (agentType) {
    case "backend":
    case "frontend":
    case "mobile":
      checks.push(...DOMAIN_CHECKS[agentType](workspace));
      break;
    case "engineer":
      checks.push(...engineerChecks(workspace, selection, changes()));
      break;
    case "qa":
      checks.push(checkQaReport(workspace, selection));
      break;
    case "debug":
      if (existsSync(join(workspace, "pyproject.toml"))) {
        checks.push(checkPythonTests(workspace));
      } else if (existsSync(join(workspace, "package.json"))) {
        checks.push(checkFrontendTests(workspace));
      } else {
        checks.push(
          createCheck("Debug Tests", "skip", "No test runner detected"),
        );
      }
      break;
    case "pm":
      checks.push(checkPmPlan(workspace, selection));
      break;
    case "refactor":
      checks.push(checkExistingTests(changes()));
      break;
    case "db":
      checks.push(checkMigrations(changes()));
      break;
    case "docs":
      checks.push(await checkDocReferences(changes()));
      break;
    case "tf-infra":
      checks.push(...checkTerraform(workspace, changes()));
      break;
    case "architecture":
      checks.push(checkDecisionFiles(changes()));
      break;
  }
  return checks;
}

export async function collectVerifyReport(
  agentType: AgentType,
  workspace: string,
  identity: VerifySelection = {},
): Promise<VerifyResult> {
  const checks: VerifyCheck[] = [];
  let selection: VerifySelection;
  try {
    selection = resolveVerifySelection(workspace, agentType, identity);
    if (selection.taskId && !selection.sessionId)
      throw new Error("--task-id requires --session-id or --run-id");
  } catch (error) {
    return {
      ok: false,
      agent: agentType,
      workspace,
      checks: [
        createCheck("Verification Identity", "fail", (error as Error).message),
      ],
      summary: { passed: 0, failed: 1, warned: 0 },
    };
  }
  checks.push(checkScopeViolation(workspace, agentType, selection));
  checks.push(checkHardcodedSecrets(workspace));
  checks.push(checkTestSmells(workspace));
  checks.push(checkTodoComments(workspace));
  checks.push(checkDeclaredOutputs(workspace, agentType));
  checks.push(checkTddEvidence(workspace, agentType, selection));
  checks.push(...(await runAgentChecks(agentType, workspace, selection)));

  const passed = checks.filter((c) => c.status === "pass").length;
  const failed = checks.filter((c) => c.status === "fail").length;
  const warned = checks.filter((c) => c.status === "warn").length;

  return {
    ok: failed === 0,
    agent: agentType,
    workspace,
    checks,
    summary: { passed, failed, warned },
  };
}
