---
title: "Guide: Bug Fixing"
sidebar_label: Bug Fixing
description: Structured seven-step debugging workflow with severity triage, escalation signals, source-backed diagnosis, and post-fix validation.
---

# Guide: Bug Fixing

## When to use the debug workflow

Use `/debug` to diagnose a specific bug. A plain request such as "find the root cause" loads the `oma-debug` skill through the skill hint, but only the slash command starts this workflow. The seven-step workflow includes severity triage, source-backed diagnosis, and post-fix validation.

The debug workflow supports all configured vendors. Steps 1-5 run inline. Step 6 (similar pattern scanning) may delegate to a `debug-investigator` subagent when the scan scope is broad (10+ files or multi-domain errors), followed by step 7’s memory record.

---

## Bug report template

When reporting a bug, provide as much of the following as possible. Each field helps the debug workflow narrow the search faster.

### Required fields

| Field | Description | Example |
|:------|:-----------|:--------|
| **Error message** | The exact error text or stack trace | `TypeError: Cannot read properties of undefined (reading 'id')` |
| **Steps to reproduce** | Ordered actions that trigger the bug | 1. Log in as admin. 2. Navigate to /users. 3. Click "Delete" on any user. |
| **Expected behavior** | What should happen | User is deleted and removed from the list. |
| **Actual behavior** | What actually happens | Page crashes with a white screen. |

### Optional fields (highly recommended)

<!-- oma-docs:ignore-start -->
| Field | Description | Example |
|:------|:-----------|:--------|
| **Environment** | Browser, OS, Node version, device | Chrome 124, macOS 15.3, Node 22.1 |
| **Frequency** | Always, sometimes, first-time only | Always reproducible |
| **Recent changes** | What changed before the bug appeared | Merged PR #142 (user deletion feature) |
| **Related code** | Files or functions you suspect | `src/api/users.ts`, `deleteUser()` |
| **Logs** | Server logs, console output | `[ERROR] UserService.delete: user.organizationId is undefined` |
| **Screenshots/recordings** | Visual evidence | Screenshot of the error screen |
<!-- oma-docs:ignore-end -->

The more context you provide upfront, the fewer back-and-forth questions the debug workflow needs.

---

## Severity triage (P0-P3)

Severity determines how the bug is handled and how quickly it should be fixed.

### P0: critical (immediate response)

**Definition:** Production is down, data is being lost or corrupted, security breach is active.

**Response expectation:** Drop everything. This is the only task until resolved.

**Examples:**
- Authentication system is bypassed; all users can access admin endpoints.
- Database migration corrupted the users table; accounts are inaccessible.
- Payment processing is double-charging customers.
- API endpoint returns other users' personal data.

**Debug approach:** Skip the full template. Provide the error message and any stack trace. The workflow starts immediately at Step 2 (Reproduce).

### P1: high (same session)

**Definition:** A core feature is broken for a significant number of users. Workaround may exist but is not acceptable long-term.

**Response expectation:** Fix within the current work session. Do not start new features until resolved.

**Examples:**
- Search returns no results for queries containing special characters.
- File upload fails for files larger than 5MB (limit should be 50MB).
- Mobile app crashes on launch for Android 14 devices.
- Password reset emails are not sent (email service integration broken).

**Debug approach:** Full seven-step loop. QA review recommended after fix.

### P2: medium (this sprint)

**Definition:** A feature works but with degraded behavior. Affects usability but not functionality.

**Response expectation:** Schedule for the current sprint. Fix before the next release.

**Examples:**
- Table sorting is case-sensitive ("apple" sorts after "Zebra").
- Dark mode has unreadable text in the settings panel.
- API response time for /users endpoint is 8 seconds (should be under 1s).
- Pagination shows "Page 1 of 0" when the list is empty.

**Debug approach:** Full seven-step loop. Include in QA regression suite.

### P3: low (backlog)

**Definition:** Cosmetic issue, edge case, or minor inconvenience.

**Response expectation:** Add to backlog. Fix when convenient, or batch with related changes.

**Examples:**
- Tooltip text has a typo: "Delet" instead of "Delete".
- Console warning about deprecated React lifecycle method.
- Footer alignment is off by 2 pixels on viewport widths between 768-800px.
- Loading spinner continues for 200ms after content is visible.

