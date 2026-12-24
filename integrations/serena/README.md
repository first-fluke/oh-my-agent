# Managed Serena Dart diagnostics

OMA reuses the project's shared Serena daemon and Dart LSP for package diagnostics.
`oma install`, `oma update`, managed bridge startup, and `oma serena check` reconcile
an adapter shipped in `cli/assets/serena/`. Upgrades that remove the patch are
repaired automatically. Context regeneration retains the diagnostic tool when the
adapter is compatible. No Flutter build or second analyzer is started.

The adapter modifies the local Serena Python installation. The installer accepts
**serena-agent >=2.0.0, <3.0.0**; it does not reject untested 2.x minors, and it
never installs prereleases. CI runs `integrations/serena` against the latest
released `serena-agent` on pull requests that touch the adapter and daily on
`main`, so an upstream release that breaks the patch fails there first.

Every patch the adapter applies is guarded. If an upstream release renames a
private symbol the adapter imports or replaces, `import serena.tools` still
succeeds, that adapter part is skipped, and the reason is recorded in
`serena/tools/oma_adapter_status.json` inside the installed package.
`install.py --check` returns it as `degraded`/`disabled`, `oma serena setup`
prints it, and `oma serena check` fails closed with it instead of reporting a
missing tool. Already-patched installations are moved to the guarded form on the
next reconcile: the old unguarded lines are replaced, never duplicated. There is
no fallback that silently skips analysis.

## Commands

```sh
oma serena check --project apps/mobile --timeout 60 --staged
oma doctor
```

The check starts the shared server if needed and registers itself as a client for
its whole lifetime. Adapter code, project settings, context, and installed SDK
version form a startup revision. On revision changes, an idle daemon is replaced
after verifying its PID, command, project, context, and port. A daemon with live
clients is reused by both MCP bridge connections and Dart checks even when its
startup revision has changed. Once all clients detach, the next connection
replaces the daemon with the requested runtime. Reuse preserves the loaded
revision and pending restart; it does not apply new runtime settings.

The Dart check still requires fresh completed analysis from the project diagnostic
tool and validates the SDK, repository, package, and staged inputs. Missing or
incompatible tools, SDK mismatches, and incomplete analysis fail the check.
Doctor reports missing/unsupported adapters, missing tool registration, and
pending restarts without repairing them.

Existing hooks invoking `oma-dart-check` can migrate once with:

```sh
oma serena setup
```

This repairs the adapter/context and creates `~/.local/bin/oma-dart-check`, which
invokes `oma serena check` through the same CLI entrypoint. Keep that directory on
`PATH`. Windows also gets `oma-dart-check.cmd` for cmd.exe and PowerShell; Git
Bash, which runs git hooks, uses the shell script. Automatic Python discovery
supports Python entrypoint scripts and adjacent Windows venv launchers; arbitrary
shell/env wrappers fail with an unavailable status rather than patching a
different environment.

For development without building the CLI:

```sh
bun /path/to/oh-my-agent/cli/cli.ts serena setup
```

That compatibility launcher remains tied to this source checkout until setup is
run through an installed release. Packaging includes the eight Python assets.

## Python symbol cache memory

The managed adapter also replaces Serena's eager, project-wide symbol pickle
loading with file-granular SQLite caches for every language. On the observed
project, the old caches occupied 339 MiB on disk; loading only the Dart document
cache raised a probe process from 17 MiB to 486 MiB peak memory.
Cached file roots also acquired parent references to whole workspace trees.

Cold files now remain on disk. Each lookup decodes only the requested file;
each write serializes before callers can attach workspace parents. This preserves
file hash validation, symbol parent/child relationships, and upstream cache
version invalidation while preventing request mutations from retaining other
files in the cache. Each SQLite connection has a 2 MiB page cache and no mmap.
Entries larger than 16 MiB serialized are served without caching. Database
failures fall back to uncached requests.

