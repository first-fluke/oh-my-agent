# Metrics Signal

## 1. Scope

Metrics are the "M" in MELT+P (Metrics, Events, Logs, Traces + Profiles).

This file covers the metric decisions that are easy to get wrong in an OTel pipeline:
- Instrument, temporality, and naming rules that affect aggregation
- Which auto-instrumented metrics serve as SLI inputs, and the healthcheck rule
- `host_metrics` receiver for host-level collection
- Kubernetes metric sources
- Cardinality and tenant-label rules (pointer)

Owned elsewhere:
- SLI selection, SLO targets, error budgets, and burn-rate alert rules: `../boundaries/slo.md`
- OpenCost metric surface, scrape config, and unit economics: `cost.md`
- Cardinality guardrails, series budgets, and remediation: `../meta-observability.md` (Section C: Cardinality Guardrails)
- Long-term storage backend selection: `../vendor-categories.md` category (i)

---

## 2. Instrument, Temporality, and Naming Rules

Source: <https://opentelemetry.io/docs/specs/otel/metrics/api/>

### 2.1 Instrument Selection

| Measurement | Instrument | Rule |
|-------------|------------|------|
| Cumulative total that never decreases | Counter | Never use for values that can decrease |
| Quantity that rises and falls (queue length, in-flight requests) | UpDownCounter | Never use for strictly increasing values |
| Point-in-time reading from an external source | Gauge (prefer the async `ObservableGauge`) | No accumulation |
| Distribution (duration, size) | Histogram | Set explicit bucket boundaries per instrument |

### 2.2 Histogram Buckets

The default OTel SDK boundaries are `[0, 5, 10, 25, 50, 75, 100, 250, 500, 750, 1000, 2500, 5000, 7500, 10000]`, sized for millisecond values. A seconds-based duration histogram recorded against these lands almost entirely in the first buckets and `histogram_quantile` becomes meaningless. Override the boundaries with a View for every seconds-based instrument of your own (HTTP instrumentation brings its own), in Python for example `View(instrument_name="job.duration", aggregation=ExplicitBucketHistogramAggregation([0.01, 0.05, 0.1, 0.5, 1, 2, 5]))`.

### 2.3 Summary Is Legacy Interoperability Data

Summary is a legacy metric data type carried by the OTel data model for Prometheus/OpenCensus imports; the Meter API does not create a Summary instrument. Its quantiles are computed per process and cannot be merged across replicas: a `p99` from three replicas is not a fleet `p99`. Use Histogram + `histogram_quantile` for any distributed system. Keep an existing Summary only when the downstream consumer cannot be migrated and the measurement is single-process.

### 2.4 Temporality: Delta vs Cumulative

The OTLP metric exporter defaults to `cumulative`. Delta is a configurable preference for supported instrument kinds; verify the exporter and language implementation.
Prometheus counters expose cumulative values; gauges can increase or decrease. Choose conversion according to the instrument and backend, not a blanket monotonic rule for every metric.

Set the preference via environment variable:

```
OTEL_EXPORTER_OTLP_METRICS_TEMPORALITY_PREFERENCE=cumulative
```

For delta OTLP input destined for a cumulative backend, use the Collector `delta_to_cumulative` processor (alpha). The `prometheus` receiver scrapes Prometheus input; it is not a delta OTLP conversion processor. Sources: <https://opentelemetry.io/docs/specs/otel/metrics/sdk_exporters/otlp/> and <https://github.com/open-telemetry/opentelemetry-collector-contrib/tree/main/processor/deltatocumulativeprocessor>.

### 2.5 Naming and Labels

- Durations are recorded in seconds (`_seconds`), sizes in bytes (`_bytes`), fractions as `_ratio` (0.0–1.0), and counters end in `_total` when exposed in Prometheus format.
- Use `http.route` (normalized), never raw `url.full`, as a label.
- Never use `user.id`, `request.id`, `trace.id`, raw `url.full`, or `error.message` as metric labels. The full label rules live in `../meta-observability.md` (Section C: Cardinality Guardrails).

---

## 3. SLI and Health Metrics

### 3.1 Auto-Instrumented SLI Inputs

OTel auto-instrumentation provides request rate, error, and duration metrics for common frameworks. These are the usual SLI inputs:

| Source | Metric | Instrument |
|--------|--------|------------|
| HTTP server | `http.server.request.duration` | Histogram |
| HTTP server (in-flight) | `http.server.active_requests` | UpDownCounter |
| HTTP client | `http.client.request.duration` | Histogram |
| RPC | `rpc.server.call.duration`, `rpc.client.call.duration` | Histogram |
| Database client | `db.client.operation.duration` | Histogram |

Confirm each metric's stability tier in the semconv registry and confirm that the framework's instrumentation library emits it before an SLO depends on it. SLI formulas, SLO targets, and burn-rate rules are in `../boundaries/slo.md`.

### 3.2 Healthcheck Endpoints and Metrics

A probe decides about one instance, so it checks only what this instance alone can fail at. What all instances share belongs in a metric:

