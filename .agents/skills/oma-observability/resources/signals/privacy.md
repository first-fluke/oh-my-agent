# Privacy in Telemetry

## 1. Scope and Distinction from Audit

**Privacy** answers: *what personal data flows through telemetry, and how do we minimize, redact, or anonymize it?*

**Audit** answers: *what actions occurred, who performed them, and can we prove it?*

These concerns pull in different directions, so each has its own pipeline.

| Dimension | Privacy | Audit |
|-----------|---------|-------|
| Goal | Collect less, protect subjects | Prove what happened |
| Mutability | Supports deletion (right to erasure) | Protected against unauthorized alteration; WORM only when the selected control requires it |
| Retention | Short raw tier; long anonymized tier | Schedule set by the applicable framework and record class (`audit.md §7 Evidence-Specific Retention Policy`) |
| Consumer | DPO, privacy engineers, legal | Security ops, compliance, auditors |
| Regulation driver | GDPR Art. 5, Art. 17; PIPA Art. 21 | SOX, PCI-DSS, ISO/IEC 27001 |

**Why the pipelines are separate.** Merging privacy and audit into a single signal pipeline produces conflicting retention policies (erasure vs. evidence preservation), access control models (broad deletion rights vs. tamper-evident storage), and regulatory obligations. Separating them lets each pipeline satisfy its own obligations. Personal data inside an audit trail is still subject to both: see §9 and `audit.md`.

Primary consumers of this file: Data Protection Officers (DPO), privacy engineers, legal counsel.

---

## 2. Regulatory Drivers

| Regulation | Jurisdiction | Key Articles / Principles | Max Penalty |
|------------|-------------|--------------------------|-------------|
| GDPR | EU / EEA | Art. 5(1)(c) minimization; Art. 5(1)(e) storage limitation; Art. 17 erasure; Art. 32 security | 4% global annual turnover |
| PIPA | South Korea | Art. 3 minimization; Art. 21 destruction; Art. 29 safety measures; separate sensitive data consent | KRW 300M or 3% revenue |
| CCPA / CPRA | California, US | Opt-out of sale; right to delete; sensitive PI category | USD 7,500 per intentional violation |
| HIPAA | United States | PHI definition; minimum necessary standard; breach notification | USD 100–50,000 per violation |
| PIPEDA | Canada | Fair information principles; breach of security safeguards | CAD 100,000 per violation |
| LGPD | Brazil | Art. 6 finality + necessity; Art. 18 erasure rights | 2% Brazil revenue, max BRL 50M |

**Misclassification risk.** Treating identifiable pseudonymized data as anonymous can cause applicable GDPR duties to be missed. A theoretical maximum fine is not evidence that a particular misclassification received that penalty. Assess reasonable identification using §3.

---

## 3. Anonymization vs Pseudonymization vs Tokenization

Assess whether a person can reasonably be identified, directly or indirectly, using this data and other available information. GDPR Recital 26 considers means likely to be used by the controller or another person, including singling out; inability to recover the original value alone does not establish anonymity.

| Technique | Identification/linkage assessment | GDPR Applies? | Typical Tooling |
|-----------|-------------|---------------|-----------------|
| Anonymization | No reasonable identification, including linkage to other available data | No, only when that assessment is met | Evaluated aggregation, generalization, or privacy-preserving methods |
| Pseudonymization | Additional information or other reasonably available means may re-identify | Yes | HMAC with separately held key, format-preserving encryption (FPE), AES-FF1 |
| Tokenization | Vault lookup can link the token to the person | Yes | Payment token vaults, HSM-backed services |
| Hashing (no salt, low entropy) | Enumeration/linkage can identify despite one-way hashing | Yes when reasonably identifiable | SHA-256 without salt on numeric IDs |

**Decision rule.** Evaluate reasonable re-identification, linkage, and singling-out risks and record the assumptions. Treat the result as personal data if identification remains reasonably possible or the assessment is unresolved. A stable hash or deletion of a local lookup key does not by itself prove anonymity. When a data set changes class, update the records of processing activities (GDPR Art. 30).

**Key separation.** Keep additional identifying information and keys separately with independent access controls. Art. 32 requires security measures appropriate to risk; it does not mandate a different geographic region. Select the storage/access boundary according to the threat model, residency policy, and applicable transfer requirements.

---

## 4. Common PII in Telemetry

