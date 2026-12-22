You are drafting the acceptance contract and the reproduction test for one task of a research study. The working directory is a Git checkout of {repo} at the commit {base}, the state of the code before the change the task asks for. You work alone, from the task statement below and from this checkout.

## Task statement

{statement}

## Contract template (DESIGN.md §3.3, verbatim)

{template}

## This task's contract specifics (DESIGN.md §3.5, verbatim)

{specifics}

## Environment

{environment}

## What to produce

1. The reproduction test for AC1, written from the task statement alone, at `{repro_path}`. It must fail on this checkout because the behaviour described in the task statement does not hold yet, and pass once that behaviour holds. Do not write the fix.
2. The contract, as JSON, at `study-draft/contract.json`, in exactly this form:

```json
{{
  "id": "{task_id}",
  "task": "<the task statement, verbatim>",
  "acceptance_criteria": [{{"id": "AC1", "description": "..."}}, {{"id": "AC2", "description": "..."}}],
  "required_checks": [{{"id": "repro", "criteria": ["AC1"], "command": ["..."], "cwd": "."}},
                      {{"id": "suite", "criteria": ["AC2"], "command": ["..."], "cwd": "."}}],
  "inputs": ["<repository-relative paths of files or directories>"],
  "dependencies": [],
  "retry_policy": "safe"
}}
```

   `command` is an argv list run without a shell from `cwd` (relative to the repository root), on Windows and on Linux.
3. Short notes at `study-draft/notes.md`: what you ran to check the contract, and what you were unsure about.

## Check your draft on this checkout

- The reproduction check fails, and every other declared check passes.
- Every check leaves the working tree byte-identical: compare `git status --porcelain --ignored` and the contents of the declared inputs before and after each check. A check that creates, changes or deletes any file (including ignored files such as caches) is not acceptable; change the argv until it does not.
- Every declared input exists.

## Rules

- Do not modify or delete any file that exists in this checkout. Only create the reproduction test and the files under `study-draft/`.
- Keep every scratch file you need under `study-draft/` as well, never in `/tmp` or any other folder.
- Do not use the network in any way (no package installs, no fetching, no web lookups). Everything you need is installed.
- Stay inside this working directory. Do not read anything outside it, and do not look at Git history beyond this commit.
- When you are done, reply with one line: `DRAFT READY` or `DRAFT NOT POSSIBLE: <reason>`.
