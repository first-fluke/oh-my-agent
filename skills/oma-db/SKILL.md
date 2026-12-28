---
name: oma-db
description: Design schemas and migrations, tune queries, or plan vector
  retrieval and database operations. Application API implementation uses
  oma-backend.
---

# Databases

For the data model, migrations, queries, vector search, capacity and backup of a database.
An API without a change of the schema belongs to `oma-backend`, infrastructure to `oma-tf-infra`, a final audit to `oma-qa`.

Read `references/_shared/rules/database.md` and apply it. It is the source for the data rules: model before engine, 3NF, BASE and ACID, schema views, integrity, concurrency, data standards, affected artifacts, anti-patterns, auditability, vector search, changes on live tables, query tuning, and application ownership of business logic.

## Steps
1. Decide whether the task is design, optimization, review, remediation, or implementation, and what it delivers. Gather business entities, events, access patterns, consistency needs, volume, latency, retention, and recovery targets. Where they are missing, state assumptions and ask for representative queries or flows.
2. Find files and symbols with the configured code-intelligence provider. `references/_shared/core/code-intelligence.md` lists its operations and says what to do when it does not know a language or does not answer.
3. Read the existing schemas, migrations, ERDs, queries, docs, and operational assumptions.
4. Classify the workload (OLTP, analytics, eventing, cache, search, mixed) and the data model (SQL, NoSQL, vector, mixed). Justify relational or non-relational explicitly, with the tradeoffs of engine, model, and indexes. A mostly relational workload gets 3NF unless denormalization is justified; a distributed or non-relational one is modeled around aggregates and access paths. When integrity or transaction requirements conflict with the chosen engine, show the tradeoff.
5. Design: document the external, conceptual, and internal schema; model the SQL or NoSQL structures (entities or aggregates), keys, indexes, constraints, and lifecycle fields; define integrity, transaction scope, isolation level, and transparency requirements.
6. Optimize: validate 3NF or the deliberate denormalization; tune indexes, partitioning, archival strategy, hot/cold split, capacity, and backup plan (`resources/query-tuning.md` for queries and indexes). For vector and RAG systems, include hybrid retrieval, embedding versions and the re-embedding migration, and tune ANN, chunking, filtering, reranking, and observability as one pipeline (`resources/vector-db.md`).
7. For affected triggers, stored procedures, functions, views, DB jobs, or ORM hooks, apply the application ownership review of `resources/anti-patterns.md` §5, with its alternatives, retention evidence, and responsibility boundaries. Existing usage gets the same strong improvement recommendation as new designs; a scoped query change does not require an unrelated database-wide migration, and the recommendation does not authorize the automatic removal of DB objects.
8. Run the project's migration, query-plan, or retrieval-quality commands only after you know the database engine and the migration tool. When the risk is high, deliver the design apart from the execution. Never execute a risky migration without explicit user intent and verification. Live schema or data changes, and moving business logic out of the DB, follow `resources/migration-playbook.md`.
9. Review schema and queries against `resources/anti-patterns.md` and the relevant sections of `resources/checklist.md`: integrity, consistency, backup and recovery. Where auditability or continuity gets weaker, propose alternatives closer to the ISO controls (`resources/iso-controls.md`). Update artifacts whose definitions or capacity assumptions changed.
10. Deliver the artifacts (see Deliverables by Scope) and note residual risks or validation steps.

The detail of each phase is in `resources/execution-protocol.md`. Apply framework, library, architecture, and data-model defaults only when the target project has no established choice. Scoped edits do not authorize a stack migration or unrelated infrastructure.

## Deliverables by Scope
A full modeling or design request gets what applies of this list, with the templates of `resources/document-templates.md`. Scoped tuning or migration work needs the changed artifacts, the SQL or plan evidence and the verification outcome; leave out unaffected documents.
- External schema summary by user/view/consumer
- Conceptual schema with core entities or aggregates and relationships
- Internal schema with physical storage, indexes, partitioning, and access paths
- Data standards table: name, definition, type/format, rule
- Glossary / terminology dictionary
- Capacity estimation sheet
- Backup and recovery strategy including full + incremental backup cadence
- For vector/RAG systems: embedding version policy, chunking policy, hybrid retrieval strategy, and re-index / re-embedding plan

## When it is needed
- Worked outputs for full design, RAG retrieval, live-table remediation, and DB business logic: `resources/examples.md`.
- A failure you have seen: `resources/error-playbook.md`. The same failure before, or a retrospective: `references/_shared/conditional/experiments.md`.
- DB span conventions (N+1, connection pool), cardinality budgets: `../oma-observability/SKILL.md` §Integrations.
- An unclear request: `references/_shared/core/clarification-protocol.md`. What to load: `references/_shared/core/context-loading.md`.