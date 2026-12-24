# oma-observability Checklist

> Consolidated verification checklist. Check the items that apply before shipping observability changes to production; report items that were not verified.
> Each item: action; criterion; priority.
> Source files live under `resources/` from the skill root.

## Priority legend

- **P0**: block ship; do not merge or deploy without this
- **P1**: must-before-prod; complete before promoting to production
- **P2**: this-sprint; schedule and close within the current sprint

---

## Section 1: Setup validation (pre-commit / pre-merge)

- [ ] Record the deployed OTel SDK and Collector versions; confirm the attribute names in use match the semconv those SDKs emit and the current registry (`standards.md §1`) (P0)
- [ ] Define `service.name`, `service.namespace`, `service.version` on every instrumented service OTel Resource; all three attributes present and non-empty (P0)
- [ ] Define `deployment.environment.name`, `cloud.provider`, `cloud.region`, `cloud.availability_zone` on every OTel Resource; required for region-dimension pivot in incident forensics (P0)
- [ ] Define `host.id`, `k8s.pod.name`, `k8s.node.name`, `k8s.cluster.name`, `container.id` on every Kubernetes workload Resource; required for server-dimension pivot (P0)
- [ ] Configure W3C Trace Context (`traceparent`) as default propagator; every HTTP/gRPC call between your own services must forward the header, an external vendor gets it only when it is on the allowlist (`boundaries/cross-application.md` §9); confirm by checking `trace_id` consistency across service log streams (P0)
- [ ] Verify W3C Baggage carries only allowed keys; `tenant.id`, feature flag state, deployment SHA, region hint are allowed; user email, session tokens, and credentials are prohibited per `standards.md §W3C Baggage` (P0)
- [ ] Strip or validate inbound baggage at ingress gateway; external callers must not inject arbitrary baggage into internal services (P0)
- [ ] Use only stable semconv groups (`service.*`, `k8s.*`, `http.*`, `db.*`, `network.*` core, `error.*`) for production SLO inputs; Development-tier attributes (`host.*`, `cloud.*`, `tls.*`, `network.connection.*`) must not feed SLOs (P0)
- [ ] Configure `memory_limiter` processor as the first processor in every Collector pipeline; `limit_percentage: 75`, `spike_limit_percentage: 20`, so that it refuses data from 55% (P0)
- [ ] Batch in the exporter (`sending_queue.batch`), or with the `queue_batch` processor in front of `prometheus_remote_write`, which has no such setting; the `batch` processor is deprecated (P1)
- [ ] Validate that OTLP transport choice matches topology; gRPC port 4317 for pod-to-pod; HTTP port 4318 for browser SDKs and proxy-traversal paths (P1)
- [ ] Verify UDP StatsD datagrams fit within path MTU; max 1472 B on standard Ethernet IPv4; use Unix Domain Socket (`unixgram`) for same-host paths (P1)
- [ ] Version all observability artifacts in git; dashboards, alert rules, SLO definitions, and Collector configs must be applied via CI/CD, not edited in the UI (P1)

---

## Section 2: Pre-production readiness

- [ ] Confirm matrix coverage gaps are identified and acknowledged; every uncovered cell in `matrix.md` has an explicit N/A rationale or a remediation plan (P1)
- [ ] Set cardinality budget per service; alert at 80% of budget (default 5 000 series/service); configure `count({job="<service>"}) > 4000` alert (P1)
- [ ] Allow-list metric attributes explicitly in the OTel SDK View; use `attribute_keys` to prevent unbounded label sets; never let raw `url.full`, `user.id`, `request.id`, `trace.id`, or `error.message` appear as metric labels (P0)
- [ ] Normalize high-cardinality route labels; the `transform` processor replaces UUIDs, then numeric path segments, with `/_` (e.g., `/users/42` → `/users/_`) and adds up the data points that now share a route (`meta-observability.md` C2) (P1)
- [ ] Define per-tenant sampling policy when multi-tenant; enterprise tenants may require 100% error retention + dedicated pipeline; free-tier tenants use probabilistic baseline (P1)
- [ ] Configure four-tier tenant isolation strategy; select Tier (soft label / routing / dedicated-collector / dedicated-backend) per tenant compliance obligation and document the decision (P1)
- [ ] Propagate `tenant.id` via W3C Baggage on all spans, logs, and metrics in multi-tenant services; use the canonical key `tenant.id`; do not use `customer_id`, `org_id`, or `account_id` as synonyms (P1)
- [ ] Verify `tenant.region` drives data residency routing; EU and KR tenants must have telemetry routed to compliant regional Collector pipelines before reaching a cross-region backend (P0)
- [ ] Configure two-tier Collector topology for Kubernetes; DaemonSet agent (`host_metrics`, `file_log`, `kubelet_stats`, `k8s_attributes`) forwarding to Deployment gateway (`tail_sampling`, exporters) (P1)
- [ ] Deploy the `load_balancing` exporter upstream of the `tail_sampling` processor; consistent hash by `trace_id` ensures complete traces arrive at the same gateway replica (P0)
- [ ] Confirm `exception.type`, `exception.message`, `exception.stacktrace`, `code.function.name`, `code.file.path`, `code.line.number` are populated on every ERROR span or on exception LogRecords joinable by `trace_id`/`span_id`; `span.recordException(e)` remains valid for atomicity, but the span-event form is deprecated since semconv 1.40 — set `OTEL_SEMCONV_EXCEPTION_SIGNAL_OPT_IN=logs/dup` during migration (P0)
- [ ] Confirm IP address logging is masked or hashed before long-term retention; IP addresses are personal data under GDPR Art. 4(1) and PIPA; apply prefix truncation or HMAC+salt at pipeline ingress (P0)

