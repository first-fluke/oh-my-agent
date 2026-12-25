/** A customer as the shop sends it. */
export function cleanCustomer(raw) {
  const result = {};
  let name = String(raw.name ?? "").replace(/\s+/g, " ");
  name = name.trim();
  if (name.length > 80) {
    name = name.slice(0, 80);
  }
  if (!name) {
    throw new TypeError("customer without a name");
  }
  result.name = name;
  const email = String(raw.email ?? "").trim();
  if (email) {
    if (!email.includes("@")) {
      throw new TypeError(`bad email: ${email}`);
    }
    result.email = email.toLowerCase();
  }
  const phone = String(raw.phone ?? "").replace(/\D/g, "");
  if (phone) {
    result.phone = phone;
  }
  result.country = raw.country || "DE";
  result.tags = [...new Set(raw.tags ?? [])].sort();
  return result;
}

/** A supplier as purchasing sends it. */
export function cleanSupplier(raw) {
  const result = {};
  let name = String(raw.name ?? "").replace(/\s+/g, " ");
  name = name.trim();
  if (name.length > 100) {
    name = name.slice(0, 100);
  }
  if (!name) {
    throw new TypeError("supplier without a name");
  }
  result.name = name;
  const email = String(raw.email ?? "").trim();
  if (email) {
    if (!email.includes("@")) {
      throw new TypeError(`bad email: ${email}`);
    }
    result.email = email;
  }
  const phone = String(raw.phone ?? "").replace(/(?!^\+)\D/g, "");
  if (phone) {
    result.phone = phone;
  }
  result.country = raw.country ?? null;
  result.tags = [...new Set(raw.tags ?? [])];
  return result;
}

/** A colleague as the staff office sends it. */
export function cleanEmployee(raw) {
  const result = {};
  let name = String(raw.name ?? "").replace(/\s+/g, " ");
  if (name.length > 80) {
    name = name.slice(0, 80);
  }
  name = name.trim();
  if (!name) {
    throw new TypeError("employee without a name");
  }
  result.name = name;
  result.country = raw.country ?? "DE";
  const phone = String(raw.phone ?? "").replace(/\D/g, "");
  result.phone = phone ? phone.slice(-9) : null;
  const email = String(raw.email ?? "").trim();
  if (email && !email.includes("@")) {
    throw new TypeError(`bad email: ${email}`);
  }
  result.email = email ? email.toLowerCase() : null;
  return result;
}
