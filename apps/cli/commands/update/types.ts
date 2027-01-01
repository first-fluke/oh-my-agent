export type UpdateOptions = {
  force?: boolean;
  withNewSkills?: boolean;
  ci?: boolean;
  global?: boolean;
  yes?: boolean;
  /** Replace newer installed assets with this CLI's release (default: refuse). */
  allowDowngrade?: boolean;
  all?: boolean;
  vendor?: string;
  /** Named install bundle to re-apply (all | engineer | researcher | marketing). */
  preset?: string;
};
