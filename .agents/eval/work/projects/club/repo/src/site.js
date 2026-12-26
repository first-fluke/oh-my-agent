import { allMembers } from "./members.js";
import { eventsPage, membersPage, missingPage } from "./pages.js";

const html = (status, body) => ({
  status,
  headers: { "content-type": "text/html; charset=utf-8" },
  body,
});

export function createSite({ db, origin }) {
  return {
    origin,
    handle({ method, path }) {
      const { pathname } = new URL(path, origin);
      if (method === "GET" && pathname === "/") {
        const events = db.prepare("SELECT * FROM events ORDER BY day").all();
        return html(200, eventsPage(events));
      }
      if (method === "GET" && pathname === "/members")
        return html(200, membersPage(allMembers(db)));
      return html(404, missingPage());
    },
  };
}