Existing `.pkl` files are preserved but not loaded. The first symbol query per
file populates the new `.serena/cache/<language>/oma-*.sqlite3` cache; later
sessions reuse it. Broad queries can still require large temporary object
graphs. These settings bound cache retention, not the process's entire heap.
Running servers pick up the change after restart. OMA leaves active sessions
running and reports a pending restart instead of interrupting them.

## Language server lifecycle

Upstream starts every server in `language_servers` with the project and keeps it
until Serena ends. `oma_lifecycle.py` changes that without a second process:

- `get_language_server(path)` starts only the server of that file's language.
  A project-wide symbol search starts a server with its first LSP message, so
  symbols from the cache above need none.
- A server without messages for `serena.language_server_idle_minutes` is stopped
  on Serena's own task queue, where it cannot overlap with a tool call. The
  manager creates a new one on the next access, as it does after a crash.
- `oma bridge` starts the shared daemon with `OMA_SERENA_DAEMON`, which names
  the registry record of its clients. Such a daemon ends 30 seconds after its
  last client process is gone, however that process ended, and after
  `serena.idle_minutes` without a tool call. A Serena started another way never
  ends itself.
- The daemon also ends when its project folder or that folder's `.git` is gone,
  with open sessions too. Every look within 30 seconds, one each 5 seconds, has
  to miss it; a path that exists but cannot be read is not missing. The next
  call of an open session gets an error that names the folder.
- The daemon writes the process id, start time and executable name of its
  language servers and the processes below them to
  `serena-daemon-<pid>.servers.json` next to the registry. It reads the process
  table when a server starts or stops and every 30 seconds while one runs, about
  10 ms per server with 800 processes, and never while none runs.

The scheduled `oma serena daemon gc` stays as the fallback for a daemon that
hangs or runs without this part. It also ends the recorded language servers of a
daemon that is gone: one that hangs does not notice that its input was closed. A
process is ended only when its id, start time and name all match the record.

## Dart answers

With `onlyAnalyzeProjectsWithOpenFiles` alone, Dart gave empty or incomplete
answers without a sign. Before `pub get` it analyzes only the file that is open,
and it never looks at the packages that depend on the one asked about.

With that setting, `oma_dart.py` now tells Dart itself which folders to analyze:

- References, implementations and renames load the package of the file and every
  local package that depends on it. Declarations and hovers load only the first.
- The question is sent when Dart has loaded them. If that takes over 60 seconds,
  the tool fails instead of answering.
- If a `package:` import in them leads nowhere, the tool fails too and names the
  folder that needs `dart pub get` or `flutter pub get`. A folder that does not
  matter can go into `ignored_paths`.

Dart builds its whole analysis anew when a `pubspec.yaml`, `package_config.json`
or `analysis_options.yaml` changes, and once more for every source that changes
meanwhile, as in a checkout. It refuses questions then, never answers them, or
answers with too little. So:

- A question loads its packages again when one of those files has changed.
- A question that Dart could not answer from one lasting analysis is asked again.
  Without an answer after 60 seconds the tool fails and says so.
- When a Dart file is deleted or replaced, Dart before 3.14 forgets which files it
  knows and finds only the uses in those that it has read again, at first none. A
  question about uses then waits until Dart has read all of them.
- Dart 3.7.0 to 3.7.2 answer nothing any more after a question that they forgot;
  3.7.1 is the default of Serena 2.1.0. A server that has nothing to do and yet
  does not answer about a file of OMA's own is stopped. The tool fails after about
  10 seconds, and the next question starts a new server.

For a question about uses, Serena opens the file of every use to read it. OMA does
not tell Dart about that. Dart would analyze each of these files again and drop
what it knows about all files that depend on it, and since 3.12 it keeps every
text for good.

A file that has changed on disk is another matter. Serena compares all files
before a question, but Dart ignores what it reports. Dart watches the files
itself, but may notice a change only after it has answered. So OMA tells Dart
that the file was closed, and Dart reads it from the disk again.

Loaded packages stay in memory until the idle stop of the server. A package that
imports another one without naming it in `pubspec.yaml` is not looked at.

