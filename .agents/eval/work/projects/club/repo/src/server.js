import { createServer } from "node:http";
import { openDatabase } from "./db.js";
import { createSite } from "./site.js";

const port = Number(process.env.PORT ?? 3000);
const site = createSite({
  db: openDatabase(process.env.DATABASE_FILE ?? "club.db"),
  origin: process.env.ORIGIN ?? `http://localhost:${port}`,
});

createServer(async (request, response) => {
  const chunks = [];
  for await (const chunk of request) chunks.push(chunk);
  const { status, headers, body } = await site.handle({
    method: request.method,
    path: request.url,
    headers: request.headers,
    body: Buffer.concat(chunks).toString(),
  });
  response.writeHead(status, headers).end(body);
}).listen(port);
