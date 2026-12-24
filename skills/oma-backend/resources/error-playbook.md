# Backend Agent - Error Recovery Playbook

When you encounter a failure, find the matching scenario and follow the recovery steps.
Use the relevant recovery steps. If required information or authority is missing, pause the dependent action and continue independent work.

---

## Import / Module Not Found

**Symptoms**: Module/package not found errors

1. Check the import path: typo? wrong package name?
2. Verify the dependency exists in your package manifest
3. If missing: add it through the project's package manager when project conventions and the task scope justify it, and list it in the result; otherwise report it as "requires `<pm> add X`" instead of installing
4. If it's a local module: look at its outline with the configured code-intelligence provider
5. If the path changed: search for the class name to find the new location

---

## Test Failure

**Symptoms**: test runner returns FAILED, assertion errors

1. Read the full error output: which test, which assertion, expected vs actual
2. Locate the failing test by name and read its implementation
3. Determine: is the test wrong or is the implementation wrong?
   - Test expects old behavior → update test
   - Implementation has a bug → fix implementation
4. Run tests only when the user or the active workflow asked for test runs: the failing test with verbose output, after the fix also the affected regression tests, and a broader suite only when impact or project requirements justify it
5. Otherwise name the tests to run in your result
6. **After 3 failures**: Try a different approach. Record current attempt in progress and implement alternative

---

## Database Migration Error

**Symptoms**: Migration command fails, `IntegrityError`, duplicate column

1. Read the error; is it a conflict with existing migration?
2. Check the current migration state: applied revisions against the migration files
3. Inspect applied steps and partial changes first. In production or shared environments, prefer a reviewed forward fix. Roll back only in disposable development databases or with a tested, data-safe down migration; do not rewrite an already-applied migration.
4. If schema mismatch: compare model with actual DB schema
5. Mark a migration as applied (`prisma migrate resolve --applied <name>`) only after you compared its SQL with the real schema and they match: when you take over an existing database, or after a step that was finished by hand. **NEVER** do it just to get rid of an error (risk of data loss)

---

## Authentication / JWT Error

**Symptoms**: 401/403 responses, `InvalidTokenError`, `ExpiredSignatureError`

1. Check: is the secret key consistent between encode and decode?
2. Check: is the algorithm specified (`HS256` vs `RS256`)?
3. Check: is the token being sent in the correct header format? (`Bearer {token}`)
4. Check: is token expiry set correctly? (access: 15min, refresh: 7day)
5. Test with a manually created token to isolate the issue

---

## N+1 Query / Slow Response

**Symptoms**: API response > 500ms, many similar SQL queries in logs

1. Enable SQL logging on the database connection
2. Count queries for a single request
3. If N+1: add eager loading strategy appropriate for your ORM to the query
4. If slow single query: check indexes with `EXPLAIN ANALYZE` (it runs the statement: plain `EXPLAIN` for one that writes)
5. If still slow: consider caching with Redis

---

## Rate Limit / Quota Error (LLM runtime)

**Symptoms**: `429`, `RESOURCE_EXHAUSTED`, `rate limit exceeded` (any vendor runtime — Gemini, Claude, Codex, etc.)

1. Identify the source. An expected rate-limit response from the application under review is a test result, not an agent-provider quota failure.
2. For provider quota exhaustion, stop affected provider calls and record the unavailable checks; continue independent authorized work when possible.
3. Preserve injected session/task/run IDs and the claim path. Save progress/results under the configured memory base using the task/run-scoped names in `../references/_shared/runtime/memory-protocol.md`.
4. Use a valid claim status (`partial`, `blocked`, or `failed`) with the actual cause and unresolved work per `../references/_shared/runtime/result-contract.md`; do not invent a `quota_exceeded` status.

---

## Workflow State Unavailable

Follow `../references/_shared/runtime/memory-protocol.md`; state storage is independent of the code-intelligence provider.

1. Use the injected progress/result paths and session/task identity.
2. If a file operation fails, retry once when the failure may be transient.
3. Preserve work and report the failed path and error to the coordinator. Do not silently redirect artifacts to `/tmp` or mark a missing result as completed.
4. For read-only tasks, return the result through the runtime's response channel as required by the dispatch contract.

---

## General Principles

- **After 3 failures**: If same approach fails 3 times, must try a different method
- **Blocked**: If a missing fact or a repeated failure stops progress, save current state and report `blocked` with the cause in `unresolved`
- **Out of scope**: If you find issues in another agent's domain, only record in result; do not modify directly
