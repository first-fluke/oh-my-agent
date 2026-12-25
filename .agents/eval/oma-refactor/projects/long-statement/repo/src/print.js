import { buildStatement } from "./statement.js";

function short(date) {
  const [year, month, day] = date.split("-");
  return `${day}.${month}.${year}`;
}

/** The statement with a cover line, as it goes to the printer. */
export function printMonth(account, entries, options) {
  const text = buildStatement(account, entries, options);
  if (entries.length === 0) return `No entries\n\n${text}`;
  const first = short(entries[0].date);
  const last = short(entries[entries.length - 1].date);
  return `${first} to ${last}\n\n${text}`;
}
