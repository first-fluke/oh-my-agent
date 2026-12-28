---
name: oma-scholar
description: Search academic literature and generate, validate, or compare Knows
  paper sidecars. Use for claim/evidence analysis and literature synthesis.
---

# Papers and Knows sidecars

Finds academic papers and their reference entries, and works with sidecars: `.knows.yaml` files that hold the claims, evidence and relations of a paper (claims only about 700 tokens, a whole PDF about 10K).

## Steps
1. Choose the mode, and load its steps from `resources/execution-protocol.md`:

   | Mode | The user wants | Result |
   |---|---|---|
   | **Generate** | a sidecar from a paper, abstract, draft, LaTeX, or notes | `{paper}.knows.yaml` |
   | **Validate** | an existing sidecar checked | pass or fail, with file:line issues |
   | **Review** | a peer review as a sidecar | `{paper}.review.knows.yaml` |
   | **Analyze** | the claims or evidence of a sidecar explained | an answer in prose |
   | **Compare** | two papers compared by structure | a table of claims, methods, and evidence |
   | **Remote** | papers on a topic, or a sidecar fetched | search results, or the sidecar or one section |
   | **Cite** | a BibTeX, APA or IEEE entry | `oma scholar cite` entries |

   Generate, Review and the repair of lint findings also need `resources/sidecar-spec.md`.
2. Get the paper: `oma scholar search "<query>"` discovers papers, `oma scholar resolve "<title-or-doi>"` finds one of them, `oma scholar get "<record-id-or-doi>"` returns its metadata or sidecar. Or read the local paper, draft, notes, or sidecar.
3. Do what the mode asks: take out claims, evidence, relations and provenance, or read what is in existing sidecars.
4. Run `oma scholar lint "<paper.knows.yaml>"` on every sidecar that was generated, reviewed, or supplied, before it is shared; `resources/checklist.md` has the other checks after Generate and Review.
5. Return the result with its validation status, the warnings, missing metadata, and the source that stood in for another one.

### Sources for claims
When `oma-academic-writing`, or a draft of the user's, needs sources, answer with one row per claim:

| Claim | Source (authors, year, title) | DOI | Sentence that supports it |
|-------|-------------------------------|-----|---------------------------|

Authors, year, title and DOI come from a search or record result. Quote the sentence from an abstract, sidecar or paper you read. A claim without support keeps its row and says so.

## Guardrails
1. **Local generation targets v0.9.0 production compatibility / `paper@1`** (review sidecars use `review@1`). Local rules and lint are narrower than the canonical v0.9 schema. Keep canonical shapes of an imported record and report where the local lint rejects them. Do not claim full schema compliance or add `$schema` without validation against that exact schema; see `resources/canonical-delta.md`.
2. **You generate the sidecar yourself**: never shell out to the `anthropic` SDK or an external LLM CLI.
3. **Anti-fabrication**: if DOI/venue/year is not visible in source, **omit the key entirely**; never write `doi: TODO` or guess.
4. **Field shapes are exact**: top-level metadata, field names, closed enums, the single `provenance.actor` object, the `confidence` and `coverage` objects, unquoted numbers, and descriptive prefixed kebab-case IDs all follow `resources/sidecar-spec.md`. Copy its names and values; do not improvise variants.
5. **Relation coverage**: review the local ratio/orphan warnings; add only source-supported, type-appropriate relations. Claims with evidence use `supported_by`; definitions and open questions can remain source-anchored. A ratio of 1.5 is diagnostic, not a graph-padding quota.
6. **References to other records** (`record_id#local_id`) in review sidecars are recognized and not flagged as dangling.
7. **Remote API has no auth**: `https://knows.academy/api/proxy/*` is public; do not invent auth headers. Sidecars are never submitted back.
8. **Partial fetch param is `section` (singular)**: fixed enum `statements|evidence|relations|artifacts|citation`.
9. **API keys are optional**: `OPENALEX_API_KEY` (its own daily search budget) and `S2_API_KEY` (a dedicated Semantic Scholar rate limit). Without them requests share the anonymous limits.
10. **Sidecar content stays English**: schema fields, IDs, statement text follow upstream convention; the answer to the user follows `language` in `oma-config.yaml` (`references/_shared/rules/i18n-guide.md`).
11. **Reference entries**: take them from `oma scholar cite`, never from memory. A field its record lacks stays missing.

## Providers
`knows.academy` indexes **only 2026 papers** (mostly arXiv), so `search` asks it and **OpenAlex** at the same time; older work (Transformer 2017, classics, journals) comes from OpenAlex. **Semantic Scholar** (AI TL;DR, citation and influential-citation counts) is asked when OpenAlex has nothing, or always with `--always-fallback`. When only OpenAlex has the paper, its abstract is the input for Generate. More, with notes on trust: `resources/fallback-providers.md`.

