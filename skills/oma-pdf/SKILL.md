---
name: oma-pdf
description: Extract PDF text, headings, tables, and images into Markdown with
  opendataloader-pdf; Korean and English scans with kordoc. Use for PDF parsing,
  not PDF layout creation.
---

# PDF Skill - PDF to Markdown Conversion

## Scheduling

### Goal
Convert PDF files into structured Markdown or another requested extraction format while preserving readable document structure for LLM context, RAG, or downstream review.

### Intent signature
- User asks to convert, parse, read, extract, or transform a PDF.
- User needs PDF text, headings, lists, tables, or images prepared for AI consumption.
- User mentions "PDF to markdown", "parse PDF", "read this PDF", or equivalent wording.

### When to use
- Converting PDF documents to Markdown for LLM context or RAG
- Extracting structured content such as tables, headings, lists, images, footnotes, or hyperlinks
- Preparing PDF data for AI consumption
- Checking whether a PDF has a text layer before choosing OCR

### When NOT to use
- Generating or creating PDFs -> use document-generation tools
- Editing existing PDFs -> out of scope
- Reading an already-text file -> use direct file reading
- Reading HWP, HWPX, HWPML, DOCX, XLSX, or PPTX -> use `oma-hwp`
- Making or changing slide decks -> use `oma-slide`

### Expected inputs
- `input_path`: PDF file or folder path
- `output_dir`: optional target directory
- `format`: optional output format, default `markdown`
- `ocr_languages`: optional OCR language list for scanned or image-based PDFs
- `extraction_options`: optional flags for tagged structure, image extraction, or hybrid conversion

### Expected outputs
- Markdown, text, JSON, HTML, or combined extraction output
- A short report with output path, page count, and conversion issues

### Dependencies
- Java 11 or newer (`java -version`): `opendataloader-pdf` is a Java program
- `uvx opendataloader-pdf` for standard conversion
- `bunx kordoc@latest` (needs `bun`) for Korean and English scans, and for text PDFs when Java or `uv` is missing; the first run installs about 400 MB, the first OCR about 18 MB more
- `uvx --from "opendataloader-pdf[hybrid]" opendataloader-pdf-hybrid` for scans in other scripts, formulas, and picture descriptions (the hybrid server is a console script of the `[hybrid]` extra, not a standalone package)
- Local filesystem access to input and output paths
- Optional preflight commands when available: `file`, `wc`, or `pdfinfo`

## Structural Flow

### Transitions
- If the preview text is readable, use standard conversion.
- If the PDF is tagged and standard output is garbled, retry with `--use-struct-tree`.
- If tables are missing or broken, retry with kordoc first, then with `--table-method cluster` or `--markdown-with-html`; keep the output whose tables match the page.
- If the PDF is scanned or image-based, find its language before you choose: look at a page or ask. Korean or English -> kordoc with `--ocr-mode on`, no server. Any other script -> hybrid OCR server. kordoc prints garbage for a script it does not know and still exits 0.
- If formulas or picture descriptions are wanted, use hybrid mode.
- If Java or `uv` is missing, do not stop: convert a text PDF with kordoc and `--ocr-mode off`. Say what that can cost (some headings, and the order of the text on pages with several columns and boxes) and that Java gives the better result.
- If conversion fails because the PDF is encrypted, stop and ask for the password or an unlocked copy.
- If conversion hits memory or size limits, process smaller page ranges into distinct output directories (or append `--to-stdout`) so repeated runs do not overwrite the same basename.
- When a transition above leaves standard conversion, record the selected mode with subject `pdf.route-selection` per `references/_shared/runtime/route-selection.md` (mode, and the probe or output defect that required it).

### Failure and recovery
| Failure | Recovery |
|---------|----------|
| `uvx` or Java missing (`Unable to locate a Java Runtime`, `java: command not found`) | Text PDF, or Korean or English scan: convert with kordoc and name the missing tool (`uv`; Java 11 or newer, for example `brew install --cask temurin`). Anything that needs the hybrid server: ask the user to install it |
| `opendataloader-pdf-hybrid` not found | Invoke via `uvx --from "opendataloader-pdf[hybrid]" opendataloader-pdf-hybrid`; the bare package name does not exist on PyPI |
| Password-protected PDF | Ask for password or unlocked PDF |
| Garbled output | Retry with tagged structure or hybrid mode |
| Missing tables | Retry with kordoc, then `--table-method cluster` or `--markdown-with-html`; a scan follows the scan route for its language |
| OCR language mismatch | Retry with explicit OCR languages, for example `ko,en` |
| Large file or memory pressure | Split into page ranges using distinct output directories or `--to-stdout`; never reuse one output directory for the same basename |

