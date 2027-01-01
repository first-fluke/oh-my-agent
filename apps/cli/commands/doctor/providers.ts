import { isSerenaInstalled } from "../../../../.agents/hooks/core/code-intelligence-unavailable.js";
import { findOmaCode } from "../../../../.agents/hooks/core/oma-code.js";
import { isGortexTracked } from "../../io/gortex.js";
import { askOmaCode, type CodeEngine } from "../../io/oma-code.js";
import { createSearchContext } from "../../platform/search-context.js";
import { createSearchProviderRegistry } from "../../platform/search-providers.js";
import { readVendorsFromConfig } from "../../platform/skills-installer.js";
import { createMemoryProvider } from "../../state/semantic-memory.js";
import type { MemoryProviderStatus } from "../../types/memory.js";
import type { SearchProviderInspection } from "../../types/search-provider.js";
import { isVersionAtLeast } from "../../utils/claude-version.js";
import { type CodeProviderName, loadProviders } from "../../utils/providers.js";
import { SERENA_MIN_VERSION } from "../../vendors/serena.js";
import { checkCLI, checkMCPConfig } from "./environment-checks.js";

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
    /** Serena only: at least one selected host has its MCP server enabled. */
    mcpConfigured?: boolean;
    /** oma-code only: what it says about each language it has a compiler for. */
    languages?: CodeEngine[];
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

/** What oma-code says about its languages, or why it does not answer. */
async function omaCodeStatus(
  root: string,
): Promise<{ languages?: CodeEngine[]; issue?: string }> {
  const program = findOmaCode();
  if (!program)
    return {
      issue:
        "oma-code is selected but not installed; run `oma code install`. Until then native search fallback applies",
    };
  const silent = (reason: string) => ({
    issue: `oma-code does not answer (${program}): ${reason}`,
  });
  try {
    const reply = await askOmaCode(
      root,
      { operation: "status" },
      { signal: AbortSignal.timeout(5000) },
    );
    if (reply.status === "refused") return silent(reply.message);
    const { engines } =
      reply.status === "complete" ? reply.result : reply.partial;
    return { languages: engines };
  } catch (error) {
    return silent(error instanceof Error ? error.message : String(error));
  }
}

async function checkCodeIntelligence(
  root: string,
  provider: CodeProviderName,
  issues: string[],
): Promise<ProviderDoctorCheck["codeIntelligence"]> {
  const status = {
    provider,
    experimental: provider === "gortex",
    fallback: "native search/read; no automatic provider switch",
  };
  if (provider === "oma-code") {
    const { issue, languages } = await omaCodeStatus(root);
    if (issue) issues.push(issue);
    return {
      ...status,
      binaryAvailable: !issue,
      ...(languages ? { languages } : {}),
    };
  }
  if (provider === "serena") {
    const binaryAvailable = isSerenaInstalled();
    const mcpConfigured = readVendorsFromConfig(root).some(
      (vendor) => checkMCPConfig(root, vendor, "serena").configured,
    );
    if (!binaryAvailable)
      issues.push(
        "Serena is missing from PATH. Install Serena separately. Native search is available in the meantime.",
      );
    else {
      const { version } = await checkCLI("serena", "serena", "");
      if (!isVersionAtLeast(version, SERENA_MIN_VERSION))
        issues.push(
          `OMA's MCP entry needs Serena ${SERENA_MIN_VERSION} or later, but \`serena --version\` ${version ? `says "${version}"` : "gives no answer"}.`,
        );
    }
    if (!mcpConfigured)
      issues.push(
        "No selected host has Serena MCP enabled. Check the host settings or run `oma link`.",
      );
    return { ...status, binaryAvailable, mcpConfigured };
  }
  const { installed } = await checkCLI(
    "gortex",
    "gortex",
    "Install Gortex separately; then explicitly track the intended repositories",
    ["version"],
  );
  if (!installed)
    issues.push(
      "Selected Gortex binary is unavailable; native search fallback applies",
    );
  // A present binary is not enough: an untracked root makes every Gortex
  // graph tool answer `repo_not_tracked`. Unknown (daemon unresponsive) is
  // reported as neither tracked nor an issue — no false positives.
  const tracked = installed ? isGortexTracked(root) : null;
  if (tracked === false)
    issues.push(
      "Gortex does not track this project; run `oma update` (or `gortex track <root>`) so graph tools can answer",
    );
  return {
    ...status,
    binaryAvailable: installed,
    ...(tracked === null ? {} : { tracked }),
  };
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
    codeIntelligence: await checkCodeIntelligence(
      root,
      providers.code_intelligence,
      issues,
    ),
    semanticMemory,
    issues,
  };
}