---

## Section 3: Production operations

- [ ] Scrape OTel Collector self-metrics (`otelcol_*`) from a separate Prometheus instance or second Collector; Collector failures must not destroy their own observability (P0)
- [ ] Check pipeline health per hop/exporter and implement completed synthetic backend-delivery probes where end-to-end verification is required; set policy-aware thresholds and monitor probe job freshness (`meta-observability.md` A5) (P0)
- [ ] Alert when more than 1% of export attempts fail for 5 minutes; divide by failed + sent (`meta-observability.md` Section F, Alert 2), because a ratio to sent alone stays silent when nothing gets through (P0)
- [ ] Alert on `otelcol_receiver_refused_spans > 0` sustained for 2 minutes; indicates queue full or parse failures (P0)
- [ ] Alert on Collector heap usage exceeding 50% of container memory limit; `otelcol_process_runtime_heap_alloc_bytes > 0.5 * container_limit`, before `memory_limiter` refuses data at 55% (P0)
- [ ] Configure NTP or chrony on all host VMs and Kubernetes nodes; clock drift must stay below 100 ms for reliable trace waterfall ordering (P0)
- [ ] Alert when a clock is off by more than 100 ms, or not synchronized, for 5 minutes (`meta-observability.md` Section F, Alert 3); triggers waterfall inversion risk (P0)
- [ ] Collect the clock offset of each host: node_exporter for systemd-timesyncd, the Collector receiver `chrony` for chrony; required for the clock drift alert to fire (P1)
- [ ] Configure tail_sampling policy with 100% error + 100% high-latency + 5-10% probabilistic baseline; gateway Collector only; `decision_wait: 30s` to buffer all spans (P1)
- [ ] Apply exporter retry configuration; `initial_interval: 5s`, `max_interval: 30s`, `max_elapsed_time: 300s`, `queue_size` in items (`sizer: items`) to handle transient backend unavailability without infinite queue growth (P1)
- [ ] Scrape Fluent Bit self-metrics at `:2020/api/v1/metrics/prometheus`; monitor `fluentbit_output_errors_total` alongside `otelcol_*` for unified pipeline health view (P1)
- [ ] Publish a meta-observability Grafana dashboard; must include the synthetic-probe delivery panel (`meta-observability.md` A5), receiver accepted vs refused, exporter sent vs failed, exporter queue size vs capacity, heap usage, clock drift heatmap, and top cardinality metrics table (P1)
- [ ] Enforce retention policy per signal; metrics: 15d full-res (30d where a 28-day SLO reads them) / 90d 5m / 2y 1h; operational logs: 7d / 30d / 90d; sampled traces: 30d; profiles: 14d (P1)

---

## Section 4: Incident forensics readiness

- [ ] Verify all MRA resource attributes are present on every signal before production; `service.name`, `service.namespace`, `service.version`, `deployment.environment.name`, `cloud.*`, `host.id`, `k8s.*`, `container.id` (P0)
- [ ] Confirm `trace_id` appears on every structured log record; log-trace join is impossible without it; set via OTel SDK current span context (P0)
- [ ] Confirm `span_id` appears on every structured log record alongside `trace_id`; required for sub-trace log correlation (P0)
- [ ] Inject `request_id` at the API gateway; propagate as `x-request-id` header; log on every record; expose to end user for support tickets (P1)
- [ ] Verify metric exemplars are enabled and linked to `trace_id`; required for metric-to-trace pivot in Step 2 of the 6-dimension narrowing flow (P1)
- [ ] Confirm the 6-dimension narrowing flow can execute in under 15 minutes; run a tabletop drill: symptom capture → trace_id acquisition → region → server → service → layer → code → cross-signal validation (P1)
- [ ] Validate vendor query patterns are documented for all backends in use; Honeycomb, Datadog, Grafana Tempo, Jaeger, Sentry, Elastic query syntax must be accessible during an incident (P1)
- [ ] Test log-trace join by `trace_id` across at least two services in the production environment; the join must return matching records within the same request's span (P1)
- [ ] Confirm release marker log events include `service.name`, `service.version`, `deployment.environment.name`, and deployment SHA; without markers, Step 5 release correlation in the forensics playbook is blind (P0)

---

## Section 5: Compliance & Audit

