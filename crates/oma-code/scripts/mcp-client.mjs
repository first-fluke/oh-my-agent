// Talks to `oma-code mcp` with the official client libraries for JavaScript, version 1 and 2.
import assert from "node:assert/strict";
import { Client } from "@modelcontextprotocol/client";
import { StdioClientTransport } from "@modelcontextprotocol/client/stdio";
import { Client as Client1 } from "@modelcontextprotocol/sdk/client/index.js";
import { StdioClientTransport as Transport1 } from "@modelcontextprotocol/sdk/client/stdio.js";

const [program, project] = process.argv.slice(2);
const start = { command: program, args: ["mcp", "--project", project] };
const me = { name: "check", version: "1.0.0" };
const client2 = (mode) => new Client(me, { versionNegotiation: { mode } });

for (const [name, client, transport, era] of [
  ["1", new Client1(me), new Transport1(start)],
  ["2, legacy", client2("legacy"), new StdioClientTransport(start), "legacy"],
  ["2, auto", client2("auto"), new StdioClientTransport(start), "modern"],
  [
    "2, 2026-07-28",
    client2({ pin: "2026-07-28" }),
    new StdioClientTransport(start),
    "modern",
  ],
]) {
  process.stdout.write(`JavaScript ${name}: `);
  // Also what nobody has asked for, like an answer to a cancelled question.
  const errors = [];
  client.onerror = (error) => errors.push(String(error));
  const call = (tool, args, options) => {
    const params = { name: tool, arguments: args };
    return era
      ? client.callTool(params, options)
      : client.callTool(params, undefined, options);
  };
  const says = async (tool, args, text, refused = false) => {
    const result = await call(tool, args);
    assert.match(result.content[0].text, text);
    assert.equal(Boolean(result.isError), refused);
  };

  await client.connect(transport);
  if (era) assert.equal(client.getProtocolEra(), era);
  assert.equal(client.getServerVersion().name, "oma-code");
  assert.match(client.getInstructions(), /needs no second search/);
  assert.equal((await client.listTools()).tools.length, 8);

  await says(
    "code_search",
    { pattern: "oma-code mcp", literal: true },
    /^\w+: \d+ matching/,
  );
  await says("code_search", { patern: "a" }, /unknown field `patern`/, true);
  await assert.rejects(call("code_rename", {}), /Unknown tool/);

  const cancel = new AbortController();
  const slow = call(
    "code_search",
    { pattern: "(\\w+\\s+){9}zzz" },
    { signal: cancel.signal },
  );
  setTimeout(() => cancel.abort("not wanted any more"), 30);
  await assert.rejects(slow);
  const files = () =>
    says("code_files", { globs: ["*.rs"] }, /^Complete: \d+ files/);
  await Promise.all(Array.from({ length: 20 }, files));

  const { pid } = transport;
  await client.close();
  assert.throws(() => process.kill(pid, 0), "the server still runs");
  assert.deepEqual(errors, []);
  console.log("fine");
}
