# Browser MCP selection

`oma install` offers a multi-select for Aside, Chrome DevTools, Firefox DevTools, and ego lite. Aside is selected by default; ego lite is never preselected. Use Space to toggle choices and Enter to continue; selecting none disables browser MCP servers. Reinstalling preselects the saved choices.

Run `oma update mcp` to change the selection without downloading a release or updating skills. `oma --global update mcp` changes the global installation. `--vendor codex,claude` limits which vendor configurations are updated. With `--yes` or `--ci`, the command keeps the saved selection, or chooses Aside when no preference exists.

The selection is saved under the existing preference key:

```yaml
mcp:
  devtools_browsers: [aside, chrome, ego, firefox]
```

An explicit `[]` means no browser MCP. Ordinary `oma update` and `oma link` reconcile the saved selection; an unset preference in an existing installation is left unchanged. Other MCP servers and settings are preserved. Deselected browser entries are removed from the targeted configurations.

Project reconciliation also removes deselected browser entries from existing user configurations for the targeted vendors. For example, `[aside]` removes project Chrome DevTools and user Firefox DevTools entries. It does not install the selected browser into user configurations. An ordinary `oma update` repairs this drift even when the installed version is already current.

Aside is registered as:

```json
{
  "mcpServers": {
    "aside": {
      "command": "aside",
      "args": ["mcp"]
    }
  }
}
```

`oma install` and `oma update mcp` automatically install a missing Aside CLI using `curl -fsSL https://releases.aside.com/install.sh | bash`. Existing installations are reused. Installation failures stop the command before saving the selection. If the installed executable is outside PATH, new MCP entries use its absolute path (`ASIDE_CLI_BIN_DIR/aside`, default `~/.local/bin/aside`). Chrome and Firefox use their existing `npx` launchers (`chrome-devtools-mcp@latest` and `@mozilla/firefox-devtools-mcp@latest`). OMA registers the MCP servers; it does not install browser applications.

## ego lite

ego lite (`ego`) is a Chromium browser for people and agents that ships a CLI instead of an MCP server. Selecting it writes no MCP entry in any vendor configuration; deselecting it removes nothing, because nothing was written. Agents use it through the `ego-browser` CLI: the browser-verification guidance in `oma-qa`, `oma-debug`, and `oma-frontend` tells them to run `ego-browser skill` and follow the guide it prints for the installed version.

ego lite has no unattended installer. It is a GUI app for macOS and Windows from https://lite.ego.app/, and its first-run onboarding registers `ego-browser` (on macOS under `~/.local/bin`). `oma install` and `oma update mcp` therefore only check for the CLI on PATH and in `~/.local/bin`. When it is missing they print the install and onboarding steps and still save the selection; they never download ego lite or fail because of it. An `ego`-only selection does not add the pi MCP adapter package.

## Vendor coverage

Every installable OMA vendor except MiniMax, whose configuration file is not documented, has an explicit browser MCP adapter. Paths below are relative to the project, or to the user's HOME where prefixed with `~/`. Global native configurations remain in vendor-owned HOME locations, separate from OMA definitions at `$OMA_HOME/.agents/` (default `~/.oma/.agents/`).

