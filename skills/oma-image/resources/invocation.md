# Image Invocation Reference

## Commands

```
/oma-image a red apple on white background
/oma-image --vendor all --size 1536x1024 jeju coastline at sunset
/oma-image -n 3 --quality high --output-dir ./hero "minimalist dashboard hero illustration"
/oma-image change the word Juice to Tea in ./menu.png
```

```
oma image generate "<prompt>" [--vendor auto|codex|pollinations|antigravity|all] [-n 1..5] \
                             [--size WxH|auto] \
                             [--quality low|medium|high|auto] \
                             [--model <name>] \
                             [--output-dir <dir>] [--allow-external-output] \
                             [-r <path>]... \
                             [--timeout 180] [-y] [--no-prompt-in-manifest] \
                             [--dry-run] [--output text|json]
oma image edit <picture> "<what to change>" [--vendor auto|codex|antigravity] \
                             [--output-dir <dir>] [--allow-external-output] \
                             [--timeout 180] [-y] [--no-prompt-in-manifest] \
                             [--dry-run] [--output text|json]
oma image doctor
oma image vendor list
```

`--model <name>` picks a model of a vendor for which `oma image doctor` lists models; the others pick their own and ignore it.

## Changing a picture (`oma image edit`)

```
oma image edit banner.png "change 40% to 60%"
```

The result is saved as `<name>-edit.<ext>` (then `-edit-2`, ...) with `manifest.json` next to it; the original and files already there stay as they are. With `--output json`, `source` and `result` give the sizes and `differences` says what differs besides the change. A vendor that cannot edit is refused with exit code 4 before anything runs. What holds after an edit: "What an edit does" in `SKILL.md`.

## Reference-guided regeneration (`-r`, `--reference`)

Attach images to guide a **newly generated** image's style, subject identity, lighting, or composition. Repeatable or comma-separated. The output is a new generation, not a pixel-preserving edit of the input.

```
oma image generate -r ~/Downloads/otter.jpeg "same otter in dramatic lighting"
oma image generate -r a.png -r b.png "blend these two styles"
```

`oma image doctor` says how many images each vendor takes and which files. `--vendor auto` leaves out a vendor that cannot take them; a vendor asked for by name is refused with exit code 4. The file type is read from the file's content, not from its extension. `manifest.json` lists the images under `reference_images`.

**Paths**: absolute or relative to `$CWD`. Host CLIs usually expose attached images via:
- **Claude Code**: `~/.claude/image-cache/<session-uuid>/<N>.png` (surfaced in system messages as `[Image: source: <path>]`; undocumented, and the cache is cleared when the session ends)
- **Antigravity**: workspace upload directory ("Upload to Agent"; exact path shown in the IDE file tree)
- **Codex CLI as host**: `-i` attaches to the LLM context only and exposes no filesystem path; the user must pass an explicit path (e.g. `~/Downloads/foo.png`), and in-conversation pastes cannot be forwarded

Prefer a user-supplied explicit path over a host-cache path when the file must outlive the session.

## Agent Behavior: Auto-forward Attached References (MANDATORY)

When ALL of the following are true, the calling agent MUST pass the attached image via `--reference <path>` automatically. Never describe the image in prose as a workaround.

1. The user asks for a new generated variation (for example, "same subject in dramatic lighting", "make a new illustration in this style", or "regenerate this at a different angle").
2. A host-surfaced attached image is visible to the agent (e.g. a Claude Code system message with `[Image: source: <path>]`, or an Antigravity workspace upload path, or an explicit filesystem path in the user's message).
3. The selected vendor takes reference images (`auto` takes one that does).

**Required action**: invoke `oma image generate --reference <absolute-path> "<prompt>"`, with `--vendor` only if the user named one. When the user wants the attached picture itself changed, pass its path to `oma image edit` instead. Do NOT:

- Fall back to prose description ("I'll describe the otter's appearance...").
- Ask the user to re-type or re-attach the path.
- Claim the CLI doesn't support references without first running `oma image generate --help` to verify.

**If the local CLI is outdated** (`--reference` is missing from `--help`): tell the user to run `oma update` once, then retry. Do not silently degrade to prose.

**If the reference path is from Claude Code's `image-cache`**: note to the user that the path is session-scoped and suggest copying the file to a durable location if they want to reuse it later. Still proceed with the generation.

**Unsupported edit requests**: "paint inside this mask", "keep every pixel except", "crop", "resize", and "convert this file" need an image editor or library; neither `edit` nor `--reference` does them.

## Shared Infrastructure (from other skills)

Other skills call `oma image generate --output json` and parse the JSON manifest from stdout.

## Output Layout

A run never replaces a manifest: in a folder that has `manifest.json` it writes `manifest-2.json`, `manifest-3.json`, and so on, and prints the path (`manifestPath` with `--output json`).

Filenames follow `<vendor>[-<model>]-<shortid>[-<n>].<ext>` — the model segment is omitted when the vendor picks the model, the extension reflects the file's real format (JPEG is common), and `-<n>` appears only when `-n` > 1.

```
.agents/results/images/
├── 20260424-143010-6rh75w/                    # oma image edit banner.png "..."
│   ├── banner-edit.png
│   └── manifest.json
├── 20260424-143052-ab12cd/                    # single-vendor run
│   ├── pollinations-flux-ab12cd.jpg
│   │   (or codex-ab12cd.png, antigravity-ab12cd.jpg)
│   └── manifest.json
└── 20260424-143122-7z9kqw-compare/            # --vendor all run
    ├── codex-7z9kqw.png
    ├── pollinations-flux-7z9kqw.jpg
    ├── antigravity-7z9kqw.jpg
    └── manifest.json
```
