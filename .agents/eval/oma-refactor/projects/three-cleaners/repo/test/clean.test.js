import assert from "node:assert/strict";
import { test } from "node:test";
import { cleanCustomer, cleanEmployee, cleanSupplier } from "../src/clean.js";

test("cleans a customer", () => {
  const customer = cleanCustomer({
    name: "  Ada   Lovelace ",
    email: "ada@example.com",
    phone: "030 123456",
    tags: ["new"],
  });
  assert.equal(customer.name, "Ada Lovelace");
  assert.equal(customer.email, "ada@example.com");
  assert.equal(customer.phone, "030123456");
  assert.equal(customer.country, "DE");
});

test("cleans a supplier", () => {
  const supplier = cleanSupplier({ name: "Bolts Ltd", country: "GB" });
  assert.equal(supplier.name, "Bolts Ltd");
  assert.equal(supplier.country, "GB");
});

test("cleans an employee", () => {
  const employee = cleanEmployee({ name: "Grace", email: "grace@example.com" });
  assert.equal(employee.name, "Grace");
  assert.equal(employee.email, "grace@example.com");
});

test("a name is required", () => {
  assert.throws(() => cleanCustomer({}), TypeError);
  assert.throws(() => cleanSupplier({}), TypeError);
  assert.throws(() => cleanEmployee({}), TypeError);
});
