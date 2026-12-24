---
name: oma-observability
description: Design or troubleshoot telemetry, SLOs, and incident diagnostics.
  Route to the relevant signal, system boundary, or vendor guide.
---

# Observability Agent - Intent-based Router

## Scheduling

### Goal
Route, design, tune, and review observability work across MELT+P signals, layers, boundaries, vendor categories, transport choices, meta-observability, and incident forensics.

### Intent signature
- User asks for observability, telemetry, OTel, metrics, logs, traces, profiles, SLOs, RUM, APM, incident forensics, trace propagation, transport tuning, or observability-as-code.
- User needs vendor/category routing or observability architecture instead of a single vendor's already-covered setup.

### When to use
- Setting up an observability pipeline (OTel SDK + Collector + vendor backend)
- Designing traceability across service and domain boundaries (W3C propagators, baggage, multi-tenant, multi-cloud)
- Tuning transport layer (UDP/MTU, OTLP gRPC vs HTTP, Collector DaemonSet vs sidecar topology)
- Running incident forensics (6-dimension localization: code / service / layer / host / region / infra)
- Selecting a vendor category (OSS full-stack vs commercial SaaS vs high-cardinality specialist vs profiling specialist)
- Implementing observability-as-code (Grafana Jsonnet dashboards, PrometheusRule CRD, OpenSLO YAML, SLO burn-rate alerts)
- Meta-observability (pipeline self-health, clock skew detection, cardinality guardrails, retention matrix)
- Covering the MELT+P signal set: metrics, logs, traces, profiles (OTEP 0239), cost (OpenCost), audit (SOC2/ISO), privacy (GDPR/PIPA)
- Evaluating log-pipeline migrations against current upstream support and project requirements

### When NOT to use
- Prompt versions, evaluations, and quality scores of LLM apps: use Langfuse, Arize Phoenix, LangSmith, or Braintrust directly (speed, tokens, and errors of the model calls belong here)
- Data pipeline lineage: use OpenLineage + Marquez, dbt test, or Airflow lineage backends
- IoT / hardware / datacenter physical-layer telemetry (IPMI, BMC, SNMP); use vendor DCIM tooling (Nlyte, Sunbird, Device42)
- Chaos engineering orchestration: use Chaos Mesh, Litmus, Gremlin, or ChaosToolkit (this skill consumes their telemetry; it does not orchestrate chaos)
- GPU / TPU infrastructure observability: use NVIDIA DCGM Exporter + Prometheus
- Software supply chain (SBOM, attestation): use sigstore (cosign / rekor), in-toto framework, SLSA level attestations
- Incident response workflow (on-call rotation, paging, escalation); use PagerDuty, Jira Service Management, or Grafana Cloud IRM
- Full TLS packet inspection: use packet-analysis or vendor TLS inspection tooling
- Security scanning, skill/MCP audits, or penetration testing: use `oma-security` (this skill covers security telemetry only: audit trails, WAF signals, PII redaction)
- Single-vendor setup already fully covered by that vendor's own published skill; invoke the vendor skill directly

### Expected inputs
- Observability intent, target system, architecture boundary, signals, vendor context, and incident symptoms if any
- Existing OTel/collector/vendor configs, dashboards, SLOs, trace/log/metric examples, or deployment topology

### Expected outputs
- Routed observability guidance, setup/migration/tuning plan, incident-forensics path, alerting/SLO guidance, or observability-as-code recommendations
- Transport, meta-observability, privacy, audit, and retention checks
- Vendor delegation target when appropriate

### Dependencies
Load resources conditionally: the execution protocol, then the one guide that the table in §References names. No reference is a mandatory preload.

- Guides under `resources/`, and the OTel, W3C, and CNCF sources they name
- Optional CLI/config tooling from the target stack

## Structural Flow

### Transitions
- If a vendor-owned skill fully covers setup, delegate instead of duplicating docs.
- If migration is requested, verify upstream support and compatibility before choosing a replacement.

### Failure and recovery
- If live CNCF/vendor status is load-bearing, verify current status.
- If telemetry samples are missing, provide instrumentation/collection steps before analysis.
- If scope belongs to out-of-scope domains, route to external authoritative tools.

### Exit
- Success: observability path is routed, evidence-backed, and checks are explicit.
- Partial success: missing telemetry, stale vendor status, or external-domain handoff is explicit.

## Logical Operations