| Vendor | Project configuration | Global configuration | Server map / format |
| --- | --- | --- | --- |
| Claude Code | `.mcp.json` | `~/.claude.json` | `mcpServers`, JSON |
| Codex | `.codex/config.toml` | `~/.codex/config.toml` | `mcp_servers`, TOML |
| Cursor | `.cursor/mcp.json` | `~/.cursor/mcp.json` | `mcpServers`, JSON, `type: stdio` |
| Qwen | `.qwen/settings.json` | `~/.qwen/settings.json` | `mcpServers`, JSON |
| Grok | `.grok/config.toml` | `~/.grok/config.toml` | `mcp_servers`, TOML |
| Kiro | `.kiro/settings/mcp.json` | `~/.kiro/settings/mcp.json` | `mcpServers`, JSON |
| Kimi | `.kimi-code/mcp.json` | `~/.kimi-code/mcp.json` | `mcpServers`, JSON |
| Antigravity CLI | `.agents/mcp_config.json` | `~/.gemini/antigravity-cli/mcp_config.json` | `mcpServers`, JSON |
| CommandCode | `.mcp.json` | `~/.commandcode/mcp.json` | `mcpServers`, JSON |
| Copilot CLI | `.github/mcp.json` | `~/.copilot/mcp-config.json` | `mcpServers`, JSON, `type: local` |
| OpenCode | `opencode.jsonc` or existing config files | `~/.config/opencode/opencode.json[c]` | `mcp`, JSONC, `type: local`, command array |
| Kilo | `kilo.jsonc` or existing config files | `~/.config/kilo/kilo.json[c]` | `mcp`, JSONC, `type: local`, command array |
| Qoder | `.qoder/settings.json` | `~/.qoder/settings.json` | `mcpServers`, JSON |
| Pi | `.pi/mcp.json` | `~/.pi/agent/mcp.json` | `mcpServers`, JSON, via MCP adapter |
| Hermes | User configuration only | `~/.hermes/config.yaml` | `mcp_servers`, YAML |
| ZCode | `.zcode/config.json` | `~/.zcode/cli/config.json` | `mcp.servers`, JSON |

