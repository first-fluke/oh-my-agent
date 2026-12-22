import type { Readable, Writable } from "node:stream";

type JsonRpcId = number | string;
interface JsonRpcMessage {
  id?: JsonRpcId | null;
  method?: string;
  params?: unknown;
  result?: unknown;
  error?: { code: number; message: string };
}

export interface AcpClientHandlers {
  /** Agent → client notification (no reply expected). */
  onNotification(method: string, params: unknown): void;
  /** Agent → client request: the result, or undefined for an unknown method. */
  onRequest(method: string, params: unknown): unknown;
  /** A stdout line that is not JSON-RPC (e.g. CLI usage text). */
  onStrayOutput(line: string): void;
}

/**
 * The client side of the Agent Client Protocol that OMA needs: newline-delimited
 * JSON-RPC 2.0 over the agent's stdio. Spec: https://agentclientprotocol.com
 */
export class AcpConnection {
  private nextId = 0;
  private closed?: Error;
  private readonly pending = new Map<
    JsonRpcId,
    PromiseWithResolvers<unknown>
  >();

  constructor(
    private readonly input: Writable,
    output: Readable,
    private readonly handlers: AcpClientHandlers,
  ) {
    // Not readline: it also splits at U+2028, which JSON leaves unescaped.
    let rest = "";
    output.setEncoding("utf8");
    output.on("data", (chunk: string) => {
      const lines = (rest + chunk).split("\n");
      rest = lines.pop() ?? "";
      for (const line of lines) this.receive(line);
    });
    output.on("end", () => {
      this.receive(rest);
      this.close(new Error("ACP agent closed its output"));
    });
    // A write after the agent exited raises EPIPE: report it through the
    // pending requests instead of as an unhandled error.
    for (const stream of [input, output])
      stream.on("error", (error: Error) => this.close(error));
  }

  async request<T>(method: string, params: unknown): Promise<T> {
    if (this.closed) throw this.closed;
    const reply = Promise.withResolvers<unknown>();
    this.pending.set(++this.nextId, reply);
    this.send({ id: this.nextId, method, params });
    try {
      return (await reply.promise) as T;
    } catch (error) {
      throw new Error(`${method}: ${(error as Error).message}`);
    }
  }

  notify(method: string, params: unknown): void {
    this.send({ method, params });
  }

  /** Reject every in-flight request; later requests reject immediately. */
  close(error: Error): void {
    this.closed ??= error;
    for (const reply of this.pending.values()) reply.reject(this.closed);
    this.pending.clear();
  }

  private send(message: JsonRpcMessage): void {
    if (!this.closed)
      this.input.write(`${JSON.stringify({ jsonrpc: "2.0", ...message })}\n`);
  }

  private receive(line: string): void {
    let message: JsonRpcMessage | null = null;
    try {
      message = JSON.parse(line);
    } catch {}
    const { id = null, method, params, result, error } = message ?? {};
    if (method !== undefined) {
      if (id === null) this.handlers.onNotification(method, params);
      else this.answer(id, method, params);
    } else if (id !== null) {
      const reply = this.pending.get(id);
      this.pending.delete(id);
      if (error) reply?.reject(new Error(`${error.message} (${error.code})`));
      else reply?.resolve(result ?? {});
    } else if (line.trim()) this.handlers.onStrayOutput(line);
  }

  /** Echo the id verbatim: agy sends strings. */
  private answer(id: JsonRpcId, method: string, params: unknown): void {
    try {
      const result = this.handlers.onRequest(method, params);
      this.send(
        result === undefined
          ? {
              id,
              error: { code: -32601, message: `method not found: ${method}` },
            }
          : { id, result },
      );
    } catch (error) {
      this.send({ id, error: { code: -32603, message: String(error) } });
    }
  }
}