**Debug approach:** May not need the full debug loop. Direct fix with regression test is sufficient.

---

## The seven-step debug loop in detail {#the-seven-stage-debug-loop-in-detail}

The `/debug` workflow executes these steps in order. It uses the configured code-intelligence provider. Native search is only for paths outside the project or ignored paths when that provider is unavailable or times out.

```mermaid
flowchart LR
  s1["1 Collect"] --> s2["2 Reproduce"] --> s3["3 Diagnose"] --> s4["4 Propose fix"]
  s4 --> s5["5 Fix and regression test"] --> s6["6 Scan similar patterns"] --> s7["7 Document"]
```

### Step 1: collect error information

The workflow asks for (or receives from the user):
- Error message and stack trace
- Steps to reproduce
- Expected vs actual behavior
- Environment details

If an error message is already provided in the prompt, the workflow proceeds immediately to Step 2.

### Step 2: reproduce the bug

**Tools used:** the configured search and symbol tools, or native `rg` and scoped reads when configured tools are unavailable.

The goal is to locate the error in the codebase: find the exact line where the exception is thrown, the exact function that produces wrong output, or the exact condition that causes the unexpected behavior.

This step transforms a user-reported symptom ("the page crashes") into a codebase-level location (`src/api/users.ts:47, deleteUser() throws TypeError`).

### Step 3: diagnose root cause

**Tools used:** reference and symbol navigation when available, followed by targeted native reads when it is not.

The workflow traces backward from the error location to find the actual cause. It checks for these common root cause patterns:

| Pattern | What to Look For |
|:--------|:----------------|
| **Null/undefined access** | Missing null checks, optional chaining needed, uninitialized variables |
| **Race conditions** | Async operations completing out of order, missing await, shared mutable state |
| **Missing error handling** | try/catch absent, promise rejection unhandled, error boundary missing |
| **Wrong data types** | String where number expected, missing type coercion, incorrect schema |
| **Stale state** | React state not updating, cached values not invalidated, closure capturing old value |
| **Missing validation** | User input not sanitized, API request body not validated, boundary conditions unchecked |

Diagnose the root cause, not the symptom. If `user.id` is undefined, ask why user is undefined at this point in the execution path, not how to guard against undefined.

### Step 4: propose minimal fix

The workflow presents:
1. The identified root cause (with evidence from the code trace).
2. The proposed fix (changing only what is necessary).
3. An explanation of why this fixes the root cause, not just the symptom.

The workflow presents the proposal before editing. It waits for confirmation when the change is not already authorized by the request or execution policy; an existing authorization lets it continue without a second prompt.

**Minimal fix principle:** Change the fewest lines possible. Do not refactor, do not improve code style, do not add unrelated features. The fix should be reviewable in under 2 minutes.

### Step 5: apply fix and write regression test

Two actions happen in this step:

1. **Implement the fix**: The approved minimal change is applied.
2. **Write a regression test**: A test that:
   - Reproduces the original bug (the test must fail without the fix)
   - Verifies the fix works (the test must pass with the fix)
   - Prevents the same bug from recurring in future changes

The regression test is the most important output of the debug workflow. Without it, the same bug can be reintroduced by any future change.

### Step 6: scan for similar patterns

After the fix is applied, the workflow scans the entire codebase for the same pattern that caused the bug.

**Tools used:** the configured pattern search or a scoped native search with the pattern identified as the root cause.

For example, if the bug was caused by accessing `user.organization.id` without checking if `organization` is null, the scan looks for all other instances of `organization.id` access without null checks.

**Subagent delegation criteria:** The workflow spawns a `debug-investigator` subagent when:
- The error spans multiple domains (e.g., both frontend and backend affected).
- The similar pattern scan scope covers 10+ files.
- Deep dependency tracing is needed to fully diagnose the issue.

Vendor-specific spawn methods:

| Vendor | Spawn Method |
|:-------|:------------|
| Claude Code | Agent tool with `.claude/agents/debug-investigator.md` |
| Codex CLI | Model-mediated subagent request, results as JSON |
| Antigravity / Fallback | `oma agent spawn debug "scan prompt" {session_id} -w {workspace}` |

All similar vulnerable locations are reported. Confirmed instances are fixed as part of the same session.

### Step 7: document the bug