A variable of the host that names another folder counts for the global configuration, such as `CLAUDE_CONFIG_DIR` (its `.claude.json` then lies in that folder), `CODEX_HOME`, or `XDG_CONFIG_HOME` for OpenCode and Kilo. [Supported Agents](SUPPORTED_AGENTS.md#folders-of-a-global-installation) lists them all. OpenCode updates existing project-root and `.opencode/` JSON/JSONC configurations so higher-priority files do not retain an obsolete OMA browser selection. JSONC, TOML and YAML comments and unrelated settings are preserved.

The retired Gemini CLI path `.gemini/settings.json` is not an Antigravity configuration target. With Antigravity selected, `oma update` removes matching OMA default Serena and browser MCP entries from that existing project file. It preserves customized launchers, unrelated MCP servers and other settings, and leaves HOME files and symlinked configurations alone. This cleanup does not create the file, register replacement servers there, or force a same-version download. Without Antigravity, only OMA's own Serena entry in it becomes `oma-code`, as in the project files of every host that is not selected.

<!-- oma-docs:ignore-start -->
Kiro browser entries previously written to `settings/cli.json` are removed from that incorrect location and reconciled into `settings/mcp.json`.
<!-- oma-docs:ignore-end -->

Pi needs `pi-mcp-adapter`: OMA adds `npm:pi-mcp-adapter` to `.pi/settings.json` (or the global agent directory's `settings.json`). Pi automatically installs missing registered packages on startup after project trust. Existing pinned adapter packages and other packages are retained. Selecting no browsers removes the browser entries without uninstalling the adapter, which may serve other MCP servers.

Hermes always uses its user configuration; installation respects the existing HOME export consent. An ordinary update includes explicitly recorded vendors even when they have no project directory. `--all` retains OMA's existing project-scoped vendor policy; HOME-only vendors can be selected explicitly with `--vendor`. Claude and CommandCode share `.mcp.json` in project mode, so changes to that shared file affect both clients. Copilot's native project file is `.github/mcp.json`; a separately customized `.mcp.json` can take precedence. Client-side workspace trust and tool policies still apply when the client starts.

## Servers with an address

A server that is reached at an address instead of being started is written once, in `.agents/mcp.json`:

```json
{ "mcpServers": { "canva": { "type": "http", "url": "https://mcp.canva.com/mcp" } } }
```

`oma link`, `oma install`, and `oma update` write it to the MCP file of every selected vendor in the form of that vendor, and `oma link` prints where to sign in. `"type": "sse"` marks a server that only speaks SSE. Plain `headers` go along, but a server whose headers or address hold a key or a reference such as `${NAME}` is written to no further host: `oma link` names those hosts, and you add it there in the host's own way. A server with `disabled: true` or `enabled: false` is left out.

A vendor keeps an entry it already has under the same name; Cursor and Antigravity follow `.agents/mcp.json`. A server that OMA copied to Claude Code, Cursor or Antigravity is taken out again when it leaves `.agents/mcp.json`, unless you changed its entry. An entry with the same address and without the field its host needs (`type` for Claude Code, `httpUrl` for Qwen) gets that field. ZCode reads `.agents/mcp.json` itself until its own file names a server, so OMA writes there only after that.

| Vendor | Entry | Sign-in | Source |
| --- | --- | --- | --- |
| Claude Code | `type: http`, `url` | `/mcp` | [MCP](https://code.claude.com/docs/en/mcp) |
| Codex | `url`, headers as `http_headers` | `codex mcp login <name>` | [MCP](https://learn.chatgpt.com/docs/extend/mcp) |
| Cursor | `url` | Customize page | [MCP](https://cursor.com/docs/mcp) |
| Qwen | `httpUrl`; a plain `url` means SSE | `/mcp` | [MCP](https://qwenlm.github.io/qwen-code-docs/en/users/features/mcp/) |
| Grok | `url` | browser on first use, or `/mcps` | [MCP servers](https://docs.grok.com/build/features/mcp-servers) |
| Kiro | `url` | browser on connect, or `/mcp` | [Configuration](https://kiro.dev/docs/mcp/configuration/) |
| Kimi | `url`; SSE with `transport: sse` | `/mcp-config login <name>` | [MCP](https://www.kimi.com/code/docs/en/kimi-code-cli/customization/mcp.html) |
| Antigravity | `serverUrl` | `/mcp`, then Authenticate | [MCP](https://antigravity.google/docs/mcp) |
| CommandCode | `type: http`, `url` | browser on connect, or `/mcp` | [MCP](https://commandcode.ai/docs/mcp) |
| Qoder | `type: http`, `url` | `/mcp` | [MCP reference](https://docs.qoder.com/cli/mcp-reference) |
| Copilot CLI | `type: http`, `url`, `tools: ["*"]` | `/mcp` | [Add MCP servers](https://docs.github.com/en/copilot/how-tos/copilot-cli/customize-copilot/add-mcp-servers) |
| OpenCode | `type: remote`, `url`, `enabled: true` | `opencode mcp auth <name>` | [MCP servers](https://opencode.ai/docs/mcp-servers/) |
| Kilo | `type: remote`, `url`, `enabled: true` | `kilo mcp auth <name>` | [Docs](https://kilo.ai/docs/) |
| Pi | `url` | `/mcp-auth <name>` | [MCP adapter](https://pi.dev/packages/pi-mcp-adapter) |
| Hermes | `url` | `hermes mcp login <name>` | [MCP](https://hermes-agent.nousresearch.com/docs/user-guide/features/mcp) |
| ZCode | `type: http`, `url` | Settings → MCP Servers → Open authorization | [MCP services](https://zcode.z.ai/en/docs/mcp-services) |

## Verification references

Native paths and schemas were checked against [Claude MCP scopes](https://code.claude.com/docs/en/mcp), [Cursor MCP configuration](https://cursor.com/docs/mcp), [Qwen MCP configuration](https://qwenlm.github.io/qwen-code-docs/en/users/features/mcp/), [Grok MCP configuration](https://docs.x.ai/build/features/mcp-servers), [Kiro configuration](https://kiro.dev/docs/mcp/configuration/), and [Kimi configuration](https://www.kimi.com/code/docs/en/kimi-code-cli/configuration/config-files.html). The paths of every host are in [one table](../apps/cli/vendors/browser-mcp-targets.ts).

The added integrations follow [CommandCode settings](https://commandcode.ai/docs/settings), [Copilot CLI MCP files](https://docs.github.com/en/copilot/how-tos/copilot-cli/customize-copilot/add-mcp-servers), [OpenCode MCP configuration](https://opencode.ai/docs/mcp-servers/), [Pi package loading](https://github.com/earendil-works/pi/blob/main/packages/coding-agent/docs/packages.md), [Pi MCP adapter](https://pi.dev/packages/pi-mcp-adapter), [Hermes MCP configuration](https://hermes-agent.nousresearch.com/docs/user-guide/features/mcp), and [ZCode load paths](https://zcode.z.ai/en/docs/mcp-services).

Tests exercise each vendor in both scopes, all three selections, deselection, repeated reconciliation, custom settings, configuration overrides, malformed files, and write-free previews. These are configuration integration tests; they do not launch every vendor application or perform a live browser MCP handshake.
