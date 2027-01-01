import { beforeEach } from "vitest";

beforeEach(() => {
  // Tests must not report fake subprocesses to the developer's Orca session.
  process.env.OMA_ORCA_SUBAGENTS = "0";
  // Inside Orca the hooks behave differently; a test that wants that says so.
  delete process.env.ORCA_CLI_COMMAND;
  delete process.env.ORCA_TERMINAL_HANDLE;
});
