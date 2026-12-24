---
name: video
description: Agent-native, key-optional video generation workflow that turns a brief into a finished MP4 — script → parallel asset generation (voice/visual/caption) → render-spec → HyperFrames compositor (MPT alternative) → QA loop → output + manifest
disable-model-invocation: true
---

- Follow `.agents/skills/_shared/core/execution-policy.md` for authorization, clarification, verification, and completion. Execute required steps on the selected path in dependency order; apply documented branch and skip conditions.
- **Key-optional by default.** The baseline uses no external API key: you write the script, oma-voice speaks, oma-image draws, and captions and HyperFrames are free. Never disable a key-free fallback to force a paid call, and never drop a requested paid path silently.
- **The determinism boundary is `render-spec.json` and the asset files.** Never edit assets or the render spec by hand after generation; re-run the stage that produced them.
- **A human records demos.** Never automate a login or capture credentials; URL query tokens stay masked.
- **The `oma video` CLI owns the pipeline.** This workflow owns the brief, the script, the QA loop and the decision checkpoints. Do not reimplement orchestration, provider selection or rendering.
- **Code intelligence and state are separate capabilities.** Follow `.agents/skills/_shared/core/code-intelligence.md` for configured tools and native fallback. Follow `.agents/skills/_shared/runtime/memory-protocol.md` for run tracking and result paths. Do not require an MCP memory tool or automatically install, initialize, or track a repository.
- **Read the oma-video skill BEFORE starting.** Read `.agents/skills/oma-video/SKILL.md` and follow its guardrails and execution protocol, including `resources/execution-protocol.md`. If the skill is not installed, stop and ask the user to run `oma install` first.

---

> **Vendor note:** This workflow executes inline. The script-authoring step (Step 3) is performed by the running agent itself — **the agent is the LLM key** (agent-as-key). A subagent may be spawned only for broad multi-scene research; the asset pipeline (Steps 4-7) runs through the `oma video` CLI, not through subagents.

---

## L1 Decision Events

Emit required L1 decisions by calling `oma state emit` directly, as documented in the `Emitting Decisions` section of `.agents/skills/_shared/runtime/event-spec.md`. `{sessionId}` is the ID that the caller passed; otherwise generate one for this run, in `YYYYMMDD-HHmmss` format.

Record **mode-selection** at Step 2. Record **cost-confirmation** at Step 4 only when the estimate reaches the guardrail or a paid-provider choice needs authorization. Emit and verify that decision before a non-dry run, paid rerun, or provider action; an under-guardrail default does not require a confirmation event.

---

## Step 1: Resolve Brief and Preflight

1. Take the brief from the request. If there is none, ask what the video is about and which mode it is (`shorts`, `explainer` or `demo`).
2. Run `oma video doctor --output json` before any work on assets. It only reports. Install what is missing before the run, never during it: `oma video doctor --install` for HyperFrames, `--install-mpt` for MPT, `--install-strudel` for music.
3. A blocker for the chosen mode, such as no compositor for `shorts` or `explainer`: report the remedy and stop. A missing optional provider (Pexels, Cap): say so and go on.
4. Record the brief, the mode and the doctor result in the run's memory file.

---

## Step 2: Confirm Mode and Plan

Infer the mode as "Decide and confirm" in `SKILL.md` says, then state the mode, aspect, locale, caption style, visual track, compositor and output name (`<mode>-<slug>.mp4`). Ask only what the execution policy still requires. For `demo`, say that a human performs the capture and get `--capture <path>` before you go on; with `--source web --url`, the URL is context only. A demo without `--polish` outputs the raw recording (`SKILL.md`, guardrail 5). Then record the choice:

```bash
oma state emit "decision.made" '{"subject":"video.mode-selection","instanceId":"<brief/script revision>","decision":"<resolved mode, aspect, source, and visual/compositor choices>","rationale":"<brief constraints and existing instruction or delegated choice>","evidence":["<brief or script artifact path>"]}' --session-id {sessionId}
oma state verify --workflow video --checkpoint mode-selection --instance "<brief/script revision>" --session-id {sessionId}
```

---

## Step 3: Author `script.json` (agent-as-key)

You are the script provider; do not call another LLM.

