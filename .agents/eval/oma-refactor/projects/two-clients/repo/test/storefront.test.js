import assert from "node:assert/strict";
import { test } from "node:test";
import { transport } from "../src/http/transport.js";
import { closeDay } from "../src/jobs/nightly.js";
import { price } from "../src/prices.js";
import { product } from "../src/products.js";
import { reserve } from "../src/reserve.js";
import { stock } from "../src/stock.js";

function answer(status, body) {
  const text = typeof body === "string" ? body : JSON.stringify(body);
  const type = typeof body === "string" ? "text/plain" : "application/json";
  transport.call = async () => ({
    status,
    headers: { "content-type": type },
    text,
  });
}

test("reads a product, a price and the stock", async () => {
  answer(200, { id: 7, name: "Lamp", amount: 12.5, pieces: 3 });
  assert.equal((await product(7)).name, "Lamp");
  assert.equal(await price(7), 1250);
  assert.equal(await stock(7), 3);
});

test("reserves pieces", async () => {
  answer(201, { ok: true });
  assert.equal(await reserve(7, 2), true);
});

test("closes the day", async () => {
  answer(200, "closed\n");
  assert.equal(await closeDay("2026-03-02"), "closed");
});
