---
name: oma-docs
description: Check documentation references, sync docs to code changes, and
  detect translation drift. Use for documentation maintenance in a repository.
---

# Documentation maintenance

Keeps the docs in line with the repository through `oma docs`, and says what was not checked. The CLI only produces structured data and calls no model; you read the docs and the code, judge, and write. Do not invent CLI findings, and never call a vendor LLM API from the docs CLI.

## Steps
1. Take the mode, the paths or range, and the permission to edit from the request. Without a mode it is `verify`. Read only the section of that mode in `resources/commands.md`; it has the flags and output files.

   | Mode | Command | Result |
   |---|---|---|
   | `verify` | `oma docs verify --json` | references that do not resolve |
   | `sync` | `oma docs sync <range> --json` | candidate docs for a diff; you draft the patches |
   | `i18n` | `oma docs i18n --json` | drift between docs and translations, report only |
   | `lint` | `oma docs lint --json` | style of localized prose, report only |

2. The range of `sync` is the one that was requested. For the current tracked edits, run `oma docs sync HEAD --json`, which takes staged and unstaged changes together. For the latest change on a clean tree, use `HEAD~1..HEAD` when it exists. Before the first commit, look at the index and the working tree directly.
3. Check each proposed correction against the current code and the text around it. A review-only request ends with proposals. An edit request that is already authorized covers its corrections, without another approval per file; ask only about a material missing decision or new scope, and go on with independent work while you wait. In `/docs sync`, first record one decision for the whole run (`docs.sync-patch-approval`; Step 4 of the workflow has the command).
4. Apply the smallest correction. Corrections of a translation go through `../oma-translation/SKILL.md` and keep its language, terminology, and placeholders.
5. Run the affected checks again after the edits, and rebuild the reference index once after a batch of patches.
6. Report the findings with paths and evidence, the edits, the checks that did not run, and what still fails. A clean reference scan proves neither that the text is right nor that a translation is complete.

## Rules
- Changes stay within the assigned diff or acceptance criteria; `references/_shared/core/execution-policy.md` governs authorization and completion.
- Secret-bearing files (`.env*`, private keys, credentials) and their values stay out of patches and reports.
- Honor ignore blocks, `oma-docs: skip` in a file, and configured exclusions. A missing file that git ignores, such as the output of a run, counts as skipped, not as a broken reference.
- `verify` rewrites the index `docs/generated/doc-refs.json`; the optional URL scan writes `docs/generated/url-drift.json`. Git ignores both.
- The hook at the end of a workflow runs only when `docs.auto_verify` is enabled (off by default), and it is warn-only: broken references do not block the workflow.

## When it fails
- No CLI: say first that the automated check is not available, then inspect by hand anyway. List the markdown files in question, extract `[text](path)`, `![alt](path)`, and `href`/`src` targets, resolve each from the folder of its file, and report the paths that are missing. Skip http(s) URLs and name them as unverified. Label the result "manual inspection — `oma docs verify` did not run"; never present it as CLI output, and never make installing the CLI a prerequisite.
- No `lychee`, or an incomplete URL scan: report the core results and which URLs are unverified.
- `Nothing compared` or `Nothing checked`: no doc was read, so there is no result to report. Correct the path, or for i18n and lint set `docs.i18n` (`resources/commands.md`), and run again.
- One document cannot be parsed: record it as skipped and go on with the others.
- A patch does not apply: read the current text again and make the same authorized correction there.
- The index cannot be written: report it, and do not call the index or the check complete.

## Hand over
- Research in outside sources: `oma-search`. Translating a known text: `oma-translation`. Application code: its specialist.
- Moving decision or report files into the canonical layout is not a mode: `oma docs migrate`, only when asked for (`resources/commands.md`).