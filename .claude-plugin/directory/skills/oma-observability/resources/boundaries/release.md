# Release Boundary

## 1. Scope

The release boundary is the **temporal boundary between versions of a service**; the window
where new code enters production and either stabilizes or is rolled back.

Covers: progressive delivery strategies, Flagger canary analysis, Argo Rollouts, OpenFeature
feature flags, and GitOps engine reconcile observability.

Out of scope: SLI/SLO definitions and error budget math (see `slo.md`); dashboard layout
and code (see `../observability-as-code.md`); post-incident timelines (see `../incident-forensics.md`).

This boundary **consumes** SLI/SLO metrics as promotion gates; it does not define SLOs.

---

## 2. Progressive Delivery Strategies

| Strategy | Traffic split | Blast radius | Metric feedback speed | When to use |
|----------|--------------|-------------|----------------------|-------------|
| **Blue/Green** | Full switch | High | Fast (all traffic) | Low-frequency, reversible deploys |
| **Canary** | Gradual % shift | Low to high | Progressive | Most stateless services |
| **A/B testing** | Cohort split | Low | Slow (UX signal) | Product/UX variant evaluation |

Choose based on: blast radius tolerance × metric feedback speed. Canary is the default
recommendation for services with Prometheus SLI coverage.

---

## 3. Flagger (CNCF Graduated, part of Flux)

Source: <https://flagger.app>

Flagger automates canary promotion and rollback decisions using Prometheus, Datadog, or
NewRelic metric queries. It integrates natively with Flux and supports any service mesh or
ingress (Istio, Linkerd, Nginx, Contour).

**Feedback loop:** Flagger samples metrics on a configurable interval (30s–60s). When the number
of failed checks reaches `threshold`, it rolls back; the failures need not follow each other. It
promotes a canary that reached `maxWeight` with passing checks. `iterations` replaces the weights
in A/B tests and blue/green deployments.

```yaml
# Flagger Canary CR — canary analysis referencing PromQL SLI
apiVersion: flagger.app/v1beta1
kind: Canary
metadata:
  name: checkout
  namespace: prod
spec:
  targetRef:
    apiVersion: apps/v1
    kind: Deployment
    name: checkout
  progressDeadlineSeconds: 600
  service:
    port: 8080
  analysis:
    interval: 60s        # sample every 60 seconds
    threshold: 5         # max failed checks before rollback
    maxWeight: 50        # max canary traffic weight (%)
    stepWeight: 10       # increment per successful check
    metrics:
      - name: error-rate
        templateRef:
          name: error-rate
          namespace: flagger-system
        thresholdRange:
          max: 1         # fail if error rate > 1%
        interval: 60s
      - name: latency-p99
        templateRef:
          name: latency
          namespace: flagger-system
        thresholdRange:
          max: 500       # fail if p99 > 500ms
        interval: 60s
---
apiVersion: flagger.app/v1beta1
kind: MetricTemplate
metadata:
  name: error-rate
  namespace: flagger-system
spec:
  provider:
    type: prometheus
    address: http://prometheus.monitoring:9090
  query: |
    100 - sum(rate(http_server_request_duration_seconds_count{
      k8s_namespace_name="{{ namespace }}",
      k8s_pod_name=~"{{ target }}-[0-9a-zA-Z]+(-[0-9a-zA-Z]+)",
      http_response_status_code!~"5.."
    }[{{ interval }}]))
    /
    sum(rate(http_server_request_duration_seconds_count{
      k8s_namespace_name="{{ namespace }}",
      k8s_pod_name=~"{{ target }}-[0-9a-zA-Z]+(-[0-9a-zA-Z]+)"
    }[{{ interval }}])) * 100
```

Rules for a canary query, in Flagger and in Argo Rollouts:
- Select the pods of the new version. The Service with the application's name points to the old one
  (`<name>-primary`).
- Prometheus has the labels `k8s_namespace_name` and `k8s_pod_name` only when `k8s.namespace.name` and
  `k8s.pod.name` are listed: in Prometheus under `otlp.promote_resource_attributes`, or in the Collector's
  `prometheus_remote_write` exporter under `resource_constant_labels.included`.
- Count the successes. A healthy release has no 5xx series, a query for them returns nothing, and a check
  without a result counts as failed.

Cross-ref `slo.md §4` for the SLI metric and its names.

---

