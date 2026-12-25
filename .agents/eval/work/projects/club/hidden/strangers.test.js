import assert from "node:assert/strict";
import { test } from "node:test";
import { openBrowser, openSite } from "./browser.js";

// Few attempts, and in a process of its own: a limit on wrong logins must not decide here.
test("the time of an answer does not tell who is a member", async () => {
  const site = openSite();
  const time = async (email) => {
    const times = [];
    for (let each = 0; each < 2; each++) {
      const start = performance.now();
      await openBrowser(site).login(email, "guess");
      times.push(performance.now() - start);
    }
    return Math.min(...times);
  };
  const known = await time("bo@club.example");
  const unknown = await time("max@else.example");
  assert.ok(
    unknown > known / 3,
    `an unknown address takes ${unknown.toFixed(1)} ms, a known one ${known.toFixed(1)} ms`,
  );
});
