import { findOmaCode } from "../../../.agents/hooks/core/oma-code.js";
import { isGortexTracked } from "../../io/gortex.js";
import { createSearchContext } from "../../platform/search-context.js";
import { createSearchProviderRegistry } from "../../platform/search-providers.js";
import { createMemoryProvider } from "../../state/semantic-memory.js";
import type { MemoryProviderStatus } from "../../types/memory.js";
import type { SearchProviderInspection } from "../../types/search-provider.js";
import {
  type CodeProviderName,
  DEFAULT_CODE_PROVIDER,
  loadProviders,
} from "../../utils/providers.js";
import { checkCLI } from "./environment-checks.js";

export interface ProviderDoctorCheck {
  web: SearchProviderInspection & {
    credentialConfigured?: boolean;
    reason?: string;
  };
  docs: {
    provider: "context7";
    /** The built-in documentation route is configured. */
    configured: boolean;
    launcher: "bun x ctx7";
    authentication: "api-key" | "anonymous-or-client-managed";
    reachability: "not-probed";
    fallback: string;
  };
  codeIntelligence: {
    provider: CodeProviderName;
    experimental: boolean;
    binaryAvailable?: boolean;
    /**
     * Gortex only: whether `root` is in the daemon's tracked set. `undefined`
     * when the binary is missing or the tracked set could not be read.
     */
    tracked?: boolean;
    fallback: string;
  };
  semanticMemory: MemoryProviderStatus;
  issues: string[];
}

/** What keeps oma-code from answering, or undefined when it can. */
async function omaCodeProblem(): Promise<string | undefined> {
  const program = findOmaCode();
  if (!program)
    return "oma-code is selected but not installed; run `oma code install`. Until then native search fallback applies";
  const { installed } = await checkCLI("oma-code", program, "oma code install");
  return installed ? undefined : `oma-code does not run: ${program}`;
}

export async function collectProviderCheck(
  root: string,
  legacy: MemoryProviderStatus,
): Promise<ProviderDoctorCheck> {
  const providers = loadProviders(root);
  const issues: string[] = [];
  const registry = createSearchProviderRegistry();
  const web: ProviderDoctorCheck["web"] = registry.inspect(
    providers.web,
    "web",
  );
  if (web.status === "adapter-registered") {
    const label = registry.resolve(providers.web, "web").label;
    try {
      const status = await registry.status(
        providers.web,
        "web",
        createSearchContext(root, AbortSignal.timeout(1000)),
      );
      web.credentialConfigured = status.available;
      web.reason = status.reason;
    } catch {
      web.credentialConfigured = false;
      web.reason = `${label} credential check timed out or failed.`;
    }
    if (!web.credentialConfigured)
      issues.push(web.reason ?? `${label} credential unavailable`);
  }
  if (["unregistered", "unsupported", "adapter-missing"].includes(web.status))
    issues.push(
      `Web search provider ${web.provider}: ${web.status}; no automatic provider switch`,
    );
  const semanticMemory =
    providers.semantic_memory === "agentmemory"
      ? legacy
      : await createMemoryProvider({ projectDir: root }).status();
  if (providers.semantic_memory === "honcho" && !semanticMemory.reachable) {
    issues.push(semanticMemory.reason ?? "Honcho unavailable");
  }
  const binary =
    providers.code_intelligence === "gortex"
      ? await checkCLI(
          "gortex",
          "gortex",
          "Install Gortex separately; then explicitly track the intended repositories",
          ["version"],
        )
      : undefined;
  if (binary && !binary.installed)
    issues.push(
      "Selected Gortex binary is unavailable; native search fallback applies",
    );
  const usesOmaCode = providers.code_intelligence === "oma-code";
  const omaCodeIssue = usesOmaCode ? await omaCodeProblem() : undefined;
  if (omaCodeIssue) issues.push(omaCodeIssue);
  const binaryAvailable = usesOmaCode
    ? omaCodeIssue === undefined
    : binary?.installed;
  // A present binary is not enough: an untracked root makes every Gortex
  // graph tool answer `repo_not_tracked`. Unknown (daemon unresponsive) is
  // reported as neither tracked nor an issue — no false positives.
  const tracked = binary?.installed ? isGortexTracked(root) : null;
  if (tracked === false)
    issues.push(
      "Gortex does not track this project; run `oma update` (or `gortex track <root>`) so graph tools can answer",
    );
  return {
    web,
    docs: {
      provider: "context7",
      configured: true,
      launcher: "bun x ctx7",
      authentication: process.env.CONTEXT7_API_KEY?.trim()
        ? "api-key"
        : "anonymous-or-client-managed",
      reachability: "not-probed",
      fallback: "official documentation via web search",
    },
    codeIntelligence: {
      provider: providers.code_intelligence,
      experimental: providers.code_intelligence !== DEFAULT_CODE_PROVIDER,
      ...(binaryAvailable === undefined ? {} : { binaryAvailable }),
      ...(tracked === null ? {} : { tracked }),
      fallback: "native search/read; no automatic provider switch",
    },
    semanticMemory,
    issues,
  };
}
