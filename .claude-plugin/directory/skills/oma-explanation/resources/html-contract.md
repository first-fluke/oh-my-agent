# HTML Explainer Contract

This resource says how the finished HTML file is checked. For content requirements, refer to the sibling `document-structure.md` file. Only when you write the HTML by hand, read `html-by-hand.md` as well (self-contained rule, fonts, layout and accessibility, quiz script).

## 1. Validation
Run `oma explain validate <file>` on every page. It checks that the page loads no external resource (hyperlinks are allowed), keeps code in `<pre>` or `pre-wrap` containers, has the quiz script, is named `{YYYY-MM-DD}-{slug}.html` (date in the oma-config `timezone`, system timezone when unset), and shows no secret-like value outside code blocks.
Loop: fix and re-validate at most **3 iterations**, then STOP and surface the failing items to the user.

## 2. Secret Gates
Secrets must be gated at two stages:
1. **Pre-generation:** Scan the collected diff.
2. **Post-generation:** Scan the final HTML (as background prose may quote unchanged files, the diff scan alone is insufficient). The validator skips `<pre>` and `<code>`, where an actual credential is still a secret, so also run this (zero matches required):
   ```bash
   grep -E -i '(api_key|api-key|secret|password|token|private[-_]key|connection[-_]string)\s*[=:]\s*["'\'']?[A-Za-z0-9\-_]{16,}["'\'']?' {file}
   grep -E '(^|[^A-Za-z0-9_-])(sk-[A-Za-z0-9_-]{20,}|ghp_[A-Za-z0-9]{36}|github_pat_[A-Za-z0-9_]{30,}|xox[baprs]-[A-Za-z0-9_-]{10,}|AKIA[0-9A-Z]{16})' {file}
   ```
A hit that only quotes a pattern (an example `api_key` in a configuration walkthrough) is a reviewed false positive: note it in the provenance footer instead of mangling the example.

**Diff scan:** match the same patterns, and leave out `.env`, `.env.*`, `*.pem`, `*.key`, `id_rsa` and `id_rsa*`.

**On Any Hit:**
- **STOP** immediately.
- Report the masked locations only (NEVER echo the actual value).
- Redacted continuation requires explicit user confirmation.

## 3. Sharing Caution
**Caution (informational, for the operator):** the artifact embeds code excerpts — treat it like source code when sharing externally. The generated document does not carry this caution: the footer's contract is `document-structure.md` §9 and has no sharing-caution line.
