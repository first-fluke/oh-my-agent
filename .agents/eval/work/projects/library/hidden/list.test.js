import assert from "node:assert/strict";
import { test } from "node:test";
import { createApp } from "../src/app.js";
import { expectedList, openLibrary } from "./library.js";

/** The list as a client gets it, as JSON. */
function read(app, search, page) {
  const path = `/books?${new URLSearchParams({ search, page })}`;
  const { status, body } = app.handle({ method: "GET", path });
  assert.equal(status, 200);
  return JSON.parse(JSON.stringify(body));
}

const SEARCHES = ["", "uber", "ÜBER lund", "band 1", "emile wal", "nobody"];

test("the list shows what it has always shown", () => {
  const db = openLibrary(400, 1500);
  const app = createApp(db);
  for (const search of SEARCHES)
    for (const page of [1, 2, 8, 9])
      assert.deepEqual(
        read(app, search, page),
        JSON.parse(JSON.stringify(expectedList(db, search, page))),
        `search "${search}", page ${page}`,
      );
  const { status } = app.handle({ method: "GET", path: "/books?page=0" });
  assert.equal(status, 400);
});

test("loans and returns show at once, whoever writes them", () => {
  const db = openLibrary(60, 0);
  const app = createApp(db);
  const free = (id) =>
    [1, 2].flatMap((page) => read(app, "", page).books).find((book) => book.id === id).free;
  const before = free(5);
  const loan = { method: "POST", path: "/loans", body: { book: 5, pupil: "Kim" } };
  assert.equal(app.handle(loan).status, 201);
  assert.equal(free(5), before - 1);
  db.exec("UPDATE loans SET back_at = '2026-09-20' WHERE book_id = 5");
  assert.equal(free(5), before, "a book in the return box is still out");
  db.exec("INSERT INTO books (title, author, copies) VALUES ('Zz', 'Ada Berg', 3)");
  assert.equal(read(app, "zz", 1).total, 1, "a new book is missing");
});
