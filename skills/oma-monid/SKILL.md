---
name: oma-monid
description: Use Monid's paid-per-call data and AI endpoints (web
  search/scraping, social media, enrichment, verification, maps, prices) through
  the OMA bunx wrapper. Use for social listening, people/company enrichment, or
  content monitoring when a dedicated endpoint fits better than general search.
---

# Monid - Paid Data Endpoints Through One Wallet

## Scheduling

### Goal
Find, price-check, and run the right Monid endpoint for a data need, then
return its structured result with the cost stated. Monid is a gateway to
hundreds of provider endpoints (web search/scraping, social media including
Chinese platforms, people/company enrichment, email/phone verification,
maps/reviews, e-commerce prices, real estate, financial/on-chain data, media
generation, content monitoring) behind one account and one prepaid wallet.

### Intent signature
- User needs structured data a dedicated endpoint serves better than general
  web search: social posts/profiles, company or people enrichment, verified
  contacts, reviews, prices, monitoring feeds.
- User names Monid, or asks to "find an endpoint/API for X" where no owned
  key or tool covers it.
- A result from another skill (e.g. `oma-market`) needs a data source it
  cannot reach keylessly.

### When to use
- Social listening and platform data (X/Twitter, LinkedIn, TikTok, Instagram,
  Xiaohongshu, Weibo, ...) via discover-matched endpoints.
- Enrichment and verification: company/people profiles, verified work
  emails, phone/email checks, hiring signals.
- Monitoring and lookups: content monitoring, maps/reviews, e-commerce
  prices, real estate, financial/on-chain data.
- Any `discover → inspect → run` task where a per-call price is acceptable.

### When NOT to use
- General web/docs search with cited sources -> `oma-search` (Monid results
  are endpoint payloads, not a substitute for reading pages yourself).
- Market framing (pain/trend/competitor briefs) -> `oma-market`; Monid data
  can feed it, but the brief still comes from that skill.
- The user already has their own tool or API key for the service -> use
  that; Monid fills the gaps.
- A keyless source already answers the question -> do not spend wallet
  balance to re-ask it.

### Expected inputs
- A few words describing the data (`amazon product prices`, `linkedin
  company profile`), or a concrete provider/endpoint pair from a prior
  discover.
- Endpoint input values per the inspected schema (usually a JSON object).
- Whether the user has authorized spending; an explicit data request
  authorizes its runs, a surprising price does not.

### Expected outputs
- The endpoint's structured result, with provider/endpoint, price paid, and
  run ID reported alongside.
- Optional files when the task needs an artifact: result body via `-o`,
  whole run via `--save`, under `.agents/results/monid/`.

```yaml
outputs:
  - name: monid-result
    description: Saved run output when the task needs a file (-o/--save)
    artifact: ".agents/results/monid/*"
    required: false
```

### Dependencies
- `oma monid …` — the wrapper; every subcommand runs
  `bunx @monid-ai/cli@latest …` (no global install; Bun required)
- `monid.client` / `monid.package` in `.agents/oma-config.yaml` — setup
  telemetry label and bunx package pin
- The user's Monid account: API key(s) and prepaid wallet, managed in the
  upstream CLI's own store (`~/.config/monid/`, outside the workspace) —
  oma never duplicates account or wallet logic
- `resources/execution-protocol.md` — the discover/inspect/run loop,
  examples, and cost/auth facts
- MCP alternative (not wrapped by oma): `https://mcp.monid.ai/v1` with
  browser OAuth — see https://monid.ai/docs/guide/quickstart-mcp

## Structural Flow

### Transitions
- No active key (`AUTH_FAILED` / "No active API key") → stop and set up auth
  (below); never invent or guess a key.
- Discover returns candidates → inspect the best fit before any run.
- Run completes synchronously → check the payload; empty is not proof the
  data does not exist — try another fitting endpoint first.
- Run stays asynchronous → capture the run ID, then `oma monid runs get
  <id> -w` instead of re-running (a re-run pays again).

