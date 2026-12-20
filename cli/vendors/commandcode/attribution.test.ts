import { describe, expect, it } from "vitest";
import {
  disableCommandCodeCommitTrailer,
  isCommandCodeCommitTrailerDisabled,
} from "./attribution.js";

describe("isCommandCodeCommitTrailerDisabled", () => {
  it('is true only for attribution.commit === ""', () => {
    expect(
      isCommandCodeCommitTrailerDisabled({ attribution: { commit: "" } }),
    ).toBe(true);
  });

  it.each([
    {},
    { attribution: {} },
    { attribution: { commit: null } },
    { attribution: { commit: false } },
    { attribution: { commit: "Co-authored-by: Me <me@example.com>" } },
    { attribution: "" },
    { attribution: [] },
    { includeCoAuthoredBy: false },
  ])("is false for %j", (settings) => {
    expect(isCommandCodeCommitTrailerDisabled(settings)).toBe(false);
  });
});

describe("disableCommandCodeCommitTrailer", () => {
  it("adds attribution.commit to empty settings", () => {
    expect(disableCommandCodeCommitTrailer({})).toEqual({
      attribution: { commit: "" },
    });
  });

  it("replaces a custom trailer and keeps other attribution fields", () => {
    const next = disableCommandCodeCommitTrailer({
      attribution: {
        commit: "Co-authored-by: Me <me@example.com>",
        future: true,
      },
    });

    expect(next).toEqual({ attribution: { commit: "", future: true } });
  });

  it("replaces a non-object attribution value", () => {
    expect(disableCommandCodeCommitTrailer({ attribution: "on" })).toEqual({
      attribution: { commit: "" },
    });
  });

  it("keeps unrelated keys, their order, and the deprecated key", () => {
    const settings = {
      hooks: { SessionStart: [] },
      attribution: { commit: "Co-authored-by: Me <me@example.com>" },
      includeCoAuthoredBy: true,
      statusline: { version: 1 },
    };

    const next = disableCommandCodeCommitTrailer(settings);

    expect(Object.keys(next)).toEqual([
      "hooks",
      "attribution",
      "includeCoAuthoredBy",
      "statusline",
    ]);
    expect(next).toEqual({ ...settings, attribution: { commit: "" } });
  });

  it("does not mutate its input", () => {
    const settings = { attribution: { commit: "x" } };

    disableCommandCodeCommitTrailer(settings);

    expect(settings).toEqual({ attribution: { commit: "x" } });
  });

  it("produces settings that read as disabled", () => {
    expect(
      isCommandCodeCommitTrailerDisabled(
        disableCommandCodeCommitTrailer({ attribution: { commit: "x" } }),
      ),
    ).toBe(true);
  });
});
