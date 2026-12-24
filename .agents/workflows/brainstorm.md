---
name: brainstorm
description: Design-first ideation workflow that explores user intent, clarifies constraints, proposes approaches, and produces an approved design document before planning
disable-model-invocation: true
---

- Follow `.agents/skills/_shared/core/execution-policy.md` for authorization, clarification, verification, and completion. Execute required steps on the selected path in dependency order; apply documented branch and skip conditions.
- **Do NOT write any code.** This workflow produces a design document, not implementation.
- Follow `.agents/skills/_shared/core/code-intelligence.md`: discover the configured provider’s tools; use native search only for paths outside this project or ignored paths when unavailable or timed out. Do not install a provider or track a repository automatically.
- Use native file tools and `.agents/skills/_shared/runtime/memory-protocol.md` for durable coordination state; code-intelligence memory tools are not required.

---

> **Vendor note:** This workflow runs in this session; the Step 5 reviewers are the only agents it starts. All vendors use their native code analysis and file tools.

---

## L1 Decision Events

Emit required L1 decisions by calling `oma state emit` directly, as documented in the `Emitting Decisions` section of `.agents/skills/_shared/runtime/event-spec.md`. `{sessionId}` is the ID that the caller passed; otherwise generate one for this run, in `YYYYMMDD-HHmmss` format.

---

## Step 1: Explore Project Context

Use MCP code analysis tools to understand the current codebase:
- Configured structure tools or scoped directory/file inspection for project structure and existing architecture.
- Configured symbol/pattern search or native search to identify relevant modules, patterns, and conventions.
- Summarize what exists and what the user's idea would affect.

---

## Step 2: Ask Clarifying Questions

Ask the user clarifying questions **one at a time**. Prefer multiple-choice options when possible.
For all clarification and approval questions in this workflow, follow `.agents/skills/_shared/core/clarification-protocol.md`: prefer an available asynchronous question tool, continue independent work, and wait for explicit answers before dependent approval steps.
Key areas to clarify:
- **Intent**: What problem are they solving? Who is the target user?
- **Scope**: Must-have vs nice-to-have features
- **Constraints**: Tech stack, timeline, existing integrations
- **Success criteria**: How will they know it's done?

Do NOT proceed to Step 3 until you have a clear understanding of the user's intent.

---

## Step 3: Propose Approaches

Present distinct viable approaches when a material choice remains unresolved.
Usually two or three are enough; do not invent alternatives solely to meet a
count or reopen a choice already settled by the user's request.

### Optional TRIZ-lite (contradiction problems only)

**Default: off.** If the core issue is a technical or UX tradeoff ("improving A worsens B"), draft approaches collapse into the same axis (only knob-turning: interval, TTL, debounce, log level), or the user asks for inventive / contradiction framing, load and follow:

`.agents/skills/oma-brainstorm/resources/triz-lite.md`

Use T1–T4 only to **seed** mechanistically different options, then present them with the brief format below. Skip TRIZ-lite for ordinary product exploration without a contradiction. Do not run full TRIZ, ARIZ, classical matrices, or fake numeric scores.

### Presentation order (mandatory)

**Prose briefs first → comparison matrix → recommendation.** Do not lead with a matrix-only dump.

For **each** approach, write a short choosable brief (enough to decide — not a full Step 4 design):

```markdown
## Approach {A|B|C} — {short name}
**Label:** tactical | structural
**One-liner:** {one sentence}

### What changes (user / system scenario)
- When the user {does X} → {what they see / what the system does}
- How this differs from today: {1–2 sentences}

### How it works (plain language)
- {3–5 short bullets on the mechanism — no file lists or code}

### What it solves vs leaves
- Solves: ...
- Intentionally leaves: ...
- Residual risks: ...

### Cost feel
- Effort: S | M | L
- Likely touch surface: {areas}
- Reversibility: low | medium | high

### Pros / Cons
- Pros: ...
- Cons: ...
```