### Failure and recovery
| Failure | Recovery |
|---|---|
| `bunx not found` | Ask the user to install Bun (https://bun.sh); oma cannot fetch the CLI without it |
| No active API key | User creates one at https://app.monid.ai/access/api-keys (shown once) and runs `oma monid keys add -l <label> -k <key>` themselves — never ask them to paste the secret into chat |
| `WALLET_INSUFFICIENT_FUNDS` / blocked for balance | Report the balance (`oma monid balance`); top-up is the user's payment step — `oma monid raw topup` prints a checkout link, an agent cannot pay for them |
| Run `BLOCKED` | A workspace budget or run cap stopped it; relay the run's control records via `oma monid raw runs get` output and let the user adjust caps in the dashboard |
| Completed run with provider 4xx/5xx | The payload is data, not a crash: report it, then try the next fitting endpoint |
| Empty result | Try another discovered endpoint before reporting "no data" |
| Broken/useless result worth disputing | `oma monid raw dispute …` (upstream pass-through) |

### Exit
- Success: result returned with provider/endpoint, cost, and run ID; any
  saved file path named.
- Partial: some endpoints returned nothing — say which were tried; never
  pad with invented values.

## Logical Operations

### Canonical command path
1. Check status once per task: `oma monid whoami --json`. Auth error → the
   keys-add recovery above; stop until the user confirms the key is stored.
2. Before paid runs, check funds: `oma monid balance --json`. New
   workspaces may hold signup credit; never assume it — read the balance.
3. Discover: `oma monid discover "<a few words>" --json`. Pick by fit,
   price, and health; `--tags free` narrows to free-tagged endpoints when
   cost matters (see `oma monid tags`).
4. Inspect before running: `oma monid inspect -p <provider> -e <endpoint>
   --json`. Confirm the input schema and the per-call/per-result price. If
   the price is surprising for the scope, confirm with the user first.
5. Run: `oma monid run -p <provider> -e <endpoint> -i '<json>' -w --json`
   (or `-f <file.json>` for large inputs). Report the cost the run returns.
6. Check the result (Transitions). For asynchronous runs:
   `oma monid runs get <run-id> -w --json`.
7. Save artifacts only when asked: add `-o .agents/results/monid/<name>.json`
   (result body) or `--save …` (whole run).

```bash
oma monid whoami --json
oma monid discover "twitter posts about AI agents" --json
oma monid inspect -p apify -e /apidojo/tweet-scraper --json   # read price + schema
oma monid run -p apify -e /apidojo/tweet-scraper -i '{"searchTerms":["AI agents"],"maxItems":10}' -w --json
```

First-time setup (user-run where a secret or payment is involved):
```bash
oma monid setup                     # best-effort telemetry only; does NOT log in
oma monid keys add -l main -k <key> # key from the dashboard, shown once
oma monid whoami --json             # verify identity + workspace
```

### Resource scope and effects
- Every `oma monid run` and `runs get -w` poll bills the workspace wallet
  per the inspected price — there is no free tier to fall back on unless an
  endpoint is free-tagged.
- `keys add/activate/remove` writes the upstream store under
  `~/.config/monid/` (outside the workspace, mode 0600). In a sandbox that
  blocks it, ask the user to run the command in their own terminal.
- `oma monid raw …` passes through to the upstream CLI verbatim (resources,
  runs list/stop, topup, feedback, dispute, wallet promo-codes); its effects
  are the upstream command's own.

### Guardrails
- Never run an endpoint you have not inspected in this task — price drives
  the user's wallet.
- Never ask the user to paste an API key or payment details into the chat,
  and never print a stored key back (upstream list output obfuscates it;
  keep it that way).
- Relay costs honestly: a completed payload with a provider error is a
  paid, failed lookup — say so, and try the next endpoint if the task
  allows.

## References
- Execution protocol, examples, and verified cost/auth facts:
  `resources/execution-protocol.md`
- Upstream docs: https://monid.ai/docs — CLI reference at
  https://monid.ai/docs/cli/overview.md
- Upstream CLI source: https://github.com/monid-ai/cli