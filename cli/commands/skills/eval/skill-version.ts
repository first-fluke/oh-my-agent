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
import { INSTALLED_SKILLS_DIR } from "../../../constants/index.js";
import { sha256Hex } from "../../../utils/hash.js";

const SKILL_FILE = "SKILL.md";
/** Every skill links to this folder as `../_shared/…`. */
const SHARED_DIR = "_shared";

/** One text of a skill with the files that its links lead to. */
export interface SkillVersion {
  id: string;
  /** SKILL.md; empty when the skill is not installed. */
  body: string;
  /** Path below the skills folder → file on disk. Empty for a bare text. */
  files: Map<string, string>;
  /** Changes with the text and with every file that an agent could open. */
  hash: string;
}

export function skillVersion(
  id: string,
  body: string,
  files: Map<string, string> = new Map(),
): SkillVersion {
  const contents = [...files]
    .filter(([path]) => path !== join(id, SKILL_FILE))
    .sort(([a], [b]) => a.localeCompare(b))
    .map(([path, file]) => `\n${path} ${sha256Hex(readFileSync(file))}`);
  return {
    id,
    body,
    files,
    hash: sha256Hex(body + contents.join("")).slice(0, 16),
  };
}

/** All files of `dir`, keyed by their place below the skills folder. */
function filesBelow(dir: string, place: string): Array<[string, string]> {
  if (!existsSync(dir)) return [];
  return readdirSync(dir, { recursive: true, encoding: "utf-8" })
    .map((path): [string, string] => [join(place, path), join(dir, path)])
    .filter(([, file]) => statSync(file).isFile());
}

/** The installed skill, or an empty text when there is none. */
export function loadSkill(id: string, workspace: string): SkillVersion {
  const skills = join(workspace, INSTALLED_SKILLS_DIR);
  const file = join(skills, id, SKILL_FILE);
  if (!existsSync(file)) return skillVersion(id, "");
  return skillVersion(
    id,
    readFileSync(file, "utf-8"),
    new Map([
      ...filesBelow(join(skills, SHARED_DIR), SHARED_DIR),
      ...filesBelow(join(skills, id), id),
    ]),
  );
}

/**
 * Another version of an installed skill. A file replaces SKILL.md and keeps the
 * other files; a folder brings its own.
 */
export function loadDraft(path: string, installed: SkillVersion): SkillVersion {
  const source = resolve(path);
  const isFolder = existsSync(source) && statSync(source).isDirectory();
  const file = isFolder ? join(source, SKILL_FILE) : source;
  if (!existsSync(file)) throw new Error(`--against: ${file} does not exist`);
  const { id, files } = installed;
  const kept = [...files].filter(
    ([place]) => !isFolder || !place.startsWith(join(id, "/")),
  );
  return skillVersion(
    id,
    readFileSync(file, "utf-8"),
    new Map([...kept, ...(isFolder ? filesBelow(source, id) : [])]),
  );
}

function replaceAll(text: string, names: Record<string, string>): string {
  return Object.entries(names).reduce(
    (result, [from, to]) => result.replaceAll(from, to),
    text,
  );
}

/** Whether the skill says `text` anywhere, in SKILL.md or beside it. */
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
 * loads it: the folder, then SKILL.md. `names` replaces words of the skill in
 * all of its files, so that a model cannot know them from an earlier version.
 */
export function placeSkill(
  skill: SkillVersion,
  runDir: string,
  names: Record<string, string> = {},
): string {
  const body = replaceAll(skill.body, names);
  if (skill.files.size === 0) return body;
  const skills = join(runDir, INSTALLED_SKILLS_DIR);
  for (const [place, file] of skill.files) {
    const target = join(skills, place);
    mkdirSync(dirname(target), { recursive: true });
    cpSync(file, target);
    const text = readFileSync(target, "utf-8");
    const renamed = replaceAll(text, names);
    if (renamed !== text) writeFileSync(target, renamed);
  }
  const folder = join(skills, skill.id);
  mkdirSync(folder, { recursive: true });
  writeFileSync(join(folder, SKILL_FILE), body);
  return `Base directory for this skill: ${folder}\n\n${body}`;
}
