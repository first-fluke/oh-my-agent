# Image Agent - Execution Protocol

## Step -1: Resolve the Brief (agent-side, before `oma image generate`)

Apply **Creative brief** in `SKILL.md` before shelling out.

## Step 0: Parse Request

1. Extract prompt and flags from the invocation.
2. Resolve defaults from shipped code defaults → the `image:` section of `.agents/oma-config.yaml` → env vars → CLI flags (lowest to highest precedence).
3. Validate:
   - `count` ∈ [1, 5]
   - `size` is `auto` or any `WxH` passing `size-guard.ts` (each edge ∈ [16, 3840], multiples of 16, aspect ratio 1:3..3:1).
   - `quality` ∈ {`low`, `medium`, `high`, `auto`}
   - `vendor` ∈ {`auto`, `codex`, `pollinations`, `antigravity`, `all`} or a concrete registered name.
   - `model` (optional): passed as-is to `pollinations`; `codex` and `antigravity` ignore it.
   - `reference` (if any): each path exists, is a regular file ≤ 5MB, magic-byte-matches PNG/JPEG/GIF/WebP, ≤ 10 total, and duplicate paths are rejected with exit 4.
4. If invalid: exit code 4 and a message identifying the offending field.

## Step 0.5: Reference-guided regeneration

When `--reference <path...>` is supplied, the operation is reference-guided regeneration: it may
follow subject, style, lighting, or composition, but it cannot promise a pixel-preserving edit.
Before continuing, reject pixel/mask operations (inpainting, object removal, selective replacement,
crop, resize, or conversion) and route them to an editor or deterministic image processor.

1. Validate every path via `reference-guard.ts`. On failure → exit 4.
2. Vendor support check (only `codex` and `antigravity` support references):
   - Explicit `--vendor <name>` / `--vendor all`: reject with exit 4 and a hint to switch vendor if any requested vendor lacks reference support.
   - `--vendor auto`: silently drop reference-unsupported vendors from the healthy set. If no reference-supporting vendor remains: exit 4 when none is registered at all, exit 5 (with per-vendor setup hints) when some are registered but unhealthy.
3. Pass validated absolute paths through `GenerateInput.referenceImages`:
   - `codex` provider appends `-i <path>` per reference to `codex exec` and adds a guidance sentence to the instruction text.
   - `antigravity` provider copies each reference into a per-run temp dir, exposes it to agy via `--add-dir <tmpdir>`, and lists the resulting paths inline in the agy prompt.
4. Record reference paths in `manifest.json` under `reference_images` (top-level array of absolute paths).

A host-attached image is forwarded through `--reference` automatically. The rule and the per-host attachment paths are in `invocation.md` ("Auto-forward Attached References").

## Step 1: Vendor Selection

1. Call `health()` on every registered provider in parallel.
2. Classify:
   - `healthy`: `ok: true`
   - `unhealthy`: `ok: false` with a hint
3. Decide based on `--vendor`:
   - `auto`: use the `healthy` providers one after the other, in the order `codex`, `antigravity`, `pollinations`, until one succeeds. If zero → exit 5.
   - `all`: every provider must be healthy. Any missing → exit 5 naming the specific vendor.
   - `<name>`: resolve the named provider. If unhealthy → exit 5 with its hint.
4. Log `using: <vendor(s)>` to stderr before generation.

## Step 2: Cost Guardrail

1. Estimate cost as `per_image_usd[vendor][model][quality] × count`: the sum over all vendors for `all`, the dearest healthy vendor for `auto`. A model without a price counts like the dearest one of its vendor.
2. If `--dry-run`: print the plan (vendors, counts, outDir, cost) and exit 0. For `auto` it names the vendor that comes first.
3. If estimate ≥ `cost_guardrail.estimate_threshold_usd` and not `--yes`/`OMA_IMAGE_YES=1`:
   - Interactive terminal (stdin is a TTY): prompt user on stderr: `Estimated cost $X.XX. Proceed? (y/N)`. Decline → exit 1.
   - Non-interactive (no TTY — agents, CI): no prompt is possible; exit 1 with a message naming `--yes`/`OMA_IMAGE_YES=1`. **Calling agents**: confirm the cost with the user in-conversation (`--dry-run` prints the estimate), then re-run with `-y`. Pass `-y` only when the run fits an existing budget authorization or newly approved spend.

## Step 3: Cancellation Setup

1. Install `SIGINT`/`SIGTERM` handlers that call `AbortController.abort()`.
2. Thread the signal into every provider call via `GenerateInput.signal`.

## Step 4: Dispatch

- **`all`**: every provider at the same time.
- **`auto`**: one provider; the next one only when it fails. A safety refusal or a cancellation ends the run.
- Providers with sub-strategies escalate internally and record every strategy attempt (ok/skipped/failed with reason).
- Non-retryable errors (safety-refused, invalid-input) short-circuit the escalation chain.

## Step 5: Write Artifacts

1. Save each image to `outDir/<vendor>[-<model>]-<runShortid>[-<n>].<ext>` — the model segment is omitted when the vendor has no caller-visible model (`codex`, `antigravity`), and `<ext>` reflects the magic-byte-sniffed format (`png`/`jpg`/`webp`/`gif`), not a fixed `.png`.
2. Build `manifest.json` with schema version 1 (see `vendor-matrix.md` for fields).
3. If `--no-prompt-in-manifest` is set, replace `prompt` with `prompt_sha256`.

## Step 6: Report

1. For each run, print a one-line status to stderr:
   - `[oma image] <vendor> ok (Xs) -> <file>`
   - `[oma image] <vendor> failed (<kind>): <reason>`
2. Print manifest path.
3. For `--output json`: write `{exitCode, manifestPath, runs}` to stdout as one JSON object.

## Step 7: Exit Code Aggregation

- Any successful run → exit 0 (failures still in manifest).
- All failures → pick the most specific exit code:
  - `safety-refused` → 2
  - `invalid-input` → 4
  - `auth-required` / `not-installed` → 5
  - `timeout` → 6
  - otherwise → 1

## On Error

| Situation | Action |
|-----------|--------|
| No vendors authenticated | Exit 5, print `Run: oma image doctor` |
| Specific vendor unhealthy | Exit 5 with the vendor's setup guide (URL + env var + steps, rendered by `oma image doctor`) |
| All sub-strategies failed for a provider | Exit 1 with last classified error; include `strategy_attempts` in manifest |
| Timeout | Exit 6, manifest records `after_ms` |
| Cancelled (Ctrl+C/SIGTERM) | In-flight calls abort, failures are recorded as `timeout`, the manifest is written, and the command exits 6 when no provider succeeded |
