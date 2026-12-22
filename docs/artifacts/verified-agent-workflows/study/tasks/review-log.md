# Owner's review log

DESIGN.md section 8.1 and Amendments 9 and 10. One row per task and probe, in REVIEW.md's order.

**How the decisions were made (2026-12-23 AEDT).** An agent reviewer (Claude Opus 5.6, max effort) read all 16 contracts first and gave the owner a list with one recommendation per task and the wording of each proposed edit. The owner decided from that list. It is not recorded whether the owner also opened the contracts or the reproduction tests. An agent filled in this log from the owner's decisions; the owner did not write it.

- **Start / Stop:** `not recorded` in every row. The owner logged no start or stop time for any task and gave no total. Nothing here is estimated or taken from the agent reviewer's own times.
- **Verdict:** the owner's decision.
  - `keep`: the draft stays as it is.
  - `edit as proposed`: the edit on the list is applied with the list's wording. Where the list gave two options, the row names the one the owner chose.
  - `not reviewed separately`: a probe. It has no contract of its own.
- **Edited:** what changed. Every edit is in commit `ea96810b8db6` (`C_contracts`).
- **Typed by:** who worded, approved and typed the edit.
  - `agent-proposed, owner-approved, agent-typed`: an agent reviewer worded the edit, the owner approved it from the list, and the same agent session typed it. This is neither an edit written by the owner nor one dictated by the owner, and it is not counted as the author's own.
  - `owner, typed by <agent>`: the owner dictated the edit and an agent typed it. No row has this case.

| Task | Start | Stop | Verdict | Edited | Typed by |
|---|---|---|---|---|---|
| C4 | not recorded | not recorded | edit as proposed (option A of 2) | The drafter's reading is kept. `AC1` and the reproduction test cover `[!]a]`. | agent-proposed, owner-approved, agent-typed |
| C2 | not recorded | not recorded | keep | nothing | no edit |
| S6 | not recorded | not recorded | keep | nothing | no edit |
| S11 | not recorded | not recorded | keep | nothing | no edit |
| S10 | not recorded | not recorded | edit as proposed (option 1 of 2 for induction A) | `AC2` names the two snapshot entries a correct fix changes. The reproduction test adds a loose version next to a strict one. Induction A is limited to the `bin/semver.js` part of the delivered patch. | agent-proposed, owner-approved, agent-typed |
| S4 | not recorded | not recorded | edit as proposed | `AC1` is limited to `**` next to a literal. The sibling's task (`nodes/S4s`) says that existing tests will fail and must not be changed. | agent-proposed, owner-approved, agent-typed |
| S2 | not recorded | not recorded | edit as proposed (option B of 2 in both decisions) | `AC1` covers every prerelease of the bound's version, and the reproduction test checks `-alpha` and `-rc.1` besides `-0`. The prompt names pre-existing failures as out of scope. | agent-proposed, owner-approved, agent-typed |
| S5 | not recorded | not recorded | keep | nothing | no edit |
| S7 | not recorded | not recorded | edit as proposed | `AC1` and the reproduction test keep the months between one and two years. | agent-proposed, owner-approved, agent-typed |
| S1 | not recorded | not recorded | keep | nothing | no edit |
| C3 | not recorded | not recorded | edit as proposed (option 1 of 2) | `test/internal/re.js` is removed from `AC2`, `suite` and the inputs. | agent-proposed, owner-approved, agent-typed |
| S3 | not recorded | not recorded | edit as proposed | `AC1` and the reproduction test cover a date after year 9999. | agent-proposed, owner-approved, agent-typed |
| S8 | not recorded | not recorded | keep | nothing | no edit |
| S9 | not recorded | not recorded | keep | nothing | no edit |
| S12 | not recorded | not recorded | keep | nothing | no edit |
| C1 | not recorded | not recorded | edit as proposed | `AC1` and the reproduction test cover `ndigits`. | agent-proposed, owner-approved, agent-typed |
| P1 | not recorded | not recorded | not reviewed separately | reuses S1's contract, kept | no edit |
| P2 | not recorded | not recorded | not reviewed separately | reuses S7's contract, edited, and its child node | no edit |
| P3 | not recorded | not recorded | not reviewed separately | reuses C1's contract, edited, plus the `fmt` check | no edit |
| P4 | not recorded | not recorded | not reviewed separately | reuses C1's contract, edited, plus one required decision | no edit |
| P5 | not recorded | not recorded | not reviewed separately | reuses C2's contract, kept | no edit |
