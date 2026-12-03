import { z } from "zod";

export const toolNames = [
  "grok",
  "claude",
  "codex",
  "gemini",
  "qwen",
  "cursor",
  "antigravity",
] as const;

export type ToolName = (typeof toolNames)[number];

export const NormalizedEntrySchema = z.object({
  tool: z.enum(toolNames),
  timestamp: z.number(),
  project: z.string().optional(),
  prompt: z.string(),
  response: z.string().optional(),
  sessionId: z.string().optional(),
  metadata: z
    .object({
      gitBranch: z.string().optional(),
      tokensUsed: z.number().optional(),
      model: z.string().optional(),
    })
    .optional(),
});

export type NormalizedEntry = z.infer<typeof NormalizedEntrySchema>;