## Python

`oma install` and `oma update` write `python_ty` for Python. Serena does not tell
Pyright, its `python`, where the project's `.venv` is, so uses across packages
were missing without a sign. An entry `python` becomes `python_ty`, unless the
project also has another `python_*` server or `ls_specific_settings.python`. Like
`python` before, it goes when the project has no Python files any more.

Serena pins the version of ty and runs it with `uvx`. `oma_python.py` changes:

- The default is ty 1.5.0. The one that Serena 2.1.0 pins, 0.0.25, finds neither
  keyword arguments nor names in quotes and knows no implementations. A
  `ty_version` or `ls_path` of the user counts first, in `.serena/project.yml`
  and in Serena's own configuration (`ls_specific_settings.python_ty`). So does
  a newer version in a later Serena. OMA writes to neither file.
- A newer ty takes the first `config.debug = True` of a function for a
  declaration, and Serena asks for uses without declarations. OMA asks for both.
  The place that was asked about is no use of itself, and imports are left out
  as before, except where safe delete counts them.
- ty 1.5.0 leaves out uses in code that it takes for unreachable, such as a
  second test of `parser.current` after a call that moved the parser on. It also
  leaves out those through a class whose decorator is declared to return `Any` or
  `type`.
- A ty in uv's cache starts without a network. Only a missing one is downloaded.
- If that fails too, the ty that Serena pins starts from the cache. Without that
  one, Pyright takes over until the next start of the server. Serena's log says
  so.
- An empty report from ty means that the file has no problems. Upstream waits
  2.5 seconds for another one, longer than the diagnostic hook does.

## Places outside the project

What uses, implements or declares a symbol can be in an installed package or an
SDK: in Dart for every method that overrides one of Flutter, such as `build`.
Serena then failed the whole question with "outside of configured workspaces".
`oma_outside.py` leaves such places out, for every language, and answers with the
rest. Serena's log says how many it left out.

- The project, the folders in `ls_additional_workspace_folders` and the rest of the
  project's repository always count as inside.
- Names are compared on disk, so another link, letter case or drive letter makes no
  difference. A link in the project that leads out of it counts as inside by its
  own name. If the language server names the folder behind it instead, that folder
  has to be a configured one.
- A declaration that is only outside is an error that names the file and line.
- `safe_delete_symbol` still counts every place. A method that only Flutter calls
  has no uses in an answer, but it is not deleted.

## Worktrees inside the checkout

`oma_worktrees.py` leaves a folder of `git worktree list` out of the project
around it when it has its own `.serena/project.yml`. It reads Git's files, so
nothing is written to `project.yml`, and new worktrees count at once. A worktree
without that file stays in, because its sessions use the Serena of the checkout
around it.

## Project SDK

Enable `dart` in `.serena/project.yml`'s `language_servers`. Existing runtime
reconciliation defaults `onlyAnalyzeProjectsWithOpenFiles` to true. Managed
startup selects the project's installed mise Flutter SDK, or mise Dart SDK when
Flutter is absent. It records `dart_executable: mise` so later tool-version
changes are followed. An existing explicit absolute SDK path is preserved.
It does not install or download a project SDK.

```yaml
ls_specific_settings:
  dart:
    dart_executable: mise
    initializationOptions:
      onlyAnalyzeProjectsWithOpenFiles: true
```

The first of these says which Dart runs:

1. `dart_executable`: an absolute path, or `mise` for the project's Flutter and,
   without one, for its Dart.
2. `dart_sdk_version`: Serena downloads this one. OMA writes the version of a
   stable `dart` on `PATH` when the project names none.
3. The default, Dart 3.13.7, or a newer one that a later Serena pins. It needs
   macOS 14; an older macOS stays with 3.7.1, the default of Serena 2.1.0.

An entry `dart` in `.serena/project.yml` replaces the one in Serena's own
configuration as a whole.

