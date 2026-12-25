import { request } from "./http/request.js";

/** The product, or a placeholder for one that the warehouse does not know. */
export function product(id) {
  return new Promise((resolve, reject) => {
    request({ path: `/products/${id}` }, (error, body) => {
      if (error) return reject(error);
      resolve(body ?? { id, name: "Unknown product" });
    });
  });
}
