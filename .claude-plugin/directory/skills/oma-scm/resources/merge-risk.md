# Large Merge Risk Triage

Trigger this step when merge scope is large by change footprint, not PR count.
A merge is large when any of these holds:
- combined changed files >= 150
- combined additions+deletions >= 3000 lines
- touching >= 3 high-churn/hotspot paths
- any candidate has `risk_score >= 60`

Use these signals:
- file overlap across PRs (same files)
- line-range overlap when available
- branch age and divergence from base
- hotspot files (high churn/recent edits)
- ownership spread (many authors/teams touching same area)
- semantic flags (API contract/interface/schema changes)

Risk score formula (0-100):

`risk_score = overlap(0-40) + divergence(0-20) + hotspot(0-15) + ownership(0-15) + semantic(0-10)`

Bucket thresholds:
- **LOW** (0-29): no overlap, low divergence, no semantic flags
- **MEDIUM** (30-59): partial overlap or moderate divergence
- **HIGH** (60-100): line overlap, repeated hotspot collisions, or semantic flags

Scoring guidance:
- `overlap`: 0 (none), 20 (same file only), 40 (same file + overlapping lines)
- `divergence`: 0 (<24h and <=10 commits behind), 10 (1-3 days or <=50 behind), 20 (>3 days or >50 behind)
- `hotspot`: 0 (stable), 8 (moderate churn), 15 (top churn paths touched)
- `ownership`: 0 (single owner/team), 8 (2-3 owners), 15 (cross-team and unclear ownership)
- `semantic`: 0 (none), 5 (minor contract touch), 10 (API/schema/interface breaking risk)

Data sources (preferred order):
1. PR metadata/diff from GitHub CLI or API
2. Line-overlap detection — compare diff hunk ranges across candidate branches (no dedicated tool required):
   ```bash
   # Resolve ONE common base for both candidate branches.
   COMMON_BASE=$(git merge-base <branch-a> <branch-b>)
   git diff -U0 "$COMMON_BASE" <branch-a> -- <file> | grep '^@@'
   git diff -U0 "$COMMON_BASE" <branch-b> -- <file> | grep '^@@'
   # Compare the "-start,count" ranges in this common original file.
   # A missing count means 1. Pure insertions (count=0) use the boundary
   # after start; compare insertion boundaries and edits touching them.
   # Do not compare "+start,count": each branch has different new-line offsets.
   ```
3. Merge simulation (GitHub mergeability/queue simulation when available)
4. Local git history for churn/hotspot and ownership hints

For large-scope merges, propose merge order as:
1. LOW in small batches
2. MEDIUM in smaller batches
3. HIGH one-by-one with explicit checkpoints

## Authorization for risky operations

**Precedence:** an explicit, unambiguous user instruction overrides this gate (same as `oma-scm` SKILL.md Guardrails) — if the user already told you exactly what to do, state what you are doing and proceed without re-confirming. The single exception that always warrants a heads-up is likely-secret material. The gate below applies when the risky condition was NOT explicitly requested by the user.

Stop and ask user confirmation if any of these are true:
- merge conflicts are present in release-critical paths or in paths with no clear owner (resolve ordinary conflicts per the SKILL.md recovery table)
- history rewrite is required (`--force`, `reset --hard`, destructive restore/clean)
- required checks, required reviews, or CODEOWNERS conditions are not satisfied
- protected/main branch policy could be violated
- release-critical paths are involved and rollback plan is unclear

Additional confirmation triggers:
- `risk_score >= 60`
- batch failure repeated 2+ times
- merge queue is unavailable and manual direct-merge is requested

## Failure and rollback
- On batch failure, bisect once and retry with smaller batch.
- If the second attempt fails, stop and apply the authorization rules above.
- Never continue high-risk merges after repeated failures without explicit approval.
- For protected/main branches, prefer revert-based rollback over history rewrite.

## Cheap merge invariants

