---
name: docs
description: Documentation drift detection and sync via `oma-docs`. Verify mode finds broken refs in all repo markdown (default glob `**/*.md`), sync mode proposes patches for docs affected by a git diff, i18n mode surfaces stale translations, and lint mode checks CJK em-dash style plus wrong-language placeholders across all locales.
disable-model-invocation: true
---

- Follow `.agents/skills/_shared/core/execution-policy.md` for authorization, clarification, verification, and completion. Execute required steps on the selected path in dependency order; apply documented branch and skip conditions.
- **Sync is proposal-only unless edits are authorized.** Follow the execution policy: an explicit request to update the scoped docs authorizes those patches; otherwise present proposals and obtain authorization before applying.
- **Never modify `.agents/` definitions.** SSOT protection covers skills, workflows, rules, agents, and config, in all modes. Generated artifacts under `.agents/results/` and `.agents/state/` are not SSOT — never delete them to "restore" protection.
- **Follow the host-LLM contract** in `.agents/skills/oma-docs/SKILL.md`: the CLI emits structured data; this workflow performs natural-language synthesis, severity grouping, and patch drafting on top of the JSON output.

---

> **Vendor note:** This workflow executes inline (no subagent spawning). All vendors invoke `oma docs` directly.

---

## L1 Decision Events

Emit required L1 decisions by calling `oma state emit` directly, as documented in the `Emitting Decisions` section of `.agents/skills/_shared/runtime/event-spec.md`. `{sessionId}` is the ID that the caller passed; otherwise generate one for this run, in `YYYYMMDD-HHmmss` format.

---

## Step 1: Detect Mode

| Mode | Request | Command | Then |
|---|---|---|---|
| `verify` (default) | check, audit or validate docs | `oma docs verify --json` | Step 4, verify |
| `sync` | `sync`, "동기화", patch docs after a change, or a git range | `oma docs sync <range> --json` | Step 4, sync |
| `i18n` | stale or missing translations, "번역 드리프트" | `oma docs i18n --json` | give CRITICAL and HIGH pairs to `oma-translation` in diff-sync mode |
| `lint` | style of translated docs, em-dashes, wrong-language placeholders | `oma docs lint --json` | give the flagged sentences to `oma-translation` |

If the intent is ambiguous, ask once: check for drift (`verify`) or propose patches for a diff (`sync`)? Pass only the options the request calls for; options, outputs and exit codes are in `.agents/skills/oma-docs/resources/commands.md`.

---

## Step 2: Preflight

1. Confirm that `oma docs` runs (`command -v oma`, or `bun run oma --help` from source). If it is missing, print an install hint and stop; do not put manual searches in its place.
2. For `sync`, use the range the user gave. Without one the command reads the staged changes, then `HEAD~1..HEAD`; if neither has anything, ask for a range.

---

## Step 3: Run the Command

Run the command of the mode. `i18n` and `lint` only report: the CLI never edits a translation. Correct translations through `oma-translation` when the edits are authorized, otherwise report them as proposals, and never translate a whole set again.

---

## Step 4: Synthesize Findings

**verify.** Group the broken references: CRITICAL for `file` refs in entry documents (CLAUDE.md, top-level READMEs, install docs), HIGH for `script` refs under `docs/`, MEDIUM for `file` refs deeper in the docs, LOW for URL drift (`docs/generated/url-drift.json`). Suggest a concrete fix for each, files central to the project first. Write any summary from the JSON, never from earlier prose.

**sync.** For each candidate document, read it and the `git diff` of its `changedFiles`, and draft the smallest unified diff that corrects what the change made wrong. Apply patches inside the authorized scope; for an open choice, ask `[y] apply  [n] skip  [d] show diff  [s] show full proposal`. Before applying or skipping each patch, record the actual action and its authorization, bound to the document and the patch revision:

```bash
oma state emit "decision.made" '{"subject":"docs.sync-patch-approval","instanceId":"<doc path>@<patch revision>","decision":"<apply|skip>: <doc path>; <specific correction or skip reason>","rationale":"<existing scoped edit authorization or actual unresolved patch choice>","evidence":["<patch proposal/diff artifact path>"]}' --session-id {sessionId}
oma state verify --workflow docs --checkpoint sync-patch-approval --instance "<doc path>@<patch revision>" --session-id {sessionId}
```

Apply with `git apply` or by writing the document. After the batch, run `oma docs verify --json > /dev/null` once, which writes the reference index again.

---

## Step 5: Report

Report the mode, the counts (broken references by kind, or candidate documents, applied and skipped patches), the three most useful actions with `file:line`, `docs/generated/doc-refs.json` and, when present, `url-drift.json`, and every check that was skipped (no `lychee`, excluded secret-bearing files).
