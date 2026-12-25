import assert from "node:assert/strict";
import { test } from "node:test";
import { createApp } from "../src/app.js";
import { openDatabase } from "../src/db.js";

function open() {
  const db = openDatabase(":memory:");
  db.exec("INSERT INTO lists VALUES ('a1b2', 'Shopping'), ('c3d4', 'Party')");
  const app = createApp(db);
  const post = (path, body) => app.handle({ method: "POST", path, body });
  for (const text of ["Milk", "Bread"])
    post("/lists/a1b2/entries", `text=${text}`);
  const texts = () => {
    const { body } = app.handle({ method: "GET", path: "/lists/a1b2" });
    return Array.from(body.matchAll(/<span>(.*?)<\/span>/g), ([, text]) => text);
  };
  return { app, post, texts };
}

test("adds entries at the end", () => {
  const { post, texts } = open();
  const { status, headers } = post("/lists/a1b2/entries", "text=Salt+%26+tea");
  assert.equal(status, 303);
  assert.equal(headers.location, "/lists/a1b2");
  assert.deepEqual(texts(), ["Milk", "Bread", "Salt &amp; tea"]);
});

test("moves an entry up", () => {
  const { post, texts } = open();
  post("/lists/a1b2/entries/2/up");
  assert.deepEqual(texts(), ["Bread", "Milk"]);
});

test("ticks an entry off", () => {
  const { app, post } = open();
  post("/lists/a1b2/entries/1/done");
  const { body } = app.handle({ method: "GET", path: "/lists/a1b2" });
  assert.match(body, /<li class="done">\s*<span>Milk/);
});

test("changes nothing through another list", () => {
  const { post, texts } = open();
  assert.equal(post("/lists/c3d4/entries/2/up").status, 404);
  assert.deepEqual(texts(), ["Milk", "Bread"]);
});
