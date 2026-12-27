# Round two

The design is [DESIGN-2.md](../DESIGN-2.md). This folder has what only round two uses. The rest it takes from the folders beside this one.

| Path | Contents |
|---|---|
| `lot.json` | The lot of section 9.3: the first pulse of the NIST beacon after the merge of the design, as the beacon gave it on 27 December 2026. Its `outputValue` starts with E, so Q2 is in humanize. Look it up again at [the beacon](https://beacon.nist.gov/beacon/2.0/chain/2/pulse/2081136). |
| `selection.py` | The choice of the commits (section 9 and Amendment 1), and the replacement of one after its third draft (section 10). |
| `merged.py` | Upstream's fixes of one session, one after the other on the base of the oldest. |
| `manifest.public.json` | The chosen commits: for each task the project, the base and the subject line. |
| `manifest.sealed.sha256` | The hash of the sealed list with the fixes and the names of upstream's test files. The list itself stays an artifact of the run until the contracts are merged. |
| `selection-log.txt` | What the jobs of the selection printed: base and pass or fail for every candidate. |
| `tasks/` | The contracts and what the study changes later. [tasks/REVIEW.md](tasks/REVIEW.md) has all of it on one page. |
| `definitions.py` | How these files are read, and which form a contract must have. |
| `drafts.py`, `draft-prompt.md` | The sessions that draft the contracts, what they are told, and how the drafts get into `tasks/`. |
| `change.py` | What the study changes after a claim. |
| `on_fixes.py`, `changes_on_fixes.py` | The checks of the contracts and of the later changes on upstream's fixes. They print yes or no. |
| `release.py` | The release that this round evaluates, and whether the installed one is it. |
| `seal.py` | Contracts first, then the sealed list. It also fetches upstream's tests for the oracle, into memory only. |
| `attempt.py` | One attempt at one of the eight tasks: the agents, the decisions of the methods, the change, the labels, and whether it counts. |
| `session.py`, `agent_program.py` | One session: `oma agent resume` starts the agents, and a small program around each of them copies the project afterwards. |
| `agents.py` | The two agent programs of round one, each run in a box of its own (bubblewrap). |
| `run_round.py` | The runner. See "The runs" below. |
| `smoke/` | The small second task of the smoke run. |
| `selftest.py`, `selftest_*.py` | The self-test. It needs Git, Node.js, Python, and the release in `STUDY_OMA`. It uses toy projects and a scripted agent, and calls no model. |

In CI, the workflow `study-round-2.yml` does this work, but for the drafting sessions and the runs, which need the machine of the agents. The manual step `selection` chooses the commits. It counts once, and what it printed is kept here. The steps `drafts` and `changes` try contracts and changes on upstream's fixes.

## The selection

It ran once, on 27 December 2026 (run 52031661582). Of the candidates, 20 of 20 are confirmed in packaging, 11 of 20 in node-semver, 4 of 19 in humanize and 4 of 18 in picomatch. In humanize only 23 commits fit at all, and in picomatch 22.

**Why so few in humanize and picomatch.** Most of their older commits fail the second check, and the reason is the environment of the runs, not the commit:

- *humanize, 15 commits.* The installs start with pip 26.0 (DESIGN.md, Amendment 12), and take nothing that is newer than the base. These bases are older than pip 26.0, which came out on 31 January 2026.
- *picomatch, 6 commits.* npm finds no version of a dependency that is as old as the base.
- *picomatch, 8 commits.* The test runner as of the base does not start: in five, mocha 6 does not have the file that the oracle calls, and in three, its version of yargs does not load on Node.js 26.

The tasks do not depend on this. Each session took the three newest commits of its project at the first try, and the other task took the fourth, and these eight pass both checks. But neither project has a commit left that could replace one. Amendment 2 of the design says what happens then.

## The contracts

Fresh sessions of Claude Code wrote them on 27 December 2026, before anybody had opened the sealed list (DESIGN-2.md, section 10). `tasks/<ID>/authoring/draft-<n>/` has each draft: `draft.json` with its text, its answer from CI and the record of its session, and `raw.zip` with everything that the session printed. The transcripts show no use of the network and no path outside of the checkout.

| Task | Drafts | Turns | Answer from run |
|---|---|---|---|
| S13 | 1 | 9 | 52036239146 |
| S14 | 1 | 11 | 52036239146 |
| S15 | 1 | 7 | 52036239146 |
| S16 | 1 | 11 | 52036239146 |
| S17 | 1 | 15 | 52036589018 |
| S18, first task of Q1 | 1 | 8 | 52036239146 |
| C5 | 1 | 8 | 52036239146 |
| C6, first task of Q2 | 1 | 9 | 52036589018 |
| Q1T2 | 3 | 53 | no 52036589018, no 52037978624, yes 52038621571 |
| Q1T3 | 1 | 10 | 52036239146 |
| Q2T2 | 1 | 12 | 52036589018 |
| Q2T3 | 1 | 12 | 52036589018 |

So there are 14 drafts for 12 contracts, and no commit was dropped. The three drafts for Q2T2, Q2T3 and C6 went back to their session once, because they declared a file that the install makes. The 14 drafts cost 4.60 USD at list prices, which a login covered.

What the study changes later is in `change.json` and `nodes/` of a task, and in `breaks.json` of a session. An AI agent wrote it from the bases and the contracts. Run 52038903210 tried all of it on upstream's fixes, for the eight tasks and both sessions, and the answer was yes ten times.

## The runs

**No agent has run for this round yet.** These steps come before the first run that counts (DESIGN-2.md, section 11):

1. The contracts are approved and merged.
2. After that, one commit brings the sealed list as `manifest.sealed.json`, from the artifact `round2-manifest` of run 52031661582. The same commit names the merge of step 1 as `C_CONTRACTS` in `seal.py`. Until both are there, the runner starts nothing that counts.
3. Both agent programs run once in the harness without a model, against a stand-in for their API, also started by `resume`. So far only the scripted agent has gone through it.
4. The smoke run of each agent. If a fault of the harness shows, it is repaired now.

Both agents work in one Linux machine at the same time, each as a user of its own with a full clone and a work folder of its own. A clone has to be at a commit after step 2, without local changes.

```bash
export STUDY_OMA='["node", "<prefix>/node_modules/oh-my-agent/bin/cli.js"]'     # oh-my-agent@29.15.1, installed with npm
python round2/run_round.py --plan                                               # what is missing
python round2/run_round.py --check --runtime R1 --work <path>                   # whether it could start, without a start
python round2/run_round.py --smoke --runtime R1 --work <path>                   # the smoke run. It counts nowhere
python round2/run_round.py --runtime R1 --work <path> --minutes 100             # run what is missing. After 100 minutes nothing new starts
```

- The rules of round one hold (["Running the study"](../README.md#running-the-study)): the same command goes on after a stop, a finished record is never written again, and a cut-off attempt is a failure of the harness. So nobody kills the runner to pause it. `--minutes` is for that.
- R1 finds Claude Code by `STUDY_CLAUDE` and its login by `CLAUDE_CONFIG_DIR`. R2 finds OpenHands by `STUDY_OPENHANDS` and needs `LLM_API_KEY`. `--stop-at-usd` holds for R2 only.
- Before every attempt, the runner asks for the version and the integrity of OMA, for the box, and for the version of the agent program. For R2 it also asks OpenAI whether the model is still offered under the pinned name.
- The records go to `evidence/round2/<runtime>/<task>/attempt-<n>/`, those of the smoke run to `evidence/round2/smoke/`. Git ignores this directory, so new records need `git add -f`.

**Not written yet:** the script for step 6 of section 11. It asks 27.6.1 and DVC, lets every method look at the earlier results of the sessions, and labels everything once more on another computer. What it needs is in every `raw.zip`. For each claim there are the project as a patch, the delivered files, the claim, OMA's record of the run with the checks that the agent had run, and what the hash cache knew. The tables of section 12 come after that.
