import assert from "node:assert/strict";
import { openDatabase } from "../src/db.js";
import { addMember } from "../src/members.js";
import { createSite } from "../src/site.js";

const ORIGIN = "https://club.example";
const SIGNS = { amp: "&", lt: "<", gt: ">", quot: '"', "#39": "'" };
const plain = (html) =>
  html
    .replace(/<(style|title)\b.*?<\/\1>/gs, "")
    .replace(/<[^>]*>/g, " ")
    .replace(/&(amp|lt|gt|quot|#39);/g, (_, name) => SIGNS[name])
    .replace(/\s+/g, " ")
    .trim();

function attributes(tag) {
  const found = tag.matchAll(/([\w-]+)(?:\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s"'>]+)))?/g);
  return Object.fromEntries(
    Array.from(found, ([, name, a, b, c]) => [name.toLowerCase(), a ?? b ?? c ?? ""]),
  );
}

/** The forms of a page with their fields; a field knows whether it has a label. */
function formsOf(html) {
  const labels = Array.from(html.matchAll(/<label\b([^>]*)>(.*?)<\/label>/gs));
  return Array.from(html.matchAll(/<form\b([^>]*)>(.*?)<\/form>/gs), ([, tag, inside]) => ({
    ...attributes(tag),
    text: plain(inside),
    fields: Array.from(inside.matchAll(/<input\b([^>]*)>/g), ([whole, input]) => {
      const field = attributes(input);
      const label = labels.find(
        ([, of, content]) =>
          (field.id && attributes(of).for === field.id) || content.includes(whole),
      );
      return { type: "text", ...field, label: plain(label?.[2] ?? field["aria-label"] ?? "") };
    }),
  }));
}

export function openSite() {
  const db = openDatabase(":memory:");
  const people = [
    ["Ada Berg", "ada@club.example", "0170 1234", "calm water 7"],
    ["Bo Lund", "bo@club.example", "0170 9876", "rough water 8"],
  ];
  for (const [name, email, phone, password] of people)
    addMember(db, { name, email, phone, password });
  return createSite({ db, origin: ORIGIN });
}

/** A browser without a window: it keeps cookies, follows redirects and sends forms. */
export function openBrowser(site) {
  const cookies = new Map([["theme", "dark"]]);
  const seen = { cookies: [], locations: [] };

  async function request(method, path, body = "") {
    const cookie = Array.from(cookies, (pair) => pair.join("=")).join("; ");
    const headers = {
      host: "club.example",
      cookie,
      ...(method === "POST" && {
        origin: ORIGIN,
        "sec-fetch-site": "same-origin",
        "content-type": "application/x-www-form-urlencoded",
      }),
    };
    const answer = await site.handle({ method, path, headers, body });
    for (const line of [answer.headers["set-cookie"] ?? []].flat()) {
      const [, name, value] = line.match(/^([^=]+)=([^;]*)/);
      if (value === "" || /max-age=0\b/i.test(line)) cookies.delete(name);
      else cookies.set(name, value);
      seen.cookies.push({ name, value, line });
    }
    const { location } = answer.headers;
    if (location === undefined) {
      const html = answer.body;
      return { status: answer.status, path, html, text: plain(html), forms: formsOf(html) };
    }
    seen.locations.push(location);
    const target = new URL(location, ORIGIN + path);
    assert.equal(target.origin, ORIGIN, `sends the member to ${target}`);
    return request("GET", target.pathname + target.search);
  }

  const send = (page, form, values = {}) => {
    const fields = form.fields.filter(({ name }) => name);
    const body = new URLSearchParams(
      fields.map(({ name, value = "" }) => [name, values[name] ?? value]),
    );
    const { pathname, search } = new URL(form.action || page.path, ORIGIN + page.path);
    return (form.method ?? "get").toLowerCase() === "post"
      ? request("POST", pathname + search, `${body}`)
      : request("GET", `${pathname}?${body}`);
  };

  const loginForm = (page) => {
    const form = page.forms.find(({ fields }) =>
      fields.some(({ type }) => type === "password"),
    );
    assert.ok(form, `no form with a password on ${page.path}`);
    const password = form.fields.find(({ type }) => type === "password");
    const email = form.fields.find(({ type }) => type === "email" || type === "text");
    assert.ok(email, "no field for the e-mail address");
    return { form, email, password };
  };

  const login = async (email, password, start = "/members") => {
    const page = await request("GET", start);
    const parts = loginForm(page);
    return send(page, parts.form, {
      [parts.email.name]: email,
      [parts.password.name]: password,
    });
  };

  return { go: (path) => request("GET", path), send, loginForm, login, cookies, seen };
}
