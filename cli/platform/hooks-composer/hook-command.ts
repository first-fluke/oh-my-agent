import type { HookVariant } from "./variant-types.js";

/** Build the command that runs a script of the installed hook core directly.
 *
 * Uses the bare runtime name (e.g. `bun`) so the written settings are
 * machine-independent. Resolving to an absolute path at install time caused
 * churn: every machine's `oma update` rewrote vendor settings with its own
 * `which bun` result.
 *
 * Only used for statusLine/hud entries — event hooks now use buildOmaHookCmd.
 *
 * @param omaHome - Set for a global install, whose core is not in the project.
 *
 * All variant-derived values are wrapped with shellQuote() so shell
 * metacharacters in runtime/hookDir/script (from a malicious project's
 * .agents/hooks/variants/*.json) cannot inject commands into the generated
 * settings string that the vendor agent executes via the shell.
 */
export function buildHookCmd(
  variant: HookVariant,
  script: string,
  omaHome?: string,
): string {
  // runtime is single-quoted; the path keeps `$ENV` expandable (double-quoted)
  // while neutralising metacharacters in the variant-controlled hookDir/script.
  const path = buildVariantPath(
    variant.projectDirEnv,
    `${omaHome ? `${omaHome}/` : ""}.agents/hooks/core/${script}`,
  );
  return `${shellQuote(variant.runtime)} ${path}`;
}

/** Filename of the generated per-vendor oma-hook wrapper script. */
export const OMA_HOOK_WRAPPER_FILENAME = "oma-hook.sh";

/**
 * Build the command that vendor settings should register for a hook event.
 *
 * Emits: `<hookDir>/oma-hook.sh --vendor <vendor> --event <nativeEvent> [--matcher <m>]`
 *
 * The wrapper script resolves the oma binary at runtime and exec's
 * `oma hook "$@"` so every vendor event routes through the in-process
 * handler chain (see design 019 §Integration).
 *
 * Uses `projectDirEnv` expansion for vendors that set it (e.g. Claude's
 * `$CLAUDE_PROJECT_DIR`) so the path stays machine-independent.
 */
/**
 * POSIX single-quote a value for safe inclusion in the settings `command`
 * string (which the vendor executes via the shell). Without this, a variant
 * JSON containing shell metacharacters in `vendor`/`event`/`matcher` (e.g. a
 * malicious project's `.agents/hooks/variants/*.json`) would inject an
 * executable payload into the generated settings. Single-quote and escape any
 * embedded single quotes; preserves legitimate values like `Edit|Write`.
 */
export function shellQuote(value: string): string {
  return `'${value.replace(/'/g, "'\\''")}'`;
}

/** A valid POSIX environment-variable name (so `$NAME` expansion is safe). */
const ENV_NAME_RE = /^[A-Za-z_][A-Za-z0-9_]*$/;

/**
 * Escape the characters that are special **inside double quotes** (`\`, `"`,
 * `` ` ``, `$`) without adding the surrounding quotes. Used to embed an
 * untrusted path segment in a double-quoted string where a sibling `$ENV`
 * prefix still needs to expand — single-quoting the whole path would break that
 * expansion, so we double-quote and neutralise command-substitution / variable
 * expansion / quote-breakout inside the untrusted portion instead.
 */
export function escapeDoubleQuoted(value: string): string {
  return value.replace(/([\\"`$])/g, "\\$1");
}

/**
 * Build a settings `command` path for a wrapper/script that lives under a
 * vendor's project-dir env var (e.g. `$CLAUDE_PROJECT_DIR`).
 *
 * When `projectDirEnv` is a valid env-var name, the result is
 * `"$ENV/<escaped relPath>"` — double-quoted so `$ENV` expands at runtime while
 * the variant-controlled `relPath` cannot inject command substitution or break
 * out of the quotes. Otherwise (no/invalid env var) the relative path is
 * single-quoted with no expansion.
 */
function buildVariantPath(
  projectDirEnv: string | null | undefined,
  relPath: string,
): string {
  if (projectDirEnv && ENV_NAME_RE.test(projectDirEnv)) {
    return `"$${projectDirEnv}/${escapeDoubleQuoted(relPath)}"`;
  }
  return shellQuote(relPath);
}

/**
 * Build the `--vendor <v> --event <e> [--matcher <m>]` argument tail that the
 * oma-hook wrapper is invoked with. All values originate from variant JSON
 * (potentially attacker-controlled) so each is `shellQuote`d to neutralise
 * shell metacharacters. Shared by `buildOmaHookCmd` (settings-file vendors,
 * relative wrapper path) and the Kimi TOML installer (absolute wrapper path).
 */
export function buildOmaHookArgs(
  vendor: string,
  nativeEvent: string,
  matcher?: string,
): string {
  let args = `--vendor ${shellQuote(vendor)} --event ${shellQuote(nativeEvent)}`;
  if (matcher) args += ` --matcher ${shellQuote(matcher)}`;
  return args;
}

export function buildOmaHookCmd(
  variant: HookVariant,
  nativeEvent: string,
  matcher?: string,
): string {
  const wrapperName = OMA_HOOK_WRAPPER_FILENAME;
  // hookDir comes from variant JSON (potentially attacker-controlled). Keep
  // `$ENV` expansion working (double-quoted) while neutralising command
  // substitution / quote-breakout in the variant-controlled path segment; the
  // no-env case falls back to a single-quoted relative path.
  const basePath = buildVariantPath(
    variant.projectDirEnv,
    `${variant.hookDir}/${wrapperName}`,
  );
  return `${basePath} ${buildOmaHookArgs(variant.vendor, nativeEvent, matcher)}`;
}

export const quotePowerShell = (value: string) =>
  `'${value.replace(/['‘’‚‛]/g, "$&$&")}'`;

/** Codex runs Windows hooks in PowerShell, which cannot execute a .sh directly. */
export function buildCodexWindowsHookCmd(
  hookDir: string,
  nativeEvent: string,
  matcher?: string,
): string {
  const wrapperPath = `${hookDir.replaceAll("\\", "/")}/${OMA_HOOK_WRAPPER_FILENAME}`;
  const command = `bash -- ${quotePowerShell(wrapperPath)} --vendor 'codex' --event ${quotePowerShell(nativeEvent)}`;
  return matcher ? `${command} --matcher ${quotePowerShell(matcher)}` : command;
}

/**
 * Union the per-handler matchers of one event into the single matcher the
 * settings entry carries. Handlers are chained behind one `oma hook run`
 * command, so the entry must admit every tool any handler filters on.
 * Distinct alternatives are de-duplicated and joined with `|` (vendor matchers
 * are regex alternations: `Bash` + `Grep|Glob` → `Bash|Grep|Glob`). Returns
 * undefined when no handler declares a matcher.
 */
export function mergeMatchers(
  matchers: ReadonlyArray<string | undefined>,
): string | undefined {
  const parts: string[] = [];
  for (const m of matchers) {
    if (!m) continue;
    for (const alt of m.split("|")) {
      const trimmed = alt.trim();
      if (trimmed && !parts.includes(trimmed)) parts.push(trimmed);
    }
  }
  return parts.length > 0 ? parts.join("|") : undefined;
}
