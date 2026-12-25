import * as http from "../http/index.js";

/** Tell the warehouse that the day is over. Never throws: the job runs alone. */
export function closeDay(day, log = console.error) {
  return new Promise((resolve) => {
    http.call({ path: `/days/${day}/close` }, (error, body) => {
      if (error) log(`close ${day}: ${error.message}`);
      resolve(error ? "failed" : String(body ?? "unknown day").trim());
    });
  });
}
