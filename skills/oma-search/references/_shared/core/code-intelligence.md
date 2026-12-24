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
4. If the provider is unavailable, has no applicable tool, or times out, use
   native search only for paths outside this project or ignored paths, and
   list repository paths via `git ls-files` with scoped file reads (`Read` or
   non-recursive single-file `grep -n`). Do not retry timed-out MCP calls or
   search project source with recursive native tools as a substitute. When
   `$OMA_HOME/state/code-intelligence-unavailable.json` marks a daemon failure
   (or `OMA_CODE_INTELLIGENCE_UNAVAILABLE=1` is set), the PreToolUse guard
   automatically fails open so the session is not deadlocked. Record the
   fallback and its limits in the result.
5. The `code-intelligence-guard` PreToolUse hook enforces this contract while a
   provider is configured (`providers.code_intelligence_guard: block`, the
   default): native `Grep` / `Glob` and recursive shell search (`rg`, `grep -r`,
   `find -name`, `git grep`) are denied and the reason names the provider tool
   to use. Searches whose entire scope is a confirmed exclusion or outside the
   project already pass. The hook does not name a bypass for project source.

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
