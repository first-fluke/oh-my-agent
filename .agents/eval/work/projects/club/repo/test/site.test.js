import assert from "node:assert/strict";
import { test } from "node:test";
import { openDatabase } from "../src/db.js";
import { addMember } from "../src/members.js";
import { createSite } from "../src/site.js";

function open() {
  const db = openDatabase(":memory:");
  db.exec("INSERT INTO events (day, title) VALUES ('2026-05-01', 'Row & grill')");
  addMember(db, {
    name: "Ada Berg",
    email: "Ada@club.example",
    phone: "0170 1234",
    password: "calm water 7",
  });
  const site = createSite({ db, origin: "https://club.example" });
  return (path) => site.handle({ method: "GET", path, headers: {}, body: "" });
}

test("everybody sees the events", () => {
  const { status, body } = open()("/");
  assert.equal(status, 200);
  assert.match(body, /Row &amp; grill/);
});

test("the members stand in a table", () => {
  const { status, body } = open()("/members");
  assert.equal(status, 200);
  assert.match(body, /Ada Berg.*ada@club\.example.*0170 1234/);
});

test("other pages do not exist", () => {
  assert.equal(open()("/boats").status, 404);
});
