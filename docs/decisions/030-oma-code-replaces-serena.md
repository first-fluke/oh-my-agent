# 030 · `oma-code` replaces Serena

- Status: **Implemented**. `oma-code` is the default. Since v29.17.0, users can [opt in to Serena](../capability-providers.md#serena) through their MCP host.
- Date: 2026-12-24
- Checked against `main` at `4918655ed` (CLI 28.0.18)
- Scope: every place where OMA uses, installs, configures, starts, patches, cleans up, documents or tests Serena

`oma-code` is OMA's own program for questions about code. A question starts what it needs and ends it again: no shared server, no index, no cache, no cleanup timer. Its operations are `search`, `files`, `symbols`, `body`, `definition`, `references`, `diagnostics` and `status`.

## Addendum · 2026-12-28 · Serena as an opt-in provider

`oma-code` remains the default. Projects that need symbol navigation in languages
such as Java, Go, Rust, Kotlin, Swift or Terraform can [select Serena](../capability-providers.md#serena).
The user installs `serena` on `PATH`. The host starts it over stdio with
`serena start-mcp-server --context ide --project-from-cwd`. OMA skips the
`oma-code` download for this choice.

This amends decision 4 below. Migration 046 changes the old template's
`providers.code_intelligence: serena` to `oma-code` once and retires the
managed installation. On fresh installs and after that migration, an explicit
`oma install --code-intelligence serena` or config edit selects Serena and
subsequent updates keep the choice.

OMA does not install or upgrade Serena, patch Python, run daemons or reapers,
or route Serena through `oma bridge`. The old settings remain ignored. The
Dart check still uses `oma-code`, and OMA still reads legacy `.serena/` data.

## What users lose

| Lost | Who notices it |
|---|---|
| Symbols, definitions, references and diagnostics for every language except TypeScript/JavaScript, Python and Dart | Projects in any other language. OMA itself sets up Terraform, Rust, Kotlin and Swift in Serena, because its skills cover them. Users can add the rest of Serena's about 80 languages, such as Go or Java. `search` and `files` work in every file. |
| Serena's rename, safe delete, symbol edits, file edits and shell | Agents use their host's tools. Of 2,670 counted calls, none renamed, deleted safely or searched for implementations; about 110 edited a file or ran a shell command. |
| Python in the server, with results kept between calls | Agents that collect a long result and read it in parts. `oma-code` keeps nothing between questions, and an answer for an agent has at most 32,000 bytes. A longer list of uses gives the places without their lines, so it stays complete. Any other list says how much is missing and how to ask for less. |
| `ignored_paths` in `.serena/project.yml` as exceptions of the search guard | Projects that listed tracked folders there to search them natively. |
| In the Dart check: findings of analyzer plugins, and those for `AndroidManifest.xml` and `lib/fix_data*` | Projects that have such plugins or files. `dart analyze` still reports them, and `dart run custom_lint` those of `custom_lint`. |
| Feedback after an edit of a file that uses Flutter, on a computer where Dart's analyzer has not read Flutter yet | The first answers take 10 to 25 s there, longer than the hook waits. It says nothing until the Dart check, which waits longer, has filled the analyzer's cache. On Windows that takes several runs. Serena's server stayed, so it could answer after a later edit. |
| `oma serena setup`, which also wrote the command `oma-dart-check` | Projects whose Git hooks call `oma-dart-check`, on a computer that never had it. There the hook has to call `oma code check`. |
| `oma serena reap`, `reaper` and `daemon gc`, `serena.mode: stdio`, the settings `serena:` and `serena_reaper:` | Nobody needs them once no server stays. |
| The keys `serena`, `serenaDaemons`, `serenaDaemonCleanup`, `serenaAdapter` and `serenaReap` in `oma doctor --json` | Scripts that read them. |

The test-smell audit is not lost: it is a script that asks `oma-code`.

## Every place, and what happens to it

**Replaced**: `oma-code` does it. **Removed**: nothing takes its place. **Kept**: stays for older installations, or has nothing to do with code intelligence.

686 files name Serena. 330 of them are copies that change together with their source: 208 translated web pages, 110 generated plugin files and 12 translated READMEs. 67 are records that stay as they are: 66 benchmark files and one study. The tables cover the other 289.

### Calls that agents make

| Serena | `oma-code` |
|---|---|
| `s.fs.search_for_pattern` | `search` |
| `s.fs.find_file`, `s.fs.list_dir` | `files` |
| `s.lsp.find_symbol` | `symbols` by name, `body` |
| `s.lsp.get_symbols_overview` | `symbols` of a file |
| `s.lsp.find_declaration` | `definition` |
| `s.lsp.find_referencing_symbols` | `references` |
| `s.lsp.get_diagnostics_for_file` | `diagnostics` |
| `s.cfg.get_current_config` | `status` |
| `s.fs.read_file`, `s.edit.*`, `s.shell.*`, `s.lsp.find_implementations` | Removed |

### Choice and settings

| Place | Then |
|---|---|
| `cli/utils/providers.ts` (`serena` or `gortex`, default `serena`), `.agents/oma-config.yaml`, `oma install --code-intelligence`, the install prompt and presets | Replaced: `oma-code` was a third choice first and is the default now. A saved `serena` stays readable and means `oma-code`. |
| `serena:` and `serena_reaper:` in `oma-config.yaml`, `loadSerenaConfig`, the config schema | Removed. `oma doctor` names keys that no longer do anything. |

### MCP entries, permissions and rules

| Place | Then |
|---|---|
| `cli/vendors/serena.ts`, `cli/platform/host-mcp.ts`, `cli/platform/provider-mcp.ts`, `cli/vendors/browser-mcp-targets.ts` | Replaced: every host gets the entry of the selected provider. The part that recognises OMA's own Serena entries is kept for the migration. The browser entries in `serena.ts` move to a file of their own. |
| Templates and packages: `.agents/mcp.json`, `.agents/mcp_config.json`, `.mcp.json`, `.github/mcp.json`, `mcp.json`, the Grok, Kimi and ZCode plugins | Replaced |
| Permissions: `cli/vendors/descriptors.ts`, `cli/vendors/claude/mcp-approval.ts`, `cli/commands/link/internal/vendor-settings.ts`, `cli/platform/agent-composer.ts`, `.agents/hooks/variants/claude.json` | Replaced |
| "Code Search" in `AGENTS.md` and `CLAUDE.md` (`cli/platform/rules.ts`) | Replaced |

### Hooks

| Place | Then |
|---|---|
| Search guard, primer and "unavailable" marker (`.agents/hooks/core/code-intelligence-*.ts`, 12 host variants), `settings-merge.ts` | Replaced: texts for `oma-code`. There is no server that can be down; the marker says that the program is not installed. |
| Edit diagnostics (`cli/commands/hook/diagnostic-feedback.ts`, `cli/io/serena-diagnostics.ts`) | Replaced by one `diagnostics` question after the edit, with the old text as `baseline` (decision 12) |
| Storing Serena's handshake after a CLI update (`cli/commands/hook/cli-version.ts`) | Removed |

### Install, update, uninstall and doctor

| Place | Then |
|---|---|
| Installing and upgrading `serena-agent` with uv, `cli/install.sh`, `cli/install.ps1`, `scripts/plugin-bootstrap.sh`, the bootstrap skill | Replaced: `oma install` and `oma update` fetch `oma-code` once, checked against a pinned hash (until 0.2.3 also `tsc` and `ty`, which are inside of it since 0.3.0). uv is no longer needed for code intelligence. |
| Serena's project file, contexts, trust and answer size (`cli/io/serena.ts`, `cli/io/serena/*`, `serena-config.ts`, `serena-runtime-settings.ts`, `project-languages.ts`) | Removed. `oma-code` needs no project file. Two lists of `project-languages.ts` stay for `oma stack detect` and `oma run merge`. |
| `oma uninstall`: timers, servers, registry | Kept as long as older installations can have them |
| `cli/commands/doctor/serena-*.ts`, the provider section, the report | Replaced by the answer of `status` |

### Shared servers and their cleanup

| Place | Then |
|---|---|
| `oma bridge`, `cli/io/mcp-bridge.ts`, `cli/io/serena-daemon*`, `serena-lock.ts`, `serena-managed-runtime.ts`, `cli/platform/serena-handshake.ts` | Removed, except the name `oma bridge` (decision 5) |
| Python patches in `cli/assets/serena/` | Removed |
| Cleanup timer and reaper: `cli/platform/serena-daemon-gc-service.ts`, `cli/platform/serena-reaper*`, `cli/io/serena-reaper*`, `oma cleanup`, `oma serena reap`, `reaper` and `daemon gc` | Removed. `cli/platform/serena-retirement.ts` takes away what they have left on a computer: servers, their records, OMA's changes to the package and both timers. The migration calls it, and so do `oma serena reap` and `oma serena daemon gc`, which the timers of older versions start. |
| `cli/io/global-home-migration.ts`, `global-home-service-migration.ts`, `cli/utils/oma-home.ts` | Kept, except that the records of Serena's servers no longer move. The removal reads the old folder, too. |
| Migrations 030 and 044 | Both were kept at the time. Migration 030 was later retired when v28 became the oldest supported upgrade source. |
| Migrations 026 and 027 | Removed. They repaired two forms of OMA's entry that `oma link` replaces now. |

### The Dart check before a commit

| Place | Then |
|---|---|
| `oma serena check`, `oma-dart-check`, `cli/assets/serena/dart_check.py` | Replaced by `files` for the Dart files of the package and `diagnostics` for these. Options, output and exit codes stay, because Git hooks of projects call both names. Plugins of the analyzer are only a note (decision 11). |

### Skills, workflows and shared text

| Place | Then |
|---|---|
| `oma-backend`, `oma-db`, `oma-debug`, `oma-frontend`, `oma-mobile`, `oma-qa`, the notes for Kilo and OpenCode | Replaced: they name the operations, not a provider. The shared contract and the workflows already do. |
| `oma-qa/resources/test-smell-audit.py` and its description | Replaced: same script, started with `python3`, asks `oma-code` (decision 9) |

### Documents, tests and CI

| Place | Then |
|---|---|
| README, 19 web pages and their 11 translations, `docs/capability-providers.md`, `docs/browser-mcp.md`, the architecture picture, `web/static/manifest.json` | Replaced at the switch |
| `docs/decisions/021-serena-memory-reaper.md`, changelogs, `docs/artifacts/`, benchmark records | Kept as history |
| `.github/workflows/serena-adapter.yml`, `integrations/serena/`, the Serena tests in `cli/`, their part of `test.yml` | Removed together with the code they test |

### `.serena/` as a folder

OMA's older versions kept their own records there: `.serena/memories/`, `.serena/metrics.json`, `.serena/retrospectives/`. `oma memory`, `oma stats`, `oma retro` and `artifact-layout.ts` read them. All of it is **kept**, and no migration deletes a `.serena/` folder.

## What OMA has put on a machine for Serena

| What | At the update |
|---|---|
| OMA's own `serena` entries in the hosts' MCP files, and their permissions | Replaced, also in the project's `.agents/mcp.json`, in the user's files that serve every project, in the one of Antigravity's desktop app, and in the project's files of hosts that it does not select, because hosts read each other's files. An entry with one argument of the user's own stays. In a file that OMA does not know, the entry keeps its name and starts `oma-code` through `oma bridge`. |
| Running servers, registry, locks, logs and stored handshakes in `$OMA_HOME/state/serena/` | Servers without a session ended, then removed |
| `oma_*.py` and OMA's block in the package `serena-agent` | Removed |
| Timers `dev.oma.serena-daemon-gc` and `dev.oma.serena-reaper`, with their systemd and Windows forms | Removed |
| `~/.serena/contexts/oma.yml` and the four older `oma-*.yml` | The older ones went with an earlier update. `oma.yml` stays: a project with `serena.mode: stdio` that was not updated yet starts Serena with it, and OMA does not know these projects. |
| Trust and answer size in `~/.serena/serena_config.yml` | Decision 7 |
| The uv tool `serena-agent` | Decision 6 |
| `.serena/` in projects | Stays |
| `oma-dart-check` | Stays and asks `oma-code` |

A session from before the update can still use one of OMA's servers. As long as one does, nothing on the machine is removed except the entries and the permissions. The cleanup timer ends that server later, does the rest, and removes itself last.

When `HOME` is not the home folder of the account, as in a test, only files in that folder are removed. The timers and the package `serena-agent` belong to the account and stay as they are.

## Order of work

1. This list.
2. `oma-code` as a third provider, chosen by hand.
3. The test-smell audit without Serena.
4. Skills and shared text that name operations.
5. The new default, the migration, the removal of the Serena code and the documents. They are reviewed in parts and released together.

## Decisions

Decided on 2026-12-24.

| # | Question | Decision |
|---|---|---|
| 1 | How do hosts start the program? MCP files are committed, so they cannot hold an absolute path. | `oma-code` is a second command of OMA's npm package: a few lines that start the fetched binary and replace themselves with it where Node can do that (macOS, Linux). The entry is `oma-code mcp` everywhere. This start costs 25 ms more than the bare binary on Linux and 44 ms on Windows (median of 100 starts in CI), and on a busy Mac 57 ms at best and 89 ms in the median. Nearly all of it is Node's own. A host pays it once per session; the edit hook and the Dart check start the binary directly. Without the binary the command still serves the host, and every answer is one sentence with the command that fetches it. |
| 2 | Where do the binary, `tsc` and `ty` live, and what fetches them? | `$OMA_HOME/tools/oma-code/<version>/` holds the binary with `tsc` and `ty` beside it, where the binary looks for them. A version is tested with exactly these two, so they come and go together. Addresses and SHA-256 are in `.agents/hooks/core/oma-code.json`, and only the release of `oma-code` writes that file. `oma install`, `oma update` and `oma code install` fetch what is missing; after OMA has updated itself, the new version runs the last one. A question never fetches. The next update removes older versions, except one that a process still runs from. Since `oma-code` 0.3.0 the compilers are a part of the program, and the folder holds only this one file. |
| 3 | Names of the server and its tools | Server `oma-code`, tools `code_search`, `code_files` and so on, because some hosts show a tool without its server. |
| 4 | What happens to a saved `code_intelligence: serena`? The template writes it into every project, so a choice cannot be told from the default. | It becomes `oma-code`. The update says once that Serena was replaced, which languages lose symbol questions, and how to keep Serena: as an own server of the host under another name, which OMA leaves alone. |
| 5 | Projects that were not updated yet still start `oma bridge`. | `oma bridge` stays and starts `oma-code mcp`, so that no session loses its tools. |
| 6 | Remove the uv tool `serena-agent`? Nothing records whether OMA or the user installed it. | It stays. The update takes OMA's patch out and prints the command that removes the tool. |
| 7 | Take back what OMA wrote into Serena's own configuration? OMA made Serena trust every project, which also lets each of them run its `activation_command`. | The trust is taken back together with OMA's patch, where it is exactly what OMA writes (`["**"]`). The answer size stays. |
| 8 | The Dart check in Git hooks | A new name, `oma code check`. `oma serena check` and `oma-dart-check` stay as names for the same thing, with the same exit codes and output. |
| 9 | Where does the test-smell audit run? | As a plain `python3` script, like `oma-refactor/resources/hotspots.py`, with a small class that asks `oma-code` instead of Serena. It asks about all places in one question, because every question starts a compiler. Until the removal the same file also runs inside Serena, and its tests run with both. Compared with Serena on the 2,462 test files of seven repositories, with the stricter default limits that the audit had then, it reports 4,279 of Serena's 4,283 findings, and 12 more that Serena's servers missed. The other 4 are about tests with a call that nobody can place. Such tests are now under `unresolved` when the call matters, 99 in all. Serena passed over the other 95 without a word. The option `max_lsp_calls` (400) is now `max_questions` (5,000), because an audit of all tests of a large repository asks about 1,800 to 3,100 places. |
| 10 | Does the search guard stay on for `oma-code`? 78 % of the calls it sends to the provider are plain text searches, which the host can do as well. | It stays on at the switch, so that only one thing changes. It is measured afterwards. |
| 11 | Is the Dart check incomplete when a package names plugins of Dart's analyzer? `oma-code` runs none, because they come from the network, and calls its answer about such a package incomplete. | No. The check names the plugins once on stderr and returns 0 or 1 as always. With 2 it would stop every commit of such a project. |
| 12 | How long does the hook wait for the feedback after an edit? The limit of 1.4 s is from the time of Serena's running server. | Up to 3 s, because every question starts a compiler. Once Dart's analyzer had filled its cache, 12 of 80 answers about one file of Dart took longer than 1.4 s, and the longest took 2.3 s. `diagnostic_feedback.timeout_ms` sets another limit. |

Every language beyond TypeScript/JavaScript, Python and Dart has `search` and `files`. A question about a symbol in such a file is refused with a message that points to `search`, and the skills for Terraform, Rust, Kotlin and Swift do not name symbol questions as if they worked.
