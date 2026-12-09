/**
 * Dangling vendor wrappers: files oma wrote into a vendor folder to expose a
 * workflow or skill, whose target under `.agents/` no longer exists.
 *
 * The per-vendor installers prune their own folder, but only for the vendors a
 * run reconciles. A project whose `vendors:` list omits a vendor (or that still
 * carries the folder of a vendor oma retired, such as `.gemini/`) keeps that
 * folder's wrappers forever once the workflow or skill behind them stops
 * shipping, and the host then lists a command that reads a missing file.
 *
 * This pass covers every wrapper surface oma has ever written, selected or
 * not, with one rule and no list of names:
 *
 *   1. The entry is provably oma's:
 *      - a link whose own target lies inside this install's `.agents/`; or
 *      - a regular file whose whole body is one of the bodies oma generates,
 *        which names its workflow; or
 *      - a hardlink/copy fallback the workflow link ledger recorded, with its
 *        content unchanged since oma wrote it.
 *   2. The `.agents/` target it names is missing, while the directory that
 *      should hold the target still exists (a missing `.agents/workflows/` is
 *      a broken install, not a retired workflow).
 *
 * A file a person wrote or edited fails rule 1 and is never touched. Surfaces
 * outside the install's native root (HOME-scoped vendor folders of a project
 * install) are not scanned: writing there needs the consent the vendor
 * selection records.
 */
import * as fs from "node:fs";
import { homedir } from "node:os";
import { dirname, isAbsolute, join, relative, resolve, sep } from "node:path";
import { CLI_SKILLS_DIR } from "../../constants/index.js";
import type { CliTool } from "../../types/index.js";
import { safeGetInstallMode } from "../install-context.js";
import { canProjectSource } from "./persistent-source.js";
import { vendorSkillsDir } from "./vendor-dirs.js";
import { WorkflowLinkLedger } from "./workflow-link-ledger.js";

/** Command that removes every wrapper {@link findDanglingVendorWrappers} reports. */
export const DANGLING_WRAPPER_FIX_COMMAND = "oma link";

export interface DanglingWrapper {
  /** Absolute path of the entry to remove. */
  path: string;
  /** `path` relative to the native root, with forward slashes. */
  display: string;
  /** How ownership was proven. */
  kind: "link" | "generated";
  /** The missing target, relative to the install root, with forward slashes. */
  target: string;
  /** Directory oma created for the entry; removed afterwards when empty. */
  container?: string;
}

/**
 * `skills`: `<dir>/<name>` is a directory link to a skill, or a directory
 * holding a `SKILL.md` wrapper. `files`: `<dir>/<name><suffix>` is the wrapper.
 */
interface WrapperSurface {
  dir: string;
  shape: "skills" | "files";
  suffix?: string;
}

/**
 * Skill folders of vendors oma no longer emits for. Their wrappers were
 * written by earlier releases and nothing else prunes them.
 */
const RETIRED_VENDOR_SKILL_DIRS = [".gemini/skills"] as const;

/** Flat wrapper folders, relative to the native root. */
const FILE_SURFACES: readonly { dir: string; suffix: string }[] = [
  { dir: ".github/prompts", suffix: ".prompt.md" },
  { dir: ".zcode/commands", suffix: ".md" },
  { dir: ".pi/prompts", suffix: ".md" },
  { dir: ".pi/agent/prompts", suffix: ".md" },
];

const MARKER = "<!-- oma:generated -->";
const FRONTMATTER_RE = /^---\n[\s\S]*?\n---\n/;
const WORKFLOW_NAME = "[A-Za-z0-9][A-Za-z0-9._-]*";
const WORKFLOW_REF = `(?<ref>(?:[^\`\\n]*/)?\\.agents/workflows/(?<name>${WORKFLOW_NAME})\\.md)`;
const escapeRe = (text: string): string =>
  text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

/**
 * Every body oma has generated for a workflow wrapper, matched whole (after
 * the frontmatter, trimmed). The frontmatter is not compared: its description
 * is copied from the workflow and changed between releases.
 */
const GENERATED_BODIES: readonly RegExp[] = [
  // Claude router skill.
  new RegExp(
    `^# /(?<heading>${WORKFLOW_NAME})\\n\\nRead and follow \`${WORKFLOW_REF}\` step by step\\.$`,
  ),
  // Marked skill wrapper.
  new RegExp(
    `^${escapeRe(MARKER)}\\n\\nRead and follow \`${WORKFLOW_REF}\` step by step\\.$`,
  ),
  // Pi prompt template.
  new RegExp(
    `^${escapeRe(MARKER)}\\n\\nRead and follow \`${WORKFLOW_REF}\` step by step\\.\\n\\nUser request:\\n\\$ARGUMENTS$`,
  ),
  // Copilot prompt file (link text and link target name the same workflow).
  new RegExp(
    `^${escapeRe(MARKER)}\\n\\nRead and follow \\[\\.agents/workflows/(?<name>${WORKFLOW_NAME})\\.md\\]\\(\\.\\./\\.\\./\\.agents/workflows/\\k<name>\\.md\\) step by step\\.$`,
  ),
];

