import { cleanSupplier } from "./clean.js";

/** Suppliers by email. The ledger looks them up with the exact spelling. */
export function supplierIndex(rows) {
  const index = new Map();
  for (const row of rows) {
    const supplier = cleanSupplier(row);
    if (supplier.email) index.set(supplier.email, supplier);
  }
  return index;
}
