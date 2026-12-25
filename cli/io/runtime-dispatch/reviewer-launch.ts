import { execFileSync } from "node:child_process";
import { isVersionAtLeast } from "../../utils/claude-version.js";
import { resolveProjectRoot } from "../../utils/fs-utils.js";
import { loadProviders } from "../../utils/providers.js";
import { prepareCommand } from "../../utils/windows-cmd.js";
import { readingTools } from "../../vendors/descriptors.js";
import { OMA_CODE_SERVER, omaCodeMcpEntry } from "../../vendors/oma-code.js";
import { tryGit } from "../git.js";
import { ConfigError } from "./config-error.js";

/** How a CLI is started for a reviewer, who reads the project and changes nothing. */
export interface ReviewerLaunch {
  args: string[];
  env: Record<string, string>;
}

/** The project's code server with those of its tools that change nothing. */
interface CodeServer {
  name: string;
  command: string;
  args: string[];
  tools: readonly string[];
}

interface Reviewer {
  command: string;
  cwd: string;
  code?: CodeServer;
}

interface ReviewMode {
  name: string;
  /** The oldest version that was tried and held. */
  since: string;
  args(reviewer: Reviewer): string[];
}

const GIT_COMMANDS = ["diff", "show", "log", "status"];

/** Grok asks about these even when a rule allows the shell. */
const GROK_ASKS = [
  "chgrp",
  "chmod",
  "chown",
  "git push",
  "kill",
  "killall",
  "pkill",
  "rm",
  "tee",
];

/** The edit tools, then what asks the user. Grok from npm has other names. */
const GROK_REMOVED =
  "search_replace,write,StrReplace,Delete,EditNotebook,ask_user_question,AskQuestion";

/**
 * The narrowest way in which each CLI reads the whole repository and runs `git
 * diff`, `git show`, `git log` and `git status` without a question, which
 * nobody could answer. A stand-in for the model asked each one for reads, for
 * the commands of a reviewer, and for writes with the edit tools, the shell,
 * Git and an MCP server, in clean settings and in settings that allow
 * everything (2026-12-25; macOS, and all but codex on Linux). Every read worked
 * and no file changed.
 *
 * - codex 0.180.0: `codex review` takes the sandbox of the user's settings,
 *   which can write in a trusted project. The override beats every settings
 *   file and permission profile. MCP servers run outside the sandbox: one that
 *   the user had approved wrote a file.
 * - claude 2.1.357: inside its sandbox every command runs that writes nothing,
 *   and `dontAsk` refuses what is left. The user's rules count, and OMA's own
 *   allow `git add` and `oma`. Before `since`, a sandbox setting that Claude
 *   Code did not understand turned the sandbox off.
 * - qwen 0.31.0: plan mode refuses even `git diff`, and it ran an edit that a
 *   rule allowed. Without `edit`, shell commands that write are refused too.
 * - grok 2.0.25 (1.0.116 in npm): a call that needs a question ends the run,
 *   and one that a deny rule matches does not. On macOS and Linux Grok starts
 *   only with its sandbox, so the shell is allowed there; on Linux a command
 *   can still change mode bits. Before `since`, commands also wrote files
 *   there.
 */
