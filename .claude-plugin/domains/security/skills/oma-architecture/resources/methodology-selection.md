# Methodology Selection Guide

Choose the lightest method that fits the problem. Start with Diagnostic Mode while the problem is fuzzy. Take Recommendation Mode by default, and a heavier mode only when its conditions below hold. Finish with ADR Mode when a durable record is useful.

How to carry a mode out: `execution-protocol.md`, Step 4. Shape of the result: `output-templates.md`.

## 1. Diagnostic Mode

Use when:
- the complaint is vague
- the user feels pain but cannot name the architecture issue
- it is unclear whether the problem is architecture, planning, QA, or debugging

## 2. Recommendation Mode

Use when:
- the decision is concrete
- the user wants an architectural direction
- the analysis does not require formal quality-attribute scenarios

## 3. Design-Twice Mode

Use when:
- the decision is structural and likely to harden into the codebase
- the first obvious option may anchor the team too early
- interface, boundary, or decomposition choices are material

## 4. ATAM-style Mode

Use when:
- the user asks for architecture review, tradeoffs, risks, or quality attributes
- reliability, performance, modifiability, security, or operability are central
- scenario-based evaluation is needed

## 5. CBAM-style Mode

Use when:
- the user asks what to prioritize or invest in first
- the decision is economic or sequencing-oriented
- multiple architecture improvements compete for time and budget

## 6. ADR Mode

Use when:
- the analysis is done and the team needs a portable record
- a concise decision artifact is the deliverable

## Recommendation vs Design-Twice

Both modes compare options; the difference is where the discipline sits:

- **Recommendation Mode** starts from options that already exist or are obvious — the work is the comparison and the call.
- **Design-Twice Mode** exists to *generate* a genuinely different second design before comparing — use it when the obvious first option would anchor the team too early.

Litmus test: if you cannot name a materially different second decomposition, you are in Recommendation Mode.