- [ ] Map audit record classes to approved retention and erasure/legal-hold rules; configure tamper protection and WORM only when the selected obligation requires it (P0)
- [ ] Implement a scheduled retention check against the approved per-class policy, including legal holds and eligible deletion; alert on a policy violation (P0)
- [ ] Include all six mandatory audit event categories; authentication, authorization, data access, administrative, security events, system events; before claiming SOC 2 or ISO 27001 compliance (P0)
- [ ] Carry required attributes on every audit event; `user.id` (pseudonymized), `actor.type`, `action`, `resource.type`, `resource.id`, `event.outcome` (P0)
- [ ] Implement PII redaction at pipeline ingestion; the Collector drops, masks, or hashes PII fields with a key (`signals/privacy.md` §6) before they reach any storage backend (P0)
- [ ] Enforce GDPR storage limitation; raw personal data must not exceed the retention period justified by the processing purpose; default operational logs ≤ 7 days raw (P0)
- [ ] Isolate record classes where their storage/access controls differ; personal audit records remain subject to privacy rules and documented erasure/retention exceptions (P0)
- [ ] Sign a Data Processing Agreement (DPA) with every observability vendor that receives personal data; required before routing production telemetry to SaaS backends (P0)
- [ ] Classify personal data and document permitted destinations, applicable GDPR Chapter V/PIPA Art.28-8 transfer grounds, safeguards, and any stricter residency contract before export; enforce the approved server-side policy (P0)
- [ ] Store pseudonymization keys separately from pseudonymized telemetry data; GDPR Art. 32 requires independent access control and audit trail for the key store (P1)
- [ ] Verify `user.id` and `user.email` are never used as metric labels; cardinality explosion and PII in TSDB are a double violation; use `filter` processor to drop any datapoint carrying these attributes (P0)

---

## Section 6: SLO & Release gate

- [ ] Define SLO with error budget policy for every user-facing service; SLO target, SLA target (SLA < SLO), 28-day rolling window, and burn-rate alert thresholds (P1)
- [ ] Implement multi-window burn-rate alerts in all three tiers: 14.4× over 1 hour, 6× over 6 hours, 1× over 3 days; windows, math, and PromQL in `boundaries/slo.md` §7; without the last tier a small steady error rate spends the budget unnoticed (P1)
- [ ] Store SLO definitions in OpenSLO YAML in git; treated as code; PR review required for any SLO target change (P1)
- [ ] Select SLI source from stable signals; mesh RED metrics or L7 application metrics preferred; log-based SLI is acceptable only as a fallback for un-instrumented services (P1)
- [ ] Configure canary analysis (Flagger or Argo Rollouts) to use SLI metrics as promotion gates; success rate threshold and latency p99 threshold both required (P1)
- [ ] Add memory saturation metric as a custom Flagger analysis gate; OOMKilled pods may not fail the success rate threshold before crashing; `container_memory_working_set_bytes` gate prevents silent OOM canary progression (P1)
- [ ] Emit `service.version` on all metrics, logs, and spans at deploy time; required for before/after comparison in canary analysis and in Step 3c of incident forensics (P0)
- [ ] Emit a structured release marker event at every deployment; must carry `service.name`, `service.version`, `deployment.environment.name`, deployment strategy, and deployment SHA (P0)
- [ ] Record SLO burn-rate threshold crossings as immutable audit events; provides compliance evidence for availability breach; cross-ref `signals/audit.md` (P1)
- [ ] Define rollback criteria and document the rollback procedure; include metric recovery verification steps in the runbook (P1)

---

## Section 7: Recovery

- [ ] Document Collector queue backpressure remediation runbook; steps: identify via `otelcol_exporter_queue_size` against `otelcol_exporter_queue_capacity`, scale gateway Collector replicas, check vendor rate limits (P1)
- [ ] Document clock drift remediation procedure; `chronyc makestep` for immediate re-sync; escalation to PTP for sub-millisecond requirements; check NTP source reachability if drift persists (P1)
- [ ] Document cardinality bomb mitigation procedure; identify offending metric with `topk(10, count({__name__!=""}) by (__name__))`, add `filter` processor to drop offending label, or `transform` processor to remove the label value (P1)
- [ ] Document Collector OOM recovery path; verify `memory_limiter` is configured; if OOM still reached, increase container memory limit or reduce `limit_percentage`; never disable `memory_limiter` (P1)
- [ ] Document vendor fallback plan for observability backend outage; identify secondary backend or local Collector buffering strategy; `sending_queue` with `queue_size` provides short-term buffering (P2)
- [ ] Document PII incident response procedure; GDPR Art. 33 breach notification to supervisory authority within 72 hours; identify affected telemetry stores, scope the affected data subjects, and engage DPO (P0)
- [ ] Document audit log retention violation response; verify the lock and lifecycle policy against the approved per-class schedule (`signals/audit.md`); restore from backup if records were deleted before their approved period; remove records kept past it (P0)
- [ ] Test Flagger auto-rollback by injecting a synthetic error rate above the failure threshold in a staging environment; verify rollback completes before the `progressDeadlineSeconds` expires (P2)
- [ ] Validate that `memory_limiter` refused spans alert fires before Collector OOM; run a controlled load test; confirm `otelcol_processor_memory_limiter_refused_spans > 0` alert fires and data loss stops short of crash (P2)
