import { createServer } from "node:http";
import https from "node:https";
import type { AddressInfo } from "node:net";
import { describe, expect, it } from "vitest";
import { http, isAxiosError } from "./http.js";

describe("http client", () => {
  it("uses an https.Agent with family 4 (IPv4-only)", () => {
    const agent = http.defaults.httpsAgent as https.Agent;
    expect(agent).toBeInstanceOf(https.Agent);
    expect((agent.options as Record<string, unknown>).family).toBe(4);
  });

  it("exports isAxiosError for error handling", () => {
    expect(typeof isAxiosError).toBe("function");
    expect(isAxiosError(new Error("not axios"))).toBe(false);
  });

  it("sends each kind of request through the client of the first call", async () => {
    const server = createServer((request, response) => {
      response.setHeader("content-type", "application/json");
      response.end(JSON.stringify({ method: request.method }));
    });
    await new Promise<void>((done) => server.listen(0, "127.0.0.1", done));
    const url = `http://127.0.0.1:${(server.address() as AddressInfo).port}/`;
    const options = { proxy: false as const };
    try {
      const answers = [
        await http.get<{ method: string }>(url, options),
        await http.post<{ method: string }>(url, {}, options),
        await http.delete<{ method: string }>(url, options),
      ];
      expect(answers.map((answer) => answer.data.method)).toEqual([
        "GET",
        "POST",
        "DELETE",
      ]);
    } finally {
      server.closeAllConnections();
      server.close();
    }
  });

  it("knows the error of a failed request as its own", async () => {
    const failure = await http
      .get("http://127.0.0.1:1/", { proxy: false, timeout: 1000 })
      .catch((error: unknown) => error);
    expect(isAxiosError(failure)).toBe(true);
  });
});
