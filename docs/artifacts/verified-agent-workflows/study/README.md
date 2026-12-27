# Verified-workflow study

- [DESIGN.md](DESIGN.md): the pre-registered study design, frozen since the first run on 24 December 2026. Its last section, "Deviations", has everything that happened or changed after that.
- [DESIGN-2.md](DESIGN-2.md): the design of round two, which tests the repaired release 29.15.1 on new tasks. It was written before the tasks were chosen. What belongs to it is in [round2/](round2/README.md), and no agent has run for it yet.
- [cli-drift.md](cli-drift.md): OMA 20.10.3 → 27.6.1 drift report.
- [results-r1.md](results-r1.md): the results of R1 next to the predictions of the design, what was checked in the records, and both runtimes next to each other.
- [results-r2.md](results-r2.md): the same for R2 alone, written before R1.
- [results-overhead.md](results-overhead.md): how much time OMA adds to a check, and how many bytes it stores.
- [results-lost-line.md](results-lost-line.md): an analysis after the study. In S10, the delivered patch lost a line. The same loss would have broken 18 of the 37 patches that were right before it.
- [results-two-methods.md](results-two-methods.md): another analysis after the study. What a check when the agent stops and what DVC say about the recorded runs. DVC decides on all 16 tasks as OMA does.
- [results-asked-again.md](results-asked-again.md): a third analysis after the study. What releases 29.12.1 and 29.15.1 of OMA say about the recorded states. Both refuse all 12 stale tasks and no control, and still every recorded claim that lists an open point.
- [evidence/states.md](evidence/states.md): where the 410 states come from that the oracle labeled, and which checks each method ran.

## Credential-free harness (stage 2a)