| Check | What it covers | When it fails |
|---|---|---|
| Liveness (`/healthz`) | The process still makes progress. Never a dependency: a restart does not repair it | The container is restarted |
| Readiness (`/readyz`) | This instance has started (configuration loaded, first connection to each dependency made), and its own parts work, such as the disk or a sidecar | The instance gets no requests |
| Metric and alert | Shared dependencies: database, cache, other services | On-call is told; the instance keeps answering |

The first connection stops a release with a wrong password before it replaces the running one. After that, a readiness probe MUST NOT fail because a shared dependency is down: all instances would leave the load balancer at once (<https://aws.amazon.com/builders-library/implementing-health-checks/>). Users would get its error page even for what needs no database, and the error rate of the service would stay clean because no request arrives.

While a dependency is down, the service answers what it can (cached or read-only data) and sends 503 for the rest, so that the outage counts in the SLI. Every instance MUST report each of its checks as a gauge, its own parts and the dependencies:

```promql
# from the OTel SDK (1 = healthy, 0 = unhealthy)
service_health_status{service="checkout", check="database"} 1

# alert: every instance says it, so the dependency is down
max by (service, check) (service_health_status) == 0

# alert: only some instances say it, so the fault is theirs
min by (service, check) (service_health_status) < max by (service, check) (service_health_status)

# Prometheus could scrape the instance; says nothing about its dependencies
up{job="my-service"} 1
```

---

## 4. `host_metrics` Receiver (OTel Collector)

Source: <https://github.com/open-telemetry/opentelemetry-collector-contrib/tree/main/receiver/hostmetricsreceiver>

The `host_metrics` receiver collects host-level OS metrics without a separate agent. It runs inside the OTel Collector process and reads from OS interfaces. Deploy it in the DaemonSet agent tier (one Collector per node); see `../transport/collector-topology.md` for the two-tier topology.

```yaml
receivers:
  host_metrics:
    collection_interval: 30s
    root_path: /hostfs    # in a container: mount the host's / there (`../transport/collector-topology.md §2`)
    scrapers:
      cpu: {}
      memory: {}
      disk: {}
      filesystem: {}
      network: {}
      load: {}
      paging: {}
      process:
        mute_process_name_error: true
```

| Scraper | Metric family | Covers |
|---------|---------------|--------|
| `cpu` | `system.cpu.*` | CPU time and utilization by state |
| `memory` | `system.memory.*` | Memory usage and utilization by state |
| `disk` | `system.disk.*` | Disk I/O bytes, operations, and busy time by device |
| `filesystem` | `system.filesystem.*` | Filesystem usage by mount point |
| `network` | `system.network.*` | Network I/O and errors by interface and direction |
| `load` | `system.cpu.load_average.*` | 1m / 5m / 15m load averages |
| `paging` | `system.paging.*` | Swap usage and paging activity |
| `process` | `process.*` | Per-process CPU time and memory |

Several metrics are disabled by default (utilization metrics in particular). Take exact metric names and defaults from the receiver's documentation for the deployed Collector version.

Where the Collector cannot run on the host, Prometheus Node Exporter is the alternative: scrape it with the `prometheus` receiver. Its metric names differ from OTel semconv (`node_cpu_seconds_total` vs `system.cpu.time`), so dashboards are not portable between the two. Prefer `host_metrics` for new deployments.

---

## 5. Kubernetes Metric Sources

Three complementary sources cover cluster, node, pod, and container metrics:

| Collector receiver | Scope |
|--------------------|-------|
| `kubelet_stats` | Pod and container metrics from kubelet API |
| `k8s_cluster` | Cluster-level state (node conditions, pod phases, deployment replicas) |
| `prometheus`, with ServiceMonitor CRDs of the Prometheus operator | Scrape application Prometheus endpoints declaratively |

`kubelet_stats` belongs in the DaemonSet agent tier; `k8s_cluster` must run as a single instance, or it duplicates cluster-state metrics. Placement of each component is in `../transport/collector-topology.md`.

---

## 6. Cardinality and Tenant Labels

Cardinality rules, measurement queries, series budgets, and SDK View allow-listing are in `../meta-observability.md` (Section C: Cardinality Guardrails). Two rules are specific to metric design:

- `tenant.id` is allowed as a metric label only with a hard cap: top-N explicit tenants (for example 1000), all others mapped to the label value `"other"`.
- Never create a new metric name per tenant (`http_requests_total_tenant_acme`); it bypasses TSDB cardinality controls and cannot be aggregated across tenants.

Per-tenant metric attribution and isolation are in `../boundaries/multi-tenant.md`.

---

## Cross-References

| Topic | File |
|-------|------|
| SLO policy, error budget, burn-rate alerts | `../boundaries/slo.md` |
| OpenCost metrics and unit economics | `cost.md` |
| Cardinality guardrails and remediation | `../meta-observability.md` |
| Collector two-tier topology (DaemonSet + gateway) | `../transport/collector-topology.md` |
| OTel spec and semconv stability tiers | `../standards.md` |
| Long-term metrics storage selection | `../vendor-categories.md` category (i) |
| Exemplars (metric → trace pivot) | `traces.md` |
