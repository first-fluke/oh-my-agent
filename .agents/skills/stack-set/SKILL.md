---
name: stack-set
description: Auto-detect project tech stack and generate stack-specific references for domain skills
disable-model-invocation: true
metadata:
  oma-kind: workflow
---

- Follow `.agents/skills/_shared/core/execution-policy.md` for authorization, clarification, verification, and completion. Execute required steps on the selected path in dependency order; apply documented branch and skip conditions.
- **This workflow is slash-invoked only** (`/stack-set`). It is NOT triggered by keyword detection.
- **Detect BEFORE generating.** Never fabricate stack values that were not detected.
- This workflow executes inline (no subagent spawning).

---

# /stack-set: Stack Configuration Workflow

## Goal
Detect the project's tech stack, then generate language-specific references in the `stack/` directory of each domain skill.

---

## Step 1: Detect

Run `oma stack detect --json` from the project root. It reads the manifests of every folder and returns:

- `backend`, `frontend`, `mobile`: one entry per part, with its `path`, `language`, `framework`, `skill` (the skill whose `stack/` describes it), `from` (the files that gave the answer) and `details` (versions and libraries).
- `unsure`: folders without one clear answer, each with a `reason` and `candidates`.

If all four are empty, report that no manifest was found and ask which stack to set up.

---

## Step 2: Present and Resolve

Show every part with its values, and every `unsure` folder with its reason. Reuse what the user already specified. Ask only about:

- what is listed under `unsure`, or a value that stays unresolved and changes what gets generated
- which domains to set up, when more than one was found and the request does not say (`all / backend / frontend / mobile`, listing only those found)
- which part to describe, when two parts share a `skill`: one `stack/` holds one stack
- an overwrite outside the requested scope

Never drop a reported part silently. Once resolved, show the values together and generate within the authorized scope, without a separate approval for each domain.

---

## Step 3: Generate

Write into `.agents/skills/{skill}/stack/`, with `skill` taken from the part. For Angular that is `angular-developer` when the user installed that skill (OMA does not ship it), otherwise `oma-frontend`.

For each selected domain, follow the section of its generation spec that fits the detected stack:

| Domain | Generation spec |
|:---|:---|
| backend | `.agents/skills/oma-backend/resources/stack-generation.md` |
| frontend | `.agents/skills/oma-frontend/resources/stack-generation.md` (Angular, or React / Next.js / Vue / Svelte) |
| mobile | `.agents/skills/oma-mobile/resources/stack-generation.md` (Swift, Kotlin, or Flutter / React Native) |

The spec belongs to the domain's OMA skill even when the files are written elsewhere (an Angular project targeting `angular-developer` still follows the `oma-frontend` spec). If a spec file is absent, that skill is not installed: report it and skip the domain instead of generating from memory.

The command reports no module layout or code conventions. Before writing, read the files in `from` and what the spec asks you to take from the project. List `from` under `detected_from`.

---

## Step 4: Verify

Confirm generated files meet requirements. Verification commands must follow the execution policy: use detected non-emitting checks, and include build/compile/package commands only when explicitly requested. If no suitable non-emitting check is available, report that limitation instead of substituting a build.

Run the `Verify` section of each generation spec used in Step 3 and report which items passed.

---

## Constraints

- Do NOT modify `.agents/skills/{skill}/SKILL.md` (abstract interface is protected)
- Do NOT modify `resources/` common files under any skill
- Only create or modify files in the resolved skill's `stack/` directory
- If `stack/` already exists, preserve unrelated content; ask before overwriting only when replacement is outside the authorized scope