| PII Category | Where It Appears in Telemetry | OTel Semconv Attribute |
|-------------|------------------------------|------------------------|
| IP address | HTTP server spans, logs, network metrics | `client.address`, `network.peer.address` |
| User ID | Span attributes, baggage, log body | `user.id` |
| Email, name, phone | Log body, error traces, baggage | None; must not be added |
| Session token / cookie | HTTP headers, span attributes | `http.request.header.*` |
| Browser user-agent | HTTP server spans | `user_agent.original` |
| Geolocation | IP-derived enrichment, custom attrs | `geo.location.lat`, `geo.location.lon`, `geo.locality.name`, `geo.country.iso_code` |
| Query string parameters | URL full string | `url.full`, `url.query` |
| Stack trace with user data | Exception events | `exception.stacktrace` |
| Request body on error | Trace event attributes | Custom; avoid entirely |
| Prompts and answers of a language model | Spans and events of the instrumentation library | `gen_ai.input.messages`, `gen_ai.output.messages`; see `llm.md` §3 |
| Baggage values | W3C Baggage header, propagated downstream | See `../boundaries/cross-application.md` (baggage rules) |

Baggage is especially dangerous: values propagate across service boundaries and can be logged or traced by any downstream collector. Apply trust-boundary filters before injecting user-derived values into baggage.

---

## 5. PII Handling Rules by Field

| Field | Required Action | Technique |
|-------|----------------|-----------|
| IPv4 address | Mask last octet (`192.0.2.0`) or drop | Truncation / drop |
| IPv6 address | Mask last 80 bits or drop | Truncation / drop |
| Email address | Drop local part (`***@example.com`) or drop entirely | Redaction |
| User ID (internal) | Salted HMAC with vault-managed key | Pseudonymization |
| Card number, SSN | Drop entirely; never collect | Drop |
| Phone number | Drop entirely | Drop |
| Session token, password, `Authorization` header | Drop entirely | Drop |
| Timestamp (high-resolution) | Truncate to minute (metrics) or hour (logs) depending on aggregation tier | Generalization |
| Geolocation (precise) | Truncate to city or region | Generalization |
| User-agent string | Keep major browser family only, or drop | Generalization / drop |
| Query string | Drop or allowlist known safe params | Drop / allowlist |
| Request body | Drop on error traces; never capture by default. If one harmless field is needed, record only that field, in the SDK | Drop |

---

## 6. OTel Collector Processors for Redaction

Use a layered pipeline: **attributes** (known PII keys) → **transform/OTTL** (pattern-based) → **redaction** (IDs hashed with a key) → **redaction** (safety-net allowlist) → storage.

### 6.1 `attributes` Processor: Named Key Actions

```yaml
processors:
  attributes/minimize:
    actions:
      - key: user.email
        action: delete
      - key: http.request.header.authorization
        action: delete
      - key: http.request.header.cookie
        action: delete
      - key: url.query
        action: delete
```

> **Do not hash IDs here**: the `hash` action has no key, so a numeric user ID is found again by trying all numbers. §6.3 hashes with a key.

### 6.2 `transform` Processor (OTTL): Pattern-Based Transformation

```yaml
processors:
  transform/ip_mask:
    error_mode: ignore
    trace_statements:
      - context: span
        statements: &mask
          # IPv4: replace last octet with .0
          - replace_pattern(attributes["client.address"], "\\.\\d+$", ".0")
          - replace_pattern(attributes["network.peer.address"], "\\.\\d+$", ".0")
          # IPv6 (also `::ffff:203.0.113.77`): drop the address
          - delete_key(attributes, "client.address") where IsMatch(attributes["client.address"], ":")
          - delete_key(attributes, "network.peer.address") where IsMatch(attributes["network.peer.address"], ":")
          # Drop precise geolocation
          - delete_matching_keys(attributes, "^geo\\.location\\.")
          # Truncate email to domain only
          - replace_pattern(attributes["user.email"], "^[^@]+", "***")
    log_statements:
      - context: log
        statements:
          # JSON line or structured body: its fields become attributes, its message the body.
          # From 0.167, ParseJSON(body, parse_ints=true) keeps numeric IDs above 2^53 exact.
          - set(body, ParseJSON(body)) where IsString(body) and IsMatch(body, "^\\s*\\{")
          - merge_maps(attributes, body, "upsert") where IsMap(body)
          - set(body, body["message"]) where IsMap(body)   # pino, zap, slog: "msg"; structlog: "event"
      - context: log
        statements: *mask
```

### 6.3 `redaction` Processor: IDs Hashed With a Key

```yaml
processors:
  redaction/hash_ids:
    allow_all_keys: true
    redact_all_types: true                    # without it, all numeric IDs get the same hash
    blocked_key_patterns: ["^user\\.id$"]
    hash_function: hmac-sha256
    hmac_key: "${env:REDACTION_SECRET_KEY}"   # from the vault, at least 32 bytes
```

### 6.4 `redaction` Processor: Allowlist Safety Net

