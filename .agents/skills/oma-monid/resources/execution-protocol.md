# Monid execution protocol

The loop is always **discover → inspect → run → check**. Skipping inspect
means running blind on price and input shape; skipping check means treating
one endpoint's empty answer as ground truth.

## 1. Status and funds (once per task)

```bash
oma monid whoami --json    # authenticated user + workspace; fails without a stored key
oma monid balance --json   # spendable wallet balance (held amounts excluded)
oma monid keys list        # locally stored keys, secrets obfuscated
```

## 2. Discover

Describe the data in a few words. Results carry price and health signals —
rank by fit first, then price/health.

```bash
oma monid discover "amazon product prices" --json
oma monid discover "linkedin company profile" --limit 5 --min-score 0.7 --json
oma monid discover "twitter posts" --tags free --json   # free-tagged endpoints only
oma monid tags --json                                    # what the tags mean
```

`--tags` accepts any of: comma-separated (`free,promotion`); endpoints
hidden during an outage can be included with `--include-unavailable`, but
prefer a healthy endpoint.

## 3. Inspect (mandatory before a run)

```bash
oma monid inspect -p apify -e /apidojo/tweet-scraper --json
```

Read the input schema, the price (per call or per result), provider notes,
and health. Build the input JSON from the schema — do not guess field names.
If the price × expected volume is surprising, confirm with the user first.

## 4. Run

```bash
# synchronous, wait for completion
oma monid run -p apify -e /apidojo/tweet-scraper -i '{"searchTerms":["AI"],"maxItems":10}' -w --json

# large input from a file; save the whole run for the record
oma monid run -p <provider> -e <endpoint> -f input.json --save .agents/results/monid/run.json --json

# fire and collect later (no second charge for polling)
oma monid run -p <provider> -e <endpoint> -i '{}' --json
oma monid runs get <run-id> -w --json
```

Exit-code semantics upstream: a completed run whose provider answered
4xx/5xx, a timeout, or a failure exits non-zero — the payload was still
returned and printed. Report it as a paid failed lookup, then try the next
endpoint.

## 5. Check the result

- Empty list/object from one endpoint ≠ the data does not exist. Go back to
  the discover list and try the next fitting endpoint before reporting
  empty.
- A run that timed out while waiting can be resumed with `runs get -w` —
  never re-run it just to see the result.
- Restate cost in your reply: provider/endpoint, run ID, price charged.

## Examples by intent

Social listening:
```bash
oma monid discover "twitter posts about a topic" --json
oma monid discover "xiaohongshu notes search" --json   # Chinese platforms included
```
then inspect/run the best fit per above.

Enrichment / verification:
```bash
oma monid discover "verified business contacts by company" --json
oma monid discover "email verification deliverability" --json
oma monid discover "phone number verification" --json
```

Monitoring and lookups:
```bash
oma monid discover "content monitoring brand mentions" --json
oma monid discover "google maps reviews place" --json
oma monid raw resources list        # provisioned resources (inboxes, numbers, machines)
oma monid raw runs list             # recent runs in this workspace
```

Feeding `oma-market`: run the listening/enrichment queries here, save the
payloads with `--save .agents/results/monid/…`, and hand the files (not
your prose summary) to `oma-market` as evidence. The market brief, its
frameworks, and its output contract stay that skill's job.

## Verified cost and auth facts

Checked against Monid's own docs/source (SKILL.md at monid.ai, "How It
Works", CLI quickstart, and the `monid-ai/cli` source) — re-check before
repeating if these go stale:

- **Pricing**: pay-as-you-go from a prepaid workspace wallet — per call and
  per result, no subscription. Prices show in `discover`, `inspect`, and
  `run` output. Some endpoints are tagged `free` / `promotion` /
  `no-markup` (free-tagged ones cost nothing); Monid as a whole is not
  free. New workspaces may hold a one-time signup credit — read it from
  `oma monid balance`, never assume it.
- **Auth**: an API key created in the dashboard
  (https://app.monid.ai/access/api-keys), shown once. The upstream CLI
  stores it (mode 0600) in `~/.config/monid/credentials.yaml` (or
  `$XDG_CONFIG_HOME/monid/`); the first key added becomes active. `oma
  monid setup` only sends best-effort client/email telemetry — it does not
  log anyone in.
- **Top-up**: funding the wallet is a payment step only the user can do.
  `oma monid raw topup` (no amount shows live limits; minimum was $5 at
  verification time) prints a Stripe checkout link; an agent must not pay.
  Upstream also documents per-run USDC payment via x402 as an alternative
  to the prepaid wallet:
  https://monid.ai/docs/guide/pay-with-x402
- **Budgets**: workspaces can set spend budgets and per-run caps in the
  dashboard; a run those controls stop returns status `BLOCKED` with
  control records instead of executing.
