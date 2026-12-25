import { createServer } from "node:http";
import { createApp } from "./app.js";
import { openDatabase } from "./db.js";

const app = createApp(openDatabase(process.env.DATABASE_FILE ?? "library.db"));

createServer(async (request, response) => {
  const chunks = [];
  for await (const chunk of request) chunks.push(chunk);
  const { status, body } = app.handle({
    method: request.method,
    path: request.url,
    body: chunks.length ? JSON.parse(Buffer.concat(chunks)) : undefined,
  });
  response.writeHead(status, { "content-type": "application/json" });
  response.end(JSON.stringify(body));
}).listen(Number(process.env.PORT ?? 3000));
