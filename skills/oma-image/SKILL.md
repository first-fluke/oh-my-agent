---
name: oma-image
description: Generate raster images, reference-guided variations, or one
  described change to a picture through the OMA image CLI. Use for image assets
  or vendor comparisons; masks, crops, and resizing use an editor.
---

# Image Agent - Multi-Vendor Image Router

## Scheduling

### Goal
Generate images and visual assets, and change one thing in an existing picture, through authenticated multi-vendor routing while preserving prompt clarity, reference-guided regeneration, cost controls, and reproducible output manifests.

### Intent signature
- User asks to generate images, visual assets, illustrations, product photos, concept art, mockups, or AI art.
- Another skill needs shared image-generation infrastructure.
- User provides reference images for a new generated variation or asks for vendor comparison.
- User asks to change something in an existing picture: a word, a color, an object, the background.

### When to use

- Generating images, visual assets, illustrations, product photos, concept art
- Comparing output between multiple image models for the same prompt
- Producing images from prompts within editor workflows (Claude Code, Codex, Antigravity)
- Other skills needing image generation infrastructure (shared invocation)
- Regenerating a new image that follows a supplied reference's subject, style, lighting, or composition
- Changing one thing in an existing picture and keeping the rest

### When NOT to use

- Masks, compositing, cropping, resizing, format conversion, or a change that must leave every other pixel as it is -> use an image editor or library
- Generating videos or audio -> out of scope
- Inline vector art / SVG composition from structured data -> use a templating skill

### Expected inputs
- Image prompt or creative brief; for an edit, the picture and the change
- Optional vendor, size, quality, count, output directory, and reference images
- A signed-in vendor: Codex, Antigravity (`agy`), or Pollinations

### Expected outputs
- Generated image files under `.agents/results/images/` or requested output directory
- A manifest with prompt, vendor, model, and reproducibility metadata: `manifest.json`, or `manifest-2.json` and so on in a folder that has one
- Vendor comparison outputs when `--vendor all` is used

### Dependencies
- `oma image generate`, `oma image edit`, and `oma image doctor`, which says for each vendor whether it is ready, what it can do, and what a picture costs
- `resources/prompt-tips.md`, and the `image:` section of `.agents/oma-config.yaml`

## Structural Flow

### Transitions
- If the subject or intended result cannot be inferred, clarify that missing input; otherwise proceed with reasonable defaults.
- If `--vendor all` is requested, require every requested vendor to be available.
- If the request is reference-guided regeneration and the selected vendor supports references, pass it automatically.
- When the vendor is chosen by the agent (not fixed by an explicit `--vendor`), record it with subject `image.route-selection` per `references/_shared/runtime/route-selection.md`: vendor/model, and the auth, reference-support, or cost fact that decided it.
- If the request is to change an existing picture, use `oma image edit`. If it needs a mask, a crop, a resize, a format conversion, or untouched pixels, stop before generation and name the unsupported operation and an appropriate editor route.
- If estimated cost exceeds guardrail, require confirmation unless bypassed.

### Failure and recovery
- If auth is missing, report what `oma image doctor` asks for.
- If the selected vendor cannot take the reference pictures or cannot edit (exit 4), say which vendor can.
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
2. Classify a supplied image: the picture to change (`edit`), a reference for a new picture (`--reference`), or work for an image editor (stop per Transitions). Confirm the paths are accessible.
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
   To change a picture, name the one change; the CLI tells the vendor to keep the rest:
   ```bash
   oma image edit "<absolute-path>" "<what to change>" --output json
   ```
5. Confirm the images and the manifest exist, at the paths the command printed (`files`, `manifestPath`), run the checks in `resources/checklist.md`, and report the output paths; on failure, report the exit code and provider status. Where a size is only a hint, report the real size of the picture. After an edit, look at both pictures before you hand the new one over, and report the `differences` of the output.

### What an edit does

Codex and Antigravity redraw the whole picture from the one you give.

- Kept in trials: layout, objects, and lettering, while a color, a word, or a number was changed.
- Not kept exactly: colors and fine grain shift a little.
- Size and format are the vendor's: Codex returns a PNG of about 1.6 megapixels, Antigravity a JPEG of about 1 megapixel, so a large photo comes back smaller. Shapes of 3:2, 2:3, and 8:3 stayed; the CLI says when the shape changed.
- Tried with single changes to drawn posters and one still life, not with faces or several changes at once.

### Resource scope and effects
Reads attached or reference images. `edit` sends a copy of the picture to the vendor and never writes over the original. Creates image files and `manifest.json` under `.agents/results/images/` or the requested output directory. Runs the provider CLIs (Codex, `agy`), which call their own backends, and calls the Pollinations API. Uses provider auth and API keys. Provider APIs may be paid or rate-limited.

The `antigravity` vendor starts `agy` in a temporary folder that holds nothing but copies of the pictures you pass, and approves nothing: `agy` can only do what the user's own `agy` settings allow. When it asks for more, such as a command, the run fails and names the request.

### Guardrails

1. **Resolve the brief**: use supplied details and reasonable creative defaults. Ask only when a missing choice materially changes the requested result. Do not require approval of an expanded prompt when generation is already authorized.
2. **One vendor per request**: `auto` takes the first ready vendor in the order codex, antigravity, pollinations, and goes on to the next one only when it fails. `--vendor all` runs every enabled vendor for a comparison and needs all of them ready. `edit` takes codex, then antigravity, and has no `all`. A vendor can pass the check and still fail: a signed-out `agy`, or Codex on the ChatGPT Free plan, which has no image generation.
3. **Cost guardrail**: confirm before executing runs whose estimated cost is ≥ `$0.20` (configurable). `--yes` / `OMA_IMAGE_YES=1` bypass. Choose generation from the requested outcome, not keyword presence. **Non-interactive contexts** (agents, CI — no TTY on stdin): the CLI cannot prompt, so a run at/over the threshold exits 1 with a message naming `--yes`. Use `--dry-run` to estimate cost. Reuse an existing budget authorization; otherwise confirm the additional spend before re-running with `-y`.
4. **Path safety**: output paths outside `$PWD` require `--allow-external-output`.
5. **Cancellable**: SIGINT/SIGTERM aborts in-flight provider calls and the orchestrator.
6. **Deterministic outputs**: every run writes a manifest next to the images for reproducibility and replaces none that is there.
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