const REVIEWERS: Record<string, ReviewMode> = {
  codex: {
    name: "Codex",
    since: "0.163.0",
    args: (reviewer) => [
      "-c",
      'sandbox_mode="read-only"',
      ...codexServers(reviewer),
    ],
  },
  claude: {
    name: "Claude Code",
    since: "2.1.323",
    args: ({ cwd, code }) => {
      const { root, gitDir } = repository(cwd);
      return [
        "--disallowedTools",
        "Bash(git add *),Bash(oma *)",
        ...(code
          ? [
              "--allowedTools",
              code.tools.map((tool) => `mcp__${code.name}__${tool}`).join(","),
              "--mcp-config",
              mcpConfig(code),
            ]
          : []),
        "--add-dir",
        root,
        "--tools",
        "Read,Grep,Glob,Bash,PowerShell",
        "--strict-mcp-config",
        ...claudeSandbox([root, gitDir]),
        "--permission-mode",
        "dontAsk",
      ];
    },
  },
  qwen: {
    name: "Qwen Code",
    since: "0.21.5",
    args: ({ cwd, code }) => [
      "--approval-mode",
      "plan",
      "--allowed-tools",
      GIT_COMMANDS.map((name) => `run_shell_command(git ${name})`).join(","),
      "--exclude-tools",
      "edit,write_file,notebook_edit",
      ...(code
        ? [
            "--mcp-config",
            // Plan mode refuses a server without `trust`.
            mcpConfig(code, { trust: true, includeTools: code.tools }),
          ]
        : []),
      "--allowed-mcp-server-names",
      code?.name ?? "none",
      "--include-directories",
      repository(cwd).root,
    ],
  },
  grok: {
    name: "Grok",
    since: "1.0.114",
    args: ({ code }) => [
      "--sandbox",
      "read-only",
      "--permission-mode",
      "dontAsk",
      "--disallowed-tools",
      code ? GROK_REMOVED : `${GROK_REMOVED},use_tool,CallMcpTool`,
      ...(process.platform === "win32"
        ? [
            ...rules(
              "--allow",
              "Bash",
              GIT_COMMANDS,
              (name) => `git ${name} *`,
            ),
            ...rules("--deny", "Bash", ["mkdir *", "touch *"]),
          ]
        : [
            "--allow",
            "Bash",
            ...rules("--deny", "Bash", GROK_ASKS, (name) => `${name} *`),
          ]),
      ...(code
        ? [
            ...rules(
              "--allow",
              "MCPTool",
              code.tools,
              (tool) => `${code.name}__${tool}`,
            ),
            ...rules("--deny", "MCPTool", otherServers(code.name)),
          ]
        : []),
    ],
  },
};

/** Whether OMA knows how this CLI reviews without changing a file. */
export function hasReviewMode(vendor: string): boolean {
  return Object.hasOwn(REVIEWERS, vendor);
}

export function reviewerLaunch(
  vendor: string,
  command: string,
  cwd: string,
): ReviewerLaunch {
  const mode = hasReviewMode(vendor) && REVIEWERS[vendor];
  if (!mode) throw new ConfigError(`'${vendor}' has no review mode.`);
  const printed = ask(command, ["--version"], cwd, (text) => text.trim());
  // `grok 2.0.25 (d45bc0d81417, public 1.0.116)`: npm has the second number.
  const version = /\bpublic (\d+\.\d+\.\d+)/.exec(printed)?.[1] ?? printed;
  if (!isVersionAtLeast(version, mode.since))
    throw new ConfigError(
      `A review that can change no file needs ${mode.name} ${mode.since} or later, and \`${command} --version\` says "${printed}". Update it first.`,
    );
  return {
    args: mode.args({ command, cwd, code: codeServer(cwd) }),
    env: reviewerEnv(cwd),
  };
}

/**
 * What a reviewer needs to find code when the provider has no tool that only
 * reads: the guard then lets `rg`, `grep`, `find` and the native search pass.
 */
export function reviewerEnv(cwd: string): Record<string, string> {
  return codeServer(cwd) ? {} : { OMA_CODE_INTELLIGENCE_UNAVAILABLE: "1" };
}

/** What the prompt has to say. Codex runs every command, the others refuse some. */
export function reviewerNote(vendor: string): string | undefined {
  return vendor !== "codex" && hasReviewMode(vendor)
    ? "You can read files and run commands that change nothing, such as `git diff`, `git show`, `git log` and `git status`. A command that writes a file, also with `>`, is refused and can end the review."
    : undefined;
}

/** Why a run did not reach its end although the CLI reports success. */
export function reviewerStop(vendor: string, log: string): string | undefined {
  return vendor === "grok" &&
    /was not run, as a headless run cannot ask for approval\s*$/.test(log)
    ? "Grok stopped at a command that a reviewer may not run."
    : undefined;
}

/** What a reviewer can still change on this computer, or undefined. */
export function reviewerGap(vendor: string): string | undefined {
  return process.platform === "win32" && ["claude", "grok"].includes(vendor)
    ? "Windows has no file sandbox for this reviewer: a command that your own settings allow can still change files."
    : undefined;
}

function codeServer(cwd: string): CodeServer | undefined {
  const name = loadProviders(resolveProjectRoot(cwd)).code_intelligence;
  const tools = readingTools(name);
  return name === OMA_CODE_SERVER && tools.length > 0
    ? { name, tools, ...omaCodeMcpEntry() }
    : undefined;
}

