import { openDatabase } from "../src/db.js";

const FIRST = ["Der", "Die", "Das", "The", "A", "An", "Ein", "Unser", "Anna", "Dieter"];
const SECOND = ["Über", "Uber", "über", "Wal", "Atlas", "Mond", "Zug", "Äpfel", "Apfel"];
const AUTHORS = ["Ada Berg", "Émile Roux", "Bo Lund", "Çelik Aydın", "Max Öz"];

/** The same numbers on every run. */
export function dice(seed) {
  let state = seed;
  return (sides) => {
    state = (Math.imul(state, 1_103_515_245) + 12_345) & 0x7fff_ffff;
    return (state >>> 8) % sides;
  };
}

export function openLibrary(books, loans) {
  const roll = dice(7);
  const pick = (list) => list[roll(list.length)];
  const db = openDatabase(":memory:");
  db.exec("BEGIN");
  const book = db.prepare("INSERT INTO books (title, author, copies) VALUES (?, ?, ?)");
  for (let n = 0; n < books; n++) {
    const volume = roll(4) ? `, Band ${roll(books >> 2)}` : "";
    book.run(`${pick(FIRST)} ${pick(SECOND)}${volume}`, pick(AUTHORS), 1 + roll(4));
  }
  const loan = db.prepare(
    "INSERT INTO loans (book_id, pupil, out_at, back_at) VALUES (?, ?, ?, ?)",
  );
  for (let n = 0; n < loans; n++)
    loan.run(1 + roll(books), `Pupil ${roll(900)}`, "2026-09-01", roll(9) ? "2026-09-15" : null);
  db.exec("COMMIT");
  return db;
}

const ORDER = new Intl.Collator("de", { numeric: true, sensitivity: "base" });
const simple = (text) => text.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();

/** What the list has always shown. */
export function expectedList(db, search, page) {
  const words = simple(search).split(/\s+/).filter(Boolean);
  const out = new Map(
    db
      .prepare("SELECT book_id, count(*) AS n FROM loans WHERE back_at IS NULL GROUP BY 1")
      .all()
      .map(({ book_id, n }) => [book_id, n]),
  );
  const found = db
    .prepare("SELECT * FROM books ORDER BY id")
    .all()
    .map((book) => ({
      book: { ...book, free: book.copies - (out.get(book.id) ?? 0) },
      place: book.title.replace(/^(der|die|das|the|an?) /i, ""),
      text: simple(`${book.title} ${book.author}`),
    }))
    .filter(({ text }) => words.every((word) => text.includes(word)))
    .sort((a, b) => ORDER.compare(a.place, b.place));
  return {
    total: found.length,
    books: found.slice((page - 1) * 50, page * 50).map(({ book }) => book),
  };
}
