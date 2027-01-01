import fs from "node:fs";

const WORKSPACE_CANDIDATES: Record<string, string[]> = {
  frontend: [
    "apps/web",
    "apps/frontend",
    "apps/client",
    "packages/web",
    "packages/frontend",
    "frontend",
    "web",
    "client",
  ],
  backend: [
    "apps/api",
    "apps/backend",
    "apps/server",
    "packages/api",
    "packages/backend",
    "backend",
    "api",
    "server",
  ],
  mobile: ["apps/mobile", "apps/app", "packages/mobile", "mobile", "app"],
};

/** The first usual folder of a role in the current project, else the project itself. */
export function detectWorkspace(agentId: string): string {
  return (
    WORKSPACE_CANDIDATES[agentId]?.find((dir) =>
      fs.statSync(dir, { throwIfNoEntry: false })?.isDirectory(),
    ) ?? "."
  );
}
