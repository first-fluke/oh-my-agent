import assert from "node:assert/strict";
import { test } from "node:test";
import { getUsr } from "../src/members.js";
import { events } from "../src/track.js";

test("knows a member again", () => {
  const first = getUsr("m1");
  first.points = 5;
  assert.equal(getUsr("m1").points, 5);
});

test("tells the dashboard", () => {
  getUsr("m2");
  assert.equal(events.at(-1), "getUsr:m2");
});
