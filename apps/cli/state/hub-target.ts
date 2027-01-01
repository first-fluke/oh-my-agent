import { platform } from "node:os";
import { isAbsolute, join } from "node:path";
import {
  ensureProfile,
  profileDir,
  projectIdentity,
} from "../../../.agents/hooks/core/session-storage.ts";
import { tryGit } from "../io/git.js";
import { clientSchema } from "../io/hub-config.js";
import {
  checkHubProfile,
  privateHubDir,
  privateQueue,
  readPrivate,
} from "../io/hub-files.js";
import {
  currentOmaInvocation,
  startOmaDetached,
} from "../platform/oma-invocation.js";
import { resolveOmaInvocation } from "../utils/oma-invocation.js";
import {
  deriveHandoffScope,
  type HandoffScope,
  normalizeRemote,
  resolveHandoffScope,
} from "./handoff-scope.js";
import { digest, type HubScope, opaque } from "./hub-protocol.js";

export interface HubTarget {
  origin: string;
  device: string;
  scope: HubScope;
  local: HandoffScope;
  projectDir: string;
  tag: string;
  directory: string;
}

function localPin(projectDir: string, local: HandoffScope, scope: HubScope) {
  const owner = projectIdentity(projectDir);
  checkHubProfile(profileDir(), owner.profile);
  if (owner.profile !== local.profile)
    throw new Error("Hub requires the default local profile store");
  return digest(
    owner.projectId,
    owner.profile,
    ensureProfile().profileId,
    local.repo,
    local.work,
    local.branch,
    scope,
  );
}

// Explicit enrolment is the only point where a Git remote becomes a shared
// repository. The local pin also includes the exact checkout and profile UUID.
export function previewHubBinding(projectDir: string, profile: string) {
  if (!opaque.safeParse(profile).success)
    throw new Error("Supply a 32-digit lowercase hex namespace");
  const owner = projectIdentity(projectDir);
  const sid = "hub-preview";
  const local = resolveHandoffScope(projectDir, sid);
  const commonDir = tryGit(projectDir, [
    "rev-parse",
    "--path-format=absolute",
    "--git-common-dir",
  ]);
  const branch = tryGit(projectDir, ["symbolic-ref", "--quiet", "HEAD"]);
  const origin = tryGit(projectDir, [
    "config",
    "--local",
    "--get-all",
    "remote.origin.url",
  ]);
  const remote = origin && normalizeRemote(origin);
  const explicit = process.env.OMA_HANDOFF_WORK;
  if (
    !commonDir ||
    !isAbsolute(commonDir) ||
    !remote ||
    !branch?.startsWith("refs/heads/") ||
    (explicit !== undefined && !/^(issue|pr):[1-9]\d{0,14}$/.test(explicit)) ||
    deriveHandoffScope({
      ...owner,
      sid,
      namespace: ensureProfile().profileId,
      commonDir,
      origin,
      branch,
      explicit,
    }).repo !== local.repo
  )
    throw new Error(
      "Hub requires a trusted Git origin, exact branch and unambiguous work",
    );
  const scope = {
    profile,
    repo: digest("hub-repo-v1", remote),
    work: local.work,
    branch: local.branch,
  };
  return { local: localPin(projectDir, local, scope), scope };
}

export function hubTarget(projectDir: string, local: HandoffScope): HubTarget {
  const root = privateHubDir();
  const file = join(root, "client.json");
  const config = clientSchema.parse(JSON.parse(readPrivate(file, 64 * 1024)));
  const { origin, device } = config;
  const matches = config.bindings.filter(
    ({ local: pin, scope }) =>
      scope.work === local.work &&
      scope.branch === local.branch &&
      pin === localPin(projectDir, local, scope),
  );
  const binding = matches[0];
  if (matches.length !== 1 || !binding)
    throw new Error("No unique hub binding");
  const tag = digest("hub-v1", origin, device, binding);
  const directory = join(root, `client-${tag}`);
  privateQueue(directory);
  return {
    origin,
    device,
    scope: binding.scope,
    local,
    projectDir,
    tag,
    directory,
  };
}

export function scheduleHubSync(target: HubTarget): void {
  try {
    // Avoid a .cmd shim and shell expansion in a checkout on Windows.
    let invocation = currentOmaInvocation();
    if (platform() === "win32") {
      const { command, prefixArgs } = resolveOmaInvocation();
      if (
        !/\.exe$/i.test(command) ||
        !prefixArgs[0] ||
        !isAbsolute(prefixArgs[0])
      )
        return;
      invocation = [command, ...prefixArgs];
    }
    if (!invocation[0] || !isAbsolute(invocation[0])) return;
    const child = startOmaDetached(
      ["memory", "hub", "sync", "--target", target.tag],
      target.projectDir,
      invocation,
    );
    child.once("error", () => {
      /* Next prompt or manual sync retries. */
    });
    child.unref();
  } catch {
    // The local journal remains available to the next drain.
  }
}
