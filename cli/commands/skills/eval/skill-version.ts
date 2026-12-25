import {
  cpSync,
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";
import { AGENTS_DIR } from "../../../constants/paths.js";
import { sha256Hex } from "../../../utils/hash.js";

const SKILL_FILE = "SKILL.md";
const SKILLS = "skills";
const WORKFLOWS = "workflows";
/** Every skill links to this folder as `../_shared/…`. */
const SHARED = join(SKILLS, "_shared");
/** A workflow names files of all these folders. */
const WORKFLOW_FOLDERS = [SKILLS, WORKFLOWS, "agents", "rules"];

/** One text of a skill or workflow with the files that it leads to. */
export interface SkillVersion {
  id: string;
  /** SKILL.md or the page of the workflow; empty when neither is installed. */
  body: string;
  /** The place of this text below `.agents`. */
  page: string;
  /** Path below `.agents` → file on disk. Empty for a bare text. */
  files: Map<string, string>;
  /** Changes with the text and with every file that an agent could open. */
  hash: string;
}

export function skillVersion(
  id: string,
  body: string,
  files: Map<string, string> = new Map(),
  page = join(SKILLS, id, SKILL_FILE),
): SkillVersion {
  const contents = [...files]
    .filter(([path]) => path !== page)
    .sort(([a], [b]) => a.localeCompare(b))
    .map(([path, file]) => `\n${path} ${sha256Hex(readFileSync(file))}`);
  return {
    id,
    body,
    page,
    files,
    hash: sha256Hex(body + contents.join("")).slice(0, 16),
  };
}

export function isWorkflow(skill: SkillVersion): boolean {
  return dirname(skill.page) === WORKFLOWS;
}

/** All files of `dir`, keyed by their place below `.agents`. */
function filesBelow(dir: string, place: string): Array<[string, string]> {
  if (!existsSync(dir)) return [];
  return readdirSync(dir, { recursive: true, encoding: "utf-8" })
    .map((path): [string, string] => [join(place, path), join(dir, path)])
    .filter(([, file]) => statSync(file).isFile());
}

/**
 * The installed skill of this name, or else the workflow, or an empty text when
 * there is neither.
 */
export function loadSkill(id: string, workspace: string): SkillVersion {
  const root = join(workspace, AGENTS_DIR);
  const load = (page: string, folders: string[]) =>
    skillVersion(
      id,
      readFileSync(join(root, page), "utf-8"),
      new Map(
        folders.flatMap((folder) => filesBelow(join(root, folder), folder)),
      ),
      page,
    );
  const skill = join(SKILLS, id, SKILL_FILE);
  if (existsSync(join(root, skill)))
    return load(skill, [SHARED, dirname(skill)]);
  const workflow = join(WORKFLOWS, `${id}.md`);
  if (existsSync(join(root, workflow))) return load(workflow, WORKFLOW_FOLDERS);
  return skillVersion(id, "");
}

/**
 * Another version of an installed skill or workflow. A file replaces its text and
 * keeps the other files; the folder of a skill brings its own.
 */
export function loadDraft(path: string, installed: SkillVersion): SkillVersion {
  const source = resolve(path);
  const isFolder = existsSync(source) && statSync(source).isDirectory();
  if (isFolder && isWorkflow(installed))
    throw new Error("--against: a workflow is one file, not a folder");
  const file = isFolder ? join(source, SKILL_FILE) : source;
  if (!existsSync(file)) throw new Error(`--against: ${file} does not exist`);
  const { id, files, page } = installed;
  const folder = dirname(page);
  const kept = [...files].filter(
    ([place]) => !isFolder || !place.startsWith(join(folder, "/")),
  );
  return skillVersion(
    id,
    readFileSync(file, "utf-8"),
    new Map([...kept, ...(isFolder ? filesBelow(source, folder) : [])]),
    page,
  );
}

function replaceAll(text: string, names: Record<string, string>): string {
  return Object.entries(names).reduce(
    (result, [from, to]) => result.replaceAll(from, to),
    text,
  );
}

/** Whether the skill says `text` anywhere, in its page or beside it. */
export function skillMentions(skill: SkillVersion, text: string): boolean {
  return (
    skill.body.includes(text) ||
    [...skill.files.values()].some((file) =>
      readFileSync(file, "utf-8").includes(text),
    )
  );
}

/**
 * Lay the skill beside a run as a session finds it, and return the text that
 * loads it: the folder, then its page. `names` replaces words of the skill in
 * all of its files, so that a model cannot know them from an earlier version.
 */
export function placeSkill(
  skill: SkillVersion,
  runDir: string,
  names: Record<string, string> = {},
): string {
  const body = replaceAll(skill.body, names);
  if (skill.files.size === 0) return body;
  const root = join(runDir, AGENTS_DIR);
  for (const [place, file] of skill.files) {
    const target = join(root, place);
    mkdirSync(dirname(target), { recursive: true });
    cpSync(file, target);
    const text = readFileSync(target, "utf-8");
    const renamed = replaceAll(text, names);
    if (renamed !== text) writeFileSync(target, renamed);
  }
  const page = join(root, skill.page);
  mkdirSync(dirname(page), { recursive: true });
  writeFileSync(page, body);
  return `Base directory for this skill: ${dirname(page)}\n\n${body}`;
}