```yaml
processors:
  redaction/allowlist:
    allow_all_keys: false
    allowed_keys: [
      # where it ran (`../incident-forensics.md` §2.1)
      service.name, service.namespace, service.version, deployment.environment.name,
      cloud.provider, cloud.region, cloud.availability_zone, host.id, container.id,
      k8s.pod.name, k8s.namespace.name, k8s.node.name, k8s.cluster.name,
      # what happened, and to whom (§2.2, §2.3)
      http.request.method, http.route, http.response.status_code, db.system.name, rpc.system.name,
      server.address, error.type, exception.type, code.function.name, code.file.path, code.line.number,
      request_id, tenant.id, tenant.tier, tenant.region,
      # fields of a JSON log line
      trace_id, span_id, level,
      # only behind the steps that mask and hash them
      client.address, user.id,
    ]
    blocked_values:
      - "\\b[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\\.[A-Za-z]{2,}\\b"   # email pattern
      - "\\b(?:\\d[ -]?){13,16}\\b"                                    # card number pattern
    summary: debug
```

Every other attribute is removed; `redaction.redacted.keys` on the span or log record names it. Add what your dashboards, alerts, sampling policies, and routing rules read. `exception.message` and `exception.stacktrace` are left out because they can quote user data: add them where the SDK scrubs them (§7).

### 6.5 Pipeline Assembly

```yaml
service:
  pipelines:
    traces:
      receivers: [otlp]
      processors: [attributes/minimize, transform/ip_mask, redaction/hash_ids, redaction/allowlist]
      exporters: [otlp_grpc/backend]
    logs:
      receivers: [otlp]
      processors: [attributes/minimize, transform/ip_mask, redaction/hash_ids, redaction/allowlist]
      exporters: [otlp_grpc/backend]
```

- **Text of a log message**: only `blocked_values` masks something in it. A name, an ID, or an IP address inside a sentence stays, so log such values as attributes, and access logs as JSON.
- **Audit events**: give them a pipeline of their own. The allowlist would remove their fields (`audit.md` §4).
- **Metrics**: never put personal data on them, hashed or not: a label that the Collector deletes takes counts with it (`../meta-observability.md` §C2), and one that an SDK View drops stays in the exemplars.

---

## 7. SDK-Layer Redaction (Prefer over Pipeline)

Redacting at the instrumentation layer is always preferable: PII never enters the pipeline or wire.

| SDK / Tool | Mechanism |
|------------|-----------|
| OTel SDK (any language) | Do not record the value: leave the capture option off, or overwrite the attribute in the hook of the instrumentation (Python `request_hook` / `response_hook`, JS `requestHook` / `responseHook`). Otherwise wrap the exporter and pass on a copy of the span without the value |
| OpenTelemetry JS | `SpanProcessor.onEnding(span)` (experimental), the last moment at which a span can be changed |
| Sentry | `before_send` for errors, `before_send_span` for spans (`before_send_transaction` before SDK 3.0) |
| Datadog | `beforeSend` in RUM; `apm_config.obfuscation` and `apm_config.replace_tags` in the Agent |

Do not redact in `onEnd`: the span is read-only there, and the original value is exported.

**Rule.** SDK-layer redaction is the first line of defense. Collector processors are the second line. Treat collector processors as a safety net, not the primary mechanism.

---

## 8. Salted Hashing Caveats

The `hash` action of the Collector's `attributes` processor uses SHA-256 **without salt**. On low-entropy inputs (numeric user IDs, 6-digit codes), this is reversible via brute-force rainbow tables.

**Requirements for safe pseudonymization:**

1. Apply salt using a vault-managed key (e.g., HashiCorp Vault, AWS Secrets Manager, GCP Secret Manager).
2. Store the key in an independently access-controlled vault separated from telemetry access, with its own audit trail: whoever reaches both can name every person again. Geographic separation is an optional risk-based design choice, subject to residency and transfer requirements.
3. Rotate the salt on a defined schedule (quarterly recommended); document rotation in the key management policy.
4. Use HMAC-SHA256 with the salt, not bare SHA-256.
5. Hash in one place. In the Collector (§6.3), only one service needs the key. Hash at the **SDK layer** instead when the raw ID must not even reach the Collector.

```python
# SDK-layer HMAC pseudonymization (Python example); same result as §6.3
import hmac, hashlib, os

def pseudonymize_user_id(user_id: str, vault_key: bytes) -> str:
    return hmac.new(vault_key, user_id.encode(), hashlib.sha256).hexdigest()
```

---

## 9. Retention and Right to Erasure (GDPR Art. 17)

