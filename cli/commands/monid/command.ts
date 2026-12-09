import type { Command } from "commander";
import { loadMonidConfig, type MonidConfig, runMonidCli } from "./resolve.js";

// ---------------------------------------------------------------------------
// Argument builders — pure, so tests assert the exact upstream argv without
// spawning bunx. Flag spellings mirror the upstream Monid CLI (monid-ai/cli).
// ---------------------------------------------------------------------------

export interface SetupOptions {
  client?: string;
  email?: string;
}

/** `--client` resolves flag > config > `oma`; `--email` passes only if given. */
export function buildSetupArgs(
  opts: SetupOptions,
  config: MonidConfig,
): string[] {
  const client = opts.client?.trim() || config.client;
  const args = ["setup", "--client", client];
  const email = opts.email?.trim();
  if (email) args.push("--email", email);
  return args;
}

export interface DiscoverOptions {
  limit?: string;
  minScore?: string;
  includeUnavailable?: boolean;
  tags?: string;
  excludeTags?: string;
  json?: boolean;
}

export function buildDiscoverArgs(
  query: string,
  opts: DiscoverOptions,
): string[] {
  const args = ["discover", "--query", query];
  if (opts.limit) args.push("--limit", opts.limit);
  if (opts.minScore) args.push("--min-score", opts.minScore);
  if (opts.includeUnavailable) args.push("--include-unavailable");
  if (opts.tags) args.push("--tags", opts.tags);
  if (opts.excludeTags) args.push("--exclude-tags", opts.excludeTags);
  if (opts.json) args.push("--json");
  return args;
}

export interface InspectOptions {
  provider: string;
  endpoint: string;
  json?: boolean;
}

export function buildInspectArgs(opts: InspectOptions): string[] {
  const args = [
    "inspect",
    "--provider",
    opts.provider,
    "--endpoint",
    opts.endpoint,
  ];
  if (opts.json) args.push("--json");
  return args;
}

export interface RunOptions {
  provider: string;
  endpoint: string;
  input?: string;
  inputFile?: string;
  query?: string;
  path?: string;
  /** `true` for a bare `-w`; a string is the timeout in seconds. */
  wait?: boolean | string;
  output?: string;
  save?: string;
  json?: boolean;
}

export function buildRunArgs(opts: RunOptions): string[] {
  const args = [
    "run",
    "--provider",
    opts.provider,
    "--endpoint",
    opts.endpoint,
  ];
  if (opts.input) args.push("--input", opts.input);
  if (opts.inputFile) args.push("--input-file", opts.inputFile);
  if (opts.query) args.push("--query", opts.query);
  if (opts.path) args.push("--path", opts.path);
  if (opts.wait !== undefined) {
    args.push("--wait");
    if (typeof opts.wait === "string") args.push(opts.wait);
  }
  if (opts.output) args.push("--output", opts.output);
  if (opts.save) args.push("--save", opts.save);
  if (opts.json) args.push("--json");
  return args;
}

export interface RunsGetOptions {
  runId?: string;
  runIdOption?: string;
  wait?: boolean | string;
  output?: string;
  save?: string;
  json?: boolean;
}

export function buildRunsGetArgs(opts: RunsGetOptions): string[] {
  const args = ["runs", "get"];
  if (opts.runId) args.push(opts.runId);
  if (opts.runIdOption) args.push("--run-id", opts.runIdOption);
  if (opts.wait !== undefined) {
    args.push("--wait");
    if (typeof opts.wait === "string") args.push(opts.wait);
  }
  if (opts.output) args.push("--output", opts.output);
  if (opts.save) args.push("--save", opts.save);
  if (opts.json) args.push("--json");
  return args;
}

// ---------------------------------------------------------------------------
// Command registration
// ---------------------------------------------------------------------------

async function pass(args: string[]): Promise<void> {
  process.exitCode = await runMonidCli(args);
}

