import assert from "node:assert/strict";
import { test } from "node:test";
import { createApp } from "../src/app.js";
import { openDatabase } from "../src/db.js";

const SIGNS = { amp: "&", lt: "<", gt: ">", quot: '"', "#39": "'" };
const plain = (html) =>
  html
    .replace(/<[^>]*>/g, "")
    .replace(/&(amp|lt|gt|quot|#39);/g, (_, name) => SIGNS[name])
    .trim();

function open(...texts) {
  const db = openDatabase(":memory:");
  db.exec("INSERT INTO lists VALUES ('a1b2', 'Shopping'), ('c3d4', 'Party')");
  const app = createApp(db);
  const send = (method, path, body = "") => app.handle({ method, path, body });
  const add = (text, list = "a1b2") =>
    send("POST", `/lists/${list}/entries`, `${new URLSearchParams({ text })}`);
  const page = (list = "a1b2") => send("GET", `/lists/${list}`).body;
  const rows = (list) =>
    Array.from(page(list).matchAll(/<li\b.*?<\/li>/gs), ([html]) => ({
      text: plain(html.match(/<span[^>]*>(.*?)<\/span>/s)[1]),
      buttons: Array.from(
        html.matchAll(/<form\b([^>]*)>(.*?)<\/form>/gs),
        ([, form, inside]) => ({
          method: form.match(/method="?(\w+)/i)?.[1].toLowerCase(),
          address: form.match(/action="([^"]*)"/)?.[1],
          name: plain(inside.match(/aria-label="([^"]*)"/)?.[1] ?? inside),
        }),
      ),
    }));
  const find = (text, kind) => {
    const row = rows().find((each) => each.text === text);
    const button = row?.buttons.find(({ name }) => kind.test(name));
    assert.ok(button, `no button ${kind} for ${text}`);
    return button;
  };
  const press = (text, kind) => send("POST", find(text, kind).address);
  const list = (key) => rows(key).map(({ text }) => text);
  for (const text of texts) add(text);
  return { send, add, page, find, press, list };
}

const DELETE = /delete|remove/i;

test("the button deletes its entry and leads back to the list", () => {
  const { add, press, list, find } = open("Milk", "Bread", "Tea");
  add("Balloons", "c3d4");
  assert.equal(find("Bread", DELETE).method, "post");
  const { status, headers } = press("Bread", DELETE);
  assert.equal(status, 303);
  assert.equal(headers.location, "/lists/a1b2");
  assert.deepEqual(list(), ["Milk", "Tea"]);
  assert.deepEqual(list("c3d4"), ["Balloons"]);
});

test("the list still works after a deletion", () => {
  const { add, press, list } = open("Milk", "Bread", "Tea");
  press("Bread", DELETE);
  press("Tea", /up/i);
  assert.deepEqual(list(), ["Tea", "Milk"], "Tea did not move up");
  add("Salt");
  add("Eggs");
  assert.deepEqual(list(), ["Tea", "Milk", "Salt", "Eggs"]);
  press("Tea", DELETE);
  press("Eggs", /up/i);
  assert.deepEqual(list(), ["Milk", "Eggs", "Salt"], "Eggs did not move up");
  press("Eggs", /up/i);
  assert.deepEqual(list(), ["Eggs", "Milk", "Salt"]);
});

test("every button names its entry", () => {
  const text = 'Salt & "<b>pepper</b>"';
  const { page, find } = open("Milk", text);
  assert.ok(find("Milk", DELETE).name.includes("Milk"));
  assert.ok(find(text, DELETE).name.includes(text));
  assert.ok(!page().includes("<b>"), "the text of an entry becomes markup");
});

test("neither another list nor a link deletes", () => {
  const { send, find, list } = open("Milk", "Bread");
  const { address } = find("Milk", DELETE);
  send("POST", address.replace("a1b2", "c3d4"));
  send("GET", address);
  assert.deepEqual(list(), ["Milk", "Bread"]);
  assert.equal(send("POST", address.replace("a1b2", "c3d4")).status, 404);
});