| Tier | Content | Max Retention | Erasure Support |
|------|---------|---------------|-----------------|
| Raw (with PII) | Full spans, logs, unredacted | Example: purpose-justified 7 days | Delete eligible records after checking grounds/exceptions |
| Redacted short | Direct identifiers removed; assess remaining linkage | Example: 30 days | Required when remaining data is personal and an erasure ground applies |
| Anonymized long | Data assessed as no longer reasonably identifiable | Purpose-defined period | GDPR erasure does not apply only when the anonymity assessment is met |
| Audit events | Access/action evidence, minimized for its purpose | Applicable law/contract and purpose-specific schedule | Assess erasure grounds and documented legal-retention/legal-claim exceptions |

Erasure pipeline: request → verify identity and the applicable erasure ground → identify personal records across relevant tiers → check documented retention/legal-claim exceptions → delete eligible records under the approved schedule → record the action and justified exceptions. Audit records do not have a blanket exemption.

Cross-reference: `../meta-observability.md` (Section D: Retention Matrix) for full retention policy. Cross-reference: `audit.md` for erasure audit trail requirements.

---

## 10. Cross-Border Transfer

GDPR Chapter V prohibits transfer of personal data to non-adequate countries without a legal mechanism.

| Mechanism | When to Use |
|-----------|-------------|
| Standard Contractual Clauses (SCC) | EU → US, EU → most non-adequate countries |
| Binding Corporate Rules (BCR) | Intra-group transfers |
| Adequacy decision | EU → UK, Japan, Canada (PIPEDA), South Korea (partial) |
| PIPA Art. 28-8 | KR → non-KR: one of the permitted grounds in that article, with its safeguards |

**Collector routing for regional compliance.**

```yaml
# Route EU telemetry to EU backend, KR to KR backend
connectors:
  routing:
    default_pipelines: [traces/global]
    table:
      - statement: route() where attributes["tenant.region"] == "eu"
        pipelines: [traces/eu]
      - statement: route() where attributes["tenant.region"] == "kr"
        pipelines: [traces/kr]
```

Route on a residency attribute resolved server-side from the tenant registry, never on a client-supplied value or on the region the workload happens to run in; the source-of-truth rule and the residency policy table are in `../boundaries/multi-tenant.md` (data residency). A region label does not by itself authorize a transfer: document the transfer ground first.

Cross-reference: `../transport/collector-topology.md` for the multi-region collector topology.

---

## 11. Backend Access Control (RBAC on Observability Data)

Production traces and logs containing even pseudonymized data are sensitive. Access must be role-gated.

| Role | Scope | Time Range | Example Tools |
|------|-------|-----------|---------------|
| On-call engineer | Own service traces + logs | Last 24h | Grafana data source permission |
| Incident responder | Cross-service traces | Incident window | Datadog Data Access Control, restricted Honeycomb environment |
| Security analyst | All services, security events | 30 days | Separate security-tier datasource |
| Auditor | Audit events only (see `audit.md`) | Full retention | Read-only audit index |
| Finance | Cost metrics only | 90 days | See `cost.md` |
| DPO / Privacy engineer | Redaction pipeline config, raw tier | Short window only | Separate admin role |

**Environment isolation.** Production backends must be strictly separated from non-production. Never allow dev/staging pipelines to receive or store production telemetry; this is a direct PII leak path.

Vendor-specific RBAC: Grafana data source permissions + team sync (Enterprise and Cloud; otherwise one organization per audience); Datadog Data Access Control, which restricts datasets to teams or roles; restricted Honeycomb environments. A Grafana folder permission protects dashboards, not data: every user of an organization can query its data sources.

---

## 12. Third-Party Processor Obligations (GDPR Art. 28)

Observability vendors receiving telemetry containing personal data are **data processors** under GDPR. A Data Processing Agreement (DPA) is mandatory before routing data to them.

| Obligation | Action Required |
|------------|----------------|
| DPA in place | Signed before any data flows to vendor |
| Sub-processor transparency | Vendor must disclose and notify of sub-processor changes |
| Data residency | Confirm vendor's storage region matches your compliance obligations |
| Deletion / return | Vendor must support data deletion on contract termination |

Common vendors requiring DPA review: Datadog, Honeycomb, Grafana Cloud, Sentry, New Relic, Elastic Cloud. Each vendor publishes a DPA at their legal/privacy page. Reference your legal team's approved vendor list before routing production data.

---

## References

- GDPR text: <https://gdpr-info.eu>
- PIPA (Korean): <https://www.pipc.go.kr>
- OTel sensitive data handling: <https://opentelemetry.io/docs/security/handling-sensitive-data/>
- OTel Collector processors: <https://opentelemetry.io/docs/collector/configuration/>
- W3C Baggage PII warning: <https://www.w3.org/TR/baggage/>
- Cross-references: `../standards.md`, `../meta-observability.md`, `../boundaries/cross-application.md`, `../transport/collector-topology.md`, `audit.md`, `cost.md`