function inside(parent: string, child: string): boolean {
  const rel = relative(parent, child);
  return (
    rel !== "" &&
    rel !== ".." &&
    !rel.startsWith(`..${sep}`) &&
    !isAbsolute(rel)
  );
}

const posix = (path: string): string => path.split(sep).join("/");

function isRealDirectory(path: string): boolean {
  try {
    return fs.lstatSync(path).isDirectory();
  } catch {
    return false;
  }
}

function listEntries(dir: string): fs.Dirent[] {
  // A link standing in for the whole folder is the user's; do not walk it.
  if (!isRealDirectory(dir)) return [];
  try {
    return fs.readdirSync(dir, { withFileTypes: true });
  } catch {
    return [];
  }
}

/**
 * The `.agents/` roots a link target may be written against: the install root
 * as given and, when it differs (a symlinked checkout), its real path.
 */
function agentsRoots(installRoot: string): string[] {
  const lexical = resolve(installRoot, ".agents");
  const roots = [lexical];
  try {
    const real = fs.realpathSync(lexical);
    if (real !== lexical) roots.push(real);
  } catch {
    // `.agents/` is missing; `holderExists` rejects every target below.
  }
  return roots;
}

/**
 * True when the first-level `.agents/` folder that should hold `target`
 * exists. Without it the install is incomplete and nothing is judged dangling.
 */
function holderExists(agentsRoot: string, target: string): boolean {
  const [holder, ...rest] = relative(agentsRoot, target).split(sep);
  if (!holder || rest.length === 0) return false;
  try {
    return fs.statSync(join(agentsRoot, holder)).isDirectory();
  } catch {
    return false;
  }
}

class Scanner {
  private readonly roots: string[];
  private readonly ledger: WorkflowLinkLedger;
  readonly found: DanglingWrapper[] = [];

  constructor(
    private readonly installRoot: string,
    private readonly nativeRoot: string,
  ) {
    this.roots = agentsRoots(installRoot);
    this.ledger = new WorkflowLinkLedger(installRoot);
  }

  /** Missing `.agents/` target of `absolute`, relative to the install root. */
  private missingTarget(absolute: string): string | undefined {
    for (const root of this.roots) {
      if (!inside(root, absolute)) continue;
      if (fs.existsSync(absolute) || !holderExists(root, absolute))
        return undefined;
      return posix(join(".agents", relative(root, absolute)));
    }
    return undefined;
  }

  private add(
    path: string,
    kind: DanglingWrapper["kind"],
    target: string,
    container?: string,
  ): void {
    this.found.push({
      path,
      display: posix(relative(this.nativeRoot, path)),
      kind,
      target,
      ...(container ? { container } : {}),
    });
  }

  /** A link whose own target is a missing entry of this install's `.agents/`. */
  private checkLink(path: string, container?: string): void {
    let target: string;
    try {
      target = resolve(dirname(path), fs.readlinkSync(path));
    } catch {
      return;
    }
    const missing = this.missingTarget(target);
    // existsSync follows the link: a link that still resolves is not dangling.
    if (missing && !fs.existsSync(path))
      this.add(path, "link", missing, container);
  }

  /** A regular file that is a generated wrapper or a recorded fallback link. */
  private checkFile(path: string, container?: string): void {
    const source = this.ledger.recordedSource(path);
    if (source !== undefined) {
      const missing = this.missingTarget(source);
      if (missing) this.add(path, "link", missing, container);
      return;
    }
    let content: string;
    try {
      content = fs.readFileSync(path, "utf-8");
    } catch {
      return;
    }
    const ref = generatedWrapperWorkflow(content);
    if (!ref) return;
    const target = isAbsolute(ref)
      ? resolve(ref)
      : resolve(this.installRoot, ref);
    const missing = this.missingTarget(target);
    if (missing) this.add(path, "generated", missing, container);
  }

  private checkEntry(path: string, container?: string): void {
    let stat: fs.Stats;
    try {
      stat = fs.lstatSync(path);
    } catch {
      return;
    }
    if (stat.isSymbolicLink()) this.checkLink(path, container);
    else if (stat.isFile()) this.checkFile(path, container);
  }