1. Write the script to a file as `.agents/skills/oma-video/resources/script-schema.md` says (a mismatch is exit 4), within 180 seconds and 40 scenes (`video.limits`). `shorts` opens with a hook. `explainer` takes its scenes from the README, code or data the user named and marks each as slide frame or image. `demo` puts narration and callouts over the recording. When the locale differs from the source language, translate with oma-translation; without it, keep the source text.
2. Plan without rendering:
   ```bash
   oma video generate "<brief>" --mode <mode> --script <file> --dry-run --output json
   ```
   `--script` is required: without it the CLI writes its own skeleton and yours is never used. Add `--aspect`, `--locale`, `--captions`, `--visual`, `--voice`, `--music`, `--duration`, `--compositor` and `--seed` as needed (values: execution protocol Step 0). **Without `--voice`, `video.default_voice` applies, `none` unless set, which makes a silent video: pass `--voice <profile>` for narration.**
3. Check scene count, durations and narration in the emitted `script.json`. If planning stops at the cost limit, keep its manifest; add `--yes` to the dry run only to finish the estimate.

---

## Step 4: Cost, then Assets

Read `cost.usd` and its providers in the planning manifest. When the estimate reaches `video.cost.guardrail_usd` (0.20 by default; `--max-usd` overrides it) or a paid provider needs authorization, show it, reuse authorization that covers the provider and the amount, and ask only for what is missing. Record the actual action before any provider call:

```bash
oma state emit "decision.made" '{"subject":"video.cost-confirmation","instanceId":"<script revision and provider plan>","decision":"<paid|limited|fallback|declined>: <providers, amount, and selected output scope>","rationale":"<estimate and existing authorization or actual decline/limitation>","evidence":["<planning manifest path>"]}' --session-id {sessionId}
oma state verify --workflow video --checkpoint cost-confirmation --instance "<script revision and provider plan>" --session-id {sessionId}
```

If the spend is declined, plan again with `--dry-run` on key-free providers, or stop. Below the limit, note the estimate and go on. A changed estimate or provider needs a new decision only when it needs new authorization. Pass `--yes` only for an authorized paid action. Do not author assets by hand.

```bash
oma video generate "<brief>" --mode <mode> [the flags of Step 3, without --dry-run] --output json
```

Report for voice, visuals and captions whether each took the real path or a fallback, with the warnings. A fallback is not a failure; a failed or invalid render is.

---

## Step 5: Check the Render Spec

Compare the realized cost and warnings with the plan, and settle any new authorization before a paid retry. Confirm that `render-spec.json` was written.

---

## Step 6: Composite

HyperFrames is the default; you write the composition:

1. `oma video compose <runDir> --output json`
2. Read `<runDir>/hyperframes/AUTHORING.md`, the `hyperframes` and `hyperframes-cli` references it lists, and `README.md` and the mode's guide in `.agents/skills/oma-video/resources/hyperframes-authoring/`.
3. Write `<runDir>/hyperframes/index.html`.
4. `oma video render <runDir> --output json` lints, renders, checks the video and updates the manifest. Repair every failure.

With `--compositor mpt` the CLI renders on its own. Do not pin or hand-install HyperFrames. Confirm that `<mode>-<slug>.mp4` exists, has a video stream and a positive duration.

---

## Step 7: QA Loop

Check the video against the brief and `.agents/skills/oma-video/resources/checklist.md`: length, narration, caption sync and legibility, the visual of each scene, aspect, branding and music. Re-run the smallest stage that owns a defect; never patch the output.

| Defect | Repair |
|---|---|
| Script, narration, scene count | Step 3 |
| Audio or timing; wrong or placeholder visual; caption sync or locale | Step 4, that track |
| Demo capture missing or incomplete | A new recording from the user |
| Layout, transition, crop | `index.html`, then `oma video render` (for `demo`, also `--polish`) |

To check reproducibility, `OMA_VIDEO_MOCK=1 oma video generate "<brief>" --mode <mode> --seed <n> --dry-run --output json` gives the same render spec and assets each time. Stop after three render attempts or ten minutes of recovery, report the diagnostics, and ask before you change the visual track, mode framing or compositor. Otherwise repeat until the checklist passes or the user accepts the result.

---

## Step 8: Report

Report the absolute MP4 path and its duration, the provider or fallback of each track, the final cost, the warnings and the command `oma video render <runDir>`. Record the same in the run's memory file. Errors and exit codes: execution protocol Step 8 and "On Error".
