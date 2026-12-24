# Providers

`oma scholar search` asks knows.academy and OpenAlex at the same time, and
Semantic Scholar when OpenAlex has nothing. OpenAlex and Semantic Scholar make
the skill useful beyond the (currently 2026-only) knows.academy index.

## Coverage Matrix

| Source | Coverage | Gives | Doesn't give |
|--------|----------|-------|--------------|
| **knows.academy** | **2026 only**, mostly arXiv (verified empirically; current counts via `/api/proxy/jobs/stats`) | Full v0.9 sidecar (claims, evidence, relations, methods) | Pre-2026 papers, full text |
| **OpenAlex** | ~240M works, all years | Title, authors, year, venue, DOI, abstract (reconstructed), OA PDF URL, citation count, references | Structured claims/evidence (no sidecar) |
| **Semantic Scholar** | ~214M papers, all years (Ai2) | AI TL;DR, abstract (verbatim), citation + influential-citation counts, arXiv/DOI/CorpusId cross-ids, OA PDF URL | Structured claims/evidence; anonymous access 429s under load |

When a paper is in **both**, prefer knows.academy (richer structure). When a
paper is **only in OpenAlex** (most pre-2026 work), use OpenAlex metadata as
the source for **Mode 1 Generate**, where the host LLM produces a local sidecar from
the abstract.

## Search Logic

```
search "query"
   │
   ├─ knows.academy ─┐            sidecars (2026)
   ├─ openalex ──────┴──► one list: metadata + abstract, a repeated title once
   │     │
   │     no OpenAlex hits, or --always-fallback
   │     ▼
   └─ semanticscholar ──► added to the list: metadata + TL;DR + citations
                                  ↓
                             user wants deeper? → Mode 1 Generate locally
```

Commands, accepted id forms, the `search` output fields, and the `get`
fallback marker are in SKILL.md Quick Reference.

## Which Entry to Use

Use the OpenAlex entry for:

- **Pre-2026 papers**: knows.academy doesn't index them
- **Cross-archive coverage**: non-arXiv venues, journals, books
- **Citation counts**: knows.academy doesn't track citations; OpenAlex does
- **Reference resolution**: when a sidecar's `cites` predicate points to a paper not in knows.academy

Other sources add nothing for:
- Recent (2026) arXiv papers, since knows.academy has them with rich sidecars
- Full-text reading, since neither source provides full text; fetch the OA PDF and use `oma-pdf`

## Local Generate from an OpenAlex Result

When OpenAlex returns metadata + abstract, but you want a structured sidecar:

```
1. oma scholar get <doi>        → get title, authors, year, venue, abstract
2. (optional) download OA PDF   → oma-pdf to extract full text
3. Mode 1 Generate              → host LLM produces .knows.yaml using sidecar-spec.md
4. oma scholar lint             → validate locally
```

The locally-generated sidecar is **not registered** with knows.academy; it's
yours. If you want it shared, that's a separate publishing flow (out of scope
for this skill).

## Authentication

Without a key OpenAlex allows $0.10 a day (about 100 searches), shared by
everyone behind the same IP address; a free key has its own $1 a day. See
`setup-openalex.md`. The skill works without any key.

`oma scholar` reads:
- `OPENALEX_API_KEY`: passed as `?api_key=` (recommended)
- `S2_API_KEY`: Semantic Scholar key, passed as the `x-api-key` header

None are required. Without `S2_API_KEY`, Semantic Scholar uses the shared
anonymous pool, which 429s under load; the CLI retries once after a short
delay, then skips the source. Request a free key via the form at
https://www.semanticscholar.org/product/api (delivered by email; grants a
dedicated 1 req/sec).

## Trust Considerations

- **knows.academy sidecars are AI-generated**: all have `provenance.origin: machine`. Verified `lint_passed: true` is platform-internal; our local `oma scholar lint` still finds dangling refs in some of them (use `--lenient` when consuming)
- **OpenAlex metadata is curated**: generally reliable for title/authors/DOI/year, but venue and abstract can be missing for older works
- **Reconstructed abstracts** from OpenAlex's inverted index are exact (no paraphrasing), but punctuation/formatting may be lossy
- **Semantic Scholar TL;DRs are AI-generated** (Ai2's TLDR model): good `summary` seeds for Mode 1 Generate, but verify against the abstract before citing; citation counts differ from OpenAlex's (different corpora)

## Limitations

- arXiv-only papers without DOI may show `doi: None` in OpenAlex
- Some 2026 papers exist in both sources with slightly different titles; `resolve` does case-insensitive contain matching as a heuristic
- knows.academy proxy can timeout under load; the other sources still answer
- OpenAlex rate-limits: respect ~10 req/sec courtesy limit