  scan(surface: WrapperSurface): void {
    for (const entry of listEntries(surface.dir)) {
      const path = join(surface.dir, entry.name);
      if (surface.shape === "files") {
        if (entry.name.endsWith(surface.suffix ?? "")) this.checkEntry(path);
      } else if (entry.isSymbolicLink()) {
        this.checkLink(path);
      } else if (entry.isDirectory()) {
        this.checkEntry(join(path, "SKILL.md"), path);
      }
    }
  }
}

/**
 * The `.agents/workflows/<name>.md` reference of a generated workflow wrapper,
 * or `undefined` when `content` is not exactly one oma generated: any text
 * added, removed, or changed in the body makes the file the user's.
 */
export function generatedWrapperWorkflow(content: string): string | undefined {
  const text = content.replace(/\r\n/g, "\n");
  const frontmatter = text.match(FRONTMATTER_RE)?.[0];
  if (!frontmatter) return undefined;
  const body = text.slice(frontmatter.length).trim();
  for (const pattern of GENERATED_BODIES) {
    const groups = pattern.exec(body)?.groups;
    if (!groups?.name) continue;
    if (groups.heading !== undefined && groups.heading !== groups.name)
      return undefined;
    // A skill wrapper declares the workflow it routes to as its own name.
    const declared = /^name:[ \t]*(.+?)[ \t]*$/m.exec(frontmatter)?.[1];
    if (declared !== undefined && declared !== groups.name) return undefined;
    return groups.ref ?? `.agents/workflows/${groups.name}.md`;
  }
  return undefined;
}

function wrapperSurfaces(
  installRoot: string,
  nativeRoot: string,
): WrapperSurface[] {
  const surfaces = new Map<string, WrapperSurface>();
  // A global projection is only pruned from a persistent install source (not
  // a temp directory or linked worktree). Asked once: the answer runs git.
  let persistentSource: boolean | undefined;
  const add = (surface: WrapperSurface): void => {
    const dir = resolve(surface.dir);
    // HOME-scoped folders of a project install stay with the vendor selection.
    if (!inside(resolve(nativeRoot), dir)) return;
    if (!inside(resolve(installRoot), dir)) {
      persistentSource ??= canProjectSource(
        installRoot,
        nativeRoot,
        installRoot,
        true,
      );
      if (!persistentSource) return;
    }
    if (!surfaces.has(dir)) surfaces.set(dir, { ...surface, dir });
  };
  for (const cli of Object.keys(CLI_SKILLS_DIR) as CliTool[]) {
    add({ dir: vendorSkillsDir(cli, installRoot), shape: "skills" });
    // The project path too: a global install can still hold project-era links.
    add({
      dir: join(nativeRoot, CLI_SKILLS_DIR[cli].projectPath),
      shape: "skills",
    });
  }
  for (const dir of RETIRED_VENDOR_SKILL_DIRS)
    add({ dir: join(nativeRoot, dir), shape: "skills" });
  for (const { dir, suffix } of FILE_SURFACES)
    add({ dir: join(nativeRoot, dir), shape: "files", suffix });
  return [...surfaces.values()];
}

function defaultNativeRoot(installRoot: string): string {
  return safeGetInstallMode() === "global" ? homedir() : installRoot;
}

/**
 * List oma's dangling wrappers in every vendor folder, selected or not.
 * Read-only; never throws.
 */
export function findDanglingVendorWrappers(
  installRoot: string,
  nativeRoot: string = defaultNativeRoot(installRoot),
): DanglingWrapper[] {
  try {
    const scanner = new Scanner(installRoot, nativeRoot);
    for (const surface of wrapperSurfaces(installRoot, nativeRoot))
      scanner.scan(surface);
    return scanner.found.sort((a, b) => a.display.localeCompare(b.display));
  } catch {
    return [];
  }
}

/**
 * Remove every wrapper {@link findDanglingVendorWrappers} reports and return
 * the ones removed. Best-effort per entry: one that cannot be removed is left
 * for the next run (and for `oma doctor` to report).
 */
export function removeDanglingVendorWrappers(
  installRoot: string,
  nativeRoot: string = defaultNativeRoot(installRoot),
): DanglingWrapper[] {
  const removed: DanglingWrapper[] = [];
  const ledger = new WorkflowLinkLedger(installRoot);
  for (const wrapper of findDanglingVendorWrappers(installRoot, nativeRoot)) {
    try {
      // unlink, not rm: rmSync throws EISDIR on a Windows junction.
      fs.unlinkSync(wrapper.path);
    } catch {
      continue;
    }
    ledger.forget(wrapper.path);
    if (wrapper.container) {
      try {
        // Fails when the user keeps other files here; those stay.
        fs.rmdirSync(wrapper.container);
      } catch {}
    }
    removed.push(wrapper);
  }
  try {
    ledger.save();
  } catch {
    // A stale ledger entry never grants ownership of a new file.
  }
  return removed;
}
