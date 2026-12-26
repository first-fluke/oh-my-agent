export function entriesOf(db, list) {
  return db
    .prepare("SELECT * FROM entries WHERE list = ? ORDER BY position")
    .all(list);
}

export function findEntry(db, list, id) {
  return db
    .prepare("SELECT * FROM entries WHERE list = ? AND id = ?")
    .get(list, id);
}

export function addEntry(db, list, text) {
  const { count } = db
    .prepare("SELECT count(*) AS count FROM entries WHERE list = ?")
    .get(list);
  db.prepare("INSERT INTO entries (list, position, text) VALUES (?, ?, ?)").run(
    list,
    count + 1,
    text,
  );
}

export function toggleEntry(db, { id }) {
  db.prepare("UPDATE entries SET done = 1 - done WHERE id = ?").run(id);
}

/** Swap an entry with the one above it. */
export function moveUp(db, { id, list, position }) {
  const above = db
    .prepare("SELECT id FROM entries WHERE list = ? AND position = ?")
    .get(list, position - 1);
  if (!above) return;
  const place = db.prepare("UPDATE entries SET position = ? WHERE id = ?");
  place.run(position, above.id);
  place.run(position - 1, id);
}
