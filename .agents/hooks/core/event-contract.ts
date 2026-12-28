/** Payload contracts shared by hook writers, CLI verification, and diagnostics. */
export function isEventRecord(
  value: unknown,
): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

export function isNonblankEventText(value: unknown): value is string {
  return typeof value === "string" && value.trim().length > 0;
}

/** Opaque, versioned sharing identity. Never a path or a remote URL. */
export interface HandoffScope {
  version: 1;
  profile: string;
  repo: string;
  work: string;
  branch: string;
  writer: string;
}

export function isHandoffScope(value: unknown): value is HandoffScope {
  return (
    isEventRecord(value) &&
    Object.keys(value).length === 6 &&
    value.version === 1 &&
    typeof value.profile === "string" &&
    /^(0|[1-9][0-9]{0,9})$/.test(value.profile) &&
    ["repo", "work", "branch", "writer"].every(
      (key) =>
        typeof value[key] === "string" && /^[a-f0-9]{32}$/.test(value[key]),
    )
  );
}

export const HANDOFF_KINDS = new Set([
  "work.checkpoint",
  "attempt.failed",
  "decision.made",
  "blocker.raised",
]);

export function validateEventPayload(kind: string, payload: unknown): string[] {
  const errors: string[] = [];
  const fields =
    kind === "decision.made"
      ? ["subject", "decision", "rationale"]
      : kind === "blocker.raised"
        ? ["summary"]
        : kind === "skill.routed"
          ? ["skill", "source", "stage"]
          : [];
  const record = isEventRecord(payload) ? payload : undefined;
  if (kind === "attempt.failed") fields.push("cause", "evidence", "resolution");
  if (kind === "work.checkpoint") {
    if (record?.closed !== undefined && typeof record.closed !== "boolean")
      errors.push("payload.closed must be a boolean");
    fields.push("fingerprint", "base", "verification", "next");
    for (const key of ["staged", "unstaged", "untracked"]) {
      const count = record?.[key];
      if (
        typeof count !== "number" ||
        !Number.isSafeInteger(count) ||
        count < 0
      )
        errors.push(`payload.${key} must be a nonnegative integer`);
    }
  }
  if (payload !== undefined && !record)
    errors.push("payload must be an object");
  for (const field of fields) {
    if (!isNonblankEventText(record?.[field])) {
      errors.push(`payload.${field} must be a nonblank string`);
    }
  }
  if (
    kind === "session.ended" &&
    record?.status !== "completed" &&
    record?.status !== "failed"
  ) {
    errors.push("payload.status must be completed or failed");
  }
  if (
    (kind === "gate.passed" || kind === "gate.failed") &&
    record &&
    ["head", "dirty", "treeHash"].some((field) => Object.hasOwn(record, field))
  ) {
    // Historical gate events omit fingerprints; new fingerprints are complete.
    for (const field of ["head", "treeHash"]) {
      if (record[field] !== null && typeof record[field] !== "string") {
        errors.push(`payload.${field} must be a string or null`);
      }
    }
    if (typeof record.dirty !== "boolean") {
      errors.push("payload.dirty must be a boolean");
    }
  }
  if (
    record?.instanceId !== undefined &&
    !isNonblankEventText(record.instanceId)
  ) {
    errors.push("payload.instanceId must be a nonblank string");
  }
  return errors;
}

export function validateEventEnvelope(value: unknown): string[] {
  if (!isEventRecord(value)) return ["event must be an object"];
  const errors: string[] = [];
  for (const field of ["eventId", "ts", "sid", "kind"]) {
    if (!isNonblankEventText(value[field])) {
      errors.push(`${field} must be a nonblank string`);
    }
  }
  if (isNonblankEventText(value.ts) && !Number.isFinite(Date.parse(value.ts))) {
    errors.push("ts must be a valid timestamp");
  }
  if (!Number.isInteger(value.writerPid))
    errors.push("writerPid must be an integer");
  if (value.handoff !== undefined && !isHandoffScope(value.handoff))
    errors.push("invalid handoff scope");
  if (typeof value.kind === "string") {
    errors.push(...validateEventPayload(value.kind, value.payload));
  }
  return errors;
}
