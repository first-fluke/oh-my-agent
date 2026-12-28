---
name: oma-pdf
description: Extract PDF text, headings, tables, and images into Markdown with
  opendataloader-pdf; Korean and English scans with kordoc. Use for PDF parsing,
  not PDF layout creation.
---

# PDF to Markdown

Extracts text, headings, tables, images, footnotes and links from a PDF, by default as Markdown. The source PDF stays as it is, and missing content is reported, never made up.

## Steps
1. Check that the input is a readable PDF or a folder of PDFs and that the output place can be written. The settings of section `pdf:` (defaults in `config/pdf-config.yaml`, read as `references/_shared/core/skill-config.md` says) give folder, file name and format; with `output.overwrite: false`, ask before you replace a file. Warn when the file is so large that it will be slow or run out of memory (`wc`, `pdfinfo` or `file`, when they are there).
2. Look at the text layer, without temp files:
   ```bash
   uvx opendataloader-pdf "{input_path}" -f text --pages 1-3 --to-stdout -q
   ```
   Without Java or `uv`, skip this and convert with kordoc; a `NEEDS_OCR` warning marks a scan.
3. Convert in the mode that fits:

   | The PDF | Mode |
   |---|---|
   | Readable text | standard |
   | Tagged, and the standard output is garbled | standard with `--use-struct-tree` |
   | Tables missing or broken | kordoc, then `--table-method cluster` or `--markdown-with-html`; keep the output whose tables match the page |
   | Scan in Korean or English | kordoc with `--ocr-mode on`, no server |
   | Scan in another script; formulas or picture descriptions wanted; text that stays garbled | hybrid server |

   Find the language of a scan before you choose: look at a page or ask. kordoc prints garbage for a script that it does not know and still exits 0.
   ```bash
   # standard
   uvx opendataloader-pdf "{input_path}" --format markdown --output-dir "{output_dir}"
   # kordoc: text PDF, then Korean or English scan
   bunx kordoc@latest "{input_path}" -o "{output_dir}/{input_name}.md" --table-format gfm --ocr-mode off
   bunx kordoc@latest "{input_path}" -o "{output_dir}/{input_name}.md" --table-format gfm --ocr-mode on
   # hybrid: start the server first, then convert
   uvx --from "opendataloader-pdf[hybrid]" opendataloader-pdf-hybrid --port 5002 --force-ocr --ocr-lang "{languages}"
   uvx opendataloader-pdf --hybrid docling-fast --hybrid-mode full "{input_path}" --format markdown --output-dir "{output_dir}"
   ```
   Every mode but standard is recorded with subject `pdf.route-selection` per `references/_shared/runtime/route-selection.md`: the mode, and the probe or the defect that required it.
4. Read the result for structure. Do not run a Markdown formatter over it: it renumbers lists and breaks footnote marks.
5. Report the output path, page count and format, and always garbled text, missing tables, uncertain OCR, or a partial extraction. For a Korean scan read by kordoc, say that many spaces between words get lost.

## Rules
- kordoc on a text PDF always gets `--ocr-mode off`. Once its OCR model is downloaded, the default also reads the pictures, and a document can take 100 seconds instead of 1.5.
- OCR is for a scan, a PDF of images, or a standard extraction that is not good enough.
- `opendataloader-pdf` needs Java 11 or newer (`java -version`). kordoc needs `bun`; its first run installs about 400 MB, the first OCR about 18 MB more, and it saves pictures under `images/` unless `--no-images`. The hybrid server is a console script of the `[hybrid]` extra; the bare package name does not exist on PyPI. Use it only when it runs or can be started.
- On request: `--sanitize` (PII masking), `--pages` (range), `--threads` (parallel pages), `--detect-strikethrough`, and on the hybrid server `--enrich-formula` / `--enrich-picture-description`, which need client-side `--hybrid-mode full`. Details, and how each setting maps to a flag: `resources/execution-protocol.md`.

## When it fails
- `uvx` or Java missing (`Unable to locate a Java Runtime`, `java: command not found`): do not stop. Convert a text PDF or a Korean or English scan with kordoc and name the missing tool (`uv`; Java 11 or newer, for example `brew install --cask temurin`). For a text PDF, say what that can cost (some headings, and the order of the text on pages with several columns and boxes) and that Java gives the better result. What needs the hybrid server waits until the user has installed the tool.
- Encrypted: stop and ask for the password or an unlocked copy.
- OCR in the wrong language: retry with explicit languages, for example `ko,en`.
- Too large, or out of memory: convert page ranges into distinct output directories, or append them with `--to-stdout`. A second run into the same directory overwrites the same basename.

## Hand over
- HWP, HWPX, HWPML, DOCX, XLSX, or PPTX: `oma-hwp`. Slide decks: `oma-slide`.
- Creating or editing a PDF is not done here.

What to load, and when: `references/_shared/core/context-loading.md`.