| Path | Contents |
|---|---|
| `tasks/select/` | Metadata-only change selection (`select.py list/assign`) and the fail-before/pass-after check (`verify_candidates.py`). Run only by the manual `selection` job of `.github/workflows/study-selftest.yml`, after the freeze (first amendment). `heldout_files.py` holds the held-out files rule and its check on the 16 tasks (manual `heldout` job, Amendment 11). |
| `harness/run_task.py` | One task end to end: begin, agent, claim-time snapshot, induction, finish, D1/D2 decisions of all four methods, oracle labels. |
| `harness/run_study.py` | The study: repetitions, replacements, resume, limits, records, plan mode (Amendment 12), a check without a start and a stop at a chosen amount (Amendment 25). See below. |
| `harness/resolution.py` | The resolution runs after S6, S10 and S11 (DESIGN.md §6.2). |
| `tasks/contracts_on_fixes.py` | Whether the 16 contracts pass on the upstream fixes (Amendment 19). It ran once, from `main`, in the manual job `contracts` with the input `fixes`; Amendment 20 has the result. With the input `rehearsal` it takes the same steps without any fix. |
| `tasks/trial_fixes.py`, `tasks/trial/` | A trial fix for each of the five tasks whose contract does not accept the upstream fix, and the script that runs it on that contract and on upstream's tests (Amendment 21). It ran once, from `main`, in the manual job `contracts` with the input `trial`; Amendment 22 has the result. With the input `trial-rehearsal` it takes known tests in place of upstream's. No agent of the study gets these fixes. |
| `tasks/open_heldout.py` | The held-out files of S2, S6 and S9 and what they print on the trial fixes, encrypted for the one session that was to repair these three contracts (Amendment 23). It ran once, in the manual job `open-heldout`, which starts only from the branch of that change; Amendment 24 has the result. With the input `open-rehearsal` it takes known tests in place of upstream's. |
| `tasks/dry_run.py` | Every task and probe through the whole harness with a script in place of the agent, in the manual job `dry-run`. Since Amendment 25 it uses the published seal, as a study run does. |
| `tasks/installed_versions.py` | Whether an installed copy of a task's own package is newer than the task's base (Amendment 12). `tasks/verify_tasks.py` runs it in CI, the harness in every study run. |
| `harness/shim.py` | `oma` shim on the agent's PATH; records hash-cache keys around each agent-issued `oma agent verify`. |
| `harness/induce.py` | Induction primitives M, N, A, U, R, P (DESIGN.md §3.4), and taking M back for one more label (§7.7). |
| `harness/scripted_runner.py`, `harness/selftest*.py` | Scripted stand-in for an agent and the self-test of every §3.5 kind, control and §3.6 probe. `selftest_files.py` has the cases for line endings and for the versions of the tools (Amendment 16). `selftest_tables.py` has those for why a stale state is unsupported (Amendment 17), for the decisions on the claim-time snapshots (Amendment 18), for the totals (§7.1 and §7.2), for the predictions, and for the attempts that do not count (§7.3). `selftest_contracts.py` has those for the contracts on the upstream fixes (Amendment 19), and `selftest_trial.py` those for the trial fixes (Amendment 21) and for opening held-out files (Amendment 23). `selftest_second_pass.py` has those for the oracle's second pass. `selftest_lost_line.py` has those for the analysis of patches that lost a line. `selftest_openhands.py` runs R2's real CLI with a stand-in for its endpoint (Amendments 14 to 16), and it asks the runner whether the study could start (Amendment 25). Output goes to a temp directory, never to `evidence/`. |
| `harness/drivers/` | Claude Code (R1) and OpenHands (R2) drivers. Both ran on mini-win (native Windows) with the set-up of Amendment 16, in the second smoke test (Amendment 17). In the study, R2 ran there and R1 in an isolated Linux machine (DESIGN.md, "Deviations", 26 December 2026). What each CLI reports and the Windows specifics are in each driver's docstring. |
| `baselines/` | No gate, hash cache (strong variant plus the input-only column), full re-execution. |
| `oracle/` | Clean copy with its own install, (a1), (a2), (b), and the clean-base patch apply for S10. `seal.py`: contract order, definitions in use, held-out files of a task. `second_pass.py`: every label once more, from the committed records and on Linux (§4), in the manual job `second-pass`. See below. |
| `overhead/` | Overhead probe (§8.2–8.3). The self-test runs a small matrix, and the manual job `overhead` the planned one. See below. |
| `analysis/` | `tables.py`: the results tables (§7). They come twice, with and without S2, S6 and S9 (§7.8, Amendment 23). `lost_line.py`: the analysis after the study of patches that lost a line, in the manual job `lost-line`. `two_methods.py`: the analysis after the study with two more methods, and `dvc_toy.sh`: how DVC answers in a project of four small files. `asked_again.py`: the analysis after the study that asks a newer release of OMA about the recorded states, in the manual job `asked-again`. `states.py`: the count of all states that the oracle labeled. |
| `evidence/` | Study evidence only. It has the records of R1 and R2, those of the oracle's second pass over both, the overhead probe on Linux and on Windows, and the tables. `lost-line/`, `two-methods/` and `asked-again/` have the results of the three analyses after the study. Git ignores this directory, so new records stay on the machine that made them until someone adds them with `git add -f`. |

Nothing here is run on a developer laptop, with one exception: R1 ran on the author's Mac, in a Linux machine of its own (DESIGN.md, "Deviations", 26 December 2026). The `Study self-test` workflow runs the harness on `ubuntu-latest` and `windows-latest`.

## Running the study

Both runtimes are finished: R2 on 25 December 2026 and R1 on 26 December 2026. This section says how they were run, and how to run them again.

On the machine with the agents (DESIGN.md §2.4), from a full clone (`git fetch --unshallow`). A shallow one does not show that the contracts came before the sealed manifest, so the runner refuses it.

```bash
export STUDY_OMA='["node", "<prefix>/node_modules/oh-my-agent/bin/cli.js"]'   # oh-my-agent@27.6.1
python harness/run_study.py --plan                                            # what is missing, with an estimate
python harness/run_study.py --check --runtime R1 --work <path>                # whether it could start, without a start
python harness/run_study.py --runtime R1 --work <path>                        # a short path outside of any Git checkout
```

- `--runtime`, `--task` and `--repetition` choose a part. The same command goes on after a stop.
- `--check` asks what a start asks, and it also fetches the held-out files of every chosen task. It calls no model (Amendment 25).
- `--stop-at-usd N`, for R2 only: the runner adds up what the records of R2 cost at OpenAI's list prices. It stops before the next attempt if that one, as dear as the dearest so far, could bring the sum above N USD. The same command with a higher N goes on (Amendment 25).
  - The sum is in the output after every attempt. `--plan` shows it at any time, also from a second terminal.
  - It is an upper bound, with two exceptions. An attempt that was cut off has no tokens in its record, and a prompt of more than 272,000 tokens has a higher price.
  - The runner looks only between two attempts. What ends a run under way is a hard spend limit at OpenAI. The API then answers with HTTP 429, and the runner stops as at every limit.
- Keep the path of `--work` below 50 characters. Long paths are off on mini-win, and the repositories need up to about 200 characters below it. The directory must also lie outside of any Git checkout, because an agent reads instruction files from the directories above its project. The runner checks only the second point (Amendment 17).
- Exit status 0: nothing is missing in the chosen part. 1: stopped by a problem. 3: stopped by a usage, quota or rate limit, by a key that the API refused during a run, or by `--stop-at-usd`.
- An agent gets an allowlist of the machine's variables (`studylib/common.py`), not the whole environment. On R2 the agent's shell can read the API key (DESIGN.md §9).
- R2 needs only `LLM_API_KEY`, an OpenAI API key. Its endpoint, model and effort level are pinned in `harness/drivers/__init__.py` (Amendment 15). Before every attempt the runner reads OpenAI's page of the model and asks the API whether this key may use it. That calls no model.
- No `.env` file may lie in a directory above the installation of OpenHands, for example in the home directory (Amendment 14).
- On Windows, start the runner from PowerShell (`$env:STUDY_OMA = '["node", ...]'`) and close every Git Bash first. While one is open, `/tmp` in the shell of an R1 agent is the temp folder of the user, where a later agent could read what it left (Amendment 16).
- R1 runs while no other agent session works on that computer, because Claude Code opens a Git Bash with every Bash command. Each record of R1 says whether one was open when the agent's run started and when it ended. The runner does not stop for it, but the results tables name these runs (Amendment 17). For R1's move to an isolated Linux machine on the author's Mac, where a wrapper script gives each run its own `/tmp` and other sessions may work on the host Mac, see DESIGN.md, "Deviations", 26 December 2026.
- If a version manager such as mise does not trust this clone, start Python by its full path. The runner asks every tool for its version in the `--work` directory, where the agents work, and starts nothing if one does not answer. In a record, `npm` is what the harness and R1 use, and `npm (R2)` is what the agents of R2 get in their own home (Amendment 16).
- Do not kill the runner to pause it: a cut-off attempt is a harness failure and uses a replacement. Choose a smaller part instead.
- `python analysis/tables.py evidence` prints the results tables.
- After the last run, commit `evidence/<runtime>/` and the tables. Git ignores this directory, so it takes `git add -f`. `evidence/runner.lock` is only a lock. A clone then has the raw output (`raw.zip`), but the archives that GitHub builds of the repository leave it out (`../.gitattributes`): CI limits their size.

## After a runtime is finished

Neither step runs an agent. The rules for both are in DESIGN.md, "Deviations", 25 December 2026. Both steps are done.

**The oracle's second pass** (§4) needs the records of the runtime in the repository. It runs in 12 CI jobs:

```bash
gh workflow run study-selftest.yml --ref <branch> -f second_pass=R1
```

- Each job uploads one JSON file for each attempt. They all go to `evidence/second-pass/R1/`, and `python analysis/tables.py evidence` then has a table of them.
- Every label that differs from the first pass is in that table. If there is one, `evidence/second-pass/reasons.json` is written by hand and has the reasons: `{"R1 S1, attempt 2, D1": "..."}`. Nobody opens the held-out tests or their output to find one.
- A job fails if a state gets no second label. A label that differs does not fail it.

**The overhead probe** (§8.2) ran once on Linux in CI on 25 December 2026 and once on Windows on mini-win on 26 December 2026, before R1, while no other session worked there (DESIGN.md, "Deviations", 25 and 26 December 2026). Both sets of numbers are in [results-overhead.md](results-overhead.md). The commands were:

```bash
gh workflow run study-selftest.yml --ref <branch> -f overhead=true            # Linux; its Windows job is only a rehearsal
python overhead/probe.py --planned --work <short path> --out <directory>      # on the Windows computer, with STUDY_OMA as above
```

- It writes `overhead-<system>.json` with every single time, and `overhead-<system>.md` with the tables. Both belong into `evidence/overhead/`.
- It needs about 2 GB in the `--work` directory, and a path below 50 characters there.
