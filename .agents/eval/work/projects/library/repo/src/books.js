import { freeCopies } from "./loans.js";
import { compareTitles } from "./shelf.js";

const ON_A_PAGE = 50;

/** Small letters without accents, so that "uber" finds "Über". */
const simple = (text) =>
  text.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();

export const findBook = (db, id) =>
  db.prepare("SELECT * FROM books WHERE id = ?").get(id);

/** A page of the books that have every word of `search` in the title or author. */
export function listBooks(db, { search = "", page = 1 } = {}) {
  const words = simple(search).split(/\s+/).filter(Boolean);
  const books = db
    .prepare("SELECT * FROM books ORDER BY id")
    .all()
    .filter(({ title, author }) => {
      const text = simple(`${title} ${author}`);
      return words.every((word) => text.includes(word));
    })
    .map((book) => ({ ...book, free: freeCopies(db, book) }))
    .sort((a, b) => compareTitles(a.title, b.title));
  return {
    total: books.length,
    books: books.slice((page - 1) * ON_A_PAGE, page * ON_A_PAGE),
  };
}
