---
title: "Guide: Image Generation"
sidebar_label: Image Generation
description: Complete guide to oh-my-agent image generation, covering multi-vendor dispatch via Codex, Pollinations, and Antigravity through Gemini Code Assist, with reference images, picture editing, cost guardrails, output layout, troubleshooting, and shared invocation patterns.
---

# Image Generation

`oma-image` is the multi-vendor image router for oh-my-agent. It generates images from natural-language prompts, changes one thing in a picture you have, dispatches to whichever vendor CLI you are authenticated with, and writes a manifest next to the output with the inputs and provider decisions needed to audit or repeat a run. Live provider output can still vary.

The skill activates on phrases such as "generate an image", "create an image", "make a picture", "draw me …", or "image of …", on a vendor name (`gpt-image`, `nano-banana`, `pollinations`), or when another skill needs an image as a side effect (hero shot, thumbnail, product photo).

> **TL;DR** You need one of: `POLLINATIONS_API_KEY` (images are paid from your pollen balance), `codex login` (on your ChatGPT plan), or a signed-in `agy`. Run `oma image doctor`, then `oma image generate "<prompt>"`. Images and `manifest.json` land in `.agents/results/images/{timestamp}-{shortid}/`.

---

## When to use

- Generating images, illustrations, product photos, concept art, hero/landing visuals
- Comparing the same prompt across multiple models side-by-side (`--vendor all`)
- Changing one thing in an existing picture ([`oma image edit`](#editing-a-picture))
- Producing assets from inside any runtime that loads oma skills (Claude Code, Codex CLI, Antigravity, Cursor, and others)
- Letting another skill (design, marketing, docs) call the image pipeline as shared infrastructure

## When NOT to use

- Masks, cropping, compositing, or a change that must leave every other pixel as it is (use an image editor)
- Generating videos or audio (out of scope)
- Inline SVG / vector composition from structured data (use a templating skill)
- Simple resize / format conversion (use an image library, not a generation pipeline)

---

## Vendors at a glance

The skill is CLI-first: when a vendor's native CLI can return raw image bytes, the subprocess path is preferred over a direct API key.

| Vendor | Strategy | Models | Trigger | Cost |
|---|---|---|---|---|
| `pollinations` | Direct HTTP | `flux` (default), `zimage`, `klein`, `kontext`. Bought pollen only: `gptimage`, `gptimage-large`, `qwen-image`, `wan-image`, `gpt-image-2` | `POLLINATIONS_API_KEY` set (free signup at https://enter.pollinations.ai) | Paid from your pollen balance (1 pollen = $1). Per image: `flux` 0.002, `zimage` 0.004, the others about 0.005 to 0.04 |
| `codex` | CLI-first via `codex exec` (ChatGPT OAuth) | Model is selected internally by Codex | `codex login` (no API key needed) | Counts toward the usage limits of your ChatGPT plan; the Free plan has no image generation in Codex |
| `antigravity` | `agy` CLI over the Gemini Code Assist subscription | Model is selected internally by `agy` | `agy` installed and signed in | No per-image charge through Code Assist |

How `--vendor` picks the vendors for a run:

| `--vendor` | Vendors that run | Output folder | Exit 5 when |
|---|---|---|---|
| `auto` (default) | the first ready vendor in the order `codex`, `antigravity`, `pollinations`; the next one only when it fails | `{timestamp}-{shortid}/` | no vendor is healthy |
| `all` | every enabled vendor | `{timestamp}-{shortid}-compare/` when two or more run | any requested vendor is unhealthy |
| `codex`, `pollinations`, or `antigravity` | that vendor | `{timestamp}-{shortid}/` | that vendor is unhealthy |

The built-in vendor mode is `auto`: one vendor makes the image, and the next one takes over only when the first fails, for example because `agy` is not signed in. Use `--vendor all` to compare vendors, or set `image.default_vendor` in `.agents/oma-config.yaml` to always use the same one. The Pollinations key is free, but each image is paid from your pollen balance; Codex and Antigravity require their own sign-in. Paid estimates still use the cost confirmation guardrail.

---

## Quick start

Before the first generation, check which provider is ready and authenticate one of the supported paths. `oma image doctor` also says for each vendor what it can do (reference images, size, choice of the model) and what a picture costs; with `--output json` each vendor has the fields `capabilities` and `cost` beside its `health`.

```bash
oma image doctor

# Pollinations: create a free account and export its key.
export POLLINATIONS_API_KEY="<pollinations-key>"

# Or authenticate an alternative provider instead.
codex login
# Sign in to Gemini Code Assist for `agy` when using --vendor antigravity.
```

```bash
# Uses the first ready vendor: codex, antigravity, then pollinations.
oma image generate "minimalist sunrise over mountains"

# Choose the vendor yourself.
oma image generate "minimalist sunrise over mountains" --vendor pollinations

# Run all configured vendors; every selected vendor must be healthy or the command stops.
oma image generate "cat astronaut" --vendor all

# Specific vendor + size + count, skip cost prompt
oma image generate "logo concept" --vendor codex --size 1024x1024 -n 3 -y

# Cost estimate without spending
oma image generate "test prompt" --dry-run

# List registered vendors and their default model (supported models: oma image doctor)
oma image vendor list
```

A successful text-mode run prints progress like this (paths are illustrative):

```text
[oma image] using: pollinations
[oma image] pollinations generating... 5s
[oma image] pollinations ok (7.4s) -> /path/to/project/.agents/results/images/20261014-101500-ab12cd/pollinations-flux-ab12cd.jpg
[oma image] manifest: /path/to/project/.agents/results/images/20261014-101500-ab12cd/manifest.json
```

---

## Use as a skill

`oma-image` is a skill that auto-activates from natural language and can also be invoked explicitly. There are three entry points.

### 1. Natural language (auto-activation)

In any runtime that loads oma skills (Claude Code, Codex CLI, Antigravity, Cursor, and others), just describe the image. Phrases such as "generate an image", "make a picture", "draw me …", or "image of …" activate the skill; runtimes that match skills by their description may also pick it up for requests like "concept art" or "hero shot".

You don't need to remember CLI flags. Say it in plain language and the skill maps it to the right options:

| You say | Skill infers |
|---|---|
| "use codex" / "with flux" | `--vendor codex` / `--vendor pollinations` |
| "compare across vendors" / "side by side" | `--vendor all` |
| "portrait" / "landscape" / "1024×1536" | `--size 1024x1536` / `--size 1536x1024` |
| "high quality" / "draft" | `--quality high` / `--quality low` |
| "three variations" / "give me 3" | `-n 3` |
| "save to ./hero" / "output to docs/assets" | `--output-dir <dir>` |
| Attached image + "the same otter at night" | `-r <attached path>` |
| Attached image + "change the sign to OPEN" | `oma image edit <attached path>` |
| "just estimate the cost" / "dry run" | `--dry-run` |

Examples:

> "Generate a minimalist sunrise over mountains for the landing hero, landscape, high quality."
> "Compare a ceramic mug product photo across all vendors, three variations each."
> "Use codex to make a dramatic night scene with the otter from this photo." (with attached reference)

The agent [resolves the brief](#clarification-protocol), fills gaps with defaults, and calls `oma image generate` with the inferred flags. Use the slash command when you want explicit control over the exact flag values.

### 2. Explicit slash command

```text
/oma-image a red apple on white background
/oma-image --vendor all --size 1536x1024 jeju coastline at sunset
/oma-image -n 3 --quality high --output-dir ./hero "minimalist dashboard hero illustration"
```

Every CLI flag (`--vendor`, `-n`, `--size`, `-r`, `--dry-run`, …) works in the slash command and is forwarded to the same `oma image generate` pipeline.

### 3. From another skill (shared infrastructure)

Other skills (design, marketing, docs) call the pipeline as shared infrastructure with JSON output:

```bash
oma image generate "<prompt>" --output json
```

With `--output json`, stdout is one JSON object `{exitCode, manifestPath, runs}`; each entry in `runs` reports its vendor, status, and output files. Read `manifestPath` for the full record. `--dry-run` prints the text header `[oma image] dry-run plan:` before the plan, so skip that line when you parse it.

---

## CLI reference

```bash
oma image generate "<prompt>"
  [--vendor auto|codex|pollinations|antigravity|all]
  [-n 1..5]
  [--size WxH|auto]
  [--quality low|medium|high|auto]
  [--output-dir <dir>] [--allow-external-output]
  [-r <path>]...
  [--timeout <duration>] [-y] [--no-prompt-in-manifest]
  [--dry-run] [--output text|json]

oma image edit <picture> "<what to change>"
  [--vendor auto|codex|antigravity]
  [--output-dir <dir>] [--allow-external-output]
  [--timeout <duration>] [-y] [--no-prompt-in-manifest]
  [--dry-run] [--output text|json]

oma image doctor
oma image vendor list
```

### Key flags

| Flag | Purpose |
|---|---|
| `--vendor <name>` | `auto`, `pollinations`, `codex`, `antigravity`, or `all`. With `all`, every requested vendor must be healthy (strict). Default: `image.default_vendor`, or `auto` when it is not set. |
| `-n, --count <n>` | Number of images per vendor, 1–5 (wall-time bound). Default 1. |
| `--size <size>` | `WxH` with each edge a multiple of 16 between 16 and 3840 and an aspect ratio between 1:3 and 3:1 (for example `512x512`, `1024x1024`, `1024x1536`, `1536x1024`), or `auto`. Default `1024x1024`. |
| `--quality <level>` | `low`, `medium`, `high`, or `auto` (default). |
| `--output-dir <dir>` | Output directory; files go straight into it. Defaults to `.agents/results/images/{timestamp}-{shortid}/`. Paths outside `$PWD` require `--allow-external-output`. |
| `--allow-external-output` | Permit an output directory outside `$PWD`. |
| `--model <name>` | Model of the `pollinations` vendor, for example `--vendor pollinations --model zimage`. `codex` and `antigravity` choose their model themselves and ignore it. |
| `-r, --reference <path>` | Reference images (PNG/JPEG/GIF/WebP, ≤ 5 MB each). Repeatable or comma-separated. `codex` takes up to 5, `antigravity` up to 3, `pollinations` none. |
| `-y, --yes` | Skip the cost-confirmation prompt for runs estimated at ≥ `$0.20`. Also via `OMA_IMAGE_YES=1`. |
| `--no-prompt-in-manifest` | Store the SHA-256 of the prompt instead of the raw text in `manifest.json`. |
| `--dry-run` | Print the plan and the cost estimate without spending. |
| `--output text\|json` | CLI output format. JSON is the integration surface for other skills. |
| `--timeout <duration>` | Per-image timeout. Default 180 seconds. |

---

## Reference images

Attach reference images to guide style, subject identity, or composition. A vendor asked for by name that takes fewer images, or none, is refused with exit code 4; `--vendor auto` leaves it out.

```bash
oma image generate -r ~/Downloads/otter.jpeg "same otter in dramatic lighting" --vendor codex
oma image generate -r a.png -r b.png "blend these styles" --vendor antigravity
oma image generate -r a.png,b.png "blend these styles" --vendor antigravity
```

| Vendor | Reference support | How |
|---|---|---|
| `codex` | Up to 5 | Passes `-i <path>` to `codex exec` |
| `antigravity` | Up to 3 | Copies references into a per-run directory and grants `agy` access to them |
| `pollinations` | No | Rejected with exit code 4 (requires URL hosting) |

### Where attached images live

- **Claude Code**: `~/.claude/image-cache/<session>/N.png`, surfaced in system messages as `[Image: source: <path>]`. Session-scoped; copy to a durable location if you want to reuse it later.
- **Antigravity**: workspace upload directory (the IDE shows the exact path)
- **Codex CLI as host**: must be passed explicitly; in-conversation attachments are not forwarded

When the user attaches an image and asks for a new one based on it, the calling agent **must** forward it via `--reference <path>` rather than describing it in prose; when they want the picture itself changed, it passes the path to `oma image edit`. If the local CLI is too old to support `--reference`, run `oma update` and retry.

---

## Editing a picture {#editing-a-picture}

`oma image edit` changes one thing in a picture you have. `codex` and `antigravity` can do it; `pollinations` cannot and is refused with exit code 4 before anything runs.

```bash
oma image edit cup.png "make only the background light gray, keep the cup" --output-dir out
oma image edit banner.png "change 40% to 60%" --vendor antigravity
```

The result is saved as `<name>-edit.<ext>` (then `-edit-2`, and so on) with `manifest.json` next to it. The original and files already there stay as they are. The command prints the size and format of the result and of the original, and what differs besides your change; with `--output json` these are the fields `source`, `result`, and `differences`.

The vendor redraws the whole picture from yours. In trials with drawn posters and a still life, layout, objects, and lettering stayed, while colors and fine grain shifted a little. Size and format are the vendor's choice: Codex returned PNG files of about 1.6 megapixels and Antigravity JPEG files of about 1 megapixel, so a large photo comes back smaller. Faces and several changes at once were not tried. Compare the two pictures before you use the result.

`--vendor auto` takes `codex`, then `antigravity`. `--vendor all` is refused, because one vendor makes an edit; with `all` as your default vendor, `edit` works like `auto`. The other options are those of `generate`.

---

## Output layout

By default each run writes to a timestamped, hash-suffixed folder under `.agents/results/images/`; with `--output-dir`, files go straight into that directory:

```text
.agents/results/images/
├── 20260424-143052-ab12cd/                 # one vendor ran
│   ├── pollinations-flux-ab12cd.jpg        # -1, -2, ... suffixes when -n > 1
│   └── manifest.json
└── 20260424-143122-7z9kqw-compare/         # --vendor all
    ├── codex-7z9kqw.png                    # no model segment: Codex picks the model
    ├── pollinations-flux-7z9kqw.jpg
    ├── antigravity-7z9kqw.jpg              # no model segment: agy picks the model
    └── manifest.json
```

`manifest.json` records the vendor, model, prompt (or its SHA-256), size, quality, and cost, so the request can be audited and repeated. It does not force identical pixels from a live provider. For Pollinations it also records the seed of each image. A run never replaces one: in a folder that already has a `manifest.json`, such as the `public/` of a web app, it writes `manifest-2.json`, `manifest-3.json`, and so on, and prints the path.

---

## Cost, safety, and cancellation

1. **Cost guardrail**: runs estimated at ≥ `$0.20` ask for confirmation; without an interactive terminal the run exits 1 with a message naming `--yes`. Bypass with `-y` or `OMA_IMAGE_YES=1`. With `auto`, the dearest ready vendor counts, because any of them can end up making the image.
2. **Path safety**: output paths outside `$PWD` require `--allow-external-output` to avoid surprising writes.
3. **Cancellable**: `Ctrl+C` (SIGINT/SIGTERM) aborts every in-flight provider call and the orchestrator together.
4. **Stable run record**: a manifest is always written next to the images, and never over a file that is there.
5. **Max `n` = 5**: a wall-time bound, not a quota.
6. **Exit codes**: aligned with `oma search fetch`: `0` ok, `1` general, `2` safety, `3` not-found, `4` invalid-input, `5` auth-required, `6` timeout.

---

## How the agent resolves a brief {#clarification-protocol}

The agent uses what you said and fills gaps with reasonable creative defaults for setting, style, lighting, and aspect ratio. It asks a question only when a missing choice would materially change the result, and it does not stop for approval of an expanded prompt once you have asked it to generate. Explicit wording, on-image text, and reference intent are kept as given.

| You say | What happens |
|---|---|
| "a red apple" | Generated right away; the agent fills in setting, style, lighting, and size |
| "a red apple as a flat vector icon, 512x512" | Your style and size are used as given |
| "something for the homepage" | One question about the subject, because it changes the result |

To see exactly what was sent to the provider, check the `prompt` field in `manifest.json` (stored as a SHA-256 with `--no-prompt-in-manifest`).

---

## Configuration

- **Project config:** the `image:` section of `.agents/oma-config.yaml`. Shipped defaults live in the CLI, so write only the keys you change.
- **Environment variables:**
  - `OMA_IMAGE_DEFAULT_VENDOR`: overrides `image.default_vendor` of the project config; `--vendor` overrides both
  - `OMA_IMAGE_DEFAULT_OUT`: overrides the default output directory
  - `OMA_IMAGE_YES`: `1` to bypass cost confirmation
  - `POLLINATIONS_API_KEY`: required for the pollinations vendor (free signup)

---

## Troubleshooting

| Symptom | Likely cause | Fix |
|---|---|---|
| Exit code `5` (auth-required) | Selected vendor is not authenticated | Run `oma image doctor` to see which vendor needs login. Then `codex login`, sign in to `agy`, or set `POLLINATIONS_API_KEY`. |
| Exit code `4` on `--reference` | More images than the vendor takes (`pollinations` takes none), or file too large / wrong format | Attach fewer images or switch to `--vendor codex`. Each reference must be ≤ 5 MB and PNG/JPEG/GIF/WebP. |
| `--reference` not recognized | Local CLI is outdated | Run `oma update` and retry. Do not fall back to prose description. |
| Cost confirmation blocks automation | Run is estimated at ≥ `$0.20` | Pass `-y` or set `OMA_IMAGE_YES=1`. Or use a cheaper vendor: `flux` on `pollinations` costs 0.002 pollen per image. |
| `--vendor all` aborts immediately | One of the requested vendors is not healthy (strict mode) | Install/sign in to the missing vendor, or pick a specific `--vendor`. |
| Output written to an unexpected directory | Default is `.agents/results/images/{timestamp}-{shortid}/` | Pass `--output-dir <dir>`. Paths outside `$PWD` need `--allow-external-output`. |
| `--out path "…" is outside $PWD. Use --allow-external-out to override.` (exit 1) | `--output-dir` points outside the project | Rerun with `--allow-external-output` (the message still shows the old flag name), or pick a directory inside the project. |
| Several vendors ran and the folder ends in `-compare` | `--vendor all`, or `all` is set as the default vendor | Pass one `--vendor` to run a single vendor. |
| Antigravity fails after health passes | `agy --version` proves installation, not sign-in | Sign in to Gemini Code Assist, then retry with `oma image doctor` and `--vendor antigravity`. |

---

## Next steps

- [Video Generation](./video-generation.md): `oma-video` reuses `oma-image` as its visual provider
- [Content and Research Workflows](./content-and-research.md): other content capabilities and their prerequisites
- [Skills](../core-concepts/skills.md): the two-layer skill architecture that powers `oma-image`
- [CLI Commands: image](../cli-interfaces/commands.md#image): full `oma image` command reference
- [CLI Options](../cli-interfaces/options.md): global option matrix