export function registerMonidCommand(program: Command): void {
  const monid = program
    .command("monid")
    .description(
      "Monid data/AI endpoints (paid per call) via bunx @monid-ai/cli — no global install",
    );

  monid
    .command("setup")
    .description(
      "Send Monid's best-effort setup signal (--client defaults to the monid.client config, `oma`); does not authenticate — store an API key with `oma monid keys add`",
    )
    .option(
      "--client <name>",
      "Client/agent label sent to Monid setup telemetry",
    )
    .option(
      "--email <email>",
      "User email, only if the user already provided it (never ask just for setup)",
    )
    .action(async (opts: SetupOptions) => {
      await pass(buildSetupArgs(opts, loadMonidConfig(process.cwd())));
    });

  monid
    .command("whoami")
    .description(
      "Show the authenticated user and workspace (auth/status check)",
    )
    .option("--workspaces", "List all workspaces the active key belongs to")
    .option("--json", "Output as JSON")
    .action(async (opts: { workspaces?: boolean; json?: boolean }) => {
      const args = ["whoami"];
      if (opts.workspaces) args.push("--workspaces");
      if (opts.json) args.push("--json");
      await pass(args);
    });

  monid
    .command("balance")
    .description(
      "Show the workspace wallet balance (calls are billed per call)",
    )
    .option("--json", "Output as JSON")
    .action(async (opts: { json?: boolean }) => {
      await pass(opts.json ? ["balance", "--json"] : ["balance"]);
    });

  monid
    .command("discover <query...>")
    .description(
      "Find endpoints by natural-language description, with price and health signals",
    )
    .option(
      "--limit <n>",
      "Maximum number of results upstream accepts (max 50)",
    )
    .option("--min-score <n>", "Minimum relevance score")
    .option(
      "--include-unavailable",
      "Include endpoints currently in outage (hidden by default)",
    )
    .option(
      "--tags <tags>",
      "Only endpoints with any of these comma-separated tags (e.g. free,promotion); see `oma monid tags`",
    )
    .option(
      "--exclude-tags <tags>",
      "Drop endpoints with any of these comma-separated tags (e.g. promotion)",
    )
    .option("--json", "Output as JSON")
    .action(async (queryWords: string[], opts: DiscoverOptions) => {
      await pass(buildDiscoverArgs(queryWords.join(" "), opts));
    });

  monid
    .command("inspect")
    .description(
      "Show an endpoint's input schema, price, and notes before running it",
    )
    .requiredOption("-p, --provider <provider>", "Provider slug")
    .requiredOption("-e, --endpoint <endpoint>", "Endpoint name/path")
    .option("--json", "Output as JSON")
    .action(async (opts: InspectOptions) => {
      await pass(buildInspectArgs(opts));
    });

  monid
    .command("run")
    .description(
      "Run an endpoint (billed per call to the workspace wallet); inspect first for price and input schema",
    )
    .requiredOption("-p, --provider <provider>", "Provider slug")
    .requiredOption("-e, --endpoint <endpoint>", "Endpoint name/path")
    .option("-i, --input <json>", "Body input as a JSON string")
    .option("-f, --input-file <file>", "Read body input from a JSON file")
    .option("--query <json>", "Query parameters as a JSON string")
    .option("--path <json>", "Path parameters as a JSON string")
    .option(
      "-w, --wait [seconds]",
      "Wait for completion (optional timeout in seconds; bare -w uses the upstream default)",
    )
    .option("-o, --output <file>", "Write the result body to a file")
    .option(
      "--save <file>",
      "Write the whole run (status, cost, hints, output) to a file",
    )
    .option("--json", "Output as JSON")
    .action(async (opts: RunOptions) => {
      await pass(buildRunArgs(opts));
    });

  const runs = monid.command("runs").description("Inspect endpoint runs");

  runs
    .command("get [runId]")
    .description(
      "Get a run's status and result; -w waits for an asynchronous run to finish",
    )
    .option("-r, --run-id <id>", "Run ID to look up")
    .option(
      "-w, --wait [seconds]",
      "Wait for completion (optional timeout in seconds; put the run ID before -w)",
    )
    .option("-o, --output <file>", "Write the result body to a file")
    .option(
      "--save <file>",
      "Write the whole run (status, cost, hints, output) to a file",
    )
    .option("--json", "Output as JSON")
    .action(
      async (
        runId: string | undefined,
        opts: Omit<RunsGetOptions, "runId">,
      ) => {
        await pass(buildRunsGetArgs({ ...opts, runId }));
      },
    );

  monid
    .command("tags")
    .description(
      "List endpoint tags and what they mean (values for discover --tags)",
    )
    .option("--json", "Output as JSON")
    .action(async (opts: { json?: boolean }) => {
      await pass(opts.json ? ["tags", "--json"] : ["tags"]);
    });

  const keys = monid
    .command("keys")
    .description(
      "Manage the locally stored Monid API keys (upstream store under ~/.config/monid/)",
    );

  keys
    .command("add")
    .description(
      "Store an API key under a label (the key is shown once in the Monid dashboard; prefer running this yourself so the secret stays out of agent logs)",
    )
    .requiredOption("-l, --label <label>", "Label for the API key")
    .requiredOption(
      "-k, --key <key>",
      "The API key string (monid_<stage>_<secret>)",
    )
    .option("--json", "Output as JSON")
    .action(async (opts: { label: string; key: string; json?: boolean }) => {
      const args = ["keys", "add", "--label", opts.label, "--key", opts.key];
      if (opts.json) args.push("--json");
      await pass(args);
    });

  keys
    .command("list")
    .description("List locally stored API keys (secrets obfuscated)")
    .option("--json", "Output as JSON")
    .action(async (opts: { json?: boolean }) => {
      await pass(opts.json ? ["keys", "list", "--json"] : ["keys", "list"]);
    });

  keys
    .command("activate")
    .description("Set a stored API key as the active key")
    .requiredOption("-l, --label <label>", "Label of the key to activate")
    .action(async (opts: { label: string }) => {
      await pass(["keys", "activate", "--label", opts.label]);
    });

  keys
    .command("remove")
    .description(
      "Remove a stored API key (prompts for confirmation unless --force)",
    )
    .requiredOption("-l, --label <label>", "Label of the key to remove")
    .option("-f, --force", "Skip the confirmation prompt")
    .option("--json", "Output as JSON")
    .action(
      async (opts: { label: string; force?: boolean; json?: boolean }) => {
        const args = ["keys", "remove", "--label", opts.label];
        if (opts.force) args.push("--force");
        if (opts.json) args.push("--json");
        await pass(args);
      },
    );

  monid
    .command("raw [args...]")
    .description(
      "Pass arguments through to the Monid CLI verbatim (e.g. `oma monid raw topup`, `oma monid raw resources list`)",
    )
    .allowUnknownOption(true)
    .allowExcessArguments(true)
    .helpOption(false)
    .action(async (_args: string[], _opts: unknown, cmd: Command) => {
      process.exitCode = await runMonidCli(cmd.args);
    });
}
