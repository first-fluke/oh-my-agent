---
name: oma-refactor
description: Restructure existing code while preserving observable behavior. Use
  for targeted technical debt or hotspot work with characterization tests.
---

# Refactoring

Everyone who uses the code sees the same behavior as before, its bugs included. The goal is code that the next person understands faster; numbers only point the way.

## Before the first change
- Look at the code, not at the word "refactor". Changes of behavior that the request includes go on under the implementation skill or `oma-debug`, without another approval; this skill covers only the restructuring. Nothing there to restructure (missing or stub code): say so and add no behavior.
- May the tests run now and after each step? If the user, the project and the workflow leave it open, ask once. With a no, or nobody to answer, go on to the end without them and report each step as unverified.
- Tests that hold today's behavior are missing, weak or flaky: write or repair them first, as a step of their own.
- No target given: rank by complexity times changes with `oma code hotspots` (`resources/measurement.md`). Code that rarely changes or is about to go stays as it is.
- Measure with tools that are already installed (`lizard`, `radon`, the lint limits of the project). Installing or downloading one needs the user's word.
- `resources/definition.md`: what to remove first, how to find out why code exists before you remove it, names and comments, stored data and callers outside.

## Steps
- One named transformation per step, checked with tests that did not change. Tests stay frozen while production code changes, and the other way round.
- Rename with a semantic engine, not by text replacement: `references/_shared/core/code-intelligence.md`. The same edit in many places goes through a codemod that is already installed (`ast-grep`, `jscodeshift`); read its diff.
- Commit only when the user or the workflow asked for it: one `refactor:` commit per step, with no tests, fixes or features in it. Otherwise the changes stay in the working tree and the answer lists the steps.
- After a commit that renames or moves something in many files, add its hash to `.git-blame-ignore-revs` in a commit of its own. Only the hash that reaches the main branch counts: if the branch may still be squashed or rebased, the report says that the entry then needs the new hash.
- Abstract at the third use, not before.
- A step keeps failing: undo only its own edits, those of others stay. Note what has to change first, and do that first. If that leads into code that the request does not cover, stop there and report it.
- All callers are in this repository: move them and delete the old API in the same change, without a shim. Callers outside or stored data: expand, migrate, contract over several deployments, behind a flag.

## Hand over
- A bug found on the way: leave it in, note it, `oma-debug`.
- A new convention, pattern or module boundary: `oma-architecture`, for an ADR and a plan for the other modules, before any change.
- Schema and migrations: `oma-db`; this skill only plans the order. Splitting commits: `oma-scm`. Security or quality review: `oma-qa`.
- Speed as the goal is not refactoring.

## Report
Steps, complexity, size and coupling before and after, whether the code reads better now, and what you found but left alone. Better numbers with worse readability is a failure. Rankings and reports go to `.agents/results/refactor/*.md`; an agent started by a workflow writes to the path of `references/_shared/runtime/result-contract.md`.