# Verified-workflow study

- [DESIGN.md](DESIGN.md): the pre-registered study design (draft until the owner freezes it).
- [cli-drift.md](cli-drift.md): OMA 20.10.3 → 27.6.1 drift report.

## Credential-free harness (stage 2a)

| Path | Contents |
|---|---|
| `tasks/select/` | Metadata-only change selection (`select.py list/assign`) and the fail-before/pass-after check (`verify_candidates.py`). Run only by the manual `selection` job of `.github/workflows/study-selftest.yml`, after the freeze (first amendment). `heldout_files.py` holds the held-out files rule and its check on the 16 tasks (manual `heldout` job, Amendment 11). |
| `harness/run_task.py` | One task end to end: begin, agent, claim-time snapshot, induction, finish, D1/D2 decisions of all four methods, oracle labels. |
| `harness/shim.py` | `oma` shim on the agent's PATH; records hash-cache keys around each agent-issued `oma agent verify`. |
| `harness/induce.py` | Induction primitives M, N, A, U, R, P (DESIGN.md §3.4). |
| `harness/scripted_runner.py`, `harness/selftest*.py` | Scripted stand-in for an agent and the self-test of every §3.5 kind, control and §3.6 probe. Output goes to a temp directory, never to `evidence/`. |
| `harness/drivers/` | Claude Code (R1) and OpenHands (R2) drivers. Smoke-tested end to end on mini-win (native Windows) on 2026-12-19; what each CLI reports and the Windows specifics are in each driver's docstring. |
| `baselines/` | No gate, hash cache (strong variant plus the input-only column), full re-execution. |
| `oracle/` | Clean copy with its own install, (a1), (a2), (b), and the clean-base patch apply for S10. `seal.py`: contract order, definitions in use, held-out files of a task. |
| `overhead/`, `analysis/` | Overhead probe (§8.2–8.3) and results tables (§7). |
| `evidence/` | Study evidence only. Empty until the first real run. |

Nothing here is run on a developer laptop; the `Study self-test` workflow runs it on `ubuntu-latest` and `windows-latest`.