### Canonical workflow path
1. Follow `resources/execution-protocol.md`: name the question and the system boundary it is about, and open the guide that §References names for it. Record the guide, and any vendor category chosen for a setup, with subject `observability.route-selection` per `references/_shared/runtime/route-selection.md`.
2. Read the available evidence: OTel and vendor configs, dashboards, deployment topology, telemetry samples, or incident signals. State which evidence is missing.
3. Produce the setup, migration, tuning, alert, trace, or forensics guidance; write observability-as-code, config, or docs only when requested.
4. When CNCF/vendor status is load-bearing, verify live state at `https://landscape.cncf.io`.
5. Check pipeline health, clock skew, cardinality, retention, privacy, and audit concerns (Guardrails 1 and 4).
6. Report the recommendation, evidence, risks, and handoffs in the order of `resources/execution-protocol.md` Step 4.

### Resource scope and effects
Reads observability config, dashboards, alert rules, instrumentation, and the incident symptoms, logs, metrics, traces, and profiles the user supplies. Output is guidance by default; a requested change may modify observability config, dashboards, alert rules, and instrumentation docs. Network access covers vendor or CNCF status checks and telemetry backends when a check needs them. Vendor-specific implementation is routed to vendor-owned skills or external tools.

### Guardrails
1. Before declaring a setup complete, verify pipeline health, clock synchronization, cardinality limits, and retention against the project's requirements. Record checks that could not run.
2. Verify current upstream support, attribute stability, and migration guidance when they affect the recommendation. Use official project documentation and CNCF status; stored versions are assumptions, not proof of current status.
3. Use W3C Trace Context by default, with cloud translations from `resources/boundaries/cross-application.md` where required.
4. Apply PII redaction and sampling-aware baggage controls at collection. Check retention, erasure, and audit requirements for the target system.
5. Deliver working configuration or explicitly labeled proposals. Scaffolds and unverified checks cannot count as completed setup.
6. Use existing OMA skill names for cross-skill handoffs; do not present future skills as available.

### Invocation
For example: `/oma-observability --investigate "5xx spike in checkout"`.
Other skills pass the intent, system boundary, and evidence; the result returns guidance, checks, and any vendor handoff.

### Integrations with OMA Ecosystem

| Skill | Integration point |
|-------|------------------|
| `oma-debug` | Production-failure evidence comes here: pull traces and logs by `trace_id` (resolve it from `request_id` when that is all the reporter has) and run `resources/incident-forensics.md` 6-dimension localization. Reproduction, the fix, and the regression test stay in `oma-debug` |
| `oma-qa` | Supplies review inputs, not the review: Core Web Vitals targets (INP/LCP/CLS) from `resources/layers/L7-application/web-rum.md` and backend latency evidence from `resources/signals/traces.md`. `oma-qa` owns the performance review and verdict |
| `oma-tf-infra` | Writes and reviews the Terraform that provisions Collectors, backends, and IAM. This skill supplies the requirements: topology (`resources/transport/collector-topology.md`), transport choice, retention (`resources/meta-observability.md` Section D), and release metadata. Neither skill ships ready-made observability modules |
| `oma-security` | Source, skill, and MCP scanning and scoped penetration tests. This skill hands over security findings surfaced by telemetry and keeps only the telemetry side: `resources/signals/audit.md`, `resources/layers/L7-application/waf.md`, `resources/signals/privacy.md` |
| `oma-search` | Vendor and upstream documentation lookup (`/oma-search --docs "<vendor> <topic>"`) when no vendor-owned skill is installed, and live CNCF or vendor status checks |
| `oma-scm` | Deployment SHA → `service.version` OTel attribute + release marker events; see `resources/boundaries/release.md` |
| `oma-backend` | Propagator and baggage rules (`resources/boundaries/cross-application.md`); DB N+1 and messaging span patterns in `resources/signals/traces.md` §2–§3. Back-reference: `oma-backend/SKILL.md` §References "Observability handoff" |
| `oma-frontend` | `resources/layers/L7-application/web-rum.md` INP/LCP/CLS checklist. Back-reference: `oma-frontend/SKILL.md` §References "Observability handoff" |
| `oma-mobile` | `resources/layers/L7-application/mobile-rum.md` offline-queuing pattern. Back-reference: `oma-mobile/SKILL.md` §References "Observability handoff" |
| `oma-db` | `resources/signals/traces.md` §2 DB patterns (N+1, connection pool). Back-reference: `oma-db/SKILL.md` §References "Observability handoff" |

### Versioning & Deprecation

- **No per-file version pins**: `resources/standards.md` holds the single statement on spec and semconv currency. Where content depends on an attribute's stability tier, the tier is stated inline; confirm it in the semconv registry when it is load-bearing.
- **Update triggers** (not scheduled):
  - OTel semconv promotion (Development → RC → Stable) affecting attributes cited in this skill → update `resources/standards.md` and the affected file.
  - Attribute deprecation → replace the name across all citing files.
  - CNCF status change for a vendor/project named in `vendor-categories.md` (Graduated / Archived / acquired) → update the vendor table.
  - New topic → add a row to §References, and its words to `.agents/hooks/core/triggers.json`.
