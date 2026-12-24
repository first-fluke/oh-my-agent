import { execFileSync } from "node:child_process";
import { isMap, isScalar, isSeq } from "yaml";
import { languageKey, type YamlEdit } from "./serena/project-yml.js";

/** Probe the project's installed SDK without invoking Flutter or downloading it. */
export function detectDartSdkVersion(cwd: string): string | undefined {
  try {
    const output = execFileSync("dart", ["--version"], {
      cwd,
      encoding: "utf8",
      timeout: 5_000,
      maxBuffer: 8192,
      stdio: ["ignore", "pipe", "ignore"],
    });
    // Serena's downloader uses the stable archive. Do not turn a dev/beta SDK
    // into a nonexistent stable download URL.
    return output.match(/Dart SDK version: (\d+\.\d+\.\d+) \(stable\)/)?.[1];
  } catch {
    return undefined;
  }
}

/**
 * Without a version Serena takes the default of the adapter (oma_dart.py), and
 * it analyzes every project under the workspace root. In monorepos this starts
 * unrelated analysis contexts before any file is opened. Its supported
 * initialization override limits analysis to the projects containing files
 * requested by the client. Explicit settings win.
 */
export function dartDefaults(
  cwd: string,
  detectVersion: (cwd: string) => string | undefined = detectDartSdkVersion,
): YamlEdit {
  return (doc) => {
    const languages = doc.get(languageKey(doc));
    if (
      !isSeq(languages) ||
      !languages.items.some((item) => isScalar(item) && item.value === "dart")
    )
      return false;

    const dart = ["ls_specific_settings", "dart"];
    const init = [...dart, "initializationOptions"];
    const parents = [["ls_specific_settings"], dart, init];
    const isEmpty = (node: unknown) =>
      node === undefined || (isScalar(node) && node.value === null);
    // Do not overwrite malformed/user-defined nodes or dereference aliases.
    if (
      parents
        .map((path) => doc.getIn(path, true))
        .some((node) => !isEmpty(node) && !isMap(node))
    )
      return false;

    const setMissing = (
      parent: string[],
      key: string,
      value: () => unknown,
    ) => {
      if (doc.hasIn([...parent, key])) return false;
      const wanted = value();
      if (wanted === undefined) return false;
      for (const path of parents.slice(0, parent.length))
        if (isEmpty(doc.getIn(path, true))) doc.setIn(path, doc.createNode({}));
      doc.setIn([...parent, key], wanted);
      return true;
    };
    return [
      setMissing(init, "onlyAnalyzeProjectsWithOpenFiles", () => true),
      setMissing(dart, "dart_sdk_version", () => detectVersion(cwd)),
    ].includes(true);
  };
}
