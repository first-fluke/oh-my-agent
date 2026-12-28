---
name: oma-backend
description: Implement server APIs, authentication, and application data access.
  Schema modeling and query tuning use oma-db.
---

# Backend

For server APIs (REST, GraphQL), authentication, business logic, background jobs, and the data access and migrations an API change needs, built the way the project builds them already.
Schema modeling, index design and query tuning belong to `oma-db`, web interfaces to `oma-frontend`, native apps to `oma-mobile`.

## Steps
1. Detect the stack (see Stack) and find the router, service, repository, model, migration and test that the change touches. If the schema is the main part and the API only follows it, coordinate with `oma-db`. Setting up the auth server, with its DB adapters and server libraries, stays here.
2. Find files and symbols with the configured code-intelligence provider. `references/_shared/core/code-intelligence.md` lists its operations and says what to do when it does not know a language or does not answer.
3. Read the routes, services, repositories, models, schemas and config that are there, and the stack reference where the task needs it. For relation loading, transactions, ORM performance or an N+1 risk, read `resources/orm-reference.md`.
4. Implement with validation, business logic, persistence and tests, by the Core Rules. `resources/execution-protocol.md` has the order of the work and what a `tdd` task adds.
<!-- oma-docs:ignore-start -->
5. Choose the verification commands of the project: lint, typecheck, tests, and migrations when the schema changes; the `verify:` commands in `stack/stack.yaml` come first when present. Run them only when the user or the active workflow requires it. Repair the cause of a check that fails before handoff.
<!-- oma-docs:ignore-end -->
6. Go through the applicable items of `resources/checklist.md` and report the changed behavior, which checks ran and what was not verified, and open risks. When a secret or a service is missing, report the blocker and keep the code configurable.

## Architecture Pattern

```
Router (HTTP) → Service (Business Logic) → Repository (Data Access) → Models
```

- **Router**: receives HTTP requests, validates input, calls the Service (injected through the framework's DI), and returns the response
- **Service**: owns business decisions, Repository composition, and external API calls
- **Repository**: encapsulates DB CRUD and query logic and returns ORM entities

## Core Rules
Apply framework, library, architecture, and data-model defaults only when the target project has no established choice. Scoped edits do not authorize a stack migration or unrelated infrastructure.

1. **Clean architecture**: router → service → repository → models
2. **No business logic in route handlers**
3. **All inputs validated** with your stack's validation library
4. **Parameterized queries only** (never string interpolation)
5. **JWT + Argon2id for auth** (bcrypt acceptable for legacy compatibility); rate limit auth endpoints
6. **Async where supported**; type annotations on all signatures
7. **Custom exceptions** via centralized error module (not raw HTTP exceptions)
8. **Explicit ORM loading strategy**: do not rely on default relation loading when query shape matters
9. **Explicit transaction boundaries**: group one business operation into one request/service-scoped unit of work
10. **Safe ORM lifecycle**: do not share mutable ORM session/entity manager/client objects across concurrent work unless the ORM explicitly supports it
11. **Config from the environment; a fallback is declared, never implied**: DB URLs, API keys, secrets, and feature flags come from environment variables or a secret manager, never from source. A missing credential fails with a clear error by default. A deterministic local fallback is written only when the integration is declared key-optional (a key provisioned later, a demo from a clean checkout) or a test/demo mode is explicitly selected: keep the real call and the fallback as separate env-conditional branches, mark the fallback `// TODO(oma-deferred): integrate <vendor> when key is provisioned`, and label its output as simulated. A simulated payment, authentication, mail, or other effect is never reported as a completed real operation, and shipping only the fallback leaves the spec unmet.
12. **Stateless services**: no in-memory session or user state between requests; use external stores (DB, Redis, cache) for shared state
13. **Backing services as resources**: DB, queue, cache, mail are swappable attached resources connected via config; Repository layer must not assume a specific instance

A change that alters the schema, an API, auth or a service contract may also need new generated clients or migration files. Call external APIs and backing services only when the task requires it.

## Stack
1. **Project files first**: read the existing code and the package manifests (pyproject.toml, package.json, Cargo.toml, go.mod, pom.xml, etc.).
2. **Stack reference second**: use `stack/` when present; otherwise the matching `variants/<language>/`. An installed project with a chosen preset has `stack/` and no `variants/`; the plugin and source layouts have `variants/` and no `stack/`. It adds conventions and snippet templates; the project's own code wins.
3. **Neither applies**: ask the user or suggest running `/stack-set`.

The files in that folder:

<!-- oma-docs:ignore-start -->
- `stack.yaml` (SSOT): the structured declaration (`language`, `framework`, `orm`) and the `verify:` contract. `oma verify agent backend` runs the `verify:` block of `stack/stack.yaml`. The manifest's JSON Schema is `variants/stack.schema.json` in the plugin and source layouts; an installed project does not carry it.
- `tech-stack.md`: the same for a human reader; `stack.yaml` wins on conflict.
- `snippets.md`: code to copy. `api-template.*`: the API template.
<!-- oma-docs:ignore-end -->

## When it is needed
- A failure you have seen: `resources/error-playbook.md`. The same failure before, or a retrospective: `references/_shared/conditional/experiments.md`.
- Propagators and baggage, span conventions, log correlation, PII redaction: `../oma-observability/SKILL.md` §Integrations.
- `/stack-set` generates this skill's `stack/`: `resources/stack-generation.md`.
- An unclear request: `references/_shared/core/clarification-protocol.md`. What to load: `references/_shared/core/context-loading.md`.