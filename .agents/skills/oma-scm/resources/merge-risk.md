# Large Merge Risk Triage

Trigger this step when merge scope is large by change footprint, not PR count.
A merge is large when any of these holds:
- combined changed files >= 150
- combined additions+deletions >= 3000 lines
- touching >= 3 high-churn/hotspot paths
- any candidate is HIGH risk

Use these signals:
- file overlap across PRs (same files)
- line-range overlap when available
- branch age and divergence from base
- hotspot files (high churn/recent edits)
- ownership spread (many authors/teams touching same area)
- semantic flags (API contract/interface/schema changes)

Risk level (the first line that fits decides):
- **HIGH**: two PRs change the same lines, an API/schema/interface breaks, or nobody clearly owns the code
- **MEDIUM**: the same files, high-churn files, several owning teams, a compatible API/schema change, or a branch older than 3 days or more than 50 commits behind
- **LOW**: none of these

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
- merge conflicts are present in release-critical paths or in paths with no clear owner (resolve ordinary conflicts as SKILL.md says under When it fails)
- history rewrite is required (`--force`, `reset --hard`, destructive restore/clean)
- required checks, required reviews, or CODEOWNERS conditions are not satisfied
- protected/main branch policy could be violated
- release-critical paths are involved and rollback plan is unclear

Additional confirmation triggers:
- the merge is HIGH risk
- batch failure repeated 2+ times
- merge queue is unavailable and manual direct-merge is requested

## Failure and rollback
- On batch failure, bisect once and retry with smaller batch.
- If the second attempt fails, stop and apply the authorization rules above.
- Never continue high-risk merges after repeated failures without explicit approval.
- For protected/main branches, prefer revert-based rollback over history rewrite.

## Cheap merge invariants

When `.agents/oma-config.yaml` declares `scm.merge_invariants`, a hook runs that check on the merged result right before `git merge`, `git push` or `gh pr merge`, and blocks the command when it fails. Run it again when the target branch has moved. A user-approved merge does not switch it off. To declare or debug one, read [merge-invariants.md](merge-invariants.md).
