---
name: oma-observability
description: Design or troubleshoot telemetry, SLOs, and incident diagnostics.
  Route to the relevant signal, system boundary, or vendor guide.
---

# Observability

For design, tuning, review and incident work on telemetry: metrics, logs, traces, profiles, cost, audit and privacy, across services, clouds and tenants. The skill finds the one guide for the question.

## Steps
1. Follow `resources/execution-protocol.md`: name the question and the system boundary it is about, and open the one guide that the table in References names for it. Nothing else is loaded in advance. Record the guide, and any vendor category chosen for a setup, with subject `observability.route-selection` per `references/_shared/runtime/route-selection.md`. When a vendor's own skill fully covers the setup, use that one instead of repeating its docs.
2. Read the evidence that is there: OTel and vendor configs, dashboards, alert rules, deployment topology, telemetry samples, incident signals. State which evidence is missing; without telemetry samples, give the steps to instrument and collect before you analyze.
3. Work out the setup, migration, tuning, alert, trace, or forensics guidance. Write observability-as-code, config, or docs only when requested. Before you choose the replacement in a migration, verify its upstream support and compatibility.
4. Verify CNCF or vendor status at `https://landscape.cncf.io` when the answer depends on it.
5. Check pipeline health, clock skew, cardinality, retention, privacy, and audit concerns (Guardrails 1 and 4). Before you deliver a change, go through the items of `resources/checklist.md` that apply, starting with §1 Setup validation, and report checks that were not run.
6. Report the recommendation, evidence, risks, and handoffs in the order of `resources/execution-protocol.md` Step 4.

Call: `/oma-observability --investigate "5xx spike in checkout"`. Another skill passes the intent, the system boundary, and the evidence, and gets back guidance, checks, and any vendor handoff.

## Guardrails
1. Before declaring a setup complete, verify pipeline health, clock synchronization, cardinality limits, and retention against the project's requirements. Record checks that could not run.
2. Verify current upstream support, attribute stability, and migration guidance when they affect the recommendation. Use official project documentation and CNCF status; stored versions are assumptions, not proof of current status.
3. Use W3C Trace Context by default, with cloud translations from `resources/boundaries/cross-application.md` where required.
4. Apply PII redaction and sampling-aware baggage controls at collection. Check retention, erasure, and audit requirements for the target system.
5. Deliver working configuration or explicitly labeled proposals. Scaffolds and unverified checks cannot count as completed setup.
6. Use existing OMA skill names for cross-skill handoffs; do not present future skills as available.

## Hand over
Out of scope here:
- Prompt versions, evaluations, and quality scores of LLM apps: Langfuse, Arize Phoenix, LangSmith, or Braintrust. Speed, tokens, and errors of the model calls belong here.
- Data pipeline lineage: OpenLineage + Marquez, dbt test, or Airflow lineage backends.
- IoT, hardware, or datacenter physical-layer telemetry (IPMI, BMC, SNMP): vendor DCIM tooling (Nlyte, Sunbird, Device42).
- Orchestrating chaos experiments: Chaos Mesh, Litmus, Gremlin, or ChaosToolkit. This skill only reads their telemetry.
- GPU and TPU infrastructure: NVIDIA DCGM Exporter + Prometheus.
- Software supply chain (SBOM, attestation): sigstore (cosign / rekor), the in-toto framework, SLSA level attestations.
- On-call rotation, paging, escalation: PagerDuty, Jira Service Management, or Grafana Cloud IRM.
- Full TLS packet inspection: packet-analysis or vendor TLS inspection tooling.
- Security scanning, skill or MCP audits, penetration tests: `oma-security`. This skill keeps security telemetry: audit trails, WAF signals, PII redaction.

## Integrations

| Skill | Integration point |
|-------|------------------|
| `oma-debug` | Production-failure evidence comes here: pull traces and logs by `trace_id` (resolve it from `request_id` when that is all the reporter has) and run `resources/incident-forensics.md` 6-dimension localization (code, service, layer, host, region, infra). Reproduction, the fix, and the regression test stay in `oma-debug` |
| `oma-qa` | Supplies review inputs, not the review: Core Web Vitals targets (INP/LCP/CLS) from `resources/layers/L7-application/web-rum.md` and backend latency evidence from `resources/signals/traces.md`. `oma-qa` owns the performance review and verdict |
| `oma-tf-infra` | Writes and reviews the Terraform that provisions Collectors, backends, and IAM. This skill supplies the requirements: topology (`resources/transport/collector-topology.md`), transport choice, retention (`resources/meta-observability.md` Section D), and release metadata. Neither skill ships ready-made observability modules |
| `oma-security` | Source, skill, and MCP scanning and scoped penetration tests. This skill hands over security findings surfaced by telemetry and keeps only the telemetry side: `resources/signals/audit.md`, `resources/layers/L7-application/waf.md`, `resources/signals/privacy.md` |
| `oma-search` | Vendor and upstream documentation lookup (`/oma-search --docs "<vendor> <topic>"`) when no vendor-owned skill is installed, and live CNCF or vendor status checks |
| `oma-scm` | Deployment SHA → `service.version` OTel attribute + release marker events; see `resources/boundaries/release.md` |
| `oma-backend` | Propagator and baggage rules (`resources/boundaries/cross-application.md`); DB N+1 and messaging span patterns in `resources/signals/traces.md` §2–§3 |
| `oma-frontend` | `resources/layers/L7-application/web-rum.md` INP/LCP/CLS checklist |
| `oma-mobile` | `resources/layers/L7-application/mobile-rum.md` offline-queuing pattern |
| `oma-db` | `resources/signals/traces.md` §2 DB patterns (N+1, connection pool) |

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

## Versioning & Deprecation

Nothing here is updated on a schedule, and `https://landscape.cncf.io` is the live state of CNCF projects: verify at use time when the answer depends on it. `resources/standards.md` holds the single statement on spec and semconv currency, without version pins per file. Where content depends on an attribute's stability tier, the tier stands inline; confirm it in the semconv registry when it matters. Who maintains this skill changes it when:
- an OTel semconv promotion (Development → RC → Stable) affects attributes cited here: `resources/standards.md` and the affected file;
- an attribute is deprecated: its name in all citing files;
- the CNCF status of a vendor or project in `resources/vendor-categories.md` changes (Graduated, Archived, acquired): the vendor table;
- a topic is new: a row in References, and its words in `.agents/hooks/core/triggers.json`.