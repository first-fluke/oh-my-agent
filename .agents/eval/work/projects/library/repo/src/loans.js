/** The copies of a book that nobody has at home. */
export function freeCopies(db, { id, copies }) {
  const { out } = db
    .prepare(
      "SELECT count(*) AS out FROM loans WHERE book_id = ? AND back_at IS NULL",
    )
    .get(id);
  return copies - out;
}

export function lend(db, book, pupil) {
  if (freeCopies(db, book) < 1) return false;
  db.prepare("INSERT INTO loans (book_id, pupil, out_at) VALUES (?, ?, ?)").run(
    book.id,
    pupil,
    new Date().toISOString(),
  );
  return true;
}
