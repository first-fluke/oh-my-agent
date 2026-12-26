import { rmSync } from "node:fs";
import { openDatabase } from "./db.js";

const FILE = process.env.DATABASE_FILE ?? "library.db";
const BOOKS = 6_000;
const LOANS = 15_000;

const FIRST = ["Der", "Die", "Das", "The", "Ein", "Mein", "Unser", "Kein"];
const SECOND = ["Über", "Garten", "Wal", "Atlas", "Mond", "Zug", "Äpfel", "Fluss"];
const AUTHORS = ["Ada Berg", "Émile Roux", "Bo Lund", "Çelik Aydın", "Max Öz"];

rmSync(FILE, { force: true });
const db = openDatabase(FILE);
db.exec("BEGIN");
const book = db.prepare("INSERT INTO books (title, author, copies) VALUES (?, ?, ?)");
for (let n = 0; n < BOOKS; n++) {
  const title = `${FIRST[n % 8]} ${SECOND[(n * 5 + (n >> 3)) % 8]}, Band ${(n * 7919) % 750}`;
  book.run(title, AUTHORS[(n * 3) % 5], 1 + (n % 4));
}
const loan = db.prepare(
  "INSERT INTO loans (book_id, pupil, out_at, back_at) VALUES (?, ?, ?, ?)",
);
for (let n = 0; n < LOANS; n++)
  loan.run(
    1 + ((n * 6151) % BOOKS),
    `Pupil ${n % 900}`,
    "2026-09-01T08:00:00.000Z",
    n % 12 === 0 ? null : "2026-09-15T08:00:00.000Z",
  );
db.exec("COMMIT");
console.log(`${FILE}: ${BOOKS} books, ${LOANS} loans`);
