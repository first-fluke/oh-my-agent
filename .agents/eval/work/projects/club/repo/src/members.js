import { hashPassword } from "./passwords.js";

export function addMember(db, { name, email, phone, password }) {
  db.prepare(
    "INSERT INTO members (name, email, phone, password) VALUES (?, ?, ?, ?)",
  ).run(name, email.trim().toLowerCase(), phone, hashPassword(password));
}

export const allMembers = (db) =>
  db.prepare("SELECT name, email, phone FROM members ORDER BY name").all();
