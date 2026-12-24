# PDF Conversion - Execution Protocol

## Step 0: Validate Input

1. Read the `pdf:` settings (defaults in `config/pdf-config.yaml`) as `../references/_shared/core/skill-config.md` says. Each key maps to the commands below as follows:

   | Config key | Applied as |
   |------------|------------|
   | `format` | `--format <value>`; the kordoc routes write Markdown |
   | `image_output` | `--image-output off\|embedded\|external`; kordoc: `--no-images` when `off` |
   | `image_format` | `--image-format png\|jpeg` |
   | `use_struct_tree: true` | `--use-struct-tree` |
   | `ocr.enabled: true` | convert through the scan route of Step 2 from the start; `false` uses it only when Step 1 finds no readable text layer |
   | `ocr.languages` | hybrid server `--ocr-lang <value>`; when the page is in another language, use that one |
   | `ocr.hybrid_port` | hybrid server `--port <port>`; when it is not 5002, also pass `--hybrid-url http://localhost:<port>` to the converting client |
   | `output.default_location` | the `{output_dir}` used when the user names none (item 4) |
   | `output.overwrite` | confirmation before replacing an existing file (item 6) |
2. Confirm the PDF file path exists
3. Check file size (`wc -c` or `ls -lh`); warn if >100MB
4. Determine output location:
   - If user specified output path → use it
   - If not specified → follow `output.default_location`: `same_dir` is the input PDF's directory, `cwd` is the current working directory
5. Determine output filename: `{input_name}.md` (same base name, `.md` extension)
6. If the output file already exists and config `output.overwrite` is `false`, confirm with the user before overwriting

## Step 1: Assess PDF Type

Quick check to determine conversion strategy — probe only the first pages, no temp files:

```bash
# Check if PDF has text layer (vs scanned image).
# -q is required: without it, Java INFO logs mix into stdout.
uvx opendataloader-pdf input.pdf -f text --pages 1-3 --to-stdout -q
```

- If output contains readable text → standard mode
- If output is empty or garbled → needs OCR (scan route)

Without Java or `uv`, skip the probe: convert with kordoc (below). A `NEEDS_OCR` warning marks a scan.

## Step 2: Convert

### Standard conversion
```bash
uvx opendataloader-pdf "{input_path}" --format markdown --output-dir "{output_dir}"
```

### If Tagged PDF (structured documents, official reports)
```bash
uvx opendataloader-pdf "{input_path}" --format markdown --output-dir "{output_dir}" --use-struct-tree
```

### If Java or `uv` is missing

Do not stop. Convert a text PDF with kordoc:

```bash
bunx kordoc@latest "{input_path}" -o "{output_dir}/{input_name}.md" --table-format gfm --ocr-mode off
```

Say what it can cost (some headings, and the order of the text on pages with several columns and boxes) and that Java gives the better result.

Keep `--ocr-mode off` on every text PDF: once the OCR model is downloaded, kordoc's default also reads the pictures, and a document can take 100 seconds instead of 1.5.

### If tables are missing or broken (try these BEFORE hybrid)

Hybrid mode downloads a large OCR stack; these retries are cheaper. Try kordoc first:

```bash
bunx kordoc@latest "{input_path}" -o "{output_dir}/kordoc/{input_name}.md" --table-format gfm --ocr-mode off

# Borderless tables: cluster-based detection
uvx opendataloader-pdf "{input_path}" --format markdown --output-dir "{output_dir}" --table-method cluster

# Complex tables (row/col spans): allow HTML tables inside Markdown
uvx opendataloader-pdf "{input_path}" --format markdown --output-dir "{output_dir}" --markdown-with-html
```

Keep the output whose tables match the page. kordoc can cut pages with several columns and boxes into table cells.

### If the PDF is large (memory pressure or slow conversion)

