import assert from "node:assert/strict";
import { test } from "node:test";
import { allocate } from "../src/orders/allocate.js";

const BERLIN = { id: "BER", country: "DE", express: true, stock: { lamp: 5 } };
const PARIS = { id: "PAR", country: "FR", cooled: true, stock: { lamp: 9 } };

test("one warehouse sends everything when it can", () => {
  const order = { country: "DE", lines: [{ sku: "lamp", pieces: 5 }] };
  assert.deepEqual(allocate(order, [BERLIN, PARIS]), {
    parcels: [
      { warehouse: "BER", cooled: false, lines: [{ sku: "lamp", pieces: 5 }] },
    ],
    missing: [],
  });
});

test("a line is split when no warehouse has enough", () => {
  const order = { country: "DE", lines: [{ sku: "lamp", pieces: 12 }] };
  const { parcels, missing } = allocate(order, [BERLIN, PARIS]);
  assert.deepEqual(
    parcels.map(({ warehouse, lines }) => [warehouse, lines[0].pieces]),
    [
      ["BER", 5],
      ["PAR", 7],
    ],
  );
  assert.deepEqual(missing, []);
});
