---
name: oma-hwp
description: "Read HWP, HWPX, HWPML, DOCX, XLSX, and PPTX files as Markdown with
  kordoc: text, tables, images. Reads only, never creates or edits these files;
  a PPTX that is to become a deck belongs to oma-slide."
---

# HWP and Office files to Markdown

Reads `.hwp`, `.hwpx`, `.hwpml`, `.docx`, `.xlsx` and `.pptx` with `kordoc`. The source file is never changed.

## Steps
1. Check that the input exists and is readable, that its extension is listed under Supported Formats, and that `bun --version` answers. Look at the file size and at the real source format.
2. Settle the output: the path or folder the user named, otherwise `{input name}.md` next to the input. Always pass it when a file is expected, because kordoc prints to stdout without a target.
3. Convert one file, or several into a folder:
   ```bash
   bunx kordoc@latest "{input_path}" -o "{output_path}" --table-format gfm
   bunx kordoc@latest "{input_pattern}" -d "{output_dir}" --table-format gfm
   ```
   `--format json` writes the structure as JSON. `--format chunks` writes pieces for RAG, each with the path of its headings, and every table as a piece of its own. `-p` picks pages, sections or slides. The rest is in `resources/execution-protocol.md`: passwords, OCR, and the quality flags `--dedupe-headers`, `--keep-empty-cols` and `--inline-images`.
4. Read the result: headings, tables, lists, images, footnotes.
5. Report the output path, the source format and every loss: missing tables, garbled text, encrypted parts, best-effort DRM extraction.

## Rules
- Every command names `@latest` or a pinned version; a bare `bunx kordoc` can reuse an old copy. A pin has to be 4.26.0 or later: an older one lacks options used here, so ask for a newer pin or use `@latest`.
- `--table-format gfm` writes each table as a pipe table. It repeats a row-spanning value, leaves column-spanned cells empty and puts a nested table after its parent; report that. Leave the flag out only when the caller needs the merged cells kept: kordoc then writes HTML tables.
- kordoc turns the Hancom symbols it knows into ordinary characters; an unknown one can stay as a blank box.
- kordoc brings its own ZIP, XML, SSRF and XSS defenses. Add none around it.
- The first run installs about 400 MB, the first OCR about 18 MB more.

## When it fails
- No `bun` or `bunx`: ask the user to install Bun.
- Format unsupported, or not what the extension says: check the magic bytes, then hand over or stop.
- Password: for the HWP family, ask for it and retry with it in `KORDOC_PASSWORD`. kordoc opens no locked Office file: ask for an unlocked copy.
- DRM that kordoc cannot open: report it and ask for an accessible copy.
- Empty output, or only image links: the pages are scans, or the text is in pictures. Retry with `--ocr-mode on`. The built-in OCR knows Korean and English only; another script comes out as garbage with exit 0, so report it.
- Anything else that is empty or garbled: `resources/troubleshooting.md`.

## Supported Formats
| Extension | Notes |
|---|---|
| `.hwp` | HWP 5.x binary, also DRM-locked (kordoc's port of the rhwp algorithm) |
| `.hwpx` | with nested tables and merged cells |
| `.hwpml`, or an XML `.hwp` | recognized by its signature |
| `.docx`, `.xlsx`, `.pptx` | read only; `-p` picks slides |

## Hand over
- `.pdf`: `../oma-pdf/SKILL.md`.
- A `.pptx` that is to become a deck, or a deck to make or change: `oma-slide`.
- Creating or changing a Word, Excel, PowerPoint or HWP file is not done here. For HWP, kordoc itself has `generate`, `fill`, `seal`, `patch`, `redact`, `lint`, `validate` and `render`: `bunx kordoc@latest <subcommand>`.

Settings: section `hwp:`, defaults in `config/hwp-config.yaml`, read as `references/_shared/core/skill-config.md` says (`supported_formats` lives only in the skill config). Upstream: https://github.com/chrisryugj/kordoc