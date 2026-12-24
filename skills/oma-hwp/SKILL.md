---
name: oma-hwp
description: "Read HWP, HWPX, HWPML, DOCX, XLSX, and PPTX files as Markdown with
  kordoc: text, tables, images. Reads only, never creates or edits these files;
  a PPTX that is to become a deck belongs to oma-slide."
---

# HWP Skill - HWP and Office Files to Markdown

## Scheduling

### Goal
Read Korean HWP-family and Office (DOCX, XLSX, PPTX) documents as Markdown or structured JSON while preserving document structure for LLM context, RAG, government-document review, or enterprise document processing.

### Intent signature
- User asks to convert, parse, read, extract, or transform `.hwp`, `.hwpx`, `.hwpml`, `.docx`, `.xlsx`, or `.pptx`.
- User mentions Korean word processor files, Hangul documents, government forms, "한글 파일", or a Word, Excel, or PowerPoint file to read.
- User needs headings, tables, nested tables, lists, images, footnotes, or hyperlinks extracted from these files.

### When to use
- Converting HWP-family (`.hwp`, `.hwpx`, `.hwpml`) and Office (`.docx`, `.xlsx`, `.pptx`) documents to Markdown
- Preparing Korean government/enterprise documents for LLM context or RAG
- Extracting structured content (tables, headings, lists, images) from them
- User says "convert this HWP", "parse hwpx", "read this docx", "xlsx to markdown", "한글 파일"

### When NOT to use
- PDF files -> use `oma-pdf` (OCR + Tagged PDF specialization)
- A PPTX that is to become a deck, or a deck to make or change -> use `oma-slide`
- Creating or editing a Word, Excel, PowerPoint, or HWP file -> out of scope (for HWP, kordoc itself supports `generate` / `fill` / `seal` / `patch` / `redact` / `lint` / `validate` / `render` subcommands; run `bunx kordoc@latest <subcommand>` directly if needed)
- Already-text files -> use Read tool directly

### Expected inputs
- `input_path`: `.hwp`, `.hwpx`, `.hwpml`, `.docx`, `.xlsx`, or `.pptx` file path
- `output_path` or `output_dir`: optional explicit output target
- `format`: optional output format — `markdown` (default), `json` (structured AST), or `chunks` (RAG-oriented structural chunk JSON with heading breadcrumbs and standalone table chunks)
- `page_range`: optional page, section, or slide range
- `kordoc_version`: optional pinned kordoc version (4.26.0 or later)

### Expected outputs
- Markdown output next to the input file or in the requested directory
- Optional JSON or RAG-chunks output when requested
- Markdown with every table as a GFM pipe table
- A short report with output path, detected source format, and conversion issues

### Dependencies
- `bun` and `bunx`; the first kordoc run installs about 400 MB, the first OCR about 18 MB more
- `bunx kordoc@latest` or configured pinned kordoc version
- Local filesystem access to input and output paths

## Structural Flow

### Transitions
- If the input is `.pdf`, stop and route to `oma-pdf`.
- If a `.pptx` is meant to become a deck, route to `oma-slide`; to read it, stay here.
- If `bun` is unavailable, stop and ask the user to install Bun.
- Markdown output takes `--table-format gfm`. Leave it out only when the caller needs merged cells kept; kordoc then writes HTML tables.
- If output is empty or garbled, consult `resources/troubleshooting.md`.

### Failure and recovery
| Failure | Recovery |
|---------|----------|
| `bun` or `bunx` unavailable | Ask user to install Bun |
| Unsupported or mismatched format | Check extension and magic bytes, then route or stop |
| Password-protected document | HWP family: ask for the password and retry with it in `KORDOC_PASSWORD`. Office files: kordoc cannot open them, ask for an unlocked copy |
| DRM-locked document | If kordoc cannot open it, report it and request an accessible copy |
| Empty output, or only image links | Scanned pages or text in pictures: retry with `--ocr-mode on` (built-in OCR for Korean and English only; another script comes out as garbage with exit 0, so report it) |
| Merged or nested tables | `--table-format gfm` repeats a row-spanning value, leaves column-spanned cells empty, and puts a nested table after its parent. Report it |
| Stale kordoc cache | Use `bunx kordoc@latest` or configured pinned version |
| Pinned version missing or older than 4.26.0 | It lacks options used here: say so and ask for a newer pin, or use `@latest` |

### Exit
- Success: output file exists and structure is readable.
- Partial success: output exists with explicitly reported table, glyph, encryption, or fidelity limitations.
- Failure: no reliable output is produced and the blocking cause is reported.

## Logical Operations

### Canonical command path
1. Confirm the input path exists and is readable, the extension is one listed under Supported Formats, and `bun` is available (`bun --version`). Check the file size and detect the source format.
2. Resolve the output path or directory, the default filename, and the requested format; the output location must be writable or creatable.
3. Run `kordoc` with an explicit output target and the requested options:
   ```bash
   bunx kordoc@latest "{input_path}" -o "{output_path}" --table-format gfm
   ```
   For batch conversion, use an explicit output directory:
   ```bash
   bunx kordoc@latest "{input_pattern}" -d "{output_dir}" --table-format gfm
   ```
4. Inspect the structure for headings, tables, lists, images, and footnotes.
5. Report the output path, source format, and any conversion limitations.

### Resource scope and effects
Reads the input files and does not modify the source document. Creates Markdown or JSON output files next to the input or in the requested directory. Runs `bunx kordoc`. GFM tables trade merge fidelity for plain Markdown. kordoc turns the Hancom symbols it knows into ordinary characters; an unknown one can stay as a blank box.

### Guardrails
1. Always pass `@latest` or an explicit pinned version to avoid stale `bunx` cache.
2. Always pass an explicit output target when the user expects a file.
3. Do not add custom security defenses around kordoc's ZIP, XML, SSRF, or XSS defenses.
4. Report missing tables, garbled text, empty output, encrypted segments, and best-effort DRM extraction.
5. Keep full CLI details in `resources/execution-protocol.md` and troubleshooting branches in `resources/troubleshooting.md`.

### Supported Formats
| Format | Extension | Notes |
|--------|-----------|-------|
| HWP 5.x binary | `.hwp` | Full support (incl. DRM-locked via kordoc's rhwp-algorithm port) |
| HWPX | `.hwpx` | Full support incl. nested tables, merged cells |
| HWPML | `.hwpml` (or an XML-variant `.hwp`) | Auto-detected by signature |
| Word | `.docx` | Read only |
| Excel | `.xlsx` | Read only |
| PowerPoint | `.pptx` | Read only; `-p` picks slides |

> Passwords, OCR, the conversion-quality flags (`--dedupe-headers`, `--keep-empty-cols`, `--inline-images`), and the `chunks` format are documented in `resources/execution-protocol.md`.

## References
- Execution protocol: `resources/execution-protocol.md`
- Troubleshooting: `resources/troubleshooting.md`
- Configuration: section `hwp:`, defaults in `config/hwp-config.yaml`, read as `references/_shared/core/skill-config.md` says (`supported_formats` lives only in the skill config)
- Upstream: https://github.com/chrisryugj/kordoc
- Related: `../oma-pdf/SKILL.md` (use for `.pdf` inputs)