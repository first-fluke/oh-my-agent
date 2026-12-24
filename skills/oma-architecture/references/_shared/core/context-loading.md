# Context Loading

## What to read

- The task, its acceptance criteria, and the `SKILL.md` of the owning skill. Its references are an index, not a preload list.
- Another document only when the line that names it fits your task: `execution-protocol.md` when the operation needs its command, schema or recovery detail; the selected framework or platform reference only (`stack/` describes the project, `variants/` are starter material for `/stack-set`); an error playbook only for the observed failure; `difficulty-guide.md` to decompose work; checklist sections for verification that is still open.
- Existing project conventions come before starter examples.
- Search large files before reading them whole, reduce bulk logs and data with tools to excerpts, counts and paths, and re-read what changed.
- CLI dispatch injects the entry skill and the runtime contracts and only lists the other references. A native agent reads the contracts when they were not supplied. A cross-route to another specialist does not inject that specialist's body.

| Shared resource | Load when |
|---|---|
| `../conditional/quality-score.md` | The task needs a defined baseline or an experiment comparison |
| `../conditional/experiment-ledger.md` | Recording an actual experiment |
| `../conditional/exploration-loop.md` | Repeated recovery fails on the same issue and other mechanisms are worth testing within budget, or the user asks for exploration |
| `common-checklist.md` | A broad cross-domain review needs its checks |
| `../runtime/memory-protocol.md` | Coordinating agents or resuming durable task state |

## What to hand over

To another agent: the goal (the behaviour or artifact to change), the relevant paths, errors and prior decisions, the limits (scope, compatibility, ownership, authorization), and when it is done (acceptance criteria and proportionate verification; a build only when the user asked). For a bug, the failure and the expected behaviour. Name the owning skill by its path and do not paste what the runtime injects. Keep the injected task, run and claim identity and the required artifact paths. Do not invent constraints; ask only about a missing fact that changes the result.

## Before the context gets full

In a long task, record decisions and what is left. Before compaction or a restart, save the completed work, the open acceptance criteria, paths, verification status and assumptions, then continue from there. A turn count or elapsed time is not completion and needs no new approval. Restart an agent only when it has lost its context or stalled; keep its partial result and never duplicate a live attempt.

## Measuring

Tokens are about the UTF-8 bytes / 4 of a file (`wc -c`); count the entry skill, and a resource only when it is loaded. `oma skill audit` finds overlapping routes and large entries. A required entry above the soft budget is kept and reported: shorten it or choose a narrower skill, do not drop its contract.
