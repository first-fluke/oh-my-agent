# Common Mistakes

One line each; the reason and the repair stand in the guide. Paths start in this folder.

- **CRITICAL**: security breach, compliance violation, or loss of production data
- **HIGH**: on-call cannot resolve an incident
- **MEDIUM**: worse data, higher cost, or harder maintenance

## Personal data

| Mistake | Severity | Guide |
|---|---|---|
| Pseudonymized data treated as anonymous | CRITICAL | `signals/privacy.md` §3 |
| User IDs hashed without a key (`hash` action of the `attributes` processor) | CRITICAL | `signals/privacy.md` §6.3 |
| E-mail, session tokens, or credentials in baggage; `tenant.*` baggage sent to other companies | CRITICAL | `boundaries/cross-application.md` §4 |
| Crash reports sent without a filter for e-mail, tokens, and card numbers | CRITICAL | `layers/L7-application/crash-analytics.md` §8 |
| Raw IP addresses in long-term storage | CRITICAL | `signals/privacy.md` §5 |
| `db.query.text` with the values of the query | CRITICAL | `signals/traces.md` §2 |
| `tenant.region` taken from input that the client controls | CRITICAL | `boundaries/multi-tenant.md` §8 |
| Names, IDs, or IP addresses inside the text of a log message | HIGH | `signals/privacy.md` §6.5 |
| Traces and logs open to every engineer | HIGH | `signals/privacy.md` §11 |
| Telemetry sent to a vendor before a data processing agreement is signed | HIGH | `signals/privacy.md` §12 |
| Session replay that does not mask input fields in the browser | HIGH | `layers/L7-application/web-rum.md` §7 |
| Telemetry queue on a phone not encrypted | HIGH | `layers/L7-application/mobile-rum.md` §3 |
| Personal data sent to another region without a legal transfer mechanism | HIGH | `signals/privacy.md` §10 |
| E-mail, raw IP addresses, or free text written to locked audit storage | HIGH | `signals/audit.md` §4 |
| Request bodies recorded on error spans | HIGH | `signals/privacy.md` §5 |
| Prompts or answers of a language model recorded by default | HIGH | `signals/llm.md` §3 |
| Pseudonymization key within reach of those who read the telemetry | HIGH | `signals/privacy.md` §8 |

## Metric labels and cost

| Mistake | Severity | Guide |
|---|---|---|
| `user.id` or another unbounded value as a metric label | CRITICAL | `meta-observability.md` §C2 |
| One metric name per tenant | HIGH | `signals/metrics.md` §6 |
| Raw `url.full` as a metric label | HIGH | `meta-observability.md` §C2 |
| Path or endpoint tags on Istio or Envoy request metrics | HIGH | `layers/mesh.md` §3.1 |
| Percentiles of a Summary combined across replicas | MEDIUM | `signals/metrics.md` §2.3 |
| Histogram in seconds with the default buckets, which fit milliseconds | MEDIUM | `signals/metrics.md` §2.2 |
| Message, request, trace, or user IDs as labels of a log stream (Loki) | MEDIUM | `signals/logs.md` §7 |
| Cost query without egress | MEDIUM | `signals/cost.md` §5.1 |
| Cost per tenant visible to every engineer | MEDIUM | `signals/cost.md` §7 |

## Collector

| Mistake | Severity | Guide |
|---|---|---|
| Pipeline without `memory_limiter` as its first processor | CRITICAL | `meta-observability.md` §A3 |
| Sidecar Collectors on ordinary Kubernetes nodes | HIGH | `transport/collector-topology.md` §3 |
| Gateway with a single replica | HIGH | `transport/collector-topology.md` §6 |
| Delivery to the backend never checked end to end | HIGH | `meta-observability.md` §A5 |
| `prometheus` receiver on several replicas without the target allocator | MEDIUM | `transport/collector-topology.md` §4 |
| Collector whose own metrics are scraped only by itself | MEDIUM | `meta-observability.md` §A1 |
| Fluentd replaced because it is said to be deprecated, or without a parity check | MEDIUM | `vendor-categories.md` section (h) |

## Sampling

| Mistake | Severity | Guide |
|---|---|---|
| Head sampling on a path through several services | HIGH | `transport/sampling-recipes.md` §5 |
| Tail sampling in a sidecar, which sees only its own pod | HIGH | `transport/collector-topology.md` §3 |
| Several tail samplers without a `load_balancing` exporter in front of them | HIGH | `transport/sampling-recipes.md` §5 |
| `decision_wait` shorter than the p99 latency between services | MEDIUM | `transport/sampling-recipes.md` §5 |
| Istio left at its default of 1% of traces | MEDIUM | `layers/mesh.md` §9 |

## Audit records

| Mistake | Severity | Guide |
|---|---|---|
| Audit storage without the access control and tamper protection that its record class needs | HIGH | `signals/audit.md` §5 |
| No proof that no record was changed or left out | HIGH | `signals/audit.md` §6 |
| Records kept shorter or longer than the approved schedule | HIGH | `signals/audit.md` §7 |
| Kubernetes audit logs in the store for operational logs | HIGH | `signals/audit.md` §9 |
| One role that operates the system and can also read or change its audit records | HIGH | `signals/audit.md` §11 |

## Traces and logs across services

