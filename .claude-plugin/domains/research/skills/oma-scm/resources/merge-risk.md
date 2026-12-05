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

- Run the invariant immediately before a supported merge command, not from a stale checkout. The hook prepares or resolves the current base/head combination and runs the command in a temporary candidate worktree with `OMA_SCM_MERGE_BASE` and `OMA_SCM_MERGE_HEAD` plus PR/base/head context when available.
- Prefer an existing hk check step (`hk_stage: "test"`) or an existing hk command (`hk_command: "hk check --step test --all"`). The guard runs `hk_stage` through `hk check --step <stage> --all --no-progress` in the temporary candidate worktree. A standalone `command` remains available for projects that do not use hk.
- Commands may use `<PR number or branch>`, `{{pr_number}}`, or `{{source_branch}}`; the guard substitutes the current PR number for PR merges and the push source ref for direct default-branch pushes. The same values are exported as `OMA_SCM_PR_NUMBER` and `OMA_SCM_PUSH_SRC` for scripts that prefer environment variables.
- Re-run validation whenever the target base changes after a prior check.
- File or directory non-overlap is not proof of semantic independence. An explicit waiver of rebase or a user-approved merge does not waive a declared invariant.
- An invalid declaration, failed check, merge conflict, unavailable base/head context, or inability to construct a candidate blocks the merge. An empty list is not a declaration and remains a no-op.

Supported hook paths are shell PreToolUse commands in Claude (`Bash`), Codex (`Bash`), Copilot (`Bash`), Cursor (`Shell`), Grok (`Bash`), Kimi (`Bash`), Kiro (`shell`), Qwen (`run_shell_command`), Antigravity (`run_command`), pi (bash `tool_call`), opencode (`tool.execute.before` bash), and Command Code (`shell_command` / `beforeToolCall`).

The guard recognizes environment-prefixed forms (`GIT_TRACE=1 git ...`, `GH_TOKEN=... gh ...`, and `env gh ...`) and `git -C <repo> ...`. It does not infer a destination or repository outside the parsed command; unsupported ambiguity fails closed when an invariant is declared.

The guard can parse `git merge`, fast-forward-safe direct `git push` to a detected/configured default branch, `gh pr merge`, and REST `gh api` merge endpoints shaped like `repos/{owner}/{repo}/pulls/{number}/merge`. It cannot prove the result for force-pushes, GraphQL merge mutations, `gh api graphql`, unknown PR/base/head resolution, MCP merge tools, GitHub web UI merges, queue/API merges outside the hook, or arbitrary merge endpoints. Those paths are unsupported bypasses and must not be described as universally enforced. In particular, an explicit rebase waiver or `--no-verify` is not a merge-invariant bypass.
