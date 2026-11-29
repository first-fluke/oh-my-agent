import type { IncomingMessage } from "node:http";
import { StringDecoder } from "node:string_decoder";

export function parseSSEStream(
  res: IncomingMessage,
  onMessage: (data: string) => void,
): void {
  let buffer = "";
  const decoder = new StringDecoder("utf8");

  res.on("data", (chunk: string | Buffer) => {
    buffer += typeof chunk === "string" ? chunk : decoder.write(chunk);
    buffer = buffer.replace(/\r\n/g, "\n");

    const parts = buffer.split("\n\n");
    buffer = parts.pop() || "";

    for (const part of parts) {
      const lines = part.split("\n");
      const eventData: string[] = [];

      for (const line of lines) {
        if (line.startsWith("data:")) {
          eventData.push(line.slice(5).replace(/^ /, ""));
        }
      }

      const data = eventData.join("\n");
      if (data.trim()) onMessage(data);
    }
  });
}
