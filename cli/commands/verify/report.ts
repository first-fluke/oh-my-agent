import { existsSync } from "node:fs";
import { join } from "node:path";
import type { VerifyCheck, VerifyResult } from "../../types/index.js";
import type { AgentType } from "./agent-types.js";
import { createCheck } from "./check-utils.js";
import {
  checkAnyTypes,
  checkFlutterAnalysis,
  checkFlutterTests,
  checkFrontendTests,
  checkHardcodedSecrets,
  checkInlineStyles,
  checkPythonTests,
  checkTodoComments,
  checkTypeScript,
} from "./codebase-checks.js";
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
import {
  checkBackendRawSql,
  checkBackendSyntax,
  checkBackendTests,
  findStackManifest,
} from "./stack-checks.js";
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
    case "backend": {
      const stack = findStackManifest(workspace, "oma-backend");
      if (!stack) {
        checks.push(
          createCheck(
            "Backend Stack",
            "skip",
            "stack/stack.yaml not found — run /stack-set",
          ),
        );
        break;
      }
      checks.push(checkBackendSyntax(stack.manifest, stack.dir));
      checks.push(checkBackendRawSql(stack.manifest, workspace, stack.dir));
      checks.push(checkBackendTests(stack.manifest, stack.dir));
      break;
    }
    case "frontend": {
      // stack.yaml (written by /stack-set) declares the project's own
      // type-check and test runners (e.g. `ng test` for Angular); without it,
      // fall back to the built-in tsc + Vitest checks. /stack-set writes the
      // Angular manifest under the optional external angular-developer skill
      // when it is installed, so that location is read as a fallback.
      const stack =
        findStackManifest(workspace, "oma-frontend") ??
        findStackManifest(workspace, "angular-developer");
      if (stack) {
        checks.push(checkBackendSyntax(stack.manifest, stack.dir));
        checks.push(checkInlineStyles(workspace));
        checks.push(checkAnyTypes(workspace));
        checks.push(checkBackendTests(stack.manifest, stack.dir));
      } else {
        checks.push(checkTypeScript(workspace));
        checks.push(checkInlineStyles(workspace));
        checks.push(checkAnyTypes(workspace));
        checks.push(checkFrontendTests(workspace));
      }
      break;
    }
    case "mobile": {
      const stack = findStackManifest(workspace, "oma-mobile");
      if (stack) {
        checks.push(checkBackendSyntax(stack.manifest, stack.dir));
        checks.push(checkBackendTests(stack.manifest, stack.dir));
      } else {
        checks.push(checkFlutterAnalysis(workspace));
        checks.push(checkFlutterTests(workspace));
      }
      break;
    }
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
