---
name: oma-search
description: Find external documentation, web sources, or remote code with
  citations. Local code navigation uses the configured code tools.
---

# Search

Find an external source, read the part that carries the answer, and return it with its evidence and its limits.
A search result is not a read source, and a provider or a hosting domain does not verify a claim.

## Steps

1. Take the outcome and the constraints from the request: version, recency, host, repository, sources, and the web provider when one is named.
2. Pick one primary route. A flag decides; use `resources/intent-rules.md` when the choice is unclear.

   | Route | Runs through | For |
   |---|---|---|
   | `docs` | `ctx7 library`, then `ctx7 docs`; official-site discovery when needed | Official documentation in the requested version |
   | `web` | The provider in `providers.web`: runtime tools for `native`, the CLI adapter for `brave` or `exa` | URLs that fit a query |
   | `code` | `oma search code`, over `gh` or `glab` | Implementations in remote repositories |
   | `fetch` | The runtime's URL reader or browser, or `oma search fetch <url>` | A URL that was supplied or found |

   Record the route and the web provider with subject `search.route-selection` per `references/_shared/runtime/route-selection.md`: the flag, or the outcome that decided it.
3. Run it as `resources/execution-protocol.md` says for that route. Add a second route only for an evidence gap that is still open, and record it the same way; never fan out by default.
4. Read the content that the answer needs. Keep the URLs and what was read of each, remove duplicates, and apply the source and version constraints.
   Use `resources/source-provenance.md` when provenance needs interpretation or a domain diagnostic is requested.
5. Rank by relevance and by how well the source suits the question. Return the answer or the sources, each with:
   - URL or file reference, route, actual provider, and source type
   - whether the content was read, and the passage that supports the answer
   - publication date, retrieval date, and version when they were observed
   - failed routes, unread sources, stale or archived content, and version limits

Never invent a result, a date, a source, or certainty.

## Flags

- `--docs`, `--code`, `--web`: the route.
- `--gitlab`: the remote code host.
- `--strict`: only primary or official sources whose supporting content was read. More results do not satisfy it.
- `--wide`: broader results too, each with its limits.

They leave the other constraints of the request in force.

## Commands

```bash
oma search providers          # registration, selection, and credential names
oma search web "<query>" [--provider <id>] [--limit <n>]
oma search code "<query>" [--host gitlab] [--language <lang>] [--repo <owner/repo>]
oma search fetch <url>
oma search trust <domain>     # optional domain diagnostic
```

Use `api`, `rss`, `meta`, `media`, `archive`, or `doctor` only when the operation needs that primitive.
`oma doctor` shows whether a credential is present, not whether it is valid or the API answers.

## Rules

- Keep the route, provider, source, host, version, and date that the user named.
- Finding URLs and reading a known URL are two operations; one does not replace the other.
- A snippet or an excerpt is limited evidence. Say which sources were not read.
- No made-up trust score, and no claim called verified because Context7 or GitHub served it.
- Never search local project files through the web, and never install a provider, a browser, or a dependency on your own.
- A search may contact external services, start provider or code-host processes, and open a browser. Persistent caches belong in generated state, not in a skill folder.

## When it fails

`resources/error-playbook.md` has the details per route.

- Documentation lookup missing or empty: look for the official site, within the same version and source limits.
- Web provider unavailable, not signed in, or rate-limited: report it. Do not replace an explicit choice with native search in silence.
- No URLs: refine within the constraints, or report no result. Reading some page does not stand in for a missing result.
- A known URL cannot be read: keep the access or authentication error, and the provenance of an archive copy.
- No source meets `--strict`: report the gap.

## Hand over

- Code of this project: the configured code tools, per `references/_shared/core/code-intelligence.md`, without this skill.
- Git history or blame: `oma-scm`.
- Architecture analysis: `oma-architecture`.