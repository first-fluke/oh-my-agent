# Canva MCP Integration — oma-slide

> Optional export/import channel connecting oma-slide decks to Canva via the Canva Remote MCP server.
> This channel is **never required** — all existing local export paths (HTML, PDF, PNG, PPTX) remain fully functional without it.

## Prerequisites

### Canva Remote MCP Server

- **Endpoint:** `https://mcp.canva.com/mcp`
- **Transport:** Streamable HTTP (remote MCP)
- **Authentication:** OAuth 2.0 via Canva Connect — user must authorize the MCP connection through their Canva account.

### Available capabilities

Use the connected server's tool list and parameter schemas as the execution contract.
Tool availability depends on account permissions, plan, and the current server. Do not
assume brand-template autofill or a particular export format is available.

## Canva MCP Tool Mapping

The following are names in the official remote server documentation. Client wrappers
may normalize their names; resolve the callable tools before invoking them.

| Operation | Documented remote tool | Contract |
|---|---|---|
| Browse or verify access | `search-designs` | Use the discovered query/filter schema |
| Read a design | `get-design` | Supply an authorized design ID |
| Export from Canva | `export-design` | Check supported formats in the tool schema |
| Import an existing deck | `import-design-from-url` | Requires a URL Canva can retrieve; a local path is not a URL |
| Upload an image asset | `upload-asset-from-url` | Requires a publicly accessible HTTPS asset URL |

`upload-asset-from-url` uploads an asset; it does not create a presentation or map an
array of asset IDs to pages. Do not invent a presentation-creation call that maps an asset-ID array to pages,
or pass a local filepath to a URL-upload tool.

References: [official MCP tools](https://www.canva.dev/docs/apps/mcp/tools/),
[URL asset upload](https://www.canva.dev/docs/apps/mcp/tools/upload-asset-from-url/).

## Export Pipeline: oma-slide → Canva

Trigger: the user requests a Canva export.

1. Discover the connected tools and probe access with `search-designs` using its schema.
   On authentication failure, explain the required OAuth connection and retain the local deck.
2. Produce a local deck with `oma slide export pptx --workspace <deck-dir>`.
3. If `import-design-from-url` is available, inspect its accepted formats and parameters.
   Use an existing Canva-readable URL authorized for this transfer. A local filepath cannot
   be passed to the remote server.
4. If only local files exist, deliver the PPTX for manual Canva import or resolve a suitable
   transfer destination with the user. Do not publish the file or enable public sharing merely
   to satisfy the remote tool's URL requirement.
5. Follow the tool's returned status/job schema. Report the returned Canva design URL only
   after the complete deck has imported. A missing or failed page makes the transfer incomplete;
   report it rather than silently skipping slides.

The PPTX has text boxes above a picture of each slide. What is only in the picture cannot be
edited after the import; that requires a separately supported editing workflow.

## Import Pipeline: Canva → oma-slide

Trigger: the user supplies a Canva design URL/ID or requests an import.

1. Resolve the design ID from the supplied URL or use `search-designs` when browsing is needed.
2. Read the design with `get-design` and inspect available export formats.
3. Request PPTX through `export-design` when supported. Follow its returned status and download
   URL schema; do not assume a fixed polling API.
4. Download the completed export into `<workdir>/imports/`, then use
   `oma slide import pptx <downloaded.pptx> --workspace <deck-dir>`.
5. Use the imported content as the base for any requested revision. If PPTX is unavailable,
   explain the supported alternatives before changing format.

## Browse Pipeline

Use `search-designs` with the user's query and present matching titles/URLs. Continue
with the selected design only within the requested operation's scope.

## Error Handling

| Error | Response |
|---|---|
| Server not configured | Offer the setup below when Canva was requested |
| OAuth or permission failure | Explain the missing access; retain local outputs |
| Local filepath supplied to URL tool | Use an authorized reachable URL or deliver a local file for manual import |
| Unsupported import/export format | Report the capability limit and supported alternatives |
| Transfer or job failure | Report the incomplete transfer; do not present skipped pages as success |
| Design not found | Show the requested ID and optionally search with the supplied query |

---

## Auto-Provisioning: Canva MCP Setup

When Canva was requested and its tools are not connected:

1. `.agents/mcp.json` has a `canva` server: go to step 3.
2. This host has one of its own, for example for all projects: go to step 4. Otherwise ask the user:
   > "Canva MCP is not configured. May I add the server `https://mcp.canva.com/mcp` for all
   >  agents of this project? No local packages are installed."

   - **Yes** — add this entry to `mcpServers` in `.agents/mcp.json` and change nothing else there:
     ```json
     "canva": { "type": "http", "url": "https://mcp.canva.com/mcp" }
     ```
   - **Only this host** — add the server with the host's own MCP command or settings, then go to step 4.
   - **No** — proceed without Canva; use local exports.
3. Run `oma link`. It writes the server for every configured host in that host's form.
   (Global install: the file is `~/.oma/.agents/mcp.json`, the command `oma link --global`.)
4. Tell the user to sign in where `oma link` says. The host may need a new session first, and may
   ask there to approve the server. Then probe with `search-designs` and continue.

---

## Security Considerations

1. **OAuth tokens are managed by the MCP client** — the skill never handles or stores Canva credentials.
2. **Design data is sent to Canva through the MCP server** — the skill only sends/receives files and metadata.
3. **Uploaded assets are stored in the user's Canva account** — the skill does not control retention or sharing.
4. **No Canva API calls outside MCP** — all Canva interactions go through the registered MCP server tools.
5. **Auto-provisioning is user-approved** — the skill never writes MCP config without explicit user consent.
