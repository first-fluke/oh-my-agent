# Open-Ended Execution Protocol

For the **Open-ended** route of `oma-mode`: a goal too large, unfamiliar or uncertain for a narrower workflow or one upfront plan. Not for ordinary features, routine bug fixes or work with a settled plan; when Phase A shows the task is one of these, re-route under `oma-mode.md` Step 4.

## Phase A: Frame before changing behavior

1. Make every criterion in `session-oma-mode-{sessionId}.md` falsifiable: a concrete command, invariant or observable output that disproves completion. For an aspiration ("faster", "cleaner", "migrated"), fix a measurable baseline and target first.
2. List the blast radius: what is verified in the codebase and what is still a hypothesis, such as irreversibility of a data migration, public API or schema contracts, runtime assumptions, external dependencies.
3. Set the risky unknowns apart from routine work and find the smallest experiment that can cheaply invalidate the approach.

Record unknowns, constraints and baselines in the session file before Phase B.

## Phase B: Design the sequence

Design only the units needed to resolve the unknowns and reach the criteria, not a generic template.

1. **Riskiest unknowns first**: feasibility spikes, compatibility checks and data-shape validations before bulk edits.
2. **Build the verification harness first**: characterization tests, invariant scripts or baseline metrics before existing behavior changes, so every unit is judged by the same yardstick.
3. Split into atomic units that can land one by one: one clear outcome, bounded files, a non-emitting check that leaves the repository green, and a mode: **Skill** by default, `work` only across a seam and contract already proven.
4. Record each sequence decision, tested hypothesis and pivot in the session file. For a material boundary or architecture pivot also run `oma state emit "decision.made" '<json>' --session-id {sid}` (`Emitting Decisions` in `.agents/skills/_shared/runtime/event-spec.md` says what `{sid}` is); a failed emit blocks nothing.

Put the units into the task list in execution order (`oma-mode.md` Step 4), the Step 5 judgment last.

## Phase C: Execute with checkpoints

1. Run the riskiest unit or the harness first, through **Skill** (a read-only probe when nothing is edited).
2. When a unit disproves a hypothesis, stop the later units, record what was learned and the new sequence, extend the task list and go on. Never push bulk changes over a broken assumption.
3. Verify each unit before the next one that depends on it. Never split tightly coupled code between parallel owners.
4. After the last unit, or at a real blocker, go to `oma-mode.md` Step 5.

The Step 1 criteria may not be weakened or dropped by what you learn, and the attempt budgets, authorization boundaries and 5-iteration limit of `oma-mode.md` apply.
