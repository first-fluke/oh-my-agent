import * as p from "@clack/prompts";

/** The answer of a prompt, or a clean exit when the user cancelled it. */
export function answered<T>(
  answer: T,
  cleanup?: () => void,
): Exclude<T, symbol> {
  if (p.isCancel(answer)) {
    cleanup?.();
    p.cancel("Cancelled.");
    process.exit(0);
  }
  return answer as Exclude<T, symbol>;
}
