import * as fs from "node:fs";
import { homedir } from "node:os";
import {
  basename,
  dirname,
  isAbsolute,
  join,
  relative,
  resolve,
  sep,
} from "node:path";
import {
  hasWorkflowKindFrontmatter,
  isSameFile,
  linkedPath,
  showsWorkflow,
} from "../../../../.agents/hooks/core/fs-utils.js";
import { sameFolder } from "../../utils/host-folder.js";
import { canonicalPath } from "../../utils/persistent-path.js";
import {
  applyWin32LongPathPrefix,
  assertTargetInsideSsot,
  createLink,
  type LinkKind,
} from "../fs-link.js";
import { safeGetInstallMode } from "../install-context.js";
import { inside } from "./persistent-source.js";
import { WorkflowLinkLedger } from "./workflow-link-ledger.js";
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
export function linkTarget(folder: string, source: string): string {
  const target = relative(folder, source);
  return canonicalPath(resolve(canonicalPath(folder), target)) ===
    canonicalPath(source)
    ? target
    : source;
}

/** Why an entry was left alone: Git wrote the link as text. */
export const LINK_IS_TEXT = "Git holds the link as text";

/**
 * Git holds a link as text where it makes none. Any other file in that place
 * would be committed as the path of the link, so only a real link may replace
 * it. Returns why the text is still there, if it is.
 */
export function replaceLinkText(
  path: string,
  target: string,
  kind: LinkKind,
  ssotBase?: string,
): string | undefined {
  if (ssotBase !== undefined) {
    try {
      assertTargetInsideSsot(target, path, ssotBase);
    } catch (error) {
      if (
        error instanceof Error &&
        error.message.startsWith("createLink: target")
      )
        return "source escapes SSOT base";
      throw error;
    }
  }
  const longPath = applyWin32LongPathPrefix(resolve(path));
  const linkTargetPath = isAbsolute(target)
    ? applyWin32LongPathPrefix(target)
    : target;
  const text = fs.readFileSync(longPath);
  fs.unlinkSync(longPath);
  try {
    fs.symlinkSync(linkTargetPath, longPath, kind);
    return undefined;
  } catch {
    fs.writeFileSync(longPath, text);
    return LINK_IS_TEXT;
  }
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
 * The entries oma puts into the shared folder and into vendor folders to expose
 * a skill or workflow, and the one answer to "is this entry oma's". It is when
 * it is
 *   - a link into this install's `.agents/`, or the text that Git holds in its
 *     place;
 *   - a workflow under another name: a hardlink or a copy (Windows without
 *     symlink privileges), also an old one that the ledger recorded and nobody
 *     edited; or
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
    if (safeGetInstallMode() === "global") {
      const homeAgents = resolve(homedir(), ".agents");
      this.roots.push(homeAgents, canonicalPath(homeAgents));
    }
  }

  workflow(name: string): string {
    return join(this.agentsDir, "workflows", `${name}.md`);
  }

  skillWorkflow(name: string): string {
    return join(this.agentsDir, "skills", name, "SKILL.md");
  }

  /** oma's entry at `path`; `workflow` names the one it would expose. */
  entry(path: string, workflow = ""): OwnedEntry | undefined {
    const stat = lstat(path);
    if (!stat) return undefined;
    const target = linkedPath(path);
    if (target) {
      const live = stat.isSymbolicLink()
        ? fs.existsSync(path)
        : fs.existsSync(target) || undefined;
      return this.owned(target, "link", live);
    }
    try {
      if (!stat.isFile()) return undefined;
      const legacySource = this.workflow(workflow);
      const nativeSource = this.skillWorkflow(workflow);
      const isNativeOriginal =
        Boolean(workflow) && resolve(path) === nativeSource;
      const mirrored = showsWorkflow(path, legacySource)
        ? legacySource
        : !isNativeOriginal &&
            workflow &&
            hasWorkflowKindFrontmatter(nativeSource) &&
            showsWorkflow(path, nativeSource)
          ? nativeSource
          : this.ledger.recordedSource(path);
      if (mirrored) return this.owned(mirrored, "link");
      const ref = generatedWrapperWorkflow(
        fs.readFileSync(path, "utf-8"),
        workflowDescription(legacySource) ??
          (hasWorkflowKindFrontmatter(nativeSource)
            ? workflowDescription(nativeSource)
            : null),
        (source) => !fs.existsSync(resolve(this.installRoot, source)),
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
    live?: boolean,
  ): OwnedEntry | undefined {
    const root = this.roots.find((candidate) => inside(candidate, target));
    if (!root) return undefined;
    const source = join(this.agentsDir, relative(root, target));
    return { source, kind, live: live ?? fs.existsSync(source) };
  }

  /**
   * Whether `<dir>/<name>/SKILL.md` is an oma-managed link, copy or wrapper
   * exposing the workflow of that name (never the native workflow original
   * itself).
   */
  isWorkflowLink(dir: string, name: string): boolean {
    const file = join(dir, name, "SKILL.md");
    const owned = this.entry(file, name);
    if (!owned) return false;
    if (owned.source === this.workflow(name)) return true;
    return (
      owned.source === this.skillWorkflow(name) &&
      !sameFolder(dir, join(this.agentsDir, "skills"))
    );
  }

  /** Whether the folder `name` in `dir` holds or shows a workflow. */
  isWorkflow(dir: string, name: string): boolean {
    return (
      this.isWorkflowLink(dir, name) ||
      hasWorkflowKindFrontmatter(join(dir, name, "SKILL.md"))
    );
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
    const existing = linkedPath(path);
    if (stat?.isSymbolicLink()) {
      if (existing === resolve(source) && fs.existsSync(path))
        return "already linked";
      // Under the name of a workflow, a link to anything else is the user's.
      const workflow = join(".agents", "workflows", basename(source));
      const skillWorkflow = join(
        ".agents",
        "skills",
        basename(dirname(source)),
        "SKILL.md",
      );
      if (
        kind === "file" &&
        !existing?.endsWith(`${sep}${workflow}`) &&
        !existing?.endsWith(`${sep}${skillWorkflow}`)
      )
        return "another link exists";
      fs.unlinkSync(path);
    } else if (existing === resolve(source)) {
      return replaceLinkText(
        path,
        whole ? source : linkTarget(dirname(path), source),
        kind,
        this.agentsDir,
      );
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
      const name =
        basename(source) === "SKILL.md"
          ? basename(dirname(source))
          : source.slice(dirname(source).length + 1, -".md".length);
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
