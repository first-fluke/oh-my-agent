// The stack checks of a backend, frontend and mobile folder. `verify agent
// engineer` runs those of every domain that its change touches.

import { existsSync, realpathSync } from "node:fs";
import { join, relative, sep } from "node:path";
import { detectStack, type StackDomain } from "../../io/stack-detect.js";
import type { VerifyCheck } from "../../types/index.js";
import { createCheck } from "./check-utils.js";
import {
  checkAnyTypes,
  checkFlutterAnalysis,
  checkFlutterTests,
  checkFrontendTests,
  checkInlineStyles,
  checkTypeScript,
} from "./codebase-checks.js";
import { agentTasks, type TaskChanges } from "./plan-checks.js";
import type { VerifySelection } from "./run-selection.js";
import {
  checkBackendSyntax,
  checkBackendTests,
  findStackManifest,
  lintBackendRawSql,
  type StackManifest,
  searchBackendRawSql,
} from "./stack-checks.js";

/**
 * Runs a check, or takes it from before. `folder` is the one that it runs in or
 * reads, so that parts which share it and a manifest do not run it again.
 */
type Once = <T extends VerifyCheck | null>(
  folder: string,
  key: string,
  run: () => T,
) => T;

const always: Once = (_folder, _key, run) => run();

/** The checks that a manifest runs in its own folder. */
function commandChecks(
  { manifest, dir }: { manifest: StackManifest; dir: string },
  once: Once,
) {
  const key = JSON.stringify(manifest);
  return {
    syntax: () =>
      once(dir, `syntax ${key}`, () => checkBackendSyntax(manifest, dir)),
    tests: () =>
      once(dir, `tests ${key}`, () => checkBackendTests(manifest, dir)),
    lint: () =>
      once(dir, `lint ${key}`, () => lintBackendRawSql(manifest, dir)),
  };
}

export const DOMAIN_CHECKS: Record<
  StackDomain,
  (workspace: string, once?: Once) => VerifyCheck[]
> = {
  backend: (workspace, once = always) => {
    const stack = findStackManifest(workspace, "oma-backend");
    if (!stack)
      return [
        once(workspace, "stack", () =>
          createCheck(
            "Backend Stack",
            "skip",
            "stack/stack.yaml not found — run /stack-set",
          ),
        ),
      ];
    const { syntax, lint, tests } = commandChecks(stack, once);
    return [
      syntax(),
      lint() ??
        once(workspace, "raw sql", () =>
          searchBackendRawSql(stack.manifest, workspace),
        ),
      tests(),
    ];
  },
  frontend: (workspace, once = always) => {
    // stack.yaml (written by /stack-set) declares the project's own
    // type-check and test runners (e.g. `ng test` for Angular); without it,
    // fall back to the built-in tsc + Vitest checks. /stack-set writes the
    // Angular manifest under the optional external angular-developer skill
    // when it is installed, so that location is read as a fallback.
    const stack =
      findStackManifest(workspace, "oma-frontend") ??
      findStackManifest(workspace, "angular-developer");
    const own = (key: string, check: (folder: string) => VerifyCheck) =>
      once(workspace, key, () => check(workspace));
    if (stack) {
      const { syntax, tests } = commandChecks(stack, once);
      return [
        syntax(),
        own("inline styles", checkInlineStyles),
        own("any types", checkAnyTypes),
        tests(),
      ];
    }
    return [
      own("typescript", checkTypeScript),
      own("inline styles", checkInlineStyles),
      own("any types", checkAnyTypes),
      own("frontend tests", checkFrontendTests),
    ];
  },
  mobile: (workspace, once = always) => {
    const stack = findStackManifest(workspace, "oma-mobile");
    if (stack) {
      const { syntax, tests } = commandChecks(stack, once);
      return [syntax(), tests()];
    }
    return [
      once(workspace, "analysis", () => checkFlutterAnalysis(workspace)),
      once(workspace, "flutter tests", () => checkFlutterTests(workspace)),
    ];
  },
};

const DOMAINS = ["backend", "frontend", "mobile"] as const;

/** The skill names by which a task asks for a domain. */
const SKILL_OF_DOMAIN: Record<StackDomain, RegExp> = {
  backend: /\boma-backend\b/,
  frontend: /\boma-frontend\b|\bangular-developer\b/,
  mobile: /\boma-mobile\b/,
};

const real = (folder: string) =>
  existsSync(folder) ? realpathSync(folder) : folder;

/**
 * The checks of the parts of a change. Each one runs once, and is named with
 * its domain and the folder below `root` in which it ran.
 */
function partChecks(root: string) {
  const done = new Map<string, VerifyCheck | null>();
  return (domain: StackDomain, part: string): VerifyCheck[] =>
    DOMAIN_CHECKS[domain](
      part,
      <T extends VerifyCheck | null>(
        folder: string,
        key: string,
        run: () => T,
      ) => {
        const id = [domain, real(folder), key].join("\n");
        if (!done.has(id)) {
          const check = run();
          const path = relative(real(root), real(folder)).split(sep).join("/");
          const label = path ? `${domain}, ${path}` : domain;
          done.set(id, check && { ...check, name: `${check.name} (${label})` });
        }
        return done.get(id) as T;
      },
    );
}

const depth = (folder: string) =>
  folder === "." ? 0 : folder.split("/").length;

/**
 * An engineer task has no stack of its own, so it owes the checks of every
 * domain that its change touches: with a plan, of the domains whose skills the
 * task names; else of the parts of `oma stack detect` that hold changed files.
 */
export function engineerChecks(
  workspace: string,
  selection: VerifySelection,
  changes: TaskChanges | null,
): VerifyCheck[] {
  const tasks = JSON.stringify(agentTasks(workspace, "engineer", selection));
  const named = DOMAINS.filter((domain) => SKILL_OF_DOMAIN[domain].test(tasks));
  const none = (reason: string) => [
    createCheck("Stack Checks", "skip", reason),
  ];
  const checksOf = partChecks(changes?.root ?? workspace);
  // Parts that share a manifest get the same check object for what it runs.
  const once = (checks: VerifyCheck[]) => [...new Set(checks)];
  if (!changes) {
    if (named.length === 0)
      return none("Not a Git repository, and no task names a stack skill");
    return once(named.flatMap((domain) => checksOf(domain, workspace)));
  }

  const detection = detectStack(changes.root);
  // A folder without one clear answer may be of each domain that would fit.
  const parts = [
    ...DOMAINS.flatMap((domain) =>
      detection[domain].map(({ path }) => ({ domain, path })),
    ),
    ...detection.unsure.flatMap(({ path, candidates }) =>
      candidates.map(({ domain }) => ({ domain, path })),
    ),
  ];
  const folders = parts
    .map((part) => part.path)
    .sort((a, b) => depth(b) - depth(a));
  // The innermost part that holds each changed file.
  const holders = changes.files.map(({ path }) =>
    folders.find((folder) => folder === "." || path.startsWith(`${folder}/`)),
  );

  const found = (named.length > 0 ? named : DOMAINS).flatMap((domain) => {
    const own = [
      ...new Set(
        parts.filter((part) => part.domain === domain).map((part) => part.path),
      ),
    ];
    // A named domain without a known part may hold the files that no part holds.
    if (own.length === 0)
      return named.length > 0 && holders.includes(undefined)
        ? checksOf(domain, workspace)
        : [];
    return own
      .filter((path) => holders.includes(path))
      .flatMap((path) => checksOf(domain, join(changes.root, path)));
  });
  const checks = once(found);
  return checks.length > 0
    ? checks
    : none("No changed file in a backend, frontend or mobile part");
}
