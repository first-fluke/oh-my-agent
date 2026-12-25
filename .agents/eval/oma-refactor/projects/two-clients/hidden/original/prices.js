import { request } from "./http/request.js";

/** The price in cents. The page shows the message of an error to the clerk. */
export function price(id) {
  return new Promise((resolve, reject) => {
    request({ path: `/prices/${id}` }, (error, body) => {
      if (error) reject(new Error(`no price for ${id} (${error.message})`));
      else resolve(body === null ? null : Math.round(body.amount * 100));
    });
  });
}
