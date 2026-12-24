/**
 * True inside an Orca session. Orca exports both variables to every agent it
 * launches; installed skills read the same two to route dispatch through Orca
 * workers (`_shared/core/vendor-detection.md`, Dispatch Rule).
 */
export function isOrcaSession(env: NodeJS.ProcessEnv = process.env): boolean {
  return Boolean(
    env.ORCA_CLI_COMMAND?.trim() || env.ORCA_TERMINAL_HANDLE?.trim(),
  );
}
