import { call } from "./http/index.js";

/** Reserve pieces for an order. False when the warehouse has no such product. */
export function reserve(id, pieces) {
  return new Promise((resolve, reject) => {
    call(
      { method: "POST", path: `/stock/${id}/reservations`, body: { pieces } },
      (error, body) => {
        if (error) reject(error);
        else resolve(body !== null);
      },
    );
  });
}