| Mistake | Severity | Guide |
|---|---|---|
| `traceparent` removed between your own services | HIGH | `standards.md` §2.2 |
| B3, X-Ray, Datadog, and W3C headers mixed, not converted to W3C at the ingress | HIGH | `boundaries/cross-application.md` §3.1 |
| Spans from the mesh only, because the application does not pass the trace headers on | HIGH | `layers/mesh.md` §5 |
| Log records without `trace_id` and `span_id` | HIGH | `signals/logs.md` §5 |
| Attributes missing that narrow an incident down (`service.name`, `cloud.region`, `k8s.pod.name`, …) | HIGH | `incident-forensics.md` §2 |
| `request_id` not shown to the user with an error | MEDIUM | `boundaries/cross-application.md` §7 |
| `service.namespace` missing | MEDIUM | `boundaries/cross-application.md` §5 |
| Consumer span without a link to the producer span | MEDIUM | `signals/traces.md` §3 |
| New `trace_id` when a message is replayed from a dead letter queue | MEDIUM | `signals/traces.md` §3.3 |

## Releases

| Mistake | Severity | Guide |
|---|---|---|
| `service.version` missing, or set per signal instead of on the Resource | HIGH | `boundaries/release.md` §8 |
| No event at a deployment | HIGH | `boundaries/release.md` §8 |
| Canary promoted without a gate on error rate and latency | HIGH | `boundaries/release.md` §9 |
| Canary without a memory check | HIGH | `boundaries/release.md` §9 |
| dSYM, `mapping.txt`, or other symbols not uploaded by CI | HIGH | `layers/L7-application/crash-analytics.md` §9 |
| Drift between cluster and git without an alert | MEDIUM | `boundaries/release.md` §7 |
| Feature flag evaluations not recorded | MEDIUM | `boundaries/release.md` §6 |
| Rollback without an audit record | MEDIUM | `boundaries/release.md` §10 |

## WAF

| Mistake | Severity | Guide |
|---|---|---|
| Blocks per rule not monitored | HIGH | `layers/L7-application/waf.md` §5 |
| Ruleset rollout without a deployment event | HIGH | `layers/L7-application/waf.md` §5 |
| Fail-closed rule whose external service is not monitored | HIGH | `layers/L7-application/waf.md` §6 |
| WAF events that cannot be joined with the trace of the request | MEDIUM | `layers/L7-application/waf.md` §7 |
| New rule set to `block` without at least 24 h in `log` mode | MEDIUM | `layers/L7-application/waf.md` §2 |

## Tenants

| Mistake | Severity | Guide |
|---|---|---|
| Regulated tenant on a shared backend | HIGH | `boundaries/multi-tenant.md` §3 |
| Telemetry without `tenant.id` in a system with several tenants | HIGH | `boundaries/multi-tenant.md` §4 |
| Offboarding that deletes records which must be kept, or keeps everything | HIGH | `boundaries/multi-tenant.md` §9 |

## Browser and mobile app

| Mistake | Severity | Guide |
|---|---|---|
| Third-party script without CSP reports and a pinned hash | HIGH | `layers/L7-application/web-rum.md` §6 |
| Source maps not uploaded with each release | HIGH | `layers/L7-application/web-rum.md` §8 |
| ANR rate not tracked, or counted per session instead of per daily user | HIGH | `layers/L7-application/crash-analytics.md` §10 |
| FID instead of INP in dashboards or SLOs | MEDIUM | `layers/L7-application/web-rum.md` §2 |
| API missing from the tracing allowlist of the browser SDK, or `traceparent` from the CORS headers of the API | MEDIUM | `layers/L7-application/web-rum.md` §5 |
| App that calls your API without `traceparent` | MEDIUM | `layers/L7-application/mobile-rum.md` §9 |
| Offline queue without an age limit for events | MEDIUM | `layers/L7-application/mobile-rum.md` §3 |
| Time of receipt used as the time of a mobile event | MEDIUM | `layers/L7-application/mobile-rum.md` §3 |
| Crash reports without `service.version` and a release marker | MEDIUM | `layers/L7-application/crash-analytics.md` §4 |
| One crash-free target for all devices and OS versions | MEDIUM | `layers/L7-application/crash-analytics.md` §2 |

## Network and clocks

| Mistake | Severity | Guide |
|---|---|---|
| Clock offset of the hosts not monitored | HIGH | `meta-observability.md` §B4 |
| ICMP Type 3 Code 4 blocked: small packets pass, large transfers hang | HIGH | `layers/L3-network.md` §4.2 |
| Connection pool not measured | HIGH | `signals/traces.md` §2.3 |
| QUIC switched on before anyone checked that the tools see it | HIGH | `layers/L4-transport.md` §7.5 |
| eBPF agent without a check of kernel, BTF, and capabilities | HIGH | `layers/L4-transport.md` §5.2 |
| WebSocket clients that all reconnect at once after a restart | MEDIUM | `layers/L4-transport.md` §6 |

## Dashboards, alerts, and SLOs as code

| Mistake | Severity | Guide |
|---|---|---|
| Production dashboards edited in the UI | HIGH | `observability-as-code.md` §1 |
| Alert thresholds copied per environment | MEDIUM | `observability-as-code.md` §5 |
| SLOs that exist only in the UI of a vendor | MEDIUM | `observability-as-code.md` §2 |
| Alert rules without rule tests, or the CRD given to `promtool` as it is | MEDIUM | `observability-as-code.md` §4 |

## Service endpoints

| Mistake | Severity | Guide |
|---|---|---|
| `/debug/pprof` open in production | HIGH | `signals/profiles.md` §3 |
| Readiness probe that fails with a shared dependency: all instances leave the load balancer at once | HIGH | `signals/metrics.md` §3.2 |
| Shared dependency that is down while no metric and no alert says so | MEDIUM | `signals/metrics.md` §3.2 |
