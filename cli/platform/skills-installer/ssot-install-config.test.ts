// installConfigs places the shared oma-config by the same rule as
// `oma update` (syncSharedConfig): never touch the file the user already has
// unless `force` resets it, and seed a missing one from the shipped template.

import {
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { installConfigs } from "./ssot-install.js";

const TEMPLATE_YAML = "language: en\n";

describe("installConfigs shared oma-config", () => {
  let repo: string;
  let project: string;
  const agents = () => join(project, ".agents");

  beforeEach(() => {
    repo = mkdtempSync(join(tmpdir(), "oma-install-config-repo-"));
    project = mkdtempSync(join(tmpdir(), "oma-install-config-project-"));
    mkdirSync(join(repo, ".agents"), { recursive: true });
    mkdirSync(agents(), { recursive: true });
    writeFileSync(join(repo, ".agents", "oma-config.yaml"), TEMPLATE_YAML);
  });
  afterEach(() => {
    rmSync(repo, { recursive: true, force: true });
    rmSync(project, { recursive: true, force: true });
  });

  it("bootstraps the template when the user has none", () => {
    installConfigs(repo, project);
    expect(readFileSync(join(agents(), "oma-config.yaml"), "utf8")).toBe(
      TEMPLATE_YAML,
    );
  });

  it("keeps the user's file untouched without force", () => {
    writeFileSync(join(agents(), "oma-config.yaml"), "language: ko\n");
    installConfigs(repo, project);
    expect(readFileSync(join(agents(), "oma-config.yaml"), "utf8")).toBe(
      "language: ko\n",
    );
  });

  it("force resets the user's file to the template", () => {
    writeFileSync(join(agents(), "oma-config.yaml"), "language: ko\n");
    installConfigs(repo, project, true);
    expect(readFileSync(join(agents(), "oma-config.yaml"), "utf8")).toBe(
      TEMPLATE_YAML,
    );
  });

  it("force bootstraps the template when the user has none", () => {
    installConfigs(repo, project, true);
    expect(readFileSync(join(agents(), "oma-config.yaml"), "utf8")).toBe(
      TEMPLATE_YAML,
    );
  });
});
