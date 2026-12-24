# Stitch MCP Integration (Optional)

## Overview

Google Stitch is an AI-powered UI design platform. Its MCP server enables
coding agents to interact with design projects programmatically.

Stitch MCP is **optional**. Design operations work without it; it adds
visual preview and design extraction capabilities.

## Connection and Setup

- Official remote MCP endpoint (direct HTTP): `https://stitch.googleapis.com/mcp`
- Authentication: the client's Google OAuth/ADC where it supports Stitch,
  otherwise a Stitch API key in the `X-Goog-Api-Key` header. Do not install a
  third-party MCP proxy as the default or fallback.
- Current steps: the [official Stitch MCP setup](https://stitch.withgoogle.com/docs/mcp/setup)
  and, for `agy`, the [Antigravity MCP guide](https://antigravity.google/docs/mcp?tab=cli).

When the user requests Stitch and its tools are unavailable:
1. Resolve the MCP client from the current runtime or existing config. Ask only
   if it cannot be determined; preserve other MCP server entries.
2. Run the official steps when setup is authorized; do not stop at displaying
   commands. Reuse existing credentials. The user completes sign-in, consent,
   project selection, or key creation
   ([Stitch Settings](https://stitch.withgoogle.com/settings)). Without a browser
   or interactive terminal, give them the command or link and resume afterwards.
3. Keep keys in the client's private (global) config or its secret/environment
   mechanism, never in committed files or design artifacts. Do not save a
   one-time bearer token as a permanent header or assume generic DCR OAuth works.
4. Reload the client's MCP server, discover its tools, and call `list_projects`.
   An empty list is a successful connection. Report missing permissions instead
   of claiming a connection.

Client notes:
- `agy`: use `authProviderType: "google_credentials"` with Google Cloud ADC; the
  account that runs `agy` does not replace it. Antigravity takes `serverUrl` or
  `url` for remote servers, not `httpUrl`.
- Codex: map the header to an environment variable with `env_http_headers`, so
  the key stays out of the file
  ([Codex MCP configuration](https://developers.openai.com/codex/mcp)).

## Tool Discovery

The server's tool set changes and MCP tool names may be prefixed. Before calling:
1. Use the runtime's tool discovery or MCP tool listing mechanism.
2. Match tools by suffix (`list_projects`, `get_screen`, `download_file`, ...).
3. Use the discovered names and input schemas, and only tools exposed by the
   connected official server.

The tool names below are hints for that lookup. A tool the server does not
expose is a capability limit to report.

## Operations

Uploading, creating, applying, generating, and editing change the user's
Stitch project. Perform them only as part of the requested Stitch operation.

### Carry DESIGN.md into Stitch (preferred when present)

When the server exposes the DESIGN.md design-system tools, use them so Stitch
screens follow the project's visual contract instead of a prompt paraphrase:

1. `upload_design_md`: upload the project's `DESIGN.md` to the Stitch project.
2. `create_design_system_from_design_md`: create the design system from that
   upload, immediately after it.
3. `apply_design_system`: restyle existing screens to a design system;
   `list_design_systems` gives its identifier.

`DESIGN.md` stays the source of truth; the Stitch design system is derived
from it. Without these tools, pass the relevant `DESIGN.md` decisions in the
generation prompt.

### Extract existing design context

- Find the project: `list_projects`.
- Read project details, including its design theme: `get_project`.
- List screens: `list_screens`.
- Retrieve a screen's HTML or screenshot: `get_screen`, then the server's
  file-download tool (`download_file`) with the file resource name from the
  screen's HTML or screenshot entry. Fetch a download URL directly only when
  no download tool is exposed; those URLs need credentials and can return a
  JSON wrapper instead of the file.

### Explore a requested direction

- Generate a concept: `generate_screen_from_text` with the text prompt and
  design context.
- Generate variants of an existing screen: `generate_variants`.
- Revise existing screens: `edit_screens`.
- Preview: download the screenshot for visual comparison.

### Retrieve implementation references

Download each needed screen's HTML and map screens to site routes locally.

## Without Stitch

All workflow phases function without Stitch MCP:

| Phase | With Stitch | Without Stitch |
|-------|-------------|----------------|
| EXTRACT | API-based token extraction | Manual URL HTML/CSS analysis or skip |
| PROPOSE | Visual screen generation + screenshots | Text-based concept descriptions |
| GENERATE | Download screen HTML and map routes locally | Direct code generation from DESIGN.md |

## Troubleshooting

Use the client's MCP status/logs and a `list_projects` call to diagnose
the connection. For ADC errors, rerun `gcloud auth application-default login`
and check the quota project, Stitch MCP API enablement, and IAM permissions.
For missing/invalid API keys, reopen Stitch Settings and update the private
client config's `X-Goog-Api-Key` header or its environment mapping.
If the client cannot reconnect in the current session, report that a
reload is needed; do not claim verification until `list_projects` succeeds.