`scm.merge_invariants` is a project-owned, fail-closed merge gate. Each declaration is intentionally small:

```yaml
scm:
  merge_invariants:
    - name: "project invariant"
      hk_stage: "test"
      base_branches: ["main"]
```

- Run the invariant immediately before a supported merge command, not from a stale checkout. The hook prepares or resolves the current base/head combination and runs the command in a temporary checkout-free candidate worktree (below) with `OMA_SCM_MERGE_BASE` and `OMA_SCM_MERGE_HEAD` plus PR/base/head context when available.
- Prefer an existing hk check step (`hk_stage: "test"`) or an existing hk command (`hk_command: "hk check --step test --all"`). The guard runs `hk_stage` through `hk check --step <stage> --all --no-progress` in the temporary candidate worktree. A standalone `command` remains available for projects that do not use hk.
- Commands may use `<PR number or branch>`, `{{pr_number}}`, or `{{source_branch}}`; the guard substitutes the current PR number for PR merges and the push source ref for direct default-branch pushes. The same values are exported as `OMA_SCM_PR_NUMBER` and `OMA_SCM_PUSH_SRC` for scripts that prefer environment variables.
- `command` and `hk_command` are POSIX shell. macOS and Linux run them through `/bin/sh`. Windows runs them through Git Bash (`bash.exe -c <command>`), never cmd.exe, resolved in this order: the `OMA_GIT_BASH` environment variable, the `scm.git_bash` setting, `where.exe bash` (the WSL `System32\bash.exe` launcher is skipped, and `Git\usr\bin\bash.exe` is upgraded to its `Git\bin\bash.exe` launcher so `git` is on PATH), then the known Git for Windows install locations. When none exists, the merge is blocked with `invariant command bash not found`, every searched location, and the setting key to fix it.
- Every evaluated invariant is observable. A pass emits one line, `[oma scm-guard] SCM merge invariant "<name>" passed: <expanded command> (exit 0)`, through the PreToolUse context channel: `systemMessage` (shown to the user) plus `hookSpecificOutput.additionalContext` (given to the model) for Claude, Codex, Qwen, and Command Code, and plain stdout for Kimi. Other hosts have no pre-tool context channel and stay silent. Every pass, failure, and block is also appended to `.agents/state/scm-merge-invariants.jsonl` (`at`, `invariant`, `base`, `command`, `exit`, `outcome`, `detail`, and `steps`: milliseconds per step, such as `pr lookup`, `fetch` or `pin (local objects)`, `merge-tree`, `candidate`, `invariant`, `cleanup`). A command without a declared, applicable invariant produces no line and no log entry.
- The candidate is checkout-free. `git merge-tree --write-tree` builds the merged tree from objects (a conflict blocks; Git 2.38+ is required), and the invariant runs in a `--no-checkout` temporary worktree whose HEAD is the base commit and whose index is the whole merged tree. Only the paths the invariant needs are written to disk: `candidate_paths` when declared (for example `candidate_paths: ["scripts"]`), else the directory of each repository file the `command` names (`bash scripts/pre-merge-check.sh …` writes `scripts/`), else the whole tree (always the whole tree for `hk_stage` and `hk_command`). Commands that inspect the merged tree read it through git: `OMA_SCM_CANDIDATE_TREE` is the merged tree id (`git show "$OMA_SCM_CANDIDATE_TREE:<path>"`, `git ls-tree -r`, `git diff "$OMA_SCM_MERGE_BASE" "$OMA_SCM_CANDIDATE_TREE"`), `git ls-files` / `git show :<path>` read the index, and `OMA_SCM_CANDIDATE_PATHS` lists the written pathspecs, one per line.
- The hook has already resolved, fetched, and merged the candidate, so an invariant script should read `OMA_SCM_MERGE_BASE`, `OMA_SCM_MERGE_HEAD`, and `OMA_SCM_CANDIDATE_TREE` when they are set instead of fetching and merging again. A script that fetches on its own spends the budget twice, and it may check a different snapshot than the one the hook pinned. For `gh pr merge`, the hook uses the base/head OIDs that `gh pr view` reports. When both are already commits in the local object store, it skips the fetch and creates no pinned refs. Otherwise it fetches them into `refs/oma/scm-invariant/{base,head}` and deletes those refs afterwards in one `git update-ref --stdin` transaction.
- The whole evaluation (PR lookup, fetch, candidate, invariant commands, cleanup) has a 20s budget, under the registered PreToolUse hook timeout of 26s or more (MiniMax stops hooks after 10s, so its budget is 6s), because a hook the host kills counts as a non-blocking error and the merge would run unchecked. Each step gets at most the time left. The invariant command may not use the last 3s (the cleanup reserve), so a timed-out invariant still leaves time to remove the candidate. A timed-out invariant is stopped with everything it started, so a Python checker or a loop cannot keep running and hold the candidate directory. On macOS and Linux the command runs in its own process group, and that group is killed. On Windows a timeout terminates only Git Bash's `bin\bash.exe` launcher, so the hook also stops the orphaned `usr\bin\bash.exe` child and its whole process tree (`taskkill /T`). A block caused by the budget or a timeout lists the time each step took. Running out, a timeout, a nonzero exit, a candidate construction failure, or a failure to remove the temporary worktree or pinned refs blocks the command. Any unexpected error while invariants are declared also blocks rather than failing open. Invariants whose `base_branches` do not include the merge base build no candidate at all.
- The committed `oma-hook.sh` wrapper skips every hook when it cannot find the `oma` CLI, except this gate: in a project whose `.agents/oma-config.yaml` declares `scm.merge_invariants`, a pre-tool shell command that runs `git merge`, `git push`, `gh pr merge`, or a `gh api …merge` endpoint is denied (exit 2 with the reason on stderr) until `oma` is installed or `OMA_BIN` points at it. The wrapper cannot run the invariant itself, so it denies these commands without checking the destination branch.
- Re-run validation whenever the target base changes after a prior check.
- File or directory non-overlap is not proof of semantic independence. An explicit waiver of rebase or a user-approved merge does not waive a declared invariant.
- An invalid declaration, failed check, merge conflict, unavailable base/head context, or inability to construct a candidate blocks the merge. An empty list is not a declaration and remains a no-op.

