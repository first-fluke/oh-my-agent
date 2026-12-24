# Incident Forensics Playbook

## 1. Purpose

**Goal**: given a production incident, locate root cause across 6 dimensions; code, service, layer, host, region, infra; in under 15 minutes, using the MELT+P+cost+audit+privacy signals defined across this skill tree.

The 6-dimension narrowing flow ties every signal file together through one executable playbook. No signal exists in isolation; correlation across signals is what separates diagnosis from guesswork.

**In scope**: any incident surfaced by an alert, a user report, or an anomaly detected in metrics, traces, or logs.  
**Out of scope**: incident response workflow (on-call rotation, escalation, postmortem tooling); use PagerDuty, Jira Service Management, or Grafana Cloud IRM for those.

Cross-skill entry point: `oma-debug` hands production-failure evidence to this playbook, pulling traces and logs by `trace_id` (resolved from `request_id` when that is all the reporter has).

---

## 2. Minimum Required Attributes (MRA)

Every span, log record, and metric data point MUST carry the attributes below before reaching production. Missing attributes break the narrowing flow at the step that depends on them. Check them in CI, and in staging with the `debug` exporter of the Collector.

Semconv stability tiers follow `resources/standards.md §3`. Attributes marked Stable are safe for production SLOs and alerting. Attributes marked Development must not be used as SLO inputs.

### 2.1 Resource attributes: every signal

These attributes identify the workload that emitted the signal. They must be set on the OTel Resource, not on individual spans or log records.

| Attribute | Semconv group | Stability | Example value |
|-----------|--------------|-----------|---------------|
| `service.name` | `service.*` | Stable | `payment-service` |
| `service.namespace` | `service.*` | Stable | `checkout` |
| `service.version` | `service.*` | Stable | `v2.4.1` |
| `deployment.environment.name` | `deployment.*` | Stable | `prod` |
| `cloud.provider` | `cloud.*` | Development | `aws` |
| `cloud.region` | `cloud.*` | Development | `ap-northeast-2` |
| `cloud.availability_zone` | `cloud.*` | Development | `ap-northeast-2a` |
| `host.id` | `host.*` | Development | `i-0a1b2c3d4e5f` |
| `k8s.pod.name` | `k8s.*` | Stable | `payment-7d9f4b-xk2rp` |
| `k8s.node.name` | `k8s.*` | Stable | `ip-10-0-1-45.ec2.internal` |
| `k8s.cluster.name` | `k8s.*` | Stable | `prod-ap2-cluster` |
| `container.id` | `container.*` | Stable | `a3f7c2d1e9b0...` (first 12 chars) |

Note: for non-Kubernetes hosts use `host.id`; for Kubernetes workloads set both `k8s.pod.name` and `k8s.node.name`. `host.id` is not redundant; it maps to the underlying EC2/GCE instance for host-level pivot.

### 2.2 Error span additional attributes

Error spans (those where `status.code = ERROR`) MUST additionally carry code and exception attributes to enable the Code dimension pivot.

<!-- oma-docs:ignore-start -->
| Attribute | Semconv group | Stability | Example value |
|-----------|--------------|-----------|---------------|
| `code.function.name` | `code.*` | Stable | `processPayment` |
| `code.file.path` | `code.*` | Stable | `src/payments/processor.ts` |
| `code.line.number` | `code.*` | Stable | `287` |
| `exception.type` | `exception.*` | Stable | `TimeoutException` |
| `exception.message` | `exception.*` | Stable | `Redis pool exhausted after 5000ms` |
| `exception.stacktrace` | `exception.*` | Stable | full stack trace string |
<!-- oma-docs:ignore-end -->

Set these via the OTel SDK `span.recordException(e)` call, which populates all three `exception.*` attributes atomically.

> **Migration note (semconv 1.40+)**: recording exceptions as span events is deprecated in favor of exception LogRecords (`OTEL_SEMCONV_EXCEPTION_SIGNAL_OPT_IN=logs|logs/dup`). Default SDK behavior still emits span events, and log-based exceptions can be routed back to span events at the SDK layer, so this pivot keeps working. For instrumentation that has migrated, run the same pivot by joining exception LogRecords on `trace_id`/`span_id` (§2.3).

### 2.3 Structured log mandatory fields

Every structured log record MUST carry these correlation keys. Without `trace_id`, log-trace join is impossible. Without `request_id`, user-support correlation is impossible.

| Field | Source | Example value |
|-------|--------|---------------|
| `trace_id` | OTel SDK (current span context) | `4bf92f3577b34da6a3ce929d0e0e4736` |
| `span_id` | OTel SDK (current span context) | `00f067aa0ba902b7` |
| `request_id` | `x-request-id` header (injected at API gateway) | `req_7Kp2mNxQr` |
| `tenant.id` | W3C Baggage propagation (if multi-tenant) | `tnt_A9cBx3` |

