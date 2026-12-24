# Observability Agent - Execution Protocol

## Step 0: Parse Query

1. **Extract flags** from the query string:
   - `--setup`, `--migrate`, `--investigate`, `--alert`, `--trace`, `--tune`, `--route`: force the intent
   - `--multi-tenant`, `--multi-cloud`: force the boundary
   - `--layer=L3|L4|mesh|L7`, `--signal=metrics|logs|traces|profiles|cost|audit|privacy|llm`: open the guide of that name in `resources/layers/` or `resources/signals/`
   - `--strict`: require Stable semconv only; reject Development/Experimental attributes
2. **Extract ambient context** from user message or project files:
   - Target platform: k8s, serverless (Lambda/Cloud Run), VM, bare metal
   - Scale tier: single-service, multi-service, multi-region
   - Compliance requirements: SOC2, ISO 27001, GDPR, PIPA
3. **Log** resolved flags and ambient context for transparency

## Step 1: Choose the Guide

1. The table in `SKILL.md` §References names one guide for each kind of question. A flag limits the choice to the rows that name it; without a flag, take the row that fits the request. If two fit, an incident goes first; otherwise the project decides (a Collector that already runs is `tune`, not `setup`).
2. Open that one guide. Open a second one only when a concrete question needs it.
3. If no guide covers the question, say so, and name the tool or the skill that does.
4. **Sparse-context gate**: before going on, check that the context is sufficient for the chosen intent. Minimum:
   - `investigate`: service name OR symptom category (error code, metric name) OR time window
   - `setup` / `migrate`: target platform (k8s/serverless/VM) OR language/framework
   - `alert`: SLI target or service name
   - `trace`: at least one boundary hint (service hop, mesh, cloud)
   - `tune`: signal type (metrics/logs/traces) OR problem (cost/cardinality/MTU)
   - `route`: tenant OR region OR cloud axis

   If the minimum is not present, inspect available project context first. Ask only for information that affects the next decision and cannot be recovered locally; continue independent inspection while waiting, following the shared execution policy.
5. Log the chosen guide and whether selection was `flag` or `auto`, plus any clarification requested

## Step 2: Collect Reference Material

1. Verify current official project documentation and CNCF status yourself when support or maturity affects the decision. Do not treat an old timestamp or version pin as proof of current status
2. For commercial vendor references, check whether a vendor-owned skill is installed locally before suggesting manual setup

## Step 3: Validate Against Constraints

1. Compare the proposed design with the relevant categories of `resources/anti-patterns.md`. Open the guide that a line names only when the design makes that mistake
2. Consult only the applicable sections of `resources/checklist.md`; report executed checks separately from proposed checks
3. For setup, configuration changes, or label/cardinality design, use the relevant preview in `resources/meta-observability.md` and flag unbounded dimensions. For investigation or routing, load it only when pipeline health or cardinality is implicated
4. If `--strict` flag is set → reject any semconv attribute in Development or Experimental stability tier; cite stable alternative
5. If PII is involved → apply `resources/signals/privacy.md` redaction and sampling-aware baggage rules at collection, not only at storage
6. If `--multi-tenant` → apply `resources/boundaries/multi-tenant.md` isolation rules. If `--multi-cloud` → apply `resources/boundaries/cross-application.md` §6. For both, verify data residency is explicit

## Step 4: Present

Answer in this order:

1. The recommendation in two or three sentences, with the reason and the main risk. For an incident: the suspected cause and its evidence.
2. The complete files or commands, ready to apply. If a vendor-owned skill or another OMA skill takes over from here, name it.
3. How the user can see that it works: one command and the output to expect.
4. What was not checked, and what is still open. Put the checklist items that apply into the user's words.

Do not name files or intents of this skill: they are notes for you, not an answer.

## On Error

See `resources/checklist.md §7 Recovery` for recovery steps.
