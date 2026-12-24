# Cisco AI Deep SAST

Load when the user names it or agrees to its cost. It is a young project ([cisco-open/ai-deep-sast](https://github.com/cisco-open/ai-deep-sast), public since June 2026); say so in the report.

Use an existing reviewed checkout (`CISCO_SAST_ROOT`, kept apart from the scanned repository) and its own Python (`SCANNER_PYTHON`). Record its commit and local changes and check the flags with `--help`. A missing tool, model, or dependency means `skipped`: installing or downloading one is a separate setup step. `SOURCE_TARGET` and `RUN_DIR` are absolute paths.

```bash
cd "$CISCO_SAST_ROOT"
# Semgrep only, no LLM. SEMGREP_RULES is a reviewed local file; the default p/owasp-top-ten is downloaded
"$SCANNER_PYTHON" aideepsast.py --target "$SOURCE_TARGET" --skip-llm \
  --semgrep-config "$SEMGREP_RULES" --output-dir "$RUN_DIR/cisco-fast"
# With an LLM: the code goes to LLM_BASE_URL, which is OpenAI unless set
"$SCANNER_PYTHON" deepscan.py --target "$SOURCE_TARGET" --output-dir "$RUN_DIR/cisco-deep" \
  --db-path "$RUN_DIR/cisco-deep/state.db" --commit "$TARGET_COMMIT" --show-needs-review --json-summary
```

- The LLM pass needs `LLM_MODEL`, `LLM_API_KEY`, and an agreed budget; its secret redaction does not remove all private data. Add no paid fallback, rules download, or other traffic on your own. Without `--commit` it can record the scanner's own commit.
- Without `--skip-llm`, `aideepsast.py` triages with a local Foundation-Sec-8B model (llama.cpp, about 8 GB); use that only when the model is already there.
- Only when chosen: `--dry-run` (indexes, scans nothing), `--skip-exploratory` (narrower), `--guided --guide-rules asvs|codeguard|both|semgrep` (skips what no rule matches). Semgrep-guided mode can fetch registry rules and reuses an existing `semgrep_report.json`, so check both. Stop if missing guide rules widen the LLM scan beyond the agreed budget.
- Give each source, configuration, model, or mode its own directory: the database reuses earlier results. Resume by running again on the same one.
- Keep the reports, database, stdout, stderr, and exit code, of failed runs too. `deepscan.py` exits 0 when it ran, findings or not; `aideepsast.py` exits 1 on findings at its threshold.
- Read the reports that the JSON summary names (`phases.reports.json`), with `success`, `error`, and skipped work. Missed work is `partial`.
- It reads functions of a few languages and leaves out dependency and build folders: report what it indexed, analyzed, and skipped.
- Its triage is the scanner's own verdict: keep origin and severity, and let [validation.md](validation.md) decide. Results follow [findings-contract.md](findings-contract.md).