The workflow writes a memory file with:
- Symptom and root cause
- Fix applied and files changed
- Regression test location
- Similar patterns found across the codebase

---

## Prompt template for /debug

When triggering the debug workflow, you can provide a structured prompt:

```text
/debug

Error: TypeError: Cannot read properties of undefined (reading 'id')
Stack trace:
  at deleteUser (src/api/users.ts:47:23)
  at handleDelete (src/routes/users.ts:112:5)

Steps to reproduce:
1. Log in as admin
2. Navigate to /users
3. Click "Delete" on a user whose organization was deleted

Expected: User is deleted
Actual: 500 Internal Server Error

Environment: Node 22.1, PostgreSQL 16
```

**Why this structure works:**

- **Error + stack trace** allows Step 2 to immediately locate the code (`s.fs.search_for_pattern` with "deleteUser" finds the function; `s.lsp.find_symbol` pinpoints the exact location).
- **Steps to reproduce** with the specific trigger condition ("user whose organization was deleted") hints at the root cause (null foreign key).
- **Environment** eliminates version-specific red herrings.

For simpler bugs, a shorter prompt works:

```text
/debug The login page shows "Invalid credentials" even with correct password
```

The workflow will ask for additional details as needed.

---

## Escalation signals

These signals indicate the bug requires escalation beyond the standard debug loop:

### Signal 1: same fix attempted twice

If the workflow proposes a fix, applies it, and the same error recurs, the problem is deeper than the initial diagnosis. Reassess the cause. If alternatives merit testing and the existing recovery budget permits it, use the **Exploration Loop** in the active workflow (ultrawork, orchestrate, work):

- Generate 2-3 alternative hypotheses for the root cause.
- Isolate each experiment and preserve its baseline, evidence, and unrelated work.
- Select an approach that meets required behavior and comparable measurement criteria, then verify the integrated result.

### Signal 2: multi-domain root cause

The error in the frontend is caused by a backend change that is caused by a database schema migration. When the root cause crosses domain boundaries, escalate to `/work` or `/orchestrate` to involve the relevant domain agents.

**Example:** Frontend displays "undefined" for user name. Backend returns null for `user.display_name`. Database migration added the column but existing rows have NULL values. Fix requires: database migration (backfill), backend null handling, and frontend fallback display.

### Signal 3: missing reproduction environment

The bug only occurs in production, and you cannot reproduce it locally. Signals include:
- Environment-specific configuration differences.
- Race conditions that only manifest under production load.
- Third-party service behavior differences between staging and production.

**Action:** Gather production logs, request access to production monitoring, and consider adding instrumentation/logging before attempting a fix.

### Signal 4: test infrastructure failure

The regression test cannot be written because the test infrastructure is broken, missing, or inadequate.

**Action:** Fix the test infrastructure first (or use `oma install` to configure it), then return to the debug workflow. If an executable check is not applicable, record the reason in the result contract rather than inventing a passing check.

---

## Post-fix validation checklist

After applying the fix and regression test, verify:

- [ ] **Regression test fails without the fix**: Revert the fix temporarily and confirm the test catches the bug.
- [ ] **Regression test passes with the fix**: Apply the fix and confirm the test passes.
- [ ] **Relevant existing checks still pass**: Run the project checks that cover the changed behavior. Run a build only when the task explicitly requires one.
- [ ] **Similar patterns scanned**: Step 6 has been completed and all found instances are either fixed or documented.
- [ ] **Fix is minimal**: Only the necessary lines were changed. No unrelated refactoring was included.
- [ ] **Root cause documented**: The memory file records the symptom, root cause, fix applied, files changed, regression test location, and similar patterns found.

---

## Done criteria

The debug workflow is complete when:

1. The root cause is identified and documented (not just the symptom).
2. A minimal fix is applied under the task's authorization.
3. A regression test exists that fails without the fix and passes with it.
4. The codebase has been scanned for similar patterns, and all confirmed instances are addressed.
5. A bug report is recorded in memory with: symptom, root cause, fix applied, files changed, regression test location, and similar patterns found.
6. All existing tests continue to pass after the fix.

---

## Next steps

- The root cause crosses domains: [Multi-Agent Projects](./multi-agent-project.md)
- Record or resume the fix run: [Results and Resume](./agent-results-and-resume.md)
- Something in OMA itself failed: [Troubleshooting](./troubleshooting.md)
