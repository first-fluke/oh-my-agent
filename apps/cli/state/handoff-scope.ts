import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { isAbsolute, join } from "node:path";
import type { HandoffScope } from "../../../.agents/hooks/core/event-contract.ts";
import {
  ensureProfile,
  profileDir,
  projectIdentity,
} from "../../../.agents/hooks/core/session-storage.ts";
import { tryGit } from "../io/git.js";

export {
  type HandoffScope,
  isHandoffScope,
} from "../../../.agents/hooks/core/event-contract.ts";

function hash(...parts: string[]): string {
  return createHash("sha256")
    .update(JSON.stringify(parts))
    .digest("hex")
    .slice(0, 32);
}

/** A Git URL is an identifier, never an endpoint to contact. */
export function normalizeRemote(raw: string): string | null {
  if (/[\s?#\\]|(?:^|\/)\.{1,2}(?:\/|$)/.test(raw)) return null;
  const scp = /^([^@/:]+@)?([\w.-]+):([^/].*)$/.exec(raw);
  try {
    const url = new URL(scp ? `ssh://${scp[2]}/${scp[3]}` : raw);
    if (!["ssh:", "https:"].includes(url.protocol) || !url.hostname)
      return null;
    const name = url.pathname.replace(/\/+$/, "").replace(/\.git$/, "");
    if (!/^\/[\w.-]+(?:\/[\w.-]+)+$/.test(name)) return null;
    const host =
      url.protocol === "ssh:" && url.port === "22" ? url.hostname : url.host;
    return host.toLowerCase() + name;
  } catch {
    return null;
  }
}

interface ScopeInput {
  profile: string;
  namespace: string;
  projectId: string;
  sid: string;
  commonDir: string | null;
  origin: string | null;
  branch: string | null;
  explicit?: string;
}

export function handoffWriter(projectId: string, sid: string): string {
  return hash(projectId, sid);
}

export function deriveHandoffScope(input: ScopeInput): HandoffScope {
  const {
    profile,
    namespace,
    projectId,
    sid,
    commonDir,
    origin,
    branch,
    explicit,
  } = input;
  const writer = handoffWriter(projectId, sid);
  const remote = origin && normalizeRemote(origin);
  const isolated =
    (commonDir && (!branch || !isAbsolute(commonDir))) ||
    origin?.includes("\n") ||
    (explicit !== undefined && !/^(issue|pr):[1-9]\d{0,14}$/.test(explicit));
  const repository = isolated
    ? hash("isolated", writer)
    : remote
      ? hash("remote", remote)
      : commonDir
        ? hash("common", commonDir)
        : hash("path", projectId);
  const branchKey = hash("branch", branch ?? projectId);
  return {
    version: 1,
    profile,
    repo: hash("handoff-v1", profile, namespace, repository),
    work: explicit ? hash("work", explicit) : branchKey,
    branch: branchKey,
    writer,
  };
}

// A second clone cannot opt into another checkout's history by setting its
// origin. Pin first use outside the repository. Extra roots require local trust.
function trustedOrigin(commonDir: string, origin: string): boolean {
  const remote = normalizeRemote(origin);
  if (!remote) return false;
  const dir = join(profileDir(), "handoff", "trust");
  const path = join(dir, `${hash(remote)}.json`);
  if (!existsSync(path)) {
    mkdirSync(dir, { recursive: true, mode: 0o700 });
    try {
      writeFileSync(path, JSON.stringify([commonDir]), {
        flag: "wx",
        mode: 0o600,
      });
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;
    }
  }
  const roots: unknown = JSON.parse(readFileSync(path, "utf8"));
  return Array.isArray(roots) && roots.includes(commonDir);
}

export function resolveHandoffScope(
  projectDir: string,
  sid: string,
): HandoffScope {
  const owner = projectIdentity(projectDir);
  const namespace = ensureProfile().profileId;
  const commonDir = tryGit(owner.projectDir, [
    "rev-parse",
    "--path-format=absolute",
    "--git-common-dir",
  ]);
  const branch = commonDir
    ? tryGit(owner.projectDir, ["symbolic-ref", "--quiet", "HEAD"])
    : null;
  const origin = commonDir
    ? tryGit(owner.projectDir, [
        "config",
        "--local",
        "--get-all",
        "remote.origin.url",
      ])
    : null;
  return deriveHandoffScope({
    ...owner,
    sid,
    namespace,
    commonDir,
    branch,
    origin:
      origin &&
      commonDir &&
      !origin.includes("\n") &&
      !trustedOrigin(commonDir, origin)
        ? null
        : origin,
    explicit: process.env.OMA_HANDOFF_WORK,
  });
}
