# Floo MCP server

Floo lets agents build and run production web apps: hosting, Postgres, auth,
scheduled jobs, and storage, managed through MCP. OMA bundles Floo's remote
MCP server next to Serena and Aside, so an agent can go from a local change to
a deployed app without leaving the session.

The server is declared in the `.agents/mcp.json` source of truth (and in the
emitted `mcp.json` / project `.mcp.json`):

```json
{
  "mcpServers": {
    "floo": {
      "type": "http",
      "url": "https://api.getfloo.com/mcp",
      "headers": {
        "Authorization": "Bearer ${FLOO_KEY}"
      }
    }
  }
}
```

## Getting a key

1. Sign up at [getfloo.com](https://getfloo.com) and create a Floo API key.
   See the [MCP guide](https://getfloo.com/docs/guides/mcp) for details.
2. Export the key before starting your agent host:

```sh
export FLOO_KEY=<your Floo API key>
```

The server speaks Streamable HTTP and exposes Floo's 40 platform tools
(apps, deploys, databases, env vars, logs, scheduled jobs, and storage).
If `FLOO_KEY` is not set, the Floo tools fail to authenticate; the local
Serena and Aside servers are unaffected.
