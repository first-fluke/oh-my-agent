import { findBook, listBooks } from "./books.js";
import { lend } from "./loans.js";

/** Answer a request `{ method, path, body }` with `{ status, body }`. */
export function createApp(db) {
  return {
    handle({ method, path, body }) {
      const { pathname, searchParams } = new URL(path, "http://library.local");
      if (method === "GET" && pathname === "/books") {
        const page = Number(searchParams.get("page") ?? 1);
        if (!Number.isInteger(page) || page < 1)
          return { status: 400, body: { problem: "page starts at 1" } };
        const search = searchParams.get("search") ?? "";
        return { status: 200, body: listBooks(db, { search, page }) };
      }
      if (method === "POST" && pathname === "/loans") {
        const book = findBook(db, Number(body?.book));
        if (!book || typeof body.pupil !== "string" || !body.pupil)
          return { status: 400, body: { problem: "book and pupil are needed" } };
        return lend(db, book, body.pupil)
          ? { status: 201, body: { lent: book.id } }
          : { status: 409, body: { problem: "no copy is on the shelf" } };
      }
      return { status: 404, body: { problem: "no such page" } };
    },
  };
}