/** A linked worktree keeps its Git data in the main checkout. */
function repository(cwd: string): { root: string; gitDir: string } {
  const revParse = (...args: string[]) => tryGit(cwd, ["rev-parse", ...args]);
  const root = revParse("--show-toplevel") ?? cwd;
  return {
    root,
    gitDir: revParse("--path-format=absolute", "--git-common-dir") ?? root,
  };
}

function mcpConfig(
  { name, command, args }: CodeServer,
  extra: Record<string, unknown> = {},
): string {
  return JSON.stringify({
    mcpServers: { [name]: { command, args, ...extra } },
  });
}

/**
 * Codex has no switch for all MCP servers, and stops at a name that it does not
 * know, so it has to list them. JSON strings and lists are TOML as well.
 */
function codexServers({ command, cwd, code }: Reviewer): string[] {
  const noPlugins = ["--disable", "apps", "--disable", "plugins"];
  const list = ["mcp", "list", "--json", ...noPlugins];
  const listed: { name: string }[] = ask(command, list, cwd, JSON.parse);
  const servers = listed
    .filter(({ name }) => name !== code?.name)
    .map(({ name }) => `${JSON.stringify(name)}={enabled=false}`);
  if (code) {
    const [name, program, args, tools] = [
      code.name,
      code.command,
      code.args,
      code.tools,
    ].map((value) => JSON.stringify(value));
    servers.push(
      `${name}={command=${program},args=${args},enabled_tools=${tools}}`,
    );
  }
  return servers.length > 0
    ? [...noPlugins, "-c", `mcp_servers={${servers.join(",")}}`]
    : noPlugins;
}

/**
 * Commands run without a question inside the sandbox, which closes the
 * repository for them. On Linux it needs bubblewrap and socat; without them
 * Claude Code says so, and `dontAsk` refuses what no rule of the user allows.
 * Windows has no such sandbox, and there these settings would refuse every
 * PowerShell command.
 */
function claudeSandbox(folders: string[]): string[] {
  if (process.platform === "win32") return [];
  const sandbox = {
    enabled: true,
    autoAllowBashIfSandboxed: true,
    allowUnsandboxedCommands: false,
    filesystem: { denyWrite: folders },
  };
  return ["--settings", JSON.stringify({ sandbox })];
}

/** One permission rule of Grok for each item. */
const rules = (
  flag: "--allow" | "--deny",
  tool: "Bash" | "MCPTool",
  items: readonly string[],
  pattern = (item: string) => item,
) => items.flatMap((item) => [flag, `${tool}(${pattern(item)})`]);

/**
 * Patterns for the MCP tools of every server but `server`: one for each place
 * at which another name can differ. Grok has no option for this, and `grok mcp
 * list` leaves out some servers. A deny rule also compares `oma-code__x` as
 * `oma__code-x`, so a dash stands for both.
 */
function otherServers(server: string): string[] {
  const name = `${server}__`;
  return [...name].flatMap((char, at) => {
    const same = name.slice(0, at);
    return char === "-"
      ? [`${same}[!_-]*`, `${same}_[!_]*`]
      : [`${same}[!${char}]*`];
  });
}

/** What the CLI says about itself; without it a review could change files. */
function ask<T>(
  command: string,
  args: string[],
  cwd: string,
  read: (printed: string) => T,
): T {
  try {
    const prepared = prepareCommand(command, args, { cwd });
    return read(
      execFileSync(prepared.command, prepared.args, {
        cwd,
        encoding: "utf-8",
        stdio: ["ignore", "pipe", "pipe"],
        timeout: 30_000,
        // One that ignores SIGTERM would keep OMA waiting without end.
        killSignal: "SIGKILL",
        windowsHide: true,
        ...(prepared.windowsVerbatimArguments
          ? { windowsVerbatimArguments: true }
          : {}),
      }),
    );
  } catch (error) {
    const { stderr, message } = error as { stderr?: string; message: string };
    throw new ConfigError(
      `No review without \`${[command, ...args].join(" ")}\`, which failed: ${stderr?.trim() || message}`,
    );
  }
}
