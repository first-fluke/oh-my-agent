import { type Document, isMap, isScalar, isSeq, parseDocument } from "yaml";

/** Changes a document and says whether it did. */
export type YamlEdit = (doc: Document) => boolean;

/** The text with the edits applied, or null when nothing changes or the YAML is broken. */
export function editYaml(yml: string, ...edits: YamlEdit[]): string | null {
  const doc = parseDocument(yml);
  if (doc.errors.length > 0 || (doc.contents && !isMap(doc.contents)))
    return null;
  if (!edits.map((edit) => edit(doc)).includes(true)) return null;
  // Write lists the way Serena does and leave long lines as they are.
  const text = doc.toString({ lineWidth: 0, indentSeq: false });
  return yml.includes("\r\n") ? text.replace(/\r?\n/g, "\r\n") : text;
}

/** Serena tools that belong to its memory/onboarding state plane. */
export const SERENA_STATE_TOOLS = [
  "write_memory",
  "read_memory",
  "list_memories",
  "delete_memory",
  "rename_memory",
  "edit_memory",
  "onboarding",
  "check_onboarding_performed",
];

const nameOf = (item: unknown) =>
  isScalar(item) ? String(item.value ?? "").toLowerCase() : undefined;

/** The language of a list entry: Serena has several servers for Python. */
const languageOf = (item: unknown) =>
  nameOf(item)?.replace(/^python_.*/, "python");

/** The key of the list Serena reads; it promotes `languages` when that is alone. */
export const languageKey = (doc: Document) =>
  doc.has("language_servers") ? "language_servers" : "languages";

export interface ReconcileLanguagesOptions {
  /**
   * Languages that may be REMOVED when absent from the derived ones: those OMA
   * can detect but did not find in the project. Everything else stays: entries
   * OMA has no detector for (bash, hand-added exotica) and entries the project
   * contains. Omit it to only add.
   */
  prunable?: Set<string>;
}

/**
 * Merge the derived languages into the project's list. The list is always
 * explicit and never empty, so Serena's own broad file scan does not run.
 */
export function mergeLanguages(
  languages: string[],
  { prunable }: ReconcileLanguagesOptions = {},
): YamlEdit {
  return (doc) => {
    if (languages.length === 0) return false;
    const list = doc.get(languageKey(doc), true);
    if (!isSeq(list) || list.items.length === 0) {
      doc.set(languageKey(doc), doc.createNode(languages));
      return true;
    }
    const derived = new Set(languages.map((name) => name.toLowerCase()));
    const kept = list.items.filter((item) => {
      const name = nameOf(item) ?? "";
      // OMA writes ty for Python; another server is the project's own choice.
      const language = name === "python_ty" ? "python" : name;
      return derived.has(language) || !prunable?.has(language);
    });
    const names = new Set(kept.map(languageOf));
    const added = languages.filter((name) => !names.has(name.toLowerCase()));
    if (kept.length === list.items.length && added.length === 0) return false;
    list.items = [...kept, ...added.map((name) => doc.createNode(name))];
    return true;
  };
}

/**
 * Use ty for Python. Serena does not tell Pyright, its `python`, where the
 * project's `.venv` is: uses across packages are missing without a sign, and
 * correct imports are reported as errors. A project that has another Python
 * server, or settings for Pyright, keeps its choice.
 */
export const preferTy: YamlEdit = (doc) => {
  const list = doc.get(languageKey(doc), true);
  if (!isSeq(list) || doc.getIn(["ls_specific_settings", "python"]))
    return false;
  const servers = list.items.filter((item) => languageOf(item) === "python");
  const [server] = servers;
  if (servers.length !== 1 || !isScalar(server) || nameOf(server) !== "python")
    return false;
  server.value = "python_ty";
  return true;
};

/** Serena ignores `languages` next to `language_servers`; do not let it differ. */
export const alignLanguages: YamlEdit = (doc) => {
  const { languages, language_servers: servers } = doc.toJS() ?? {};
  if (languages === undefined || !Array.isArray(servers)) return false;
  if (JSON.stringify(languages) === JSON.stringify(servers)) return false;
  doc.set("languages", doc.createNode(servers));
  return true;
};

/** Exclude Serena's state tools: OMA owns workflow and coordination state. */
export const excludeStateTools: YamlEdit = (doc) => {
  const list = doc.get("excluded_tools", true);
  if (!doc.get("excluded_tools") || (isSeq(list) && !list.items.length)) {
    doc.set("excluded_tools", SERENA_STATE_TOOLS);
    return true;
  }
  if (!isSeq(list)) return false;
  const names = new Set(list.items.map(nameOf));
  const missing = SERENA_STATE_TOOLS.filter((tool) => !names.has(tool));
  for (const tool of missing) list.add(doc.createNode(tool));
  return missing.length > 0;
};

/** Serena gives project files precedence over the launcher's interface. */
export const useRepl: YamlEdit = (doc) => {
  if (String(doc.get("agent_interface")).toLowerCase() !== "tools")
    return false;
  doc.set("agent_interface", "REPL");
  return true;
};
