---
name: oma-image
description: Generate raster images or reference-guided variations through the
  OMA image CLI. Use for image assets or explicit vendor comparisons; pixel
  editing uses an editor.
---

# Image Agent - Multi-Vendor Image Router

## Scheduling

### Goal
Generate images and visual assets through authenticated multi-vendor routing while preserving prompt clarity, reference-guided regeneration, cost controls, and reproducible output manifests.

### Intent signature
- User asks to generate images, visual assets, illustrations, product photos, concept art, mockups, or AI art.
- Another skill needs shared image-generation infrastructure.
- User provides reference images for a new generated variation or asks for vendor comparison.

### When to use

- Generating images, visual assets, illustrations, product photos, concept art
- Comparing output between multiple image models for the same prompt
- Producing images from prompts within editor workflows (Claude Code, Codex, Antigravity)
- Other skills needing image generation infrastructure (shared invocation)
- Regenerating a new image that follows a supplied reference's subject, style, lighting, or composition

### When NOT to use

- Pixel-level editing, masking, inpainting, object removal, compositing, cropping, resizing, or format conversion -> out of scope; use an image editor or a tool that explicitly supports that operation.
- Generating videos or audio -> out of scope
- Inline vector art / SVG composition from structured data -> use a templating skill
- Simple asset resizing or format conversion -> use a dedicated image library

### Expected inputs
- Image prompt or creative brief
- Optional vendor, size, quality, count, output directory, and reference images
- A signed-in vendor: Codex, Antigravity (`agy`), or Pollinations

### Expected outputs
- Generated image files under `.agents/results/images/` or requested output directory
- `manifest.json` with prompt, vendor, model, and reproducibility metadata
- Vendor comparison outputs when `--vendor all` is used

### Dependencies
- `oma image generate`, and `oma image doctor`, which says for each vendor whether it is ready, what it can do, and what a picture costs
- `resources/prompt-tips.md`, and the `image:` section of `.agents/oma-config.yaml`

## Structural Flow

### Transitions
- If the subject or intended result cannot be inferred, clarify that missing input; otherwise proceed with reasonable defaults.
- If `--vendor all` is requested, require every requested vendor to be available.
- If the request is reference-guided regeneration and the selected vendor supports references, pass it automatically.
- When the vendor is chosen by the agent (not fixed by an explicit `--vendor`), record it with subject `image.route-selection` per `references/_shared/runtime/route-selection.md`: vendor/model, and the auth, reference-support, or cost fact that decided it.
- If the request requires pixel, mask, crop, resize, or format editing, stop before generation and name the unsupported operation and an appropriate editor route.
- If estimated cost exceeds guardrail, require confirmation unless bypassed.

### Failure and recovery
- If auth is missing, report what `oma image doctor` asks for.
- If the selected vendor cannot take the reference pictures, say which vendor can.
- If the Pollinations balance does not pay for the model (exit 4), name the cheaper models of the message.
- If local CLI is outdated, ask user to run `oma update`.
- If generation times out or is blocked, surface exit code and provider status.

### Exit
- Success: images and manifest exist in the output directory.
- Partial success: some vendors fail in comparison mode and failures are reported.
- Failure: no image is produced and the route/cost/auth/safety blocker is explicit.

## Logical Operations

### Canonical command path
1. Check that the request carries enough subject, setting, style, usage, and aspect-ratio signal; resolve gaps per Creative brief.
2. Classify a supplied image as a reference for a newly generated variation, or as a request for unsupported pixel/mask editing (stop per Transitions). Confirm reference paths are accessible.
3. Check vendor authentication, what the vendor can do, and what a picture costs:
   ```bash
   oma image doctor
   ```
4. Generate:
   ```bash
   oma image generate "<prompt>" --output json
   ```
   Add `--vendor`, `--size`, `--quality`, or `-n` only when the request calls for one; otherwise the user's `image:` settings apply. With reference images:
   ```bash
   oma image generate --reference "<absolute-path>" "<prompt>" --output json
   ```
5. Confirm the images and `manifest.json` exist in the output directory, run the checks in `resources/checklist.md`, and report the output paths; on failure, report the exit code and provider status. Where a size is only a hint, report the real size of the picture.

### Resource scope and effects
Reads attached or reference images. Creates image files and `manifest.json` under `.agents/results/images/` or the requested output directory. Runs the provider CLIs (Codex, `agy`), which call their own backends, and calls the Pollinations API. Uses provider auth and API keys. Provider APIs may be paid or rate-limited.

The `antigravity` vendor starts `agy` in the output folder with `--dangerously-skip-permissions`: every tool request of `agy` during that run, commands included, is approved without asking.

### Guardrails

1. **Resolve the brief**: use supplied details and reasonable creative defaults. Ask only when a missing choice materially changes the requested result. Do not require approval of an expanded prompt when generation is already authorized.
2. **One vendor per request**: `auto` takes the first ready vendor in the order codex, antigravity, pollinations, and goes on to the next one only when it fails. `--vendor all` runs every enabled vendor for a comparison and needs all of them ready. A vendor can pass the check and still fail: a signed-out `agy`, or Codex on the ChatGPT Free plan, which has no image generation.
3. **Cost guardrail**: confirm before executing runs whose estimated cost is ≥ `$0.20` (configurable). `--yes` / `OMA_IMAGE_YES=1` bypass. Choose generation from the requested outcome, not keyword presence. **Non-interactive contexts** (agents, CI — no TTY on stdin): the CLI cannot prompt, so a run at/over the threshold exits 1 with a message naming `--yes`. Use `--dry-run` to estimate cost. Reuse an existing budget authorization; otherwise confirm the additional spend before re-running with `-y`.
4. **Path safety**: output paths outside `$PWD` require `--allow-external-output`.
5. **Cancellable**: SIGINT/SIGTERM aborts in-flight provider calls and the orchestrator.
6. **Deterministic outputs**: every run writes `manifest.json` next to the images for reproducibility.
7. **Max `n` = 5**: wall-time bound.
8. **Exit codes align with `oma search fetch`** (0, 1, 2=safety, 3=not-found, 4=invalid-input, 5=auth-required, 6=timeout). A safety refusal ends the run; `auto` takes no other vendor then.

### Creative brief
Use the requested subject and constraints. Infer setting, style, lighting, and aspect ratio when unspecified; preserve explicit text and reference intent. Ask only for a material unresolved choice. Read `resources/prompt-tips.md` for an unfamiliar image category.

## References
- Flags, reference images, and output layout: `resources/invocation.md`
- Prompt tips: `resources/prompt-tips.md`
- Checklist (run before handoff): `resources/checklist.md`
- Context loading: `references/_shared/core/context-loading.md`

### Configuration

Project-specific settings: the `image:` section of `.agents/oma-config.yaml`, which `oma update` preserves. Write only the keys you change; the CLI has the defaults.
Env vars: `OMA_IMAGE_DEFAULT_VENDOR`, `OMA_IMAGE_DEFAULT_OUT`, `OMA_IMAGE_YES`, `POLLINATIONS_API_KEY`. Flags win over env vars, and env vars over the file.