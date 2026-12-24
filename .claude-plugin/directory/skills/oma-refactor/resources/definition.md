# Refactoring - Rules in Detail

The workflow and the guardrails stand in `SKILL.md`; this document holds the details behind them.

## What must stay the same

- Preserve input and output, the meaning of public interfaces, and the meaning of side effects (records written, events emitted).
- Internal call order, private structure, and stack traces may change.
- Performance, log format, and serialization belong to the contract when a consumer depends on them (Hyrum's Law), for example through an SLA.

## When NOT to refactor

- Code about to be deleted or replaced
- Cold, low-churn stable code: touching it is pure risk
- Right before a release
- Without a safety net: build the net first
- A rewrite is right only when changing step by step costs more than the rewrite with its full re-verification, the feature freeze included.

## What points to a target

Code smells (duplication, long bodies, god classes, Feature Envy, Shotgun Surgery) and unit tests that need many mocks are signals that changes get more expensive, not defects. Self-admitted debt (SATD: `TODO`, `HACK`, and `FIXME` comments) is a signal too; do not let its tone set the priority.

## Subtraction first

Before restructuring, remove what nothing uses and collapse layers that add no decision: dead code, unused internal exports, retired flags, debug output; inline single-caller wrappers, single-implementation adapters/interfaces, and pass-through methods. Then restructure what remains. "Unused" is proven by a reference search across the repository; anything exported from a published package or read by external consumers is contract and follows the expand-contract route.

In what remains, derive values instead of synchronizing copies, narrow the scope of state (return over mutation, local over field, module over global), and route each repeated decision through one source.

## Provenance - why before remove

Code whose reason is unknown is not deleted or reshaped. Recover the reason from history first:

```bash
git log -L <start>,<end>:<path>
git log -S '<identifier>' --oneline -- <file or directory>
git blame -w -C -L <start>,<end> <path>
gh api repos/{owner}/{repo}/commits/<sha>/pulls
```

Always give `-S` a path. In a partial clone (`git config --get-regexp partialclonefilter` prints a line) Git downloads every old version that these commands read, commit by commit: name one file there, and leave out `-C`.

Read the linked PR description and review comments. Report recorded rationale (commit message, PR, review thread) separately from inference. If the reason stays unknown, keep the code, pin its behavior with a characterization test, and report the open question.

## Naming

A name tells the next reader the **role** and the **domain meaning**: `lastError`, `closestMatch`, `pendingJobs`. No metric checks this.

- Bad names: `data` (neither role nor meaning), `tmp` outside a short swap, `getUser` that also writes. A name that promises something else than the code does comes first.
- A variable that changes its role in the middle of a scope needs **Split Variable**, not a rename.
- Name functions for what they do, not how: a verb for a command, a noun or predicate for a query.
- Rename with an engine (LSP/IDE rename or a configured provider's semantic rename tool), never with find-replace, and verify it like any other step.

Comments in the touched scope:

- A comment that explains what the code does marks a naming or structure failure: rename, extract, or introduce a type until the comment is redundant, then delete it.
- Delete section banners, commented-out code, and comments justifying a workaround. Do not reword `TODO`, `HACK`, or `FIXME` comments.
- Keep only: license headers; short reasons for non-obvious behavior forced by external dependencies, platforms, or protocols; doc comments defining a public API contract; issue links for constraints code cannot express; formatter or justified lint directives; the entry-file split map (SKILL.md canonical workflow path step 8).
- When unsure, delete.

## Execution contexts

- **Greenfield**: refactoring is the third beat of TDD (Red -> Green -> Refactor); the net already exists.
- **Brownfield**: find a seam (a minimal mechanical change that enables testing) -> characterization tests that pin current behavior, bugs included -> restructure. Large scale: Strangler Fig, Branch by Abstraction, Sprout Method; the system stays working at every point. Decide per code fragment (coverage), not per project.
- **Stateful (data/API)**: git revert does not restore data. Use **Expand-Contract (parallel change)**: expand (old and new coexist) -> dual-write + backfill -> switch reads -> contract (remove old), with feature flags as the switch. For external consumers, a change of the published contract is an architecture decision: route it to `oma-architecture` (`resources/api-evolution.md`) for the ADR and the deprecation plan.
- **Internal (every consumer is in this repository)**: no parallel change. Migrate every caller and delete the old API in the same change; a compatibility shim left behind is an unfinished refactoring.
- **Team concurrency**: big renames collide with every open branch. Announce large refactorings, keep merge windows short, and register bulk mechanical commits in `.git-blame-ignore-revs`.
- **Regulated environments**: even behavior-preserving changes trigger re-verification or re-certification. Batching refactorings per release is right here, and only here.
