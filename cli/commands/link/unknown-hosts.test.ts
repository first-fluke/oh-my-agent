import { afterEach, describe, expect, it, vi } from "vitest";
import { ALL_CLI_VENDORS } from "../../constants/vendors.js";
import {
  refuseUnknownHosts,
  unknownHostNames,
  unknownHostsMessage,
} from "./unknown-hosts.js";

const known = [...ALL_CLI_VENDORS].sort();

describe("unknownHostNames", () => {
  it("keeps only the names that are no host, each once", () => {
    expect(unknownHostNames(["claude", "gemini", "foo", "gemini"])).toEqual([
      "gemini",
      "foo",
    ]);
  });

  it("is empty when every name is a host", () => {
    expect(unknownHostNames(known)).toEqual([]);
  });
});

describe("unknownHostsMessage", () => {
  it("names the unknown host and every host oma knows, sorted", () => {
    const message = unknownHostsMessage(["gemini"]);

    expect(message).toContain("Unknown host: gemini.");
    expect(message).toContain(`OMA knows: ${known.join(", ")}.`);
  });

  it("says what took the place of gemini, and nothing for another name", () => {
    expect(unknownHostsMessage(["gemini"])).toContain(
      "antigravity, which runs Gemini models",
    );
    expect(unknownHostsMessage(["foo"])).not.toContain("is no longer a vendor");
  });

  it("names several unknown hosts together", () => {
    expect(unknownHostsMessage(["claude", "foo", "gemini"])).toContain(
      "Unknown hosts: foo and gemini.",
    );
  });

  it("has no message when every name is a host", () => {
    expect(unknownHostsMessage(["claude", "codex"])).toBeUndefined();
    expect(unknownHostsMessage([])).toBeUndefined();
  });
});

describe("refuseUnknownHosts", () => {
  afterEach(() => {
    process.exitCode = 0;
    vi.restoreAllMocks();
  });

  it("prints one message and sets exit code 1", () => {
    const error = vi.spyOn(console, "error").mockImplementation(() => {});

    expect(refuseUnknownHosts(["gemini"])).toBe(true);
    expect(error).toHaveBeenCalledTimes(1);
    expect(String(error.mock.calls[0]?.[0])).toContain("Unknown host: gemini.");
    expect(process.exitCode).toBe(1);
  });

  it("lets known names and an empty list through", () => {
    const error = vi.spyOn(console, "error").mockImplementation(() => {});

    expect(refuseUnknownHosts(["claude"])).toBe(false);
    expect(refuseUnknownHosts(undefined)).toBe(false);
    expect(error).not.toHaveBeenCalled();
    expect(process.exitCode).toBe(0);
  });
});
