/** Bind installed definitions without moving project output or state references. */
export function bindDefinitionPaths(
  content: string,
  definitionsRoot: string,
): string {
  return content.replace(
    /\.agents\/(?=(?:skills|workflows|rules|agents|config|hooks|protocols)\/|oma-config\.|mcp\.json)/g,
    () => `${definitionsRoot}/`,
  );
}

/** The reverse: an installed text with the paths that its source has. */
export function unbindDefinitionPaths(
  content: string,
  definitionsRoot: string,
): string {
  return content.replaceAll(`${definitionsRoot}/`, ".agents/");
}
