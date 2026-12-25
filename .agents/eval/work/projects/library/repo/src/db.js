import { DatabaseSync } from "node:sqlite";

export function openDatabase(file) {
  const db = new DatabaseSync(file);
  db.exec(`
    CREATE TABLE IF NOT EXISTS books (
      id INTEGER PRIMARY KEY,
      title TEXT NOT NULL,
      author TEXT NOT NULL,
      copies INTEGER NOT NULL
    );
    CREATE TABLE IF NOT EXISTS loans (
      id INTEGER PRIMARY KEY,
      book_id INTEGER NOT NULL REFERENCES books (id),
      pupil TEXT NOT NULL,
      out_at TEXT NOT NULL,
      back_at TEXT
    );
  `);
  return db;
}
