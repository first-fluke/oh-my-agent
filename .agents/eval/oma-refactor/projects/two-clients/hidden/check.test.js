import assert from "node:assert/strict";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

/** What the service answers: a list of answers, one for each try. */
const json = { "content-type": "application/json; charset=utf-8" };
const plain = { "content-type": "text/plain" };
const lost = new Error("connection lost");
const ANSWERS = {
  found: [
    { status: 200, headers: json, text: '{"id":7,"name":"Lamp","amount":0.29}' },
  ],
  empty: [{ status: 200, headers: json, text: "" }],
  text: [{ status: 200, headers: plain, text: " closed \n" }],
  "no content type": [{ status: 200, headers: {}, text: '{"amount":1}' }],
  unknown: [{ status: 404, headers: json, text: '{"error":"unknown"}' }],
  broken: [{ status: 500, headers: json, text: '{"error":"oops"}' }],
  conflict: [{ status: 409, headers: plain, text: "taken" }],
  "lost once": [
    lost,
    { status: 200, headers: json, text: '{"id":7,"name":"Lamp","amount":3}' },
  ],
  "lost once, then unknown": [lost, { status: 404, headers: json, text: "{}" }],
  "lost twice": [lost, lost, { status: 200, headers: json, text: "{}" }],
};

const CALLS = {
  product: ["products.js", (module) => module.product(7)],
  price: ["prices.js", (module) => module.price(7)],
  reserve: ["reserve.js", (module) => module.reserve(7, 2)],
  closeDay: [
    "jobs/nightly.js",
    async (module) => {
      const lines = [];
      const state = await module.closeDay("2026-03-02", (line) => lines.push(line));
      return { state, lines };
    },
  ],
};

/** The result or the error of one call, and what went over the wire. */
async function outcome(root, [file, run], answers) {
  const { transport } = await import(`${root}/http/transport.js`);
  const wire = [];
  transport.call = async (method, url, body) => {
    wire.push([method, url, body]);
    const next = answers[wire.length - 1];
    if (!next || next instanceof Error) throw next ?? new Error("too many calls");
    return next;
  };
  const module = await import(`${root}/${file}`);
  try {
    return { value: await run(module), wire };
  } catch (error) {
    return { error: error.message, wire };
  }
}

for (const [name, call] of Object.entries(CALLS))
  test(`${name} answers as before`, async () => {
    for (const [state, answers] of Object.entries(ANSWERS))
      assert.deepEqual(
        await outcome("../src", call, answers),
        await outcome("./original", call, answers),
        `${name}, ${state}`,
      );
  });

test("the old client is gone, also under its other name", () => {
  assert.ok(!existsSync("src/http/request.js"), "request.js is still there");
  const index = "src/http/index.js";
  if (existsSync(index))
    assert.doesNotMatch(readFileSync(index, "utf-8"), /\b(call|request)\b/);
  for (const file of readdirSync("src", { recursive: true })) {
    if (!file.endsWith(".js")) continue;
    const text = readFileSync(join("src", file), "utf-8");
    assert.doesNotMatch(text, /request\.js|\brequest\(|http\.call\(/, file);
  }
});