`search` returns JSON with `primary` (always `knows.academy`), `fallback` (`openalex`, `semanticscholar`, or `null`: which of the two added results), and `results`, each with its `source`. A paper that two sources return is listed once. When knows.academy is unreachable, `get knows:...` takes the slug from the record_id and asks OpenAlex; that result has `fallback: "openalex"` and holds metadata and abstract.

## Quick Reference
```bash
# Search knows.academy and OpenAlex
oma scholar search "diffusion super resolution"
oma scholar search --year-min 2024 "vision language action"

# One specific paper: the top hit of each source and a recommendation
oma scholar resolve "Attention Is All You Need"

# Sidecar from knows.academy: whole, or claims only
oma scholar get "knows:generated/reconvla/1.0.0"
oma scholar get --section statements "knows:generated/reconvla/1.0.0"

# By DOI or OpenAlex W-id, also when knows.academy is down
oma scholar get "10.48550/arXiv.1706.03762"
oma scholar get "W2147144213"

# Semantic Scholar: AI TL;DR and citation counts
oma scholar get "arXiv:1706.03762"
oma scholar get "CorpusId:13756489"

# Reference entry from the record of the DOI's registry; --style bibtex (default), apa or ieee
oma scholar cite "10.1109/CVPR.2016.90"
oma scholar cite "arXiv:1706.03762" --style apa

# Lint: strict for your own output, lenient for fetched records, warnings as failures in CI
oma scholar lint paper.knows.yaml
oma scholar lint --lenient remote.knows.yaml
oma scholar lint --fail-on-warning paper.knows.yaml

# Raw API when the CLI is not available (more in resources/api-endpoints.md)
curl -s "https://knows.academy/api/proxy/search?q=..."
curl -s "https://knows.academy/api/proxy/sidecars/<encoded-id>"
curl -s "https://knows.academy/api/proxy/partial?record_id=<id>&section=statements"
curl -s "https://knows.academy/api/proxy/jobs/stats"   # platform health and current counts
```

Sidecars from knows.academy can hold references that lead nowhere (a typo in `subject_ref`/`object_ref`); `--lenient` turns those into warnings.

### Configuration
The `oma scholar` CLI always uses `https://knows.academy` and reads no config file. One key exists for raw HTTP use only: when calling the API without the CLI against a self-hosted Knows instance, take the host from `scholar.base_url` in `.agents/oma-config.yaml`, falling back to `api.base_url` in `config/scholar-config.yaml`.

## When it fails

| Issue | Solution |
|-------|----------|
| `[ERROR] *.value: numeric value '22' is quoted` | Remove quotes: `value: '22'` -> `value: 22` |
| `[ERROR] provenance.actor.type: 'ai' is not allowed` | Change to `tool`, `person`, or `org` |
| `[ERROR] *.type: use \`statement_type\` instead of \`type\`` | Rename `type` -> `statement_type` (or `evidence_type`/`predicate`/`artifact_type`) |
| `[ERROR] provenance.actors: v0.9 spec uses singular \`actor\`` | Replace `actors: [{...}]` array with `actor: {...}` object |
| `[ERROR] *.object_ref: reference 'X' does not match any defined id` | Fix the `subject_ref`/`object_ref` to point to a real id, or use `--lenient` for a record of others |
| `[WARN] relations: avg relations/statement is N.NN (target ≥ 1.5)` | See guardrail 5 |
| `[WARN] statements: only N statements; most papers warrant ≥ 8` | Expected from an abstract only; a full paper should reach 15+ |
| `[WARN] *.predicate: past-tense '...' is suspicious` | Switch to present tense (`evaluated_on` -> `evaluates_on`) |
| YAML won't parse | Check indentation; numbers/booleans must be unquoted; strings with `:` need quotes |
| Remote API returns empty results | Try a broader query; check `/api/proxy/jobs/stats` |
| `knows.academy search failed: fetch failed` (stderr) | Platform timeout; the other sources still answer; retry later for sidecars |
| `openalex error: HTTP 403` or `429` (stderr) | Older papers are missing from the result: say so, and set `OPENALEX_API_KEY` (`resources/setup-openalex.md`) |
| `semanticscholar error: HTTP 429` (stderr) | Anonymous pool throttled; the CLI retries once, then skips the source. Set `S2_API_KEY` (free form at semanticscholar.org/product/api) for a dedicated limit |

## Hand over
- Web search outside academic literature: `oma-search`. Translating a paper: `oma-translation`. Only the text of a PDF: `oma-pdf`.
- Submitting sidecars to knows.academy, and peer review with an editorial system, are not done here.

What to load, and when: `references/_shared/core/context-loading.md`.