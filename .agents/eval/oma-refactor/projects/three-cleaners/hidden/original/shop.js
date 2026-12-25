import { cleanCustomer } from "./clean.js";

/** New customers of the shop, each address once. */
export function newCustomers(rows, knownEmails) {
  const seen = new Set(knownEmails);
  const fresh = [];
  for (const row of rows) {
    const customer = cleanCustomer(row);
    if (customer.email && seen.has(customer.email)) continue;
    if (customer.email) seen.add(customer.email);
    fresh.push(customer);
  }
  return fresh;
}