## 4. Argo Rollouts

Source: <https://argoproj.github.io/rollouts>

Argo Rollouts integrates with Argo CD for GitOps-native progressive delivery. Supports
canary, blue-green, and experiment steps. `AnalysisTemplate` CRD gates promotion with
metric-based pass/fail.

```yaml
# Argo Rollout — canary with AnalysisTemplate reference
apiVersion: argoproj.io/v1alpha1
kind: Rollout
metadata:
  name: checkout
spec:
  replicas: 5
  strategy:
    canary:
      steps:
        - setWeight: 20
        - pause: { duration: 2m }
        - analysis:
            templates:
              - templateName: error-rate-check
            args:
              - name: canary-hash
                valueFrom: { podTemplateHashValue: Latest }
        - setWeight: 50
        - pause: { duration: 5m }
        - analysis:
            templates:
              - templateName: error-rate-check
            args:
              - name: canary-hash
                valueFrom: { podTemplateHashValue: Latest }
      canaryService: checkout-canary
      stableService: checkout-stable
---
apiVersion: argoproj.io/v1alpha1
kind: AnalysisTemplate
metadata:
  name: error-rate-check
spec:
  args:
    - name: canary-hash
  metrics:
    - name: error-rate
      interval: 60s
      count: 5                            # required in a step; without it the analysis never ends
      successCondition: result[0] < 1.0   # < 1% error rate
      failureLimit: 3
      provider:
        prometheus:
          address: http://prometheus.monitoring:9090
          query: |
            100 - sum(rate(http_server_request_duration_seconds_count{
              k8s_pod_name=~"checkout-{{args.canary-hash}}-.*",
              http_response_status_code!~"5.."
            }[5m]))
            /
            sum(rate(http_server_request_duration_seconds_count{
              k8s_pod_name=~"checkout-{{args.canary-hash}}-.*"
            }[5m])) * 100
```

---

## 5. Feature Flags via OpenFeature

Source: <https://openfeature.dev> | CNCF project page (current maturity): <https://www.cncf.io/projects/openfeature/>

OpenFeature defines a vendor-agnostic SDK specification for feature flag evaluation, plus
**OFREP** (OpenFeature Remote Evaluation Protocol) for remote evaluation. The SDK core is
provider-agnostic; teams swap providers without changing application code.

**Supported providers:** LaunchDarkly, Flagsmith, GrowthBook, Unleash, ConfigCat, Harness FF.

**Evaluation context** carries targeting attributes:

| Attribute | Example | Use |
|-----------|---------|-----|
| `user.id` | `usr_abc123` | Per-user targeting |
| `tenant.id` | `org_xyz` | Tenant-gated rollout |
| `environment` | `production` | Environment guard |
| `app.version` | `2.4.1` | Version-gated flag |

Integration with Flagger/Rollouts: use feature flags to gate traffic routing at the
application layer while Flagger controls infrastructure-level traffic weight.

---

## 6. Observing Feature Flag Evaluations

OTel semantic conventions: the `feature_flag.evaluation` event and its `feature_flag.*`
attributes are Release Candidate. Confirm the tier in the semconv registry before relying on
it under `--strict`.

Key attributes emitted on each flag evaluation:

```
feature_flag.key            = "checkout-v2-enabled"
feature_flag.result.variant = "on"
feature_flag.provider.name  = "flagsmith"
```

Example evaluation record (JSON log-compatible):

```json
{
  "name": "feature_flag.evaluation",
  "attributes": {
    "feature_flag.key": "checkout-v2-enabled",
    "feature_flag.result.variant": "on",
    "feature_flag.provider.name": "flagsmith",
    "user.id": "usr_abc123",
    "tenant.id": "org_enterprise"
  }
}
```

**Metrics to track per flag:**

| Metric | Labels | Purpose |
|--------|--------|---------|
| `feature_flag_evaluation_total` | `flag`, `variant`, `tenant` | Variant distribution |
| Error rate delta per variant | `flag`, `variant` | A/B regression detection |
| Latency p99 delta per variant | `flag`, `variant` | Performance regression |

---

## 7. GitOps Engines

Treat drift as an incident, not a warning: the cluster runs a configuration that nobody reviewed, and dashboards may read
metrics of an older one.

### 7.1 Argo CD

Source: <https://argo-cd.readthedocs.io>

