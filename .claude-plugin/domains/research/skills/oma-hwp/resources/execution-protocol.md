# HWP Conversion - Execution Protocol

## Step 0: Validate Input

1. Confirm the input file path exists
2. Check extension is one of `.hwp`, `.hwpx`, `.hwpml`, `.docx`, `.xlsx`, `.pptx`
   - If `.pdf` -> hand off to `oma-pdf`
   - If a `.pptx` is meant to become a deck -> hand off to `oma-slide`
3. Check file size (`wc -c` or `ls -lh`); warn if >100MB
4. Determine output location:
   - If user specified output path (`-o` or `-d`) → use it
   - Otherwise → same directory as the input file
5. Determine output filename: `{input_basename}.md`

## Step 1: Check Runtime

```bash
bun --version
```

If `bun` is not available, ask the user to install Bun (https://bun.sh). `bunx` is required.

## Step 2: Convert

> **Important**: Without `-o` or `-d`, kordoc prints the Markdown to **stdout** and does not create a file. Always pass an explicit output path to match this skill's "same directory as input" convention.

Markdown runs pass `--table-format gfm`, so merged cells stay in their columns. To keep the merges instead, leave it out: kordoc writes those tables as HTML.

### Standard conversion (single file, write next to input)
```bash
bunx kordoc@latest "{input_path}" -o "{output_path}" --table-format gfm
# {output_path} = "{dirname(input_path)}/{basename_without_ext(input_path)}.md"
```

### Output directory (multiple files)
```bash
bunx kordoc@latest "{input_pattern}" -d "{output_dir}" --table-format gfm
```

### Print to stdout (piping / preview)
```bash
bunx kordoc@latest "{input_path}" --table-format gfm
# No file written; useful when piping to another tool
```

### Page / section / slide range
```bash
bunx kordoc@latest "{input_path}" -p "{range}" --table-format gfm
```

### Password-protected document (HWP family)
kordoc opens no locked Office file: ask for an unlocked copy. For HWP, ask the user for the password. The environment variable keeps it out of the process list.
```bash
KORDOC_PASSWORD="<password>" bunx kordoc@latest "{input_path}" -o "{output_path}" --table-format gfm
```

### Scanned pages (images without text)
```bash
bunx kordoc@latest "{input_path}" -o "{output_path}" --table-format gfm --ocr-mode on
# Built-in OCR, Korean and English only; the first use downloads a model of about 18 MB
```

### JSON output (structured intermediate form)
```bash
bunx kordoc@latest "{input_path}" --format json
```

### RAG chunks output (structural chunk JSON)
```bash
bunx kordoc@latest "{input_path}" --format chunks
```
Emits RAG-oriented structural chunks: each chunk carries a heading / outline-hierarchy breadcrumb, and tables become standalone chunks. Prefer this over plain Markdown when the user is preparing HWP content for RAG ingestion or embedding pipelines.

### Conversion-quality flags (HWP-family relevant)
| Flag | Effect | When to use |
|------|--------|-------------|
| `--dedupe-headers` | Removes running headers repeated per page in HWP5 layout tables (default off) | Paginated forms where the same header row repeats; beware: may over-remove per-attachment renumbering |
| `--keep-empty-cols` | Preserves trailing empty table columns (form input fields); default trims them | Government form templates where blank fill-in columns are meaningful |
| `--inline-images` | Inlines images as base64 data URIs (BMP→PNG compression, HWP5 only) | Single self-contained Markdown file needed; skips writing an assets directory for inlined images |

Notes:
- Default format is `markdown`. Pass `--format json` for the structured AST, `--format chunks` for RAG chunks.
- `--silent` suppresses progress output, useful in automation / piping contexts.

## Step 3: Verify

1. Read the generated Markdown file
2. Verify structure:
   - Headings preserved (`#`, `##`, etc.)
   - Tables rendered as GFM pipe syntax; a nested table follows its parent, linked by a `<!-- <table … /> -->` comment
   - Lists maintained (bullets, numbered)
   - Images referenced (relative paths or inline)
   - Footnotes linked via `[^id]`
3. If the file is empty or clearly garbled, consult `troubleshooting.md`
4. If output directory is temporary, move the file to the target location
5. If the user needs the content in-conversation, read and present it

## Step 4: Report

Tell the user:
- Output file path
- Source format detected (HWP5 / HWPX / HWPML / DOCX / XLSX / PPTX)
- Any issues encountered (encrypted segments, missing tables, best-effort DRM extraction)
- Page/section count if available

## Error Recovery

| Error | Recovery |
|-------|----------|
| `bunx` / `bun` not found | Ask user to install Bun: `curl -fsSL https://bun.sh/install \| bash` |
| `지원하지 않는 파일 형식` / `unsupported file format` | Confirm extension matches actual content; check magic bytes |
| `암호로 보호된 … 문서` / code `ENCRYPTED` | HWP family: ask the user for the password and retry with it in `KORDOC_PASSWORD`. Office files: ask for an unlocked copy |
| Empty output, or only image links | Scanned pages: retry with `--ocr-mode on` |
| Broken / missing tables | Rerun without `--table-format gfm` to see the merged cells as HTML; report what differs |
| kordoc crash or stack trace | Ensure `@latest` is passed (bunx cache can be stale); if persistent, capture fixture and file issue upstream at https://github.com/chrisryugj/kordoc/issues |
| Slow conversion on large files | Use `-p` to narrow the page range; process sections separately |

## Pin vs Latest

- **Default**: `bunx kordoc@latest` (always latest). Gets upstream fixes automatically. `@latest` is required because a bare `bunx kordoc` can reuse a stale cached version indefinitely.
- **Reproducibility**: `npm view kordoc version` prints the current version; pin that one with `bunx kordoc@<version> ...`. Record it under `hwp.version` in `.agents/oma-config.yaml` (`channel: pinned`, `pinned: "<version>"`). A version older than 4.26.0 lacks options used here. Do not edit `config/hwp-config.yaml`; `oma update` overwrites it.