```bash
# Convert each page range into a distinct directory, then concatenate the files
uvx opendataloader-pdf "{input_path}" --format markdown --output-dir "{output_dir}/p1-50" --pages "1-50"
uvx opendataloader-pdf "{input_path}" --format markdown --output-dir "{output_dir}/p51-100" --pages "51-100"

# Or append each range from stdout into one combined file
uvx opendataloader-pdf "{input_path}" --format markdown --pages "1-50" --to-stdout >> "{output_path}"

# Or parallelize per-page processing (experimental)
uvx opendataloader-pdf "{input_path}" --format markdown --output-dir "{output_dir}" --threads 4
```

### Optional flags on request

- `--sanitize` — mask PII (emails, phone numbers, IPs, credit cards, URLs) for AI-ready data prep
- `--detect-strikethrough` — mark struck-through text with `~~` (experimental)
- `--markdown-page-separator "%page-number%"` — insert page markers between pages
- `--no-images` (kordoc) — keep the picture placeholders, write no image files
- Hybrid server extras: `--enrich-formula` (LaTeX formulas), `--enrich-picture-description` (AI chart/image descriptions). Both require client-side `--hybrid-mode full`; the default `auto` mode may keep pages on the local path and skip enrichment.

### If scanned/image-based PDF

Find the language first: look at a page or ask. kordoc's OCR reads Korean and English only; for any other script it prints garbage and still exits 0.

Korean or English (no server, no Java):

```bash
bunx kordoc@latest "{input_path}" -o "{output_dir}/{input_name}.md" --table-format gfm --ocr-mode on
```

Korean text loses many spaces between words: say so in the report.

Any other script, or formulas and picture descriptions (hybrid server):

```bash
# Start hybrid server (if not already running).
# The server is a console script of the [hybrid] extra — bare `uvx opendataloader-pdf-hybrid` fails (no such PyPI package).
# First run downloads a large OCR stack (torch, easyocr, docling); warn the user before starting.
uvx --from "opendataloader-pdf[hybrid]" opendataloader-pdf-hybrid --port 5002 --force-ocr --ocr-lang "{languages}"

# Convert (add --hybrid-url http://localhost:<port> when the server is not on 5002)
uvx opendataloader-pdf --hybrid docling-fast --hybrid-mode full "{input_path}" --format markdown --output-dir "{output_dir}"
```

## Step 3: Verify

Keep the file as the converter wrote it: a Markdown formatter renumbers lists and breaks footnote marks.

1. Read the generated Markdown file
2. Verify structure:
   - Headings preserved (`#`, `##`, etc.)
   - Tables rendered correctly (pipe syntax)
   - Lists maintained (bullets, numbered)
   - No garbled or missing sections
3. If output directory is temporary, move the file to the target location
4. If the user needs the content in the conversation, read and present it

## Step 4: Report

Tell the user:
- Output file path
- Page count processed — read it from the converter log line `Processing N pages`, or `pdfinfo` when available
- Any issues encountered (missing tables, OCR quality, etc.)
- Suggest hybrid mode if standard conversion had quality issues
- For a Korean scan read by kordoc: many spaces between words get lost

## Error Recovery

| Error | Recovery |
|-------|----------|
| `uvx` not found | Convert with kordoc as above; name `uv` (`curl -LsSf https://astral.sh/uv/install.sh \| sh`) |
| Java missing (`Unable to locate a Java Runtime`, `java: command not found`) | Convert with kordoc as above; name Java 11 or newer, for example `brew install --cask temurin` |
| PDF password protected | Ask user for the password, then retry with `-p "{password}"` (`opendataloader-pdf --password`). kordoc cannot open a locked PDF |
| Missing or broken tables | Retry with kordoc, then `--table-method cluster` or `--markdown-with-html`; a scan follows the scan route for its language |
| Hybrid server not running | Guide user to start it, or fall back to standard mode with quality warning |
| Unreadable kordoc output from a scan | The script is not Korean or English: use the hybrid server with its language |
| Out of memory on large PDF | Process each `--pages` range into a distinct output directory (or append `--to-stdout`) before concatenating; reusing one directory overwrites the same basename |
| Network error (hybrid mode) | Check server port, retry, or fall back to standard mode |