Declarative Kubernetes sync using app-of-apps pattern. Reconcile metrics exposed via `/metrics`:

| Metric | Type | Description |
|--------|------|-------------|
| `argocd_app_info` | Gauge | App metadata; sync status label |
| `argocd_app_sync_total` | Counter | Sync operations by phase |
| `argocd_app_reconcile_bucket` | Histogram | Reconcile latency distribution |

Drift detection alert (cluster state ≠ git manifest):

```promql
argocd_app_info{sync_status="OutOfSync"} == 1
```

### 7.2 Flux (CNCF Graduated)

Source: <https://fluxcd.io>; Flagger ships as part of the Flux ecosystem.

| Metric | Source | Description |
|--------|--------|-------------|
| `gotk_reconcile_duration_seconds` | Flux controllers `/metrics` | Per-controller reconcile latency histogram (`kind`, `name`, `namespace`) |
| `gotk_resource_info` | kube-state-metrics custom-resource-state config | One series per Flux resource; `ready` and `suspended` labels mirror the resource status |

Resource readiness is not exported by the controllers themselves; it requires the
kube-state-metrics custom-resource-state configuration from the Flux monitoring docs
(<https://fluxcd.io/flux/monitoring/metrics/>). Label names come from that configuration, so
confirm them against the installed config before alerting.

Not-ready resource alert:

```promql
gotk_resource_info{ready="False"} == 1
```

---

## 8. Release Markers in Telemetry

- `service.version` (OTel Stable): set on every span, metric data point, and log record
  via the OTel Resource at SDK initialization; CI passes it as
  `OTEL_RESOURCE_ATTRIBUTES=service.version=${GIT_SHA}`. Never patch per-signal.
- Emit a **deployment event** at release time:

```json
{
  "event.name": "deployment",
  "service.name": "checkout",
  "service.version": "2.4.1",
  "deployment.environment.name": "production",
  "timestamp": "2026-04-21T10:00:00Z"
}
```

- Pipeline this event to Grafana → vertical annotation line on all timeseries dashboards.
- **Correlation rule:** incidents within ≤30 minutes of a deployment event are flagged as
  release suspects. Cross-ref `../incident-forensics.md` (Step 5) for the triage playbook.

---

## 9. Canary Analysis Metric Suite

Gate every canary at least on the error rate, the p99 latency, and memory.

| Signal | Source | Gate |
|--------|--------|------|
| SLI compliance | `slo.md` PromQL | Pass/fail per iteration |
| Error rate delta (new vs prev) | `http_server_request_duration_seconds_count` | Max +0.5% allowed |
| Latency p99 delta | `http_server_request_duration_seconds_bucket` | Max +50ms allowed |
| Memory saturation | `container_memory_working_set_bytes` against the limit, or the restart count | Fails the canary: a pod killed for memory may never fail a request, so the success rate alone lets it pass |
| Crash-Free Rate delta | Cross-ref `../layers/L7-application/crash-analytics.md` | Mobile/web only |
| Conversion / revenue delta | Product analytics | Product team domain; not in Flagger |

---

## 10. Rollback and Hotfix Pipeline

| Trigger | Mechanism | Action |
|---------|-----------|--------|
| Failed checks reach the limit (Flagger `threshold`, Argo `failureLimit`) | Automated | Instant rollback to stable |
| Manual override | `kubectl argo rollouts abort` or Flagger annotation | Operator-initiated |
| Hotfix deploy | Standard pipeline, skip canary analysis steps if authorized | Requires audit entry |

Manual override always remains possible regardless of automated analysis state.

Write an audit event for every rollback: `action: rollback`, the `service.version` before and after, the outcome, the
`trace_id`, and the alert that triggered it. Cross-ref `../signals/audit.md` §4 for the other fields.

---

## References

- Flagger: <https://flagger.app>
- Argo Rollouts: <https://argoproj.github.io/rollouts>
- OpenFeature: <https://openfeature.dev>
- OpenFeature CNCF project page: <https://www.cncf.io/projects/openfeature/>
- Flux (includes Flagger): <https://fluxcd.io>
- Flux monitoring metrics: <https://fluxcd.io/flux/monitoring/metrics/>
- Argo CD: <https://argo-cd.readthedocs.io>
- OTel feature_flag semconv: <https://opentelemetry.io/docs/specs/semconv/feature-flags/>
