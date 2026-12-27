/** The first family of oma-code releases with the hook front end.
 * A new major or minor release must still understand this protocol.
 */
export function hasHookCommand(version: string): boolean {
  return /^0\.3\.(?:[4-9]|[1-9]\d+)$/.test(version);
}
