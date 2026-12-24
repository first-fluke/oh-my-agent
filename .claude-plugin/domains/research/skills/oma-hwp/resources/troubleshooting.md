# oma-hwp Troubleshooting

## Diagnosing conversion issues

### 1. "지원하지 않는 파일 형식" / unsupported file format
- Verify the extension matches the content. HWP5 files should start with `D0 CF 11 E0` (OLE compound). HWPX, DOCX, XLSX, and PPTX start with `50 4B 03 04` (ZIP); such an Office file starting with `D0 CF 11 E0` is locked or in the old binary format.
- Check with: `xxd "{file}" | head -1`
- If the extension is wrong, rename and retry.
- If the file is genuinely a different format, check `SKILL.md`, Supported Formats.

### 2. Encrypted or password-protected documents
- A locked Word, Excel, or PowerPoint file cannot be opened, with or without `KORDOC_PASSWORD`: ask for an unlocked copy.
- kordoc reports `암호로 보호된 … 문서` (code `ENCRYPTED`).
- Password-locked document (HWPX, HWP3, HWP5): ask the user for the password, then retry with it in `KORDOC_PASSWORD`. `--password <pw>` also works but shows in the process list.
- DRM "distribution-only" HWP (배포용): kordoc ports rhwp's AES-128 ECB algorithm and often succeeds. If it still fails, note as best-effort and continue with other files.
- A distribution-only HWPX and Hancom DRM documents cannot be opened: ask for a normal copy.

### 3. Empty Markdown output
Most likely causes:
- The document holds only scanned images, so the output is empty or only image links → retry with `--ocr-mode on` (built-in OCR for Korean and English only; the first use downloads a model of about 18 MB).
- kordoc bug on a specific document → try `bunx kordoc@latest`; if still empty, report upstream with a sample.

### 4. Missing or broken tables
- `--table-format gfm` writes every table as a GFM pipe table: a row-spanning value repeats on each row, column-spanned cells stay empty, and a nested table follows its parent, linked by a `<!-- <table … /> -->` comment.
- To keep merged cells, leave the flag out: kordoc writes those tables as HTML `<table>`.
- If tables are completely absent, confirm the source file actually contains tables (sometimes they are images: `--ocr-mode on`).

### 5. Hyperlinks look wrong
kordoc sanitizes links (XSS defense). If a legitimate link is stripped, verify the original URL scheme: only `http://`, `https://`, `mailto:`, and relative paths are preserved by default.

### 6. Image extraction issues
- kordoc extracts images from ZIP entries (HWPX) and HWP5 `BinData` streams.
- Output is typically written as `{input_basename}.assets/` next to the Markdown file.
- If images are missing, check whether the source file truly embeds them (vs linking externally).

### 7. Slow conversion / timeout on huge files
- Use `-p` to narrow to a page/section range.
- Split processing across page ranges and concatenate results.
- If a specific PDF-embedded HWPX is slow, consider oma-pdf for the PDF portion.

### 8. kordoc crash / stack trace
1. Upgrade: `bunx kordoc@latest` (bust the bunx cache if needed)
2. Capture a minimal reproducible fixture
3. File an issue: https://github.com/chrisryugj/kordoc/issues
4. Meanwhile, if only a subset of the document triggers the crash, use `-p` to skip it

### 9. Reproducibility vs freshness tradeoff
- `bunx kordoc@latest` always pulls latest. Fixes land fast, but outputs may drift. A bare `bunx kordoc` reuses the bunx cache and can be arbitrarily old; always include `@latest` or a pinned version.
- For long-running projects, pin a version under `hwp:` in `.agents/oma-config.yaml` (not `config/hwp-config.yaml` — `oma update` overwrites the skill file):
  ```yaml
  hwp:
    version:
      channel: pinned
      pinned: "<version>"   # `npm view kordoc version` prints the current one
  ```
  Then invoke via `bunx kordoc@<version> ...` in commands. Versions older than 4.26.0 lack `--table-format` or `--ocr-mode`.

## kordoc limitations (upstream-owned)
- Hancom DRM documents and distribution-only HWPX cannot be decrypted.
- Perfect fidelity of complex shapes / drawings: Markdown cannot represent drawing primitives; expect them to be dropped or replaced by placeholder markers.
