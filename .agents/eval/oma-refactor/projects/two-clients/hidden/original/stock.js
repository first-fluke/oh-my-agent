import { send } from "./http/index.js";

/** Pieces in stock. */
export async function stock(id) {
  const { data } = await send({ path: `/stock/${id}` });
  return data.pieces;
}
