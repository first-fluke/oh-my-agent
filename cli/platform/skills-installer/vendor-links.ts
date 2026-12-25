import * as fs from "node:fs";
import { homedir } from "node:os";
import { dirname, join, relative, resolve } from "node:path";
import { canonicalPath } from "../../utils/persistent-path.js";
import { createLink, type LinkKind } from "../fs-link.js";
import { safeGetInstallMode } from "../install-context.js";
import { inside } from "./persistent-source.js";
import { isSameFile, WorkflowLinkLedger } from "./workflow-link-ledger.js";
import { generatedWrapperWorkflow } from "./wrapper-ownership.js";

export interface OwnedEntry {
  /** The `.agents/` path the entry exposes, written against the install root. */
  source: string;
  /** False when that path is gone, so the host lists a command that fails. */
  live: boolean;
  kind: "link" | "generated";
}

/** The entry itself, not what a link points to; undefined when unreadable. */
export function lstat(path: string): fs.Stats | undefined {
  try {
    return fs.lstatSync(path);
  } catch {
    return undefined;
  }
}

export function readDir(dir: string): fs.Dirent[] {
  try {
    // A link standing in for the whole folder is the user's; do not walk it.
    if (!fs.lstatSync(dir).isDirectory()) return [];
    return fs.readdirSync(dir, { withFileTypes: true });
  } catch {
    return [];
  }
}

/**
 * What a link in `folder` holds to reach `source`: the relative path, or the
 * whole one when the folder itself is reached through a link. The system counts
 * the `..` from the real folder and would end somewhere else.
 */
function linkTarget(folder: string, source: string): string {
  const target = relative(folder, source);
  return canonicalPath(resolve(canonicalPath(folder), target)) ===
    canonicalPath(source)
    ? target
    : source;
}

/** `description` in a workflow file's frontmatter. */
export function workflowDescription(file: string): string | null {
  let content: string;
  try {
    content = fs.readFileSync(file, "utf-8");
  } catch {
    return null;
  }
  const frontmatter = content.match(/^---\s*\n([\s\S]*?)\n---/)?.[1];
  return frontmatter?.match(/^description:\s*(.+?)\s*$/m)?.[1]?.trim() ?? null;
}

/**
 * The entries oma puts into vendor folders to expose a skill or workflow, and
 * the one answer to "is this entry oma's". It is when it is
 *   - a link into this install's `.agents/`;
 *   - a hardlink of a workflow, or a copy the ledger recorded and nobody edited
 *     (Windows without symlink privileges); or
 *   - a file whose whole body oma generated.
 * Anything else belongs to the user and is never changed or removed.
 */
export class VendorLinks {
  readonly agentsDir: string;
  readonly ledger: WorkflowLinkLedger;
  private readonly roots: string[];

  constructor(private readonly installRoot: string) {
    this.agentsDir = resolve(installRoot, ".agents");
    this.ledger = new WorkflowLinkLedger(installRoot);
    this.roots = [this.agentsDir, canonicalPath(this.agentsDir)];
    // Global installs lived here before OMA_HOME, and it is still the shared
    // discovery folder that points at them.
    if (safeGetInstallMode() === "global")
      this.roots.push(resolve(homedir(), ".agents"));
  }

  workflow(name: string): string {
    return join(this.agentsDir, "workflows", `${name}.md`);
  }

  /** oma's entry at `path`; `workflow` names the one it would expose. */
  entry(path: string, workflow = ""): OwnedEntry | undefined {
    try {
      const stat = fs.lstatSync(path);
      if (stat.isSymbolicLink())
        return this.owned(
          resolve(dirname(path), fs.readlinkSync(path)),
          "link",
          fs.existsSync(path),
        );
      if (!stat.isFile()) return undefined;
      const source = this.workflow(workflow);
      const mirrored = isSameFile(path, source)
        ? source
        : this.ledger.recordedSource(path);
      if (mirrored) return this.owned(mirrored, "link");
      const ref = generatedWrapperWorkflow(
        fs.readFileSync(path, "utf-8"),
        workflowDescription(source),
      );
      return ref
        ? this.owned(resolve(this.installRoot, ref), "generated")
        : undefined;
    } catch {
      return undefined;
    }
  }

  private owned(
    target: string,
    kind: OwnedEntry["kind"],
    resolves = false,
  ): OwnedEntry | undefined {
    const root = this.roots.find((candidate) => inside(candidate, target));
    if (!root) return undefined;
    const source = join(this.agentsDir, relative(root, target));
    return { source, kind, live: resolves || fs.existsSync(source) };
  }

  /** Remove an entry, and its `container` folder when nothing else is in it. */
  remove(path: string, container?: string): void {
    // unlink, not rm: rmSync throws EISDIR on a Windows junction.
    fs.unlinkSync(path);
    this.ledger.forget(path);
    if (!container) return;
    try {
      fs.rmdirSync(container);
    } catch {
      // The user keeps other files here.
    }
  }

  /**
   * Link `path` to `source`. Returns why it was left alone, if it was. `whole`
   * writes the whole path instead of one relative to the folder.
   */
  place(
    path: string,
    source: string,
    kind: LinkKind,
    whole = false,
  ): string | undefined {
    const stat = lstat(path);
    if (stat?.isSymbolicLink()) {
      if (
        resolve(dirname(path), fs.readlinkSync(path)) === resolve(source) &&
        fs.existsSync(path)
      )
        return "already linked";
      fs.unlinkSync(path);
    } else if (stat && kind === "dir") {
      return "real dir exists";
    } else if (stat) {
      if (this.ledger.isCurrent(path, source)) {
        this.ledger.record(
          path,
          source,
          isSameFile(path, source) ? "hardlink" : "copy",
        );
        return "already linked";
      }
      const name = source.slice(dirname(source).length + 1, -".md".length);
      if (this.entry(path, name)?.source !== source) return "real file exists";
      this.remove(path);
    }
    fs.mkdirSync(dirname(path), { recursive: true });
    try {
      const target = whole ? source : linkTarget(dirname(path), source);
      this.ledger.record(
        path,
        source,
        createLink(target, path, kind, this.agentsDir),
      );
      return undefined;
    } catch (error) {
      if (
        error instanceof Error &&
        error.message.startsWith("createLink: target")
      )
        return "source escapes SSOT base";
      throw error;
    }
  }
}
