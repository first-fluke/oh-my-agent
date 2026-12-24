# Checklist: before you hand a sidecar over (v0.9.0)

For local-profile output of Generate and Review. A command, the sidecar, or its
source proves each point. Preserve wider canonical shapes in imported records
(including author objects, imported provenance, and normative modality); report
incompatibilities instead of destructively normalizing them.

- [ ] `oma scholar lint` ends without an error, and the report names the warnings
  that are left; one about a recommended key is usually acceptable for a local
  draft. The lint covers the mechanical rules in `sidecar-spec.md`, not the
  complete canonical schema
- [ ] Each `doi`, `venue`, `year`, ORCID, URL, author, and affiliation can be found
  in the source or in the enrichment result; the others are omitted, not guessed
- [ ] Each number and quotation in a statement can be found in the source
- [ ] `statement_type`, `modality`, `evidence_type`, and `artifact_type` values come
  from the `sidecar-spec.md` tables (review sidecars use the same
  `statement_type` enum; there is no `review_comment`)
- [ ] `source_anchors` reference a `representation_ref` that exists (e.g.,
  `rep:paper-pdf`)
- [ ] Abstract, methods, results, discussion, and limits each have a statement, or
  the report names the section that has none
- [ ] The sidecar of a complex paper has at least 15 statements
- [ ] Review sidecars (Mode 3): cross-record refs use the `record_id#local_id`
  grammar (e.g., `knows:examples/resnet/1.0.0#stmt:main-contribution`); bare
  foreign ids are still errors

## Final Report to User

Include:
- Output file path
- Counts: `statements`, `evidence`, `relations`, `artifacts`
- Ratio: relations/statements (diagnostic target 1.5; no fabricated links)
- Lint status: clean / N warnings / N errors
- Fields explicitly omitted due to anti-fabrication (e.g., "DOI not visible; please paste if you have it")