`tenant.id` is required only for multi-tenant services. Propagate via W3C Baggage per `resources/standards.md §W3C Baggage`. Do NOT carry user email or session tokens in baggage (`resources/boundaries/cross-application.md` §4).

### 2.4 Propagation requirement

W3C `traceparent` MUST propagate through every HTTP and gRPC call between your own services; an external vendor gets it only when it is on the allowlist (`resources/boundaries/cross-application.md` §9). Verify propagation at every service boundary by checking that `trace_id` is consistent across services in a single request's log stream.

---

## 3. Six-Dimension Narrowing Flow

Execute the steps in order. Each step narrows the blast radius before the next. Do not skip steps; jumping to Code before confirming Region wastes time on red herrings.

**Time budget**: 15 minutes total. Suggested split: symptom capture (1 min), trace_id acquisition (2 min), dimension pivots (8 min), cross-signal validation (3 min), release correlation + action (1 min).

### Step 1: Symptom capture

Collect the following before touching any query tool:

- **Time window**: incident start (± 2 min buffer) and current time.
- **Initial clue**: which of these does the reporter provide?
  - `trace_id`: fastest path; jump directly to Step 3.
  - `request_id`: search logs: `request_id = <value>` → extract `trace_id`.
  - User/tenant identifier: search logs: `tenant.id = <value>` in the time window (`boundaries/multi-tenant.md`).
  - Alert only: proceed to Step 2 via metrics.
- **Symptom class**: error rate spike, latency spike, OOM/crash (mobile or native: `layers/L7-application/crash-analytics.md`), or silent data corruption?

### Step 2: Acquire trace_id

If no `trace_id` was provided in Step 1, acquire one from metrics via exemplar:

1. Open the alerting metric (e.g., p99 or error rate of `http_server_request_duration_seconds`) for the incident time window.
2. Locate a data point near the spike peak. Most modern metric backends (Grafana Mimir, Prometheus with exemplars, Datadog APM metrics) attach a trace exemplar to high-value data points.
3. Click the exemplar → copy the `trace_id`.
4. If the backend does not expose exemplars, filter error logs by `deployment.environment.name = prod` and the time window, then extract `trace_id` from the first matching log record.

### Step 3: Narrow by dimension (coarse to fine)

With `trace_id` in hand, execute pivots in this order:

#### 3a. Region / Infra (`cloud.region`, `k8s.cluster.name`)

Filter the trace or log stream by region first. Multi-region incidents are rarer than single-region ones; confirming scope is cheap.

- Query: filter spans or logs where `cloud.region != ap-northeast-2` (or whichever region the alert fired for). If traces from other regions are healthy, the blast radius is single-region.
- If the issue is infra-wide (all regions): pivot to `k8s.cluster.name` to check whether a specific cluster is affected.

#### 3b. Server (`host.id`, `k8s.pod.name`, `k8s.node.name`)

Within the confirmed region, check whether the failure is pod-wide or node-wide.

- A single pod failing repeatedly suggests a pod-level issue (OOM, file descriptor leak, bad canary rollout to that pod).
- Multiple pods on the same `k8s.node.name` suggests a node-level issue (disk pressure, noisy neighbor, kernel panic).
- Uniformly distributed across nodes suggests a service-wide or downstream issue.

#### 3c. Service (`service.name`, `service.version`)

With the server scope established, identify the service boundary where errors originate.

- Inspect the trace waterfall: find the earliest span where `status.code = ERROR`.
- Record `service.name` and `service.version` from that span's resource attributes.
- If `service.version` changed recently (see Step 5), this is the primary suspect.

#### 3d. Layer (`span.kind`, layer classification)

Classify the failing span's network layer using `span.kind` and span name patterns:

| `span.kind` value | Layer | Typical next pivot |
|---|---|---|
| `SERVER` or `CLIENT` with HTTP attributes | L7 application | code.function.name |
| `CLIENT` with `db.*` attributes | L7 DB call | `signals/traces.md` §2 |
| `PRODUCER`, `CONSUMER`, or `CLIENT` with `messaging.*` | L7 messaging | check DLQ |
| eBPF-sourced span (OBI/Beyla, Pixie) | L4 transport | TCP retransmit metrics |
| Envoy/Istio proxy span | mesh | layers/mesh.md |

For L3/L4 root causes (PMTUD black hole, TCP retransmit storm), the L7 error manifests as a connection timeout. The trace will show a CLIENT span with no child spans and a `server.address` pointing to the downstream. Pivot to L3/L4 metrics from there.

