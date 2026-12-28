---
name: oma-scm
description: Manage Git branches, merges, conflicts, commits, and release
  baselines. Use for repository history and change-management operations.
---

# Git and configuration management

Runs Git operations inside the requested scope, with commits that can be traced and history that can be recovered. `references/_shared/core/execution-policy.md` governs authorization and verification.

## Steps
1. Look at the branch, the upstream, the changes that are there, and the recent conventions:
   ```bash
   git status -sb
   git diff --staged
   git diff
   git log --oneline -5
   ```
   Governance, worktrees, releases and history operations follow `resources/cm-operations.md`. For a large merge, read `resources/merge-risk.md` before you choose the order or a way back.
2. Choose the commits by the rules under Grouping. Read `resources/conventional-commits.md` for message syntax, types, footers, co-author policy and branch names; the hooks and the config of the repository set the limits.
3. Show the message. Stage explicit paths, read the staged diff, and commit with the message file:
   ```bash
   git add -- <specific-files>
   git diff --cached --check
   git diff --cached
   git commit -F <message-file>
   ```
4. Look at the new commit and at what is left in the worktree. A request to commit ends here; push or open a PR only when that was requested or the workflow requires it.
5. Report the commits and refs, the checks, and what is not done. A failed commit, a rejected push, or an unresolved conflict is not completion.

## Grouping
- An explicit instruction of the user on grouping wins.
- Otherwise the logic decides: one logical change is one commit, even across code, tests, and docs; independent changes are split by feature.
- The number of files is only a tiebreaker (at most five files lean single).

## Guardrails
1. Explicit, unambiguous user instructions take precedence over SCM defaults, including commit grouping and direct default-branch pushes. Existing authorization persists; do not ask for it again. Likely-secret material still requires stopping before staging.
2. Stage explicit paths. Do not use `git add -A` or `git add .` without explicit authorization, and never include credentials or secret files.
3. Do not rewrite shared history without explicit authorization. For an authorized rewrite, use `--force-with-lease`, never plain `--force`.
4. Read the staged diff before an amend. Unpushed commits may be amended or reorganized within the requested scope; pushed commits are shared history.
5. User-facing responses follow the configured language; commit messages, branch names, and PR titles/bodies stay in English.
6. Do not commit while subagents are editing the working tree: a pre-commit hook that stashes unstaged changes can discard their edits. Wait for them or stop them first. The SCM guard refuses the commit while a subagent of the session is open; prefix the commit with `OMA_SCM_ALLOW_BUSY=1` only after the user confirms those agents are not editing this tree.

## Push and PR safety (only when requested)
- Confirm the branch, upstream, and ahead/behind state before pushing.
- If `scm.require_pr_for_default_branch` is true, use a topic branch and PR for default-branch changes, unless the user explicitly requested a direct push.
- If `scm.merge_invariants` declares applicable base branches, run the cheap project-declared invariant against the current proposed merge result immediately before merge or supported default-branch push. Do not accept a stale checkout or path non-overlap as semantic independence.
- If the target base changes after validation, re-run the invariant against the current proposed combination before merge. A waiver of rebase or an explicit merge/rebase instruction does not waive this invariant.
- If a declared invariant fails or cannot evaluate the proposed result, block the merge or direct push. Unsupported merge APIs and tool paths do not provide universal enforcement. Declaring an invariant, or finding out why the check blocks: `resources/merge-invariants.md`.
- Keep the repository's required hooks/checks. A failure requires repair or an accurate partial result, not an assertion of success.
- Verify that the requested commits reached the intended remote branch.

## Amend, fixup, autosquash
Find out whether the target commit is shared: `git log --oneline @{u}..HEAD` when there is an upstream. A missing upstream does not prove that a commit is unshared, so inspect the remote refs then. Keep unrelated staged changes out of the operation.

## When it fails
- Unrelated files are dirty or staged: keep them outside the requested commit; never silently absorb them into an amend.
- A hook rejects the message: repair the message or the actual defect as the hook asks; do not bypass it.
- The push is non-fast-forward: fetch, inspect the divergence, and integrate locally; do not retry with force.
- Changes conflict: preserve both intents, resolve, and run the affected checks before you call it complete.
- The proposed diff holds a likely secret: stop before staging and name the path without showing the value. No credential value goes into a message or a report.

## Hand over
- CODEOWNERS: `resources/codeowners-playbook.md`. Risk of a repository at onboarding: `resources/onboarding-risk-signals.md`. Release markers and baseline comparisons: `../oma-observability/SKILL.md` §Integrations.
- Application code: its specialist. Requirements: `oma-pm`. Security or test review: `oma-qa`.