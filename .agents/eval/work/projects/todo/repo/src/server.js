import { createServer } from "node:http";
import { createApp } from "./app.js";
import { openDatabase } from "./db.js";

const db = openDatabase(process.env.DATABASE_FILE ?? "todo.db");
const app = createApp(db);

createServer(async (request, response) => {
  const chunks = [];
  for await (const chunk of request) chunks.push(chunk);
  const { status, headers, body } = app.handle({
    method: request.method,
    path: request.url,
    body: Buffer.concat(chunks).toString(),
  });
  response.writeHead(status, headers).end(body);
}).listen(Number(process.env.PORT ?? 3000));
