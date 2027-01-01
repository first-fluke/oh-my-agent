/** Resolve the currently running OMA entrypoint for internal deterministic jobs.
 * Source mode needs `node|bun apps/cli/cli.ts …`; packaged CLIs can use `oma` on PATH. */
export function resolveOmaInvocation(
  execPath: string = process.execPath,
  entry: string | undefined = process.argv[1],
): {
  command: string;
  prefixArgs: string[];
} {
  // The hook bundle only handles host events. Its adjacent full CLI also
  // handles background jobs such as memory retry drain.
  const script = entry?.replace(/(^|[\\/])cli-hook\.(js|ts)$/i, "$1cli.$2");
  if (
    script &&
    /(?:^|[\\/])(?:cli\.ts|cli\.js|oma)(?:\.[cm]?[jt]s)?$/.test(script)
  ) {
    return { command: execPath, prefixArgs: [script] };
  }
  return { command: "oma", prefixArgs: [] };
}
