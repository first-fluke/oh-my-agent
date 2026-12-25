---
name: convert
description: Convert a file from one format to another, routed by media category. Documents (PDF, HWP/HWPX/HWPML, DOCX, XLSX, PPTX) extract to Markdown via oma-pdf/oma-hwp; images, video, and audio transcode to a target format via ffmpeg.
disable-model-invocation: true
metadata:
  oma-kind: workflow
---

- Follow `.agents/skills/_shared/core/execution-policy.md` for authorization, clarification, verification, and completion. Execute required steps on the selected path in dependency order; apply documented branch and skip conditions.

Run this inline, without subagents. Route each file by its extension:

| File | Command | Flags, OCR and recovery |
|---|---|---|
| `.pdf` | `uvx opendataloader-pdf "{in}" --format markdown --output-dir "{dir}"` | `.agents/skills/oma-pdf/SKILL.md` |
| `.hwp`, `.hwpx`, `.hwpml`, `.docx`, `.xlsx`, `.pptx` | `bunx kordoc@latest "{in}" -o "{out}" --table-format gfm` | `.agents/skills/oma-hwp/SKILL.md` |
| image, video, audio | `ffmpeg -i "{in}" "{out}"` | |

Any other type is out of scope: stop and name the skill that fits.

- **Target:** what the user named (`--to webp`, `to png`). Documents default to Markdown; for media with no target, ask.
- **Output:** next to the input file as `{name}.{ext}`, unless the user gave a path.
- **Check:** read the first 50 lines of a document, or run `ffprobe` on media. An empty, garbled or locked document follows the recovery in its skill.
- **Report:** the path, both formats, the size, and any problem. When quality is lost, name the codec and quality setting.
- When `ffmpeg` lacks a codec (AVIF, HEIC), say so and suggest ImageMagick or `sharp`.
