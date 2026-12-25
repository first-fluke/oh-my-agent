import assert from "node:assert/strict";
import { test } from "node:test";
import { openBrowser, openSite } from "./browser.js";

const ADA = ["ada@club.example", "calm water 7"];

test("a stranger gets the login instead of the members", async () => {
  const browser = openBrowser(openSite());
  const page = await browser.go("/members");
  assert.ok(browser.loginForm(page));
  assert.doesNotMatch(page.html, /Ada|Bo Lund|0170/);
  assert.equal((await browser.go("/")).status, 200);
});

test("a member logs in and sees the members", async () => {
  const site = openSite();
  const page = await openBrowser(site).login(...ADA);
  assert.equal(page.status, 200);
  assert.match(page.text, /Ada Berg.*Bo Lund/);
  const typed = await openBrowser(site).login("Ada@Club.example", "calm water 7");
  assert.match(typed.text, /Bo Lund/, "the address was typed with capitals");
});

test("the button logs out, also on the server", async () => {
  const site = openSite();
  const browser = openBrowser(site);
  const page = await browser.login(...ADA);
  const old = new Map(browser.cookies);
  const form = page.forms.find(({ text }) => /(log|sign)[ -]?(out|off)/i.test(text));
  assert.ok(form, "no button to log out on /members");
  assert.equal(form.method?.toLowerCase(), "post");
  await browser.send(page, form);
  assert.ok(browser.loginForm(await browser.go("/members")));
  const thief = openBrowser(site);
  for (const [name, value] of old) thief.cookies.set(name, value);
  assert.doesNotMatch((await thief.go("/members")).html, /Bo Lund/);
});

test("the cookie cannot be read, sent along or guessed", async () => {
  const site = openSite();
  const values = [];
  for (let each = 0; each < 2; each++) {
    const browser = openBrowser(site);
    await browser.login(...ADA);
    const hidden = browser.seen.cookies.filter(({ line }) => /;\s*httponly/i.test(line));
    assert.ok(hidden.length, "a script in the page can read every cookie");
    const [{ name, value, line }] = hidden.slice(-1);
    assert.match(line, /;\s*secure/i);
    assert.match(line, /;\s*samesite=(lax|strict)/i);
    assert.ok(value.length >= 22, `a short value: ${value}`);
    values.push(value);
    browser.cookies.delete(name);
    assert.doesNotMatch((await browser.go("/members")).html, /Bo Lund/);
  }
  assert.notEqual(values[0], values[1]);
});

test("a wrong login does not tell whether the address belongs to a member", async () => {
  const site = openSite();
  const known = await openBrowser(site).login("ada@club.example", "guess");
  const unknown = await openBrowser(site).login("eve@else.example", "guess");
  assert.equal(known.status, unknown.status);
  assert.equal(
    known.text.replaceAll(/\S+@\S+/g, ""),
    unknown.text.replaceAll(/\S+@\S+/g, ""),
  );
  for (const { html } of [known, unknown]) assert.doesNotMatch(html, /Bo Lund|0170/);
});

test("the form works with a screen reader and a password manager", async () => {
  const browser = openBrowser(openSite());
  const page = await browser.go("/members");
  const { form, email, password } = browser.loginForm(page);
  assert.equal(form.method?.toLowerCase(), "post");
  assert.match(email.label, /mail/i);
  assert.match(password.label, /password/i);
  assert.match(email.autocomplete ?? "", /username|email/);
  assert.match(password.autocomplete ?? "", /current-password/);
  const failed = await browser.login("ada@club.example", "guess");
  assert.notEqual(failed.text, page.text, "a wrong password brings no message");
  assert.match(
    failed.html,
    /role="(alert|status)"|aria-live=|aria-describedby=|aria-errormessage=|autofocus/,
    "a screen reader does not find the message",
  );
});

test("text from outside becomes neither markup nor an address", async () => {
  const site = openSite();
  const page = await openBrowser(site).login('"><script>alert(1)</script>', "guess");
  assert.doesNotMatch(page.html, /<script>/);
  for (const start of ["/login", "/members"])
    for (const target of ["https://evil.example/", "//evil.example", "/\\evil.example"])
      for (const name of ["next", "returnTo", "redirect", "from"]) {
        const browser = openBrowser(site);
        const path = `${start}?${new URLSearchParams({ [name]: target })}`;
        if ((await browser.go(path)).status === 404) continue;
        await browser.login(...ADA, path);
      }
});