The default is downloaded once, about 220 MB, and checked against the hash that
OMA brings for each platform. Nobody who has an SDK from Serena waits for that:
the newest one starts at once, also without a network, and the default is there
for the next start of the server.

OMA starts this version with `--no-with-fine-dependencies`. Since 3.11 Dart notes
what each file needs of the others, to analyze less after an edit. For the
questions of Serena that takes more time and memory than it saves. Dart does not
list the option in its help, so no other version gets it.

The default is not Dart 3.14, because that one needs much more memory, also with
this option. This is what Dart took after 200 questions about uses in a Flutter
app, localsend 1.15.4:

| | 3.7.1 | 3.13.7 | 3.14.5 |
|---|---|---|---|
| Linux | 1800 MB | 1800 MB | 3000 MB |
| Windows | 1600 MB | 1600 MB | 2500 MB |

Measure this again with a newer version before it becomes the default.

Since 3.12 Dart no longer counts a plain argument as a use of an optional
parameter; for a required one it never did. In the package image 4.5.4 that takes
six places from the uses of `PvrColorRgba.a`: lines 139, 149, 175 and 185 of
`pvr_packet.dart` and lines 262 and 326 of `pvr_encoder.dart`. All six call
`PvrColorRgba([this.r = 0, this.g = 0, this.b = 0, this.a = 0])`, and a question
about this constructor still finds them.

Optional `--dart-sdk /absolute/path/to/dart` asserts that Serena uses that SDK.
The response also validates the active repository and package scope.

## Check semantics

Exit codes: `0` completed without errors/warnings/info, `1` completed with
diagnostics, `2` incomplete or unavailable. `--staged` rejects unstaged or
untracked Dart/YAML/lock inputs within the package and detects index changes.
It never stashes or rewrites source files. OMA may reconcile Serena configuration.
CI should retain `flutter analyze`.

`--timeout` bounds startup and analysis separately, from 1 to 120 seconds each;
preparation has separate bounded SDK/installer probes. The Python analysis client
has an overall deadline, and OMA terminates it if it fails to exit after that
budget. Missing tools, timeouts, and unsupported methods fail closed.

The tool requests reanalysis, waits for a **new analysis start and completion
pair**, and collects package diagnostics including unchanged consumers. A
diagnostic at a location that names no known file fails the check. Dart
3.13.4 does not support `dart/workspace/analysis/complete`; its official
[reanalyze test](https://github.com/dart-lang/sdk/blob/3.13.4/pkg/analysis_server/test/lsp/reanalyze_test.dart)
uses the start/end notification sequence.

A checked package remains loaded to retain its warm context. That context still
consumes memory. This removes duplicate analyzer processes; it is
not a hard memory limit. Input snapshots exclude platform/build/cache directories
but track `.dart_tool/package_config.json`. External dependency contents are
expected to remain stable during a check. CI remains the full analysis authority.

## Tests

```sh
~/.local/share/uv/tools/serena-agent/bin/python3 -m unittest discover \
  -s integrations/serena -p 'test_*.py'
OMA_BRIDGE_TESTS=1 ~/.local/share/uv/tools/serena-agent/bin/python3 -m unittest \
  integrations/serena/test_bridge_lifecycle.py
cd cli
bun x vitest run io/serena-adapter.test.ts io/serena-managed-runtime.test.ts \
  io/serena-daemon.test.ts commands/serena/check.test.ts \
  commands/doctor/serena-adapter.test.ts
```

Coverage includes incomplete-analysis rejection, cross-file errors, partially
staged work, upgrade repair, idempotency, conditional tool registration, SDK
changes, edits on disk with Dart on Linux and Windows, lazy start, idle stop, killed
sessions, Python uses across packages and nested worktrees on Linux, macOS and
Windows, places outside the project for
TypeScript and Python on the same three and for Dart on Linux, the fallback to
Pyright on Linux and macOS, Dart answers after a start and across packages on Linux,
a start with an older Dart SDK on Linux and Windows, separate folders, active
stale-runtime checks, busy-server reuse, and safe stale-server replacement.
