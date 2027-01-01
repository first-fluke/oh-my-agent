import { spawn } from "node:child_process";
import { createInterface } from "node:readline";
import {
  findOmaCode,
  OMA_CODE_VERSION,
  omaCodeVersions,
} from "../../../.agents/hooks/core/oma-code.ts";
import { OMA_CODE_SERVER, OMA_CODE_TOOLS } from "../vendors/oma-code.ts";

/**
 * Let the program of this OMA version take over. A host that starts a server
 * gets one also when the program is missing.
 */
export async function runOmaCode(args: string[]): Promise<void> {
  const program = findOmaCode();
  if (program) await run(program, args);
  else if (args[0] === "mcp") await serve(whatIsMissing());
  else fail(whatIsMissing());
}

function fail(message: string): void {
  console.error(message);
  process.exitCode = 1;
}

function whatIsMissing(): string {
  const own = process.env.OMA_CODE_BIN;
  return own
    ? `OMA_CODE_BIN names ${own}, which does not exist.`
    : `oma-code ${OMA_CODE_VERSION} is not in ${omaCodeVersions()}. Run \`oma code install\` and start this session again; until then, use your own search.`;
}

function run(program: string, args: string[]): Promise<void> {
  // Nothing stays between the host and the program. Windows has no
  // process.execve: the call throws and Node prints a warning about it, so
  // there the program starts below, directly.
  if (process.platform !== "win32") {
    try {
      process.execve?.(program, [program, ...args]);
    } catch {
      // When there is another reason, the program does not start below
      // either, and that says why.
    }
  }
  return new Promise((resolve) => {
    spawn(program, args, { stdio: "inherit", windowsHide: true })
      .once("error", (error) => {
        fail(error.message);
        resolve();
      })
      .once("exit", (code) => {
        process.exitCode = code ?? 1;
        resolve();
      });
  });
}

/** Speak MCP in place of the program. The answer to every call is `text`. */
async function serve(text: string): Promise<void> {
  const inputSchema = { type: "object" };
  const results: Record<string, (params: never) => object> = {
    initialize: ({ protocolVersion }: { protocolVersion: string }) => ({
      protocolVersion,
      capabilities: { tools: {} },
      serverInfo: { name: OMA_CODE_SERVER, version: OMA_CODE_VERSION },
      instructions: text,
    }),
    ping: () => ({}),
    "tools/list": () => ({
      tools: OMA_CODE_TOOLS.map((name) => ({
        name,
        description: text,
        inputSchema,
      })),
    }),
    "tools/call": () => ({ content: [{ type: "text", text }], isError: true }),
  };
  for await (const line of createInterface({ input: process.stdin })) {
    const { id, method, params } = JSON.parse(line);
    // A notification wants no answer.
    if (id === undefined) continue;
    const result = results[method]?.(params as never);
    const error = { code: -32601, message: `There is no method ${method}` };
    const answer = { jsonrpc: "2.0", id, ...(result ? { result } : { error }) };
    process.stdout.write(`${JSON.stringify(answer)}\n`);
  }
}