#### 3e. Code (`code.function.name`, `code.file.path`, `code.line.number`, `exception.stacktrace`)

On the failing span, read the error attributes set by MRA §2.2:

- `exception.type` and `exception.message` give the immediate cause.
- `exception.stacktrace` gives the call chain.
- `code.function.name` + `code.file.path` + `code.line.number` identify the exact source location without needing to search the codebase.

Cross-check: if `exception.stacktrace` points to a library call (e.g., a Redis client timeout), the root cause is likely downstream resource exhaustion, not a code bug; continue to cross-signal validation.

### Step 4: Cross-signal validation

With the failing span identified, validate the hypothesis across all available signals. Correlation is mandatory; without it, you may fix the wrong thing.

| Signal | What to check | File reference |
|--------|--------------|----------------|
| metrics | Error rate and latency p99 trend at the confirmed `service.name` + `cloud.region`. Does the scale match the alert? | `signals/metrics.md` |
| traces | Full trace waterfall: where does latency accumulate? Where does `status.code` first become ERROR? | `signals/traces.md` |
| logs | Filter by `trace_id` across all services. Look for WARNING or ERROR logs from downstream services within ±5 seconds of the failing span's start time. | `signals/logs.md` |
| profiles | If available (Parca/Pyroscope): pull the CPU flame graph for the pod in the incident window. Look for unexpectedly hot functions or heap growth. | `signals/profiles.md` |

All four signals should converge on the same root cause. If they diverge, re-examine the time window alignment (NTP drift is a common cause; see `resources/meta-observability.md` Section B).

### Step 5: Release correlation

Compare the incident start time to recent deployments of the suspected `service.name`:

| Window | Confidence of correlation |
|--------|--------------------------|
| `service.version` changed ≤ 30 minutes before incident | High; treat as primary hypothesis |
| ≤ 2 hours before incident | Medium; check changelog for risky changes |
| ≤ 24 hours before incident | Low; consider, but rule out other causes first |

Release markers must be present as structured log events or metric annotations carrying `service.version`, `deployment.environment.name`, and the deployment SHA (propagated via `oma-scm`). Without release markers, this step is blind (`resources/boundaries/release.md` §8).

A pod that is killed for memory leaves no useful trace: do this step first, then compare heap profiles of the two versions (`signals/profiles.md`). Such a pod may never fail a request, so a success-rate gate passes the bad version: add a memory check to the canary (`boundaries/release.md`).

### Step 6: Recover or rollback

Based on Steps 1-5:

- **Root cause identified, fix available**: deploy hotfix → verify metric recovery in the same time window.
- **Root cause identified, fix not immediate**: rollback to previous `service.version` through the controller that owns the Deployment (GitOps, Helm, Flagger; `kubectl argo rollouts undo` works only for Argo Rollouts) → verify metric recovery.
- **Root cause identified in downstream service**: escalate to owning team with the `trace_id`, the failing span attributes, and the cross-signal evidence bundle.
- **Root cause unresolved after 15 minutes**: escalate with the narrowed blast radius (region/host/service confirmed) and all evidence collected so far. Do not continue solo investigation beyond this threshold without escalation.

---

## 4. Vendor-Specific Query Examples

Given a `trace_id` of `4bf92f3577b34da6a3ce929d0e0e4736`, the equivalent query in each backend:

| Vendor | Interface | Query syntax |
|--------|-----------|-------------|
| Honeycomb | Query Builder | `trace:<id>` in the trace panel |
| Datadog APM | APM / Logs | `@trace_id:4bf92f3577b34da6a3ce929d0e0e4736` |
| Grafana Tempo | TraceQL | `{ trace:id = "4bf92f3577b34da6a3ce929d0e0e4736" }` |
| Jaeger | HTTP API | `GET /api/traces/4bf92f3577b34da6a3ce929d0e0e4736` |
| Sentry | Search | `trace_id:4bf92f3577b34da6a3ce929d0e0e4736` in Issues or Performance |
| SigNoz / OSS OTel | UI filter | trace_id filter field in Traces explorer |
| Elastic APM | Kibana | `trace.id: "4bf92f3577b34da6a3ce929d0e0e4736"` in Discover or APM |

For metric-to-trace pivot via exemplars (Step 2):

```
# Grafana Mimir / Prometheus with exemplars — PromQL
histogram_quantile(0.99,
  sum by (le, service_name) (
    rate(http_server_request_duration_seconds_bucket{
      deployment_environment_name="prod",
      cloud_region="ap-northeast-2"
    }[5m])
  )
)
# Click a data point spike → exemplar panel shows trace_id link
```

```
# Datadog — metric to trace pivot
# In a metric graph, click a spike → "View related traces" opens APM with
# automatic time filter and service filter applied
```
