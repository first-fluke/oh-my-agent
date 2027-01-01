# Documentation Commands

**verify mode** runs a drift check against the current codebase:

```bash
# Default: scan all repo markdown (*.md and *.mdx, gitignored files excluded),
# render markdown to stdout.
# URL link checking is delegated to lychee in the background
# (install: `brew install lychee`). Core check ~8s on a 1k-doc repo.
oma docs verify

# Narrow to a path or glob (uses minimatch)
oma docs verify "docs/**/*.md"
oma docs verify apps/cli/README.md

# Machine-readable output for CI / hooks
oma docs verify --json

# Persist full markdown report to a file (works alongside --json too)
oma docs verify --report-file ./drift-report.md

# Skip URL checking entirely (when lychee is run separately, or as a
# one-off override of docs.check_urls=true in oma-config.yaml)
oma docs verify --no-urls

# Block until lychee finishes (CI scenarios needing complete URL data)
oma docs verify --urls-sync

# Exit code: 0 = clean, 1 = broken refs found in core check, or no doc matched.
# URL drift, if any, is reported separately at docs/generated/url-drift.json
# and does NOT affect this exit code.
```

**sync mode** proposes patches for docs affected by a git diff (CLI emits candidates; the host applies edits within existing authorization):

```bash
# Default: staged changes (--cached), fallback HEAD~1..HEAD
oma docs sync

# Current tracked edits (staged and unstaged together)
oma docs sync HEAD --json

# Explicit range
oma docs sync HEAD~5..HEAD
oma docs sync main..feature-branch

# The CLI emits the candidate-doc list and applies nothing; the host LLM drafts
# patches and applies them within existing authorization.
# `sync` rebuilds the reference index before listing candidates.
# After a patch batch, run `oma docs verify` once to regenerate
# docs/generated/doc-refs.json.
```

**i18n mode** detects structural drift between source docs and their translations; report-only, never edits translations:

```bash
# Default: severity ≥ MEDIUM, markdown summary to stdout
oma docs i18n

# Machine-readable, custom threshold
oma docs i18n --json --min-severity HIGH

# Output: per-pair drift signals (line/heading diff, EN-newer flag).
# Hand CRITICAL/HIGH pairs to `oma-translation` diff-sync mode.
```

**lint mode** checks translated docs for content-level style anti-patterns (report-only, no auto-fix):

```bash
# --locales narrows the CJK rules (default: every ko, ja, zh locale)
oma docs lint
oma docs lint --json --locales ko,ja
```

Rules: `cjk-em-dash` (em-dash in CJK prose), `wrong-language` (an untranslated English copy) and `broken-bold` (a `**` that cannot close bold text, so the reader sees the asterisks; put the link outside the bold text, or move the punctuation out of it).

i18n and lint read `web/docs` and `web/i18n/{lang}/docusaurus-plugin-content-docs/current`. If `web/docs` is absent, they look for `apps/web/docs` and the corresponding translations under `apps/web/i18n`. They fail with `Nothing compared` or `Nothing checked` when no doc is there. Other places go into `oma-config.yaml`:

```yaml
docs:
  i18n:
    locales: [ko, ja] # languages of the translations
    paths: # source folder or file: the same in another language
      docs/en: "docs/{lang}"
      README.md: "README.{lang}.md"
```

**Workflow hook (opt-in)** runs verify automatically at workflow completion when `docs.auto_verify: true` in `oma-config.yaml`:

```bash
# Hook command emitted by /scm, /work, /ultrawork
oma docs verify --json
# Hook policy: warn-only in v1; non-zero exit does NOT block workflow completion
```

**migrate** is not a maintenance mode. It moves engineering decisions and result reports into their canonical directories and updates references; run it only when the user asks for that layout migration, previewing first:

```bash
oma docs migrate --dry-run
oma docs migrate --json
```
