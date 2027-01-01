export interface RuntimeMigrationEntry {
  area: "agent-runs" | "agent-plans" | "agent-resume";
  source: string;
  destination?: string;
  status: "copied" | "unchanged" | "conflict" | "deferred";
  reason?: string;
}

export interface RuntimeMigrationOptions {
  projectDir: string;
  dryRun?: boolean;
}
