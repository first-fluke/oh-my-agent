# Debugging Reference

Supporting material for a debug task: the condensed bug report, the tools reference, and handoff routing. Investigation steps are in `execution-protocol.md`.

## Documentation Template

Write a report under `.agents/results/bugs/` when the user or the active workflow
asks for one, or for a CRITICAL/HIGH bug. Complex and CRITICAL/HIGH bugs use the
full `bug-report-template.md`; for others this condensed form is sufficient:

```markdown
# Bug: [Title]
**Date**: YYYY-MM-DD
**Severity**: CRITICAL/HIGH/MEDIUM/LOW
**Status**: FIXED

## Problem
[What was broken]

## Root Cause
[Why it was broken]

## Fix
[What was changed]

## Files Modified
- path/to/file

## Testing
- [ ] Regression test: [file; RED and GREEN output, or the command and "not run"]
- [ ] Manual verification: [steps and outcome, or "not done"]
- [ ] Related areas: [what was checked]

## Prevention
[How to avoid in future]
```

## Tools Reference

- **Code intelligence**: symbol, pattern, and reference tools as `../references/_shared/core/code-intelligence.md` says
- **Browser automation**: Browser verification uses the browsers selected in `mcp.devtools_browsers`: Aside (`aside`, default), Chrome DevTools MCP (`chrome`), Firefox DevTools MCP (`firefox`), and ego lite (`ego`). Multiple selections are supported; use `oma update mcp` to change them. For an MCP selection, discover the selected server’s actual tools before use; tool names and capabilities differ between servers. ego lite has no MCP server: run `ego-browser skill` and follow the guide it prints for the installed version; if `ego-browser` is missing, report it instead of installing ego lite. An empty selection disables browser verification; report any unverified UI checks.
- **Git bisect**: Find when the bug was introduced

## Handoff

Route work that falls outside the fix to its owner per `../references/_shared/core/skill-routing.md`:

- Schema, migration design, indexing, or query tuning → `oma-db`
- Architectural change or system-boundary decision → `oma-architecture`
- Security, accessibility, or performance review → `oma-qa`
- Feature-sized implementation → `oma-frontend`, `oma-backend`, or `oma-mobile`
