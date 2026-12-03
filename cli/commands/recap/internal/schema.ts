import { z } from "zod";
import {
  type NormalizedEntry,
  NormalizedEntrySchema,
  type ToolName,
  toolNames,
} from "../../../io/conversation-parsers/types.js";

export {
  type NormalizedEntry,
  NormalizedEntrySchema,
  type ToolName,
  toolNames,
};

export const RecapOutputSchema = z.object({
  window: z.object({
    start: z.number(),
    end: z.number(),
  }),
  timezone: z.string(),
  entries: z.array(NormalizedEntrySchema),
  stats: z.object({
    totalPrompts: z.number(),
    byTool: z.record(z.enum(toolNames), z.number()),
    topProjects: z.array(
      z.object({
        name: z.string(),
        count: z.number(),
        duration: z.number().optional(),
      }),
    ),
  }),
});

export type RecapOutput = z.infer<typeof RecapOutputSchema>;
