import { z } from 'zod';

const ResourceFields = z.object({
  title: z.string().min(1, 'Title is required').max(200),
  description: z.string().max(1000).optional(),
  status: z.enum(['active', 'archived']),
});

// Defaults belong to creating only: `.partial()` keeps them, so an update would
// overwrite every field that the client left out.
export const CreateResourceSchema = ResourceFields.extend({
  status: ResourceFields.shape.status.default('active'),
});

export const UpdateResourceSchema = ResourceFields.partial();

export const ResourceQuerySchema = z.object({
  page: z.coerce.number().int().min(1).default(1),
  limit: z.coerce.number().int().min(1).max(100).default(20),
  search: z.string().optional(),
  status: ResourceFields.shape.status.optional(),
});

export type CreateResourceDto = z.infer<typeof CreateResourceSchema>;
export type UpdateResourceDto = z.infer<typeof UpdateResourceSchema>;
export type ResourceQueryDto = z.infer<typeof ResourceQuerySchema>;
