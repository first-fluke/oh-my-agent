# Code Intelligence Capability Contract

Use the repository's configured `code_intelligence` capability for code search,
navigation, impact analysis, and contract discovery. Do not name a provider as a
requirement in a workflow or skill.

## Resolve the capability

1. Read the project configuration and discover the provider's actual tools.
2. Use the configured provider when its tools are available for this repository.
3. Do not install, initialize, track, or register a repository from an agent
   session. Project-root tracking and exclude maintenance belong to
   `oma install` / `oma update`; if the provider reports the repository as
   untracked, tell the user to run `oma update`.
4. While the provider answers, use native search only for paths outside this
   project or ignored paths. If it is unavailable, has no applicable tool, or
   times out, do not retry the call: search project source with native tools
   (`rg`, `grep -rn`) as soon as the PreToolUse guard lets them through. The
   guard opens if the selected `oma-code` or `serena` is missing, or with
   `OMA_CODE_INTELLIGENCE_UNAVAILABLE=1`. While it is closed, list repository
   paths via `git ls-files` and read single files (`Read` or non-recursive
   `grep -n`). Record the fallback and its limits in the result, and go back to
   the provider when it answers again.
5. The `code-intelligence-guard` PreToolUse hook enforces this contract while a
   provider is configured (`providers.code_intelligence_guard: block`, the
   default): native `Grep` / `Glob` and shell commands that only search the
   project (`rg`, `grep -r`, `find -name`, `git grep`) are denied and the reason
   names the provider tool to use. A command that does other work too runs, so
   that this work is not lost, and a hint names the tool for the next search. A
   filter on a pipe (`… | rg x`) and a search of named files pass, and so do
   searches whose entire scope is ignored by git or outside the project. The
   hook does not name a bypass for project source.

The fallback is valid evidence when it covers the requested scope; it is not a
reason to stop independent work or to silently switch to another provider.

## Operations

Skills and workflows name operations. The tools of the configured provider carry them out.

| Operation | Question |
|---|---|
| Search | Which lines contain a text or match a pattern? |
| Files | Which files are there, by pattern or folder? |
| Outline | What does a file declare? |
| Find | Where is something with this name declared? |
| Body | What is the whole text of one function, class or other declaration? |
| Definition | Where is the name at this place declared, through imports and types? |
| References | Where is this symbol used, without what only has the same name? |
| Diagnostics | What does the compiler or type checker say about these files? |

- Search and Files work for every text file. The others depend on the language. If
  the provider does not know the language of a file, search for the name, read the
  places, and record this limit in the result.
- An answer can say that it is incomplete and name places it could not decide.
  Look at them before you conclude that something is unused or does not exist.

## State is independent of code intelligence

Workflow session, progress, result, and lesson artifacts use the configured
file-memory path from `../runtime/memory-protocol.md`. Code-intelligence MCP memory tools
do not own those artifacts and are never required to read or write them.

## Result record

Record one of:

```yaml
code_intelligence:
  provider: configured-provider | native
  mode: available | unavailable | timeout | fallback
  tools: [discovered_tool]
  limitation: null | "reason native fallback was used"
```