### Exit
- Success: output file exists and extracted structure is readable.
- Partial success: output exists but quality issues are reported explicitly.
- Failure: no reliable output is produced and the blocking cause is reported.

## Logical Operations

### Canonical command path
1. Confirm that the input path exists and is a readable PDF file, PDF folder, or supported batch input, and that the output location is writable or can be created. Resolve `output_dir` and the expected output filename from the configuration (see References); `output.overwrite: false` requires confirmation before replacing an existing output file. Check file size and warn when the input is large enough to risk slow conversion or memory pressure.
2. Assess whether the PDF has a readable text layer by extracting a text preview:
   ```bash
   uvx opendataloader-pdf "{input_path}" -f text --pages 1-3 --to-stdout -q   # text-layer probe (no temp files)
   ```
   Without Java or `uv`, skip the probe and convert with kordoc; a `NEEDS_OCR` warning marks a scan.
3. Convert in the mode the preview and Transitions select (standard, tagged-structure, kordoc, or hybrid OCR). Standard conversion:
   ```bash
   uvx opendataloader-pdf "{input_path}" --format markdown --output-dir "{output_dir}"
   ```
   With kordoc, every command for a text PDF has `--ocr-mode off`: once its OCR model is downloaded, the default also reads the pictures, and a document can take 100 seconds instead of 1.5. A Korean or English scan takes `--ocr-mode on`:
   ```bash
   bunx kordoc@latest "{input_path}" -o "{output_dir}/{input_name}.md" --table-format gfm --ocr-mode off   # text PDF
   bunx kordoc@latest "{input_path}" -o "{output_dir}/{input_name}.md" --table-format gfm --ocr-mode on    # Korean or English scan
   ```
   For a scan in another script, start the hybrid server first and then convert through hybrid mode. Attempt it only when the server is available or can be started:
   ```bash
   uvx --from "opendataloader-pdf[hybrid]" opendataloader-pdf-hybrid --port 5002 --force-ocr --ocr-lang "{languages}"
   uvx opendataloader-pdf --hybrid docling-fast --hybrid-mode full "{input_path}" --format markdown --output-dir "{output_dir}"
   ```
4. Inspect the result for readable structure. Do not run a Markdown formatter over it: it renumbers lists and breaks footnote marks.
5. Report the output path, page count, format, and any extraction quality issues; for a Korean scan read by kordoc, say that many spaces between words get lost.

On-request flags — `--sanitize` (PII masking), `--pages` (range extraction), `--threads` (parallel pages), `--detect-strikethrough`, hybrid `--enrich-formula` / `--enrich-picture-description` — are detailed in `resources/execution-protocol.md`. The two enrichment flags require client-side `--hybrid-mode full`.

### Resource scope and effects
Reads the input PDFs and does not modify the source PDF. Creates or overwrites extraction output in the output directory, depending on configuration and user intent (kordoc saves pictures under `images/` there unless `--no-images`). Runs `uvx` or `bunx` subprocesses and, for hybrid mode, may start a local hybrid server on the configured port. Large or scanned PDFs may consume significant CPU, memory, or time.

### Guardrails
1. Do not invent missing content when extraction is incomplete.
2. Always report garbled text, missing tables, OCR uncertainty, or partial extraction.
3. Prefer standard conversion first when the text layer is readable.
4. Use OCR only when the PDF is scanned, image-based, or standard extraction quality is insufficient.
5. Keep detailed command sequences in `resources/execution-protocol.md` rather than duplicating every variant here.

## References
- Execution protocol: `resources/execution-protocol.md`
- Configuration: section `pdf:`, defaults in `config/pdf-config.yaml`, read as `references/_shared/core/skill-config.md` says
- Context loading: `references/_shared/core/context-loading.md`
- Quality principles: `references/_shared/core/quality-principles.md`