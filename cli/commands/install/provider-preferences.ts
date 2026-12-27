import * as p from "@clack/prompts";
import { isMap } from "yaml";
import { createSearchProviderRegistry } from "../../platform/search-providers.js";
import { editConfig, openConfig } from "../../utils/config-edit.js";
import { answered } from "../../utils/prompt-answer.js";
import {
  type CodeProviderName,
  type HonchoConfig,
  HonchoConfigSchema,
  type ProvidersConfig,
  ProvidersSchema,
  resolveProviders,
} from "../../utils/providers.js";

export type ProviderInstallOptions = {
  webSearch?: string;
  codeIntelligence?: CodeProviderName;
  semanticMemory?: "agentmemory" | "honcho" | "none";
  honchoUrl?: string;
  honchoWorkspace?: string;
};

export type ProviderSelection = {
  providers: Required<
    Pick<ProvidersConfig, "code_intelligence" | "semantic_memory" | "web">
  >;
  honcho?: HonchoConfig;
};

function readMapping(value: unknown): unknown {
  if (value == null) return {};
  if (!isMap(value))
    throw new Error("Expected provider settings to be a mapping.");
  return value.toJSON();
}

/** Resolve explicit choices before prompting; reinstall retains saved providers. */
export async function promptProviders(
  root: string,
  nonInteractive: boolean,
  cleanup: () => void,
  options: ProviderInstallOptions = {},
): Promise<ProviderSelection> {
  const { doc } = openConfig(root);
  const existing = ProvidersSchema.parse(
    readMapping(doc.get("providers", true)),
  );
  const explicit = ProvidersSchema.parse({
    web: options.webSearch,
    code_intelligence: options.codeIntelligence,
    semantic_memory: options.semanticMemory,
  });
  const { web, code_intelligence, semantic_memory } = resolveProviders({
    web: explicit.web ?? existing.web,
    code_intelligence: explicit.code_intelligence ?? existing.code_intelligence,
    semantic_memory: explicit.semantic_memory ?? existing.semantic_memory,
  });
  const chosen: ProviderSelection = {
    providers: { web, code_intelligence, semantic_memory },
  };
  const searchRegistry = createSearchProviderRegistry();
  if (explicit.web) searchRegistry.resolve(explicit.web, "web");
  const uncancel = <T>(value: T) => answered(value, cleanup);
  if (!nonInteractive && !explicit.code_intelligence) {
    chosen.providers.code_intelligence = uncancel(
      await p.select({
        message: "Code intelligence provider?",
        initialValue: chosen.providers.code_intelligence,
        options: [
          {
            value: "oma-code" as const,
            label: "oma-code",
            hint: "default — starts nothing that stays running",
          },
          {
            value: "gortex" as const,
            label: "Gortex",
            hint: "experimental — requires a separately installed Gortex",
          },
          {
            value: "serena" as const,
            label: "Serena",
            hint: "install Serena separately and put `serena` on PATH",
          },
        ],
      }),
    );
  }
  if (!nonInteractive && !explicit.semantic_memory) {
    chosen.providers.semantic_memory = uncancel(
      await p.select({
        message: "Semantic memory provider?",
        initialValue: chosen.providers.semantic_memory,
        options: [
          {
            value: "agentmemory" as const,
            label: "Agent Memory",
            hint: "default — shared memory installed and started automatically",
          },
          {
            value: "honcho" as const,
            label: "Honcho",
            hint: "experimental — requires a running Honcho server",
          },
          {
            value: "none" as const,
            label: "None",
            hint: "keep only local workflow evidence",
          },
        ],
      }),
    );
  }
  if (!nonInteractive && !explicit.web) {
    const choices = searchRegistry.list("web").map((provider) => ({
      value: provider.id,
      label: provider.label,
      hint:
        provider.id === "native"
          ? "default — use the agent's native search"
          : "requires an API key",
    }));
    if (!choices.some((choice) => choice.value === chosen.providers.web))
      choices.push({
        value: chosen.providers.web,
        label: chosen.providers.web,
        hint: "saved provider — not registered",
      });
    chosen.providers.web = uncancel(
      await p.select({
        message: "Web search provider?",
        initialValue: chosen.providers.web,
        options: choices,
      }),
    );
  }
  if (chosen.providers.semantic_memory === "honcho") {
    const saved = HonchoConfigSchema.parse(
      existing.honcho ?? readMapping(doc.get("honcho", true)),
    );
    let base_url =
      options.honchoUrl ?? saved.base_url ?? "http://127.0.0.1:8000";
    let workspace_id = options.honchoWorkspace ?? saved.workspace_id ?? "oma";
    if (!nonInteractive && !options.honchoUrl) {
      base_url = uncancel(
        await p.text({
          message: "Honcho server URL?",
          initialValue: base_url,
          validate: (value) =>
            HonchoConfigSchema.shape.base_url.safeParse(value).success
              ? undefined
              : "Enter a valid URL.",
        }),
      );
    }
    if (!nonInteractive && !options.honchoWorkspace) {
      workspace_id = uncancel(
        await p.text({
          message: "Honcho workspace ID?",
          initialValue: workspace_id,
          validate: (value) =>
            value &&
            HonchoConfigSchema.shape.workspace_id.safeParse(value).success
              ? undefined
              : "Use 1–128 letters, digits, underscores or hyphens.",
        }),
      );
    }
    chosen.honcho = HonchoConfigSchema.parse({
      ...saved,
      base_url,
      workspace_id,
      recall_mode: saved.recall_mode ?? "messages",
    });
  } else if (
    options.honchoUrl !== undefined ||
    options.honchoWorkspace !== undefined
  ) {
    throw new Error(
      "Honcho connection options require --semantic-memory honcho.",
    );
  }
  return chosen;
}

/**
 * Persist before link() projects MCP, instructions and hook routing.
 */
export function saveProviders(
  root: string,
  selection: ProviderSelection,
): void {
  ProvidersSchema.parse(
    readMapping(openConfig(root).doc.get("providers", true)),
  );
  const { providers, honcho } = selection;
  const under = (prefix: string[], values: object) =>
    Object.entries(values).map(([key, value]): [string[], unknown] => [
      [...prefix, key],
      value,
    ]);
  // `providers.honcho` is what loadHonchoConfig reads first. A top-level
  // `honcho:` is the legacy spelling; its values are in the selection already.
  editConfig(root, [
    ...under(["providers"], providers),
    ...(honcho
      ? [
          ...under(["providers", "honcho"], honcho),
          [["honcho"], undefined] as [string[], undefined],
        ]
      : []),
  ]);
}

export function reportProviderSetup(selection: ProviderSelection): void {
  if (selection.providers.web === "brave")
    p.log.info(
      'Brave Search selected. Set BRAVE_SEARCH_API_KEY or run `oma vault store brave-search` for hidden key input. Test with `oma search web "your query"`; `oma doctor` checks credential availability without making a search request.',
    );
  if (selection.providers.web === "exa")
    p.log.info(
      'Exa selected. Set EXA_API_KEY or run `oma vault store exa-search` for hidden key input. Test with `oma search web "your query"`; `oma doctor` checks credential availability without making a search request.',
    );
  if (selection.providers.code_intelligence === "gortex")
    p.log.info(
      "Gortex selected. Install the latest Gortex separately and choose repositories to track; then run `oma doctor`.",
    );
  if (selection.providers.code_intelligence === "serena")
    p.log.info(
      "Serena selected. Install Serena separately and put `serena` on PATH. Run `oma doctor` to check the binary and MCP configuration.",
    );
  if (selection.providers.semantic_memory === "honcho")
    p.log.info(
      "Honcho selected. Start your Honcho server separately. For local embedding credentials run `oma memory keys --kind embedding`; for server authentication run `oma memory keys --kind connection`. Run `oma memory status` to check access. New connections use message recall without inferred representations.",
    );
}
