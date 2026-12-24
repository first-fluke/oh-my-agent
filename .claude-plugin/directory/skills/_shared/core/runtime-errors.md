# Runtime Errors

Trouble of the run itself, whatever the domain.

## Rate limit or quota

**Symptoms**: `429`, `RESOURCE_EXHAUSTED`, `rate limit exceeded`

1. Identify the source. An expected rate-limit response from the application under review is a test result, not a quota failure of the agent's provider.
2. When the provider's quota is exhausted, stop the affected provider calls and record the unavailable checks; continue independent authorized work when possible.
3. Preserve injected session/task/run IDs and the claim path. Save progress and results under the configured memory base with the task/run-scoped names in `../runtime/memory-protocol.md`.
4. Use a valid claim status (`partial`, `blocked`, or `failed`) with the actual cause and unresolved work per `../runtime/result-contract.md`; do not invent a `quota_exceeded` status.

## Workflow state unavailable

State storage follows `../runtime/memory-protocol.md` and is independent of the code-intelligence provider.

1. Use the injected progress/result paths and session/task identity.
2. If a file operation fails, retry once when the failure may be transient.
3. Preserve the work in an authorized durable place. Report the failed path, the error, and where the work is to the coordinator. Do not silently redirect artifacts to `/tmp` or mark a missing result as completed.
4. For read-only tasks, return the result through the runtime's response channel as required by the dispatch contract.

## Repeated failures and scope

- When the same approach has failed three times, try a different one.
- When a missing fact, credential, device, or authority, or a repeated failure stops progress, save the current state and report `blocked` with what is needed in `unresolved`.
- Record an issue in another agent's domain in the result; do not modify it directly.
