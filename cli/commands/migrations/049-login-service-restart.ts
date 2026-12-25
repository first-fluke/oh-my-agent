/**
 * Migration 049: Stop the AgentMemory login service from starting over and over.
 *
 * `agentmemory` starts its engine and ends, but the launchd job of earlier
 * versions kept it alive in any case, so launchd ran it again every ten
 * seconds. The systemd unit ended with the command and took the engine with it.
 * `oma update` writes the service anew only while the server does not answer, so
 * the installed file is changed here. The rest of it stays: its PATH, port and
 * program are those of the installation.
 *
 * Idempotent: only the old lines match. The Windows task starts at logon only.
 */
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import {
  AGENTMEMORY_SERVICE,
  agentMemoryServicePath,
  LAUNCHD_LIFECYCLE,
  SYSTEMD_LIFECYCLE,
} from "../../platform/agentmemory/service-files.js";
import { defaultServiceCommandRunner } from "../../platform/os-service.js";
import type { MemoryServiceCommandRunner } from "../../types/memory.js";
import { foreignHomeReason } from "../../utils/account-home.js";
import type { Migration } from "./index.js";

/** For each system: what marks a file of OMA, and the lines to replace. */
const CHANGES: Partial<
  Record<NodeJS.Platform, { mark: string; before: string; after: string }>
> = {
  darwin: {
    mark: `<string>${AGENTMEMORY_SERVICE.label}</string>`,
    before: `  <key>RunAtLoad</key>
  <true/>
  <key>KeepAlive</key>
  <true/>
`,
    after: LAUNCHD_LIFECYCLE,
  },
  linux: {
    mark: "Description=OMA AgentMemory daemon",
    before: `Restart=on-failure
RestartSec=2

[Install]`,
    after: `${SYSTEMD_LIFECYCLE}
[Install]`,
  },
};

export interface LoginServiceRepair {
  homeDir: string;
  platform: NodeJS.Platform;
  run?: MemoryServiceCommandRunner;
}

/**
 * Make the system read the changed file. The engine is a process group of its
 * own, or stays in the unit: neither call ends it. Returns false when launchd
 * takes the file only at the next login.
 */
function reload(
  platform: NodeJS.Platform,
  file: string,
  run: MemoryServiceCommandRunner,
): boolean {
  if (platform === "linux") {
    run({ bin: "systemctl", args: ["--user", "daemon-reload"] });
    return true;
  }
  const launchctl = (...args: string[]) =>
    run({ bin: "launchctl", args }).status === 0;
  const domain = `gui/${process.getuid?.() ?? 0}`;
  const job = `${domain}/${AGENTMEMORY_SERVICE.label}`;
  // A job that is not loaded stays as the user left it.
  if (!launchctl("print", job)) return true;
  launchctl("bootout", job);
  // `bootstrap` gets EIO while the old job is still going away.
  return launchctl("bootstrap", domain, file) || launchctl("load", "-w", file);
}

export function repairLoginService({
  homeDir,
  platform,
  run,
}: LoginServiceRepair): string[] {
  const change = CHANGES[platform];
  const file = agentMemoryServicePath(homeDir, platform);
  if (!change || !file || !existsSync(file)) return [];
  if (!run && foreignHomeReason(homeDir)) return [];
  const content = readFileSync(file, "utf8");
  if (!content.includes(change.mark) || !content.includes(change.before))
    return [];
  writeFileSync(
    file,
    content.replace(change.before, () => change.after),
  );
  const loaded = reload(platform, file, run ?? defaultServiceCommandRunner);
  return [
    `${file} (AgentMemory starts at login, and again only after a failure${loaded ? "" : "; launchd reads it at the next login"})`,
  ];
}

export const migrateLoginServiceRestart: Migration = {
  name: "049-login-service-restart",
  // Machine state under $HOME; no project asset depends on it.
  requiresReconcile: false,
  up(): string[] {
    return repairLoginService({
      homeDir: homedir(),
      platform: process.platform,
    });
  },
};
