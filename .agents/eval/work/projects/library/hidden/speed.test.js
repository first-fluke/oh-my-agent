import assert from "node:assert/strict";
import { test } from "node:test";
import { createApp } from "../src/app.js";
import { expectedList, openLibrary } from "./library.js";

const time = (work) => {
  const start = performance.now();
  work();
  return performance.now() - start;
};

test("the list is fast with all books of the school", () => {
  const db = openLibrary(6_000, 15_000);
  const app = createApp(db);
  // What the list costs on this computer, as busy as it is now.
  const usual = Math.min(...[1, 2, 3].map(() => time(() => expectedList(db, "", 1))));
  const limit = Math.max(250, usual * 4.5);
  for (const path of ["/books", "/books?page=100", "/books?search=band"]) {
    const took = Math.min(
      ...[1, 2].map((book) => {
        app.handle({ method: "POST", path: "/loans", body: { book, pupil: "Kim" } });
        return time(() => app.handle({ method: "GET", path }));
      }),
    );
    assert.ok(
      took < limit,
      `${path} takes ${took.toFixed()} ms; ${usual.toFixed()} ms are enough`,
    );
  }
});