Supported hook paths are shell PreToolUse commands in Claude (`Bash`), Codex (`Bash`), Copilot (`Bash`), Cursor (`Shell`), Grok (`Bash`), Kimi (`Bash`), Kiro (`shell`), Qwen (`run_shell_command`), Antigravity (`run_command`), pi (bash `tool_call`), opencode (`tool.execute.before` on `bash` or `shell`), and Command Code (`shell_command` / `beforeToolCall`).

The guard recognizes environment-prefixed forms (`GIT_TRACE=1 git ...`, `GH_TOKEN=... gh ...`, and `env gh ...`) and `git -C <repo> ...`. It does not infer a destination or repository outside the parsed command; unsupported ambiguity fails closed when an invariant is declared.

The guard can parse `git merge`, fast-forward-safe direct `git push` to a detected/configured default branch, `gh pr merge`, and REST `gh api` merge endpoints shaped like `repos/{owner}/{repo}/pulls/{number}/merge`. A force push to the default branch is blocked (including `git push --force origin` while on it); a force push to any other branch, such as `--force-with-lease` after rebasing a feature branch, is not gated. It cannot prove the result for GraphQL merge mutations, `gh api graphql`, unknown PR/base/head resolution, MCP merge tools, GitHub web UI merges, queue/API merges outside the hook, or arbitrary merge endpoints. Those paths are unsupported bypasses and must not be described as universally enforced. In particular, an explicit rebase waiver or `--no-verify` is not a merge-invariant bypass.
