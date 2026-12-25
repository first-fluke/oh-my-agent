import * as p from "@clack/prompts";
import { answered } from "../../../utils/prompt-answer.js";

export async function confirmCommits(branch: string): Promise<boolean> {
  return answered(
    await p.confirm({
      message: `Write these commits into ${branch}?`,
      initialValue: false,
    }),
  );
}
