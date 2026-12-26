import {
  addEntry,
  entriesOf,
  findEntry,
  moveUp,
  toggleEntry,
} from "./entries.js";
import { listPage } from "./page.js";

/** What a button of an entry does: POST /lists/:key/entries/:id/:action */
const ACTIONS = new Map([
  ["done", toggleEntry],
  ["up", moveUp],
]);

const page = (status, body) => ({
  status,
  headers: { "content-type": "text/html; charset=utf-8" },
  body,
});

const backTo = ({ key }) => ({
  status: 303,
  headers: { location: `/lists/${key}` },
  body: "",
});

export function createApp(db) {
  return {
    handle({ method, path, body = "" }) {
      const [, lists, key, entries, id, action] = path.split("/");
      const list =
        lists === "lists" &&
        db.prepare("SELECT * FROM lists WHERE key = ?").get(key ?? "");
      if (!list) return page(404, "No such list");
      if (method === "GET" && entries === undefined)
        return page(200, listPage(list, entriesOf(db, key)));
      if (method !== "POST" || entries !== "entries")
        return page(404, "No such page");

      if (id === undefined) {
        const text = new URLSearchParams(body).get("text")?.trim();
        if (!text) return page(400, "The text is missing");
        addEntry(db, key, text);
        return backTo(list);
      }

      const entry = findEntry(db, key, Number(id));
      const change = ACTIONS.get(action);
      if (!entry || !change) return page(404, "No such entry");
      change(db, entry);
      return backTo(list);
    },
  };
}
