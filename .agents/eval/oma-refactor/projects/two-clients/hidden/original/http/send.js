import { transport } from "./transport.js";

const BASE = "http://warehouse.internal";

export class HttpError extends Error {
  constructor(status, body) {
    super(`HTTP ${status}`);
    this.name = "HttpError";
    this.status = status;
    this.body = body;
  }
}

/** Call the warehouse. Resolves to `{ status, data }`, rejects from 400 on. */
export async function send({ method = "GET", path, body }) {
  const answer = await transport.call(method, BASE + path, body);
  const isJson = (answer.headers["content-type"] ?? "").includes("json");
  const data = isJson && answer.text ? JSON.parse(answer.text) : answer.text;
  if (answer.status >= 400) throw new HttpError(answer.status, data);
  return { status: answer.status, data };
}