Then:

```markdown
## Comparison at a glance
| Criterion | A | B | C |
|-----------|---|---|---|
| ... | ... | ... | ... |

## Recommendation
**{X}** — {scenario + tradeoff + why this option fits the goal and constraints}
Questions that help choose: {1–2 optional prompts for the user}
```

### Approach rules

- If useful, label the scope as `tactical` (localized change) or `structural` (boundary or system change); the label is not a quality ranking.
- Approaches must be **mechanistically distinct** when possible — not three intensities of the same knob.
- Recommend the option that satisfies the goal and actual constraints. Compare correctness, effort, deadline, reversibility, operational cost, and residual risk; a small durable change may be sufficient. Do not rank an option higher solely because its scope is structural.

Apply `.agents/skills/_shared/core/execution-policy.md`: proceed when the requested work or decision is already authorized; ask only for a material missing decision or new authorization.

Once the option is resolved from the user request, delegated choice, or a clarification, emit and verify the required option-selection decision. Record how the choice was authorized:

```bash
oma state emit "decision.made" '{"subject":"brainstorm.option-selection","instanceId":"<design topic and option revision>","decision":"<selected approach, mechanism, and scoped goal>","rationale":"<comparison evidence and existing instruction, delegated choice, or actual user selection>","evidence":["<option comparison or design artifact path>"]}' --session-id {sessionId}
oma state verify --workflow brainstorm --checkpoint option-selection --instance "<design topic and option revision>" --session-id {sessionId}
```

---

## Step 4: Present Design

Present the detailed design **section by section**:
- Architecture overview (components, data flow)
- Key interfaces and contracts
- Integration points with existing code
- Edge cases and error handling strategy

Invite feedback on material decisions; reuse existing authorization under the execution policy. Pause only sections that depend on missing information or new authorization.

---

## Step 5: Blind Review Round

Review the design before you save it. Skip this only for a trivially small design: one or two files and little at stake.

1. Choose the viewpoints that fit the scope and the risk, for example security, operations and the end user.
2. Give each viewpoint to a new reviewer (`qa-reviewer` or `architecture-reviewer`), started by the Dispatch Rule in `.agents/skills/_shared/core/vendor-detection.md`. The isolation contract in `.agents/workflows/ultrawork/resources/multi-review-protocol.md` applies, with the viewpoint in place of a guide section: the reviewer gets the design and the limits it has to meet, never this conversation, your reasons or the approvals. It reports gaps it can support and invents none to fill a list. If no reviewer can be started, check the viewpoints here one by one and say so.
3. Merge the findings. Repair what is critical before you save. For each of the rest, write down: now, later or not at all.
4. Look again at every point of Steps 2 to 4 where a concern was raised and the design went on anyway. Settle it on its merits (rules, users, architecture) or put the objection back.
5. Show the repaired design and what changed. Ask only about material decisions or authorization that are still open.

---

## Step 6: Save Design Document

Save the approved design:
1. Write the selected approach to `docs/decisions/<NNN>-<feature-name>.md` where `<NNN>` is the next zero-padded 3-digit number (`ls docs/decisions/ | grep -E '^[0-9]{3}-' | tail -1`). Run the listing immediately before writing and, if `<NNN>` is already taken, take max+1. Do not append `-design` to the filename; `design` names UI work. Preserve the actual approval status in the document.
2. Keep `docs/decisions/` versioned and update `docs/decisions/index.md`. Read existing `docs/plans/designs/` or `docs/design-docs/` as legacy fallback until migration, but write only to the canonical directory.
3. Record a short coordination summary with a link to the decision document. Run-specific critique reports belong in `.agents/results/`; promotion into `docs/` leaves the destination in the source report.

---

## Step 7: Transition to Planning

Inform the user that the design phase is complete and suggest:
> "Design approved. Run `/plan` to decompose this into actionable tasks."

The design document will be automatically loaded by the planning workflow as context.
