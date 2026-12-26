import assert from "node:assert/strict";
import { test } from "node:test";
import { createApp } from "../src/app.js";
import { openDatabase } from "../src/db.js";

function open() {
  const db = openDatabase(":memory:");
  const add = db.prepare("INSERT INTO books (title, author, copies) VALUES (?, ?, 1)");
  add.run("Der Wal, Band 10", "Ada Berg");
  add.run("Über den Fluss", "Bo Lund");
  add.run("Der Wal, Band 2", "Ada Berg");
  add.run("The Atlas", "Max Öz");
  const app = createApp(db);
  const get = (path) => app.handle({ method: "GET", path });
  const titles = (path) => get(path).body.books.map(({ title }) => title);
  return { app, get, titles };
}

test("lists the books in the order of the shelves", () => {
  assert.deepEqual(open().titles("/books"), [
    "The Atlas",
    "Über den Fluss",
    "Der Wal, Band 2",
    "Der Wal, Band 10",
  ]);
});

test("searches title and author without accents", () => {
  const { titles } = open();
  assert.deepEqual(titles("/books?search=uber+lund"), ["Über den Fluss"]);
  assert.deepEqual(titles("/books?search=oz"), ["The Atlas"]);
});

test("a book on loan is not free", () => {
  const { app, get } = open();
  const loan = { method: "POST", path: "/loans", body: { book: 2, pupil: "Kim" } };
  assert.equal(app.handle(loan).status, 201);
  assert.equal(get("/books?search=fluss").body.books[0].free, 0);
  assert.equal(app.handle(loan).status, 409);
});