- **Authoritative live state**: `https://landscape.cncf.io` for CNCF project status. This skill does not promise to track it on any schedule; verify at use time if the information is load-bearing.

Before delivering observability changes, check the items of `resources/checklist.md` that apply, starting with §1 Setup validation; report checks that were not run.

## References

This table is the only place that says which guide to open. A flag limits the choice to the rows that name it. Paths are relative to the skill root.

| Question about | Open |
|----------------|------|
| Every request: flags, required context, shape of the answer | `resources/execution-protocol.md` |
| An incident or a symptom now: error rate, latency, "since the deploy"; missing forensic attributes (`--investigate`) | `resources/incident-forensics.md` |
| First setup of a service or cluster; choice of a tool, a vendor, or a vendor-owned skill; the price model of a vendor (`--setup`) | `resources/vendor-categories.md` |
| Moving off another tool, for example Fluentd or an APM (`--migrate`) | `resources/vendor-categories.md` section (h), and the current migration guide of that tool; a legacy APM can keep sending during the move when the OTel Collector has a receiver for its protocol |
| Alert, SLI, SLO, error budget, burn rate (`--alert`) | `resources/boundaries/slo.md` |
| Trace that breaks between services, clouds, or vendors; propagators, baggage, `request_id`; outage of a third party (`--trace`, `--multi-cloud`) | `resources/boundaries/cross-application.md` |
| Istio, Linkerd, or Envoy; instrumentation without code; trace that breaks at a proxy | `resources/layers/mesh.md` |
| Data that does not arrive, Collector health, clock skew, retention; number of series, label explosion, a metrics bill that jumped (`--tune`) | `resources/meta-observability.md` |
| Volume of traces, head or tail sampling (`--tune`) | `resources/transport/sampling-recipes.md` |
| StatsD or UDP drops, MTU, fragmentation (`--tune`) | `resources/transport/udp-statsd-mtu.md` |
| OTLP over gRPC or HTTP, proxy or firewall, compression, batches and queues (`--tune`) | `resources/transport/otlp-grpc-vs-http.md` |
| Where Collectors run: agent, sidecar, gateway, fan-out (`--tune`, `--route`) | `resources/transport/collector-topology.md` |
| Tenants or regions kept apart: isolation, routing and sampling per tenant, data residency (`--route`, `--multi-tenant`) | `resources/boundaries/multi-tenant.md` |
| Release markers, canary analysis, feature flags, GitOps drift | `resources/boundaries/release.md` |
| Dashboards, alert rules, SLOs, or Collector config in git; tests of rules in CI | `resources/observability-as-code.md` |
| Metric names, histogram buckets, exemplars, labels | `resources/signals/metrics.md` |
| Log agent or pipeline, structured logs, trace ID in logs | `resources/signals/logs.md` |
| Span design; database (N+1, connection pool) and messaging patterns | `resources/signals/traces.md` |
| Continuous profiling, flame graphs, heap or CPU compared between releases | `resources/signals/profiles.md` |
| Cost per tenant, namespace, or workload; OpenCost, FinOps unit cost | `resources/signals/cost.md` |
| Audit trail, compliance evidence, retention schedule, tamper evidence | `resources/signals/audit.md` |
| Personal data: redaction, pseudonyms, transfer across borders, access to the backend | `resources/signals/privacy.md` |
| Calls to a language model: slow, failing, tokens used; prompts in telemetry | `resources/signals/llm.md` |
| Browser: RUM, Core Web Vitals, source maps, session replay | `resources/layers/L7-application/web-rum.md` |
| Mobile app: RUM, offline queue, app start, ANR | `resources/layers/L7-application/mobile-rum.md` |
| Crashes: crash-free rate, symbolication, grouping, relation to a release | `resources/layers/L7-application/crash-analytics.md` |
| WAF: 403 at the edge while the backend looks fine, false positives, ruleset rollout, fail-open or fail-closed | `resources/layers/L7-application/waf.md` |
| VPC flow logs, PMTUD black holes, IP reachability | `resources/layers/L3-network.md` |
| TCP retransmits or RTT, load-balancer idle timeouts, QUIC, eBPF | `resources/layers/L4-transport.md` |
| Attribute names and their stability, W3C Trace Context and Baggage rules, OSI scope, clocks | `resources/standards.md` |
| Check of a design against known failures | `resources/anti-patterns.md` (affected category only) |
| Checks before delivery | `resources/checklist.md` (applicable sections only) |
| Shape of the result for a first setup or a log migration | `resources/examples.md` |