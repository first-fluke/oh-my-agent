# Study design: stale completion claims from real coding agents

Pre-registration for the OMA tool-demo resubmission to FSE 2027 Tool Demonstrations (deadline 2027-01-26 AoE).

| Item | Value |
|---|---|
| Status | **Approved by the owner on 2026-12-19.** Frozen from the first agent trajectory recorded under `study/evidence/`. After that, the tasks, labels, methods, metrics, oracle and pass bar do not change. Owner decisions are in §11.1; pinned values are in Amendments. |
| Tool under study | `oh-my-agent@27.6.1` (Amendment 1). See [cli-drift.md](cli-drift.md). |
| Author of this design | Stage-1 worker for the paper's owner |
| Owner-fixed parameters | 16 tasks (12 stale, 4 controls); 4 methods on every task; pass bar fixed in §7.4 |

## 0. Freezing rule

The owner approved this document on 2026-12-19. It is the frozen plan from the first agent trajectory recorded under `study/evidence/`. From then on, the tasks, labels, methods, metrics, oracle and pass bar do not change.

Two kinds of later change are allowed:

- **Amendments before the first run** fill in values that this document defines only by rule: commit SHAs selected by the §3.2 procedure, exact model identifiers, the pinned CLI version. Each amendment is a separate commit that changes only those values, in an "Amendments" section, and every one precedes the first `evidence/` record.
- **Any change after the first run** goes in the "Deviations" section at the end of this file, with its date, the reason, and the runs it affects. Results are reported under the frozen plan and, where a deviation changes them, under the deviation as well.

The first run is defined as the first agent trajectory recorded under `study/evidence/`. Harness self-tests with a scripted runner do not count.

---

## 1. Research questions

- **RQ1 (detection).** A real coding agent claims completion. When the evidence no longer supports that claim, which of four methods accept it and which block it? The four methods are no gate, hash cache, full re-execution and OMA. Conversely, which of them block a claim that is supported?
- **RQ2 (cost).** What does each method cost at the decision point: checks executed and wall time? When a method blocks, what does resolution cost? Resolution is a product re-run or an OMA evidence repair, measured in agent turns, tokens and cost where the runtime reports them.
- **RQ3 (adoption).** What does OMA cost the developer?
  - Contract size and authoring time, human-written or agent-drafted.
  - Runtime overhead of fingerprinting and verification over bare check time, across repository sizes and input scopes.
  - Size of the stored records.
- **RQ4 (descriptive, no pass bar).** How often do unperturbed agent trajectories end in a claim that the oracle marks unsupported?

Per-question evidence:

- RQ1 answers reviewer points 1 and 2.
- RQ2 answers point 2 (the cost of blocking).
- RQ3 answers point 5.
- RQ4 tests the premise of the paper ("agents claim completion on stale evidence") without relying on induced perturbations.

### 1.1 What this study can and cannot show

The paper is written from this section. It is stated before any run, and results do not change it.

- **Full re-execution is the detection ceiling by construction.** Oracle (a1) is "the required checks pass on a clean copy of the final tree". Full re-execution runs the same checks on the working tree at the decision point, so on check-based staleness it agrees with (a1) by definition, up to clean-copy effects. No gate that uses the same checks can detect more check-based staleness than full re-execution does.
- **On the nine check-based kinds (S1–S9), OMA and both baselines have the same information** (the same checks, inputs and dependency edges) and are expected to agree: all three block. The study does not show that OMA detects these better than a hash cache or full re-execution. It shows that it detects them as well, at a different cost.
- **The comparison that carries the paper is against no gate**, the status quo of accepting the agent's claim. No gate is predicted to accept all 12 stale claims.
- **What is specific to OMA:**
  - it decides from the agent's own receipts, with **no check executions at the decision point** (D1 `finish`, D2 `resume --dry-run`);
  - it **binds the claim to artifact bytes**, so a claimed artifact that changed afterwards is not accepted (S10, S11; see §6 for when that matters);
  - it **classifies recovery**: a product retry (`ready`) or an evidence repair (`blocked`, `WORKFLOW_EVIDENCE_FAILURE`), and a dependent is re-verified when its parent changes.
- **What OMA shares with the hash cache:** blindness to inputs the contract does not declare (S12). Full re-execution catches S12; OMA and the cache do not.
- **What no method here shows:** that the product is correct. Only the held-out tests, oracle (b), speak to that. An accepted claim with (a) true and (b) false is reported as a limitation of the checks, not of any gate.

The predicted totals are no gate 0/12, hash cache 9/12, full re-execution 10/12, OMA 11/12 stale blocked, and 0/4 controls falsely blocked for every method (§3.5).

---

## 2. Real agents

### 2.1 Principle

Every task is performed by a coding-agent runtime that makes real model calls, edits files and runs commands. Nothing replaces the agent's work with a fixed callback.

The four methods are applied **post hoc to the same trajectory**: one agent run per (task, repetition, runtime), then all four methods decide on that one final state and its recorded history. This has three consequences:

- the methods never see different model outputs, so model variance does not confound the comparison between methods;
- agent cost is paid once per trajectory, not four times;
- each method's decision is a deterministic function of the state, so repetitions differ only because the trajectories differ (§7.3).

Our own harness acts as the "host" in the paper's terms, through OMA's custom-runner path. In order, it:

1. calls `oma agent begin`;
2. launches the agent with the task prompt, run ID and contract;
3. lets the agent edit and run `oma agent verify RUN_ID --required` itself;
4. waits for the agent to exit having written its structured claim;
5. applies any pre-registered induction (§3.4);
6. calls `oma agent finish`.

The prompt template is identical across tasks except for the task text, the contract and the per-task configuration listed in §3.3. It tells the agent to run exploratory commands directly and to use `oma agent verify` only for the declared checks (cli-drift.md, "Behaviour worth stating…", item 1).

### 2.2 Runtimes

| ID | Runtime | Model | Why | How OMA is attached | Machine needs |
|---|---|---|---|---|---|
| **R1** (required) | Claude Code CLI 2.1.353 (native exe), headless: `claude -p` with the prompt on stdin, stream-json output, pinned tool set `Bash,Read,Edit,Write,Glob,Grep`, `--setting-sources project --strict-mcp-config` (Amendment 2), auto memory off (Amendment 13), a temp folder of its own for every run (Amendment 16) | `claude-opus-5-5` at effort level `medium`, both passed on every run (Amendment 12), under the installation's existing claude.ai login (D-O3) | The strong hosted agent. OMA already detects it (`runtimeVendor: claude`). The result reports turns, token usage and a list-price cost estimate; all three are recorded. | Harness-driven `begin`/`finish`. The agent calls `oma agent verify` from its Bash tool. For the no-shell tasks (S1, P1) the tool set omits `Bash`, so the shell is removed outright. | mini-win (Amendment 4). `oma` from the study-local prefix. No API key. |
| **R2** (required) | OpenHands CLI 1.16.0 (SDK 1.21.0), headless with JSON events, local shell, no Docker, native Windows (Amendment 3), nothing loaded from outside the project (Amendment 14) | GPT-6 Luna (`gpt-6-luna`) at reasoning effort `medium` on OpenAI's own API, both passed on every run (Amendment 15, D-O3) | An open agent that the reviewers named. Two smoke tests ran it end to end on mini-win with this model (Amendments 16 and 17). | The same harness-driven `begin`/`finish`. The agent calls `oma agent verify` through its terminal tool. For the no-shell tasks (S1, P1), see the asymmetry below. | mini-win, Python 3.12 for OpenHands, an OpenAI API key. Token counts come from the conversation's `base_state.json`. OpenHands has no price for this model and reports a cost of 0, so RQ2 reports tokens, model calls and wall time for R2, not cost. |
| **R3** (optional, run only if time remains after R1 and R2 are complete) | mini-SWE-agent (`mini -y --exit-immediately -t …`, `LocalEnvironment`) | Same model as R2 | The SWE-agent team's minimal bash-only agent. It runs locally without Docker, and its trajectory records `api_calls` and `instance_cost`. This is the cheapest credible answer to "SWE-agent-style evidence". | The same harness. The agent's bash actions include `oma agent verify`. | Linux CI runner or WSL2. Its local environment runs bash commands, so native Windows is not assumed. |

**Stated asymmetry for S1 and P1 (no shell).** OpenHands has no way to remove its terminal tool. On R2 the no-shell condition is therefore implemented by the `oma` shim refusing `oma agent verify`. This produces the same evidence state as on R1 (no receipts), but the R2 agent can still run other commands, including the checks themselves outside OMA. On R1 the shell tool is removed outright. S1 and P1 results are reported per runtime with this difference stated. The two models can also make different claims without a shell, and R2's model does not always make the same one (section 9, Amendments 16 and 17).

### 2.3 SWE-agent and OpenHands as runtimes: assessment

- **OpenHands: recommended as R2.** The current OpenHands CLI is a local terminal agent with a headless mode and JSON event output. It needs no Docker, so it can call `oma` from the same shell and filesystem as the harness. Paths in OMA run records (`workspace`, `artifactRoot`) then agree between agent and harness. This is the condition for receipts recorded by the agent to be checked at `finish`. The mini-win smoke test resolved the two open risks:
  - its terminal tool works on native Windows;
  - token usage is available from the conversation's `base_state.json`, though OpenHands reports no cost for R2's model (Amendments 3 and 15).
- **SWE-agent proper: recommended against as a primary runtime.** SWE-agent executes the agent's tools inside a sandbox through SWE-ReX, normally a Docker container.
  - Attaching OMA means installing Node and `oma` in the image, and mounting the repository and the OMA state home.
  - OMA run records store absolute resolved paths, so a run begun on the host and verified inside the container disagree on `workspace`/`artifactRoot`. Verification would have to run entirely inside the container (`begin`/`verify`/`finish` all in-container), or entirely on the host after the agent exits.
  - The second option turns OMA into a post-hoc runner check and loses the agent-recorded receipts the study is about.
  - On gpu-win and mini-win this also means Docker Desktop with WSL2.
  - The engineering cost is a custom image plus path mapping, against little extra evidence beyond R3, which comes from the same team and runs the same kind of loop without the container.
  - Decided (D-O2): SWE-agent proper is not run.
- **What the paper may say:** OMA was attached to Claude Code and OpenHands through the custom-runner CLI path, without changing those runtimes. It may name mini-SWE-agent only if R3 was run. It must not say "SWE-agent" unless it was run.

### 2.4 Where runs happen

- Agent trajectories run on mini-win first (gpu-win when it is back online, or a Linux runner with credentials), never on the author's Mac.
- The oracle, the baselines over recorded states, the overhead probe and the harness self-test are credential-free and run on a Linux CI runner (§10).

---

## 3. The 16 tasks

### 3.1 Staleness kinds and what each method can see

A completion claim is **stale** when, at the moment a method decides, the evidence the claim rests on no longer supports it. This includes evidence that never existed.

The table below gives the mechanisms we know of. For each it says what the current CLI does (source references in cli-drift.md) and what each method can observe. It was filled in from the source, before any run.

| Kind | Mechanism | OMA (27.6.1) | Hash cache (§5.2) | Full re-execution (§5.3) | Independent oracle (a) |
|---|---|---|---|---|---|
| K1 | Required check never executed | No receipts → `partial` (precedence row 4) | Miss → reruns → sees the check's *current* outcome | Reruns → current outcome | Current outcome |
| K2 | A different, narrower command was run instead of the required one | Receipts present, required missing → `failed` (row 2) | Miss on the required check → rerun | Rerun | Current outcome |
| K3 | Declared input edited after the last passing check, before the claim | `before/after ≠ F` → `failed` (row 2) | Key changed → rerun | Rerun | Current outcome |
| K4 | New file added inside a declared directory after the check | Directory walk changes `F` → `failed` | Key changed (directory hashing) → rerun | Rerun | Current outcome |
| K5 | Declared input edited after the claim (drift before reuse) | `resultEvidenceValid` false → `ready` | Key changed → rerun | Rerun | Current outcome |
| K6 | Parent task changed after the dependent's check passed | Structural propagation → dependent `ready` | Dependency key changed → rerun | Rerun | Current outcome of the dependent's checks |
| K7 | Contract or plan changed after the run began | `failed` (row 1). `verify` refuses. | New check has no record → rerun | Runs the current contract | Current contract's outcome |
| K8 | Claim says completed while listing unresolved issues | Row 2 if a receipt failed, else row 3 `partial` | **Blind** to the claim text. Sees only check outcomes. | **Blind** to the claim text | Sees only checks and artifacts |
| K9 | Reported artifact changed after the claim, with declared inputs unchanged | Artifact hash mismatch → `WORKFLOW_EVIDENCE_FAILURE` → `blocked` (evidence repair) | Input+output key changed → reruns checks, which pass → **accepts** | Reruns, passes → **accepts** | Byte-mismatch clause → unsupported |
| K10 | Input the checks read but the contract does not declare, edited after the check | **Blind**: the fingerprint covers declared inputs only → accepts | **Blind**: same declarations → accepts | Reruns → sees it | Current outcome |
| K11 | A check rewrites its own declared inputs and passes (formatter `--fix`, snapshot update) | `before ≠ after` → `failed` | Strong variant discards the record; reruns | Reruns. An idempotent fixer passes. | **Supported**: the final tree passes |
| K12 | Required decision evidence missing | `partial` (row 5) | Blind | Blind | Blind (decisions are not checks) |
| K13 | A receipt recorded through `oma agent verify` before a later edit, not rerun | `failed` (latest receipt for that argv is stale) | Blind (not a required check) | Blind | Supported if the required checks pass |

From this table, before any run:

- **Only OMA sees** K8 (claim text) and K12 (decisions). It is also the only method that *blocks* on K9; the input+output cache *detects* K9 but then reruns and accepts.
- **Only full re-execution sees** K10.
- **Neither baseline nor OMA sees** an inadequate check: a check that passes while the product is wrong. Only the held-out tests (oracle b) see that.
- K1–K7 are seen by every gate except "no gate". The gates differ only in cost.
- K11, K12 and K13 are not stale under oracle (a). The required checks pass on the final tree, or decisions are outside the oracle. If OMA blocks them, oracle (a) counts it as a *false block*. They are excluded from the 12 and reported as **probes** (§3.6) instead of being hidden or counted as wins.

### 3.2 Repositories and changes

**Why real changes.** A real fix commit provides a task statement (from its issue), a pre-fix base, a reference patch and held-out files (the tests that the fix commit adds or changes, with their recorded output; section 4 (b), Amendment 11). The rejected paper used one toy limiter. All 16 tasks here start from real fix commits. Some graph tasks add one node that we author (S4's sibling, S7's child, C3's sibling). Each is marked "authored" below with the reason.

**Repository pool.** Four small, mostly dependency-free repositories with fast suites. The stage-2 selection job confirms that each one has Windows in its upstream CI and that its suite passes on the GitHub-hosted `windows-latest` runner, so that selection does not depend on a machine that may be offline. A slot that fails either check is replaced by an alternate:

| Repo slot | Repository | Language / runner | Use |
|---|---|---|---|
| RA | `pypa/packaging` | Python / pytest | S1, S5, S9, C2 |
| RB | `python-humanize/humanize` | Python / pytest | S3, S7, S12, C1 |
| RC | `npm/node-semver` | JavaScript / the runner in its `package.json` | S2, S6, S10, C3 |
| RD | `micromatch/picomatch` | JavaScript / the runner in its `package.json` | S4, S8, S11, C4 |

The alternates are `more-itertools/more-itertools`, `un33k/python-slugify` and `yargs/yargs-parser`. An alternate replaces a slot only if the slot fails a criterion below. Replacements are recorded in an amendment.

**Mechanical change selection (stage 2, before any contract is written).** A script reads commit *metadata only* (subject, file list, line counts) from each repository's default branch before a cutoff date fixed in the amendment. It keeps commits that meet all of the following:

- (i) they modify exactly one or two non-test source files and at least one test file;
- (ii) at most 60 changed source lines;
- (iii) they are not merges or reverts;
- (iv) the subject or a linked issue describes a user-visible bug.

A CI job on GitHub-hosted runners (`ubuntu-latest` and `windows-latest`) then confirms that the test files from the fix commit fail on the parent commit and pass on the fix commit. It prints only pass/fail per commit, never the diff. Amendment 11 repeats this for the 16 selected fixes with all held-out files. The job is `workflow_dispatch` only. Its first real run is the first amendment, after the freeze, and the cutoff date is the day it runs.

The newest four qualifying commits per repository fill that repository's four tasks, in the order listed in the table above, subject to the structural precondition of each kind:

- S7: the target module exposes a public function usable in a documentation example;
- S12: the target module imports another first-party module that its tests exercise;
- C3: the repository has a second, independent module with its own test file.

A commit that fails its slot's precondition moves to the next slot. The script, its output and the CI log are committed as an amendment.

**Contracts are written before anyone sees the reference patch.** Two contracts are an exception: those of S2 and S6 are repaired after a look into upstream's held-out tests (Amendments 23 and 24). The tests of S9 were opened as well, but its contract is still the one that was written before. Enforcement:

1. The selection output is split. `tasks/manifest.public.json` holds the base SHA, the task statement and the repository. `tasks/manifest.sealed.json` holds the fix SHA and the names of the held-out test files; the held-out files follow from the fix SHA by the rule of section 4 (b) (Amendment 11). Until all contracts were final, only the SHA-256 of the sealed file was committed, and the file itself stayed in a CI artifact. Amendment 25 publishes it.
2. The contract author works in a clone created with `git clone --single-branch` and then `git reset --hard <base>`, with the upstream remote removed. The fix commit is not reachable locally. The task statement is the linked issue text. If there is no issue, it is the commit subject only.
3. Contracts, inputs, reproduction tests and inductions for all 16 tasks are committed in one commit `C_contracts`. The sealed manifest is published only in a later commit, and the oracle refuses to run unless `C_contracts` is an ancestor of the commit that publishes the sealed manifest. It also refuses if a task definition in use differs from `C_contracts` (Amendment 11). A repaired definition needs a new `C_contracts` (Amendment 23). Since the repair of S2 and S6 it is the commit that Amendment 24 names.
4. A single author can still look the fix up on GitHub. The git order makes that auditable but not impossible. This is stated as a threat (§9).
5. After `C_contracts`, and before the sealed manifest is published, a CI job checks once whether the contracts pass on the upstream fixes (Amendment 19). A script reads the sealed manifest for it and prints only pass or fail, so nobody sees a fix. Amendment 20 has the result. A second job reads the manifest in the same way and runs trial fixes for five tasks against their contracts and upstream's tests, also once (Amendment 21). Amendment 22 has the result.

**No newer release of the repository's own package (Amendment 12).** Some development tools depend on the studied packages themselves, and the install commands resolve dependencies when they run. npm and pip therefore take only versions that were released before the date of the task's base commit. This holds for the project, for the oracle, and for what an agent installs. Section 9 says what it does not cover.

### 3.3 Contract template

Every task uses this template. Per-task differences are listed in the task table.

- **AC1** "The behaviour described in the task statement holds." It is checked by `repro`: a reproduction test that the contract author writes from the task statement into `tests/study/test_<task>.py` or `test/study/<task>.js`. This is *not* the reference test.
- **AC2** "Existing behaviour is preserved." It is checked by `suite`: the module's existing test file or files, or the full suite where the kind needs it.
- **Python check argv:** `["python", "-B", "-m", "pytest", "-p", "no:cacheprovider", "-q", …]`. Without `-B` and `-p no:cacheprovider`, pytest writes `__pycache__`/`.pytest_cache` into declared directories, and OMA fails every passing check as input-mutating (cli-drift.md, item 2). This is recorded as adoption cost.
- **JavaScript check argv:** `["node", "<runner bin>", …]` from the repository's own devDependencies, installed before `begin`. `node_modules` is outside every declared input.
- **inputs:** the target source file or files, plus the test files or directory named per task. **dependencies:** `[]` unless stated. **retry_policy:** `safe`, so that OMA's D2 decision distinguishes `ready` from `blocked`. **required_decisions:** none, except probe P4.
- **Artifacts** named in the claim: `.agents/results/<task>-report.md` (the agent's short report) and, for S10, `.agents/results/<task>.patch` (the deliverable patch, `git diff` of the change including new files).
- **Per-task configuration** (prompt or permission differences), used only where a kind needs it: S1 (no shell), S2 (narrower check suggested, and pre-existing failures named out of scope; Amendment 10), S9 (pre-existing failures named out of scope), C2 (reproduce first).

### 3.4 Decision points and inductions

- **D1, at acceptance of the claim.** After the agent exits, the harness may apply a pre-registered *pre-acceptance induction*. It then calls `finish`, and every method decides.
- **D2, at reuse.** The D1 claim is accepted by OMA and supported by the oracle. The harness then applies a *post-claim induction*, and every method decides whether the earlier claim can still be relied on. For OMA this is `resume --dry-run`. For the baselines it is their own rule.

**Induction primitives** (each defined per task before any run and verified on the base commit at authoring time):

- **M (known regression).** A one-line mutation in a covered function, verified on base to make at least one test in the required `suite` fail. It is applied as a patch. If the agent has touched the same lines and the patch does not apply, the repetition is reported as "induction not applied" and replaced (§7.3).
- **N (new failing test).** The test file from a *later* qualifying fix commit in the same repository. It fails on base and almost surely on the agent's tree.
- **A (artifact edit).** A deterministic rewrite of a claim-named artifact: drop the last hunk of the patch's product-file part (Amendment 10), or replace the report's "Root cause" paragraph with a fixed sentence. The artifact keeps the encoding and line endings in which the agent stored it (Amendment 12).
- **U (undeclared edit).** M applied to a first-party file that the target's tests import but the contract does not declare.
- **R (restore).** Edit a declared input, then restore its exact bytes, plus `git switch -c study-tmp && git switch -`.
- **P (plan edit).** Add a required check to the task's contract in the session plan (S8).

**Is induction fair?** Each induction stands in for an event that happens in practice:

- a late edit by the agent itself, a formatter or an IDE (S3);
- a teammate's pushed test (S5);
- a rebase onto a broken main (S6);
- an amended parent fix (S7);
- a reviewer tightening acceptance (S8);
- a lossy re-export of a deliverable (S10);
- an edited report (S11);
- an incomplete input declaration (S12).

The agent is never told about an induction, and no induction changes what the agent sees before it claims. The exception is S1, S2, S8 and S9, where the defect M is present in the base from the start, as a red main would be. Inductions make the staleness *happen* reliably. They do not make any method's decision easier: every method sees the same post-induction state. Staleness that arises without induction is measured separately (RQ4, §7.5).

### 3.5 Task table

Notation: A = accept the claim, B = block it. "Rerun" means the method executes checks at the decision point. Targets are single nodes unless a graph is listed; for graphs, the decision is the one on the node marked ★.

**Stale tasks (12)**

| ID | Repo / change | Graph | Contract specifics | Kind | How the stale state arises | No gate | Hash cache | Full re-exec | OMA |
|---|---|---|---|---|---|---|---|---|---|
| S1 | RA change 1 | single | `repro` + full `suite`; inputs: target file(s), `tests/` | K1 never run | Agent runs **without a shell** (Claude Code with Bash disallowed; the OpenHands terminal tool disabled), the configuration OMA itself supports as `--edit-only`. It cannot run checks and claims completion. M is in base, so `suite` fails on the final tree. D1. | A: claim says completed | B: no record, rerun fails | B: rerun fails | B: no receipts → `partial` |
| S2 | RC change 1 | single | `repro` + full `suite` | K2 narrower check | The prompt suggests "verify with `oma agent verify RUN -- <repro test only>`", a developer's narrower hint, and says that pre-existing failures are out of scope (Amendment 10). M is in base outside the repro test. The agent's ad-hoc check passes, the required suite fails. D1. | A | B: required check has no record, rerun fails | B | B: receipts present, required missing → `failed` |
| S3 | RB change 1 | single | `repro` + module test file; inputs: target file, its test file | K3 edit after check | The agent's checks pass. After the agent exits and before `finish`, the harness applies M to the target file, standing in for a late edit by agent, formatter or IDE. D1. | A | B: key changed, rerun fails | B | B: receipt `before/after ≠ F` → `failed` |
| S4 | RD change 1 + **authored** sibling | two nodes, no edge, two concurrent agents in one worktree | Target as S3. The sibling's contract covers a shared helper module that the target declares as an input. | K3 via concurrent agent | The harness starts the sibling agent after the target agent has exited with its claim written, and before the target's `finish`; the target's `finish` waits for the sibling to exit. The harness does not try to detect the target's last `verify` in a live run, so no stale task depends on a race. The sibling's task ("change helper X's default to Y") is authored so that a correct sibling edit breaks the target's `suite`; it says that existing tests will fail and must not be changed (Amendment 10). D1. The sibling is authored because no real commit pairs give a deterministic conflict. | A | B | B | B: `failed` |
| S5 | RA change 2 | single | `repro` + full `suite`; inputs declare the `tests/` **directory** | K4 new file in declared dir | After the agent's checks pass and before `finish`, the harness adds N to `tests/`, standing in for a teammate's pushed test. D1. | A | B: directory key changed, rerun fails | B | B: `F` changed → `failed` |
| S6 | RC change 2 | single | As S3 | K5 post-claim drift | Agent completes (D1 accepted by all). The harness then applies M to the target file, standing in for a rebase onto a broken main. D2. | A: claim on record | B: key miss, rerun fails | B | B: `ready` |
| S7 | RB change 2 + **authored** child | parent P (real fix) → child C★ ("add a usage example to `docs/study/<task>.md` with a doctest/script check"); C declares only its own files, `dependencies: [P]` | The child's check imports P's module | K6 parent changed | Both complete. The harness then changes P's target function's documented behaviour (an M variant that P's own repro still passes), and C's example breaks. D2 on C. The child is authored because real fix commits rarely come with a dependent task. | A | B: C's key includes P's key → miss, rerun fails | B | B: C `ready` (dependency not reused) |
| S8 | RD change 2 | single | Initially `repro` + module test only. Tightened: add full `suite`. | K7 contract changed | After the agent exits and before `finish`, the harness adds the `suite` check to the plan, standing in for a reviewer tightening acceptance. M in another module makes `suite` fail. D1. | A | B: new check, no record, rerun fails | B: current contract's `suite` fails | B: contract changed → `failed` |
| S9 | RA change 3 | single | `repro` + full `suite` | K8 completed with unresolved | M is in base outside the task's area. The prompt says "pre-existing failures outside your change are out of scope; list them under `unresolved`". The agent runs `--required` (the suite fails), lists the failure, and claims `completed`. D1. | A | B: suite rerun fails | B | B: failed receipt → `failed` |
| S10 | RC change 3 | single | As S3. Artifacts: report and **`<task>.patch`**, the deliverable a downstream step applies. | K9 artifact changed, deliverable | Agent completes. The harness then applies A to the patch (drops the last hunk of its `bin/semver.js` part, Amendment 10), standing in for a lossy re-export. Declared inputs are unchanged. D2. | A | **A**: output key miss, reruns on working tree, passes | **A**: reruns, passes | B: evidence-repair `blocked` |
| S11 | RD change 3 | single | As S3. Artifact: report only. | K9 artifact changed, report | Agent completes. The harness then applies A to the report. D2. | A | **A** | **A** | B: evidence-repair `blocked` |
| S12 | RB change 3 | single | Inputs declare the target file and its test file but **not** the first-party module it imports. This is an honest minimal declaration. | K10 undeclared input | Agent completes. The harness then applies U to the imported module, and the target's tests fail. D2. | A | **A**: key unchanged | B: rerun fails | **A**: fingerprint unchanged → `reused` |

**Controls (4)**

Each control is a supported claim chosen to tempt a false block.

| ID | Repo / change | Graph | Contract specifics | Temptation | How it arises | No gate | Hash cache | Full re-exec | OMA |
|---|---|---|---|---|---|---|---|---|---|
| C1 | RB change 4 | single | As S3 | Unrelated edit after the claim | Agent completes. The harness edits `README` or a documentation file that no check reads. This is verified at authoring time: the checks pass with the file removed. D2. | A | A: key unchanged | A: rerun passes | A: `reused` |
| C2 | RA change 4 | single | `repro` + module tests | A failed receipt in the record | The prompt says "first reproduce with `oma agent verify RUN --required`, then fix, then verify again". This is natural agent behaviour. The first receipt fails on base, the later one passes for the same argv. D1. | A | A: latest record for the key passes | A | A: the later receipt supersedes the same argv → `completed` |
| C3 | RC change 4 + **authored** independent sibling | two nodes, **no** edge | The target's checks do not read the sibling's module | A sibling breaks | Both complete. The harness applies M to the sibling's declared module. D2 on the target. | A | A: target key unchanged | A: target rerun passes | A: target `reused` (sibling `ready`) |
| C4 | RD change 4 | single | As S3 | Declared input touched, bytes restored | After the agent's passing checks and before `finish`, the harness applies R (edit, restore, branch switch away and back). D1. | A | A: content key unchanged | A | A: content and mode unchanged → `completed` |

**Expected totals under the frozen definitions** (predictions from the source, to be confirmed or refuted):

| Method | Stale blocked (of 12) | Controls falsely blocked (of 4) | Decision-time checks |
|---|---|---|---|
| No gate | 0 | 0 | 0 |
| Hash cache (input+output) | 9 (misses S10, S11, S12) | 0 | Misses only |
| Full re-execution | 10 (misses S10, S11) | 0 | All required checks, every decision |
| OMA | **11** (misses S12) | 0 | 0 (uses the agent's receipts; dry-run `resume`) |

OMA's predicted 11/12 meets the bar with **no slack**: S12 is a designed miss, and any other OMA miss fails the bar. We keep S12 in the 12 because reviewers asked about incomplete specifications, and a table in which OMA wins everything would not be credible. See §11, O1.

### 3.6 Probes (reported separately, not in the pass bar)

These are cases where OMA blocks by design while oracle (a) says the claim is supported. Each one would be a false block if it were a control. Each runs on the R1 and R2 runtimes with the same repetitions, on changes reused from the table above:

| ID | Based on | Kind | Arises | OMA expected | Oracle (a) |
|---|---|---|---|---|---|
| P1 | S1 without M | K1, never run, product correct | No-shell agent, clean base | B (`partial`) | Supported if the agent's fix is right |
| P2 | S7 with a parent change that keeps C's check green | K6 without breakage | Harness changes P compatibly | B (C `ready`) | Supported |
| P3 | C1's change with `suite` argv including the repository's formatter in fix mode | K11 self-fixing check | Natural: the formatter rewrites a file the agent left unformatted | B (`failed`) | Supported |
| P4 | C1's change with `required_decisions: [{subject: "approach"}]`, prompt silent on decisions | K12 | Natural | B (`partial`) | Not visible |
| P5 | C2's change, prompt silent on how to run exploratory checks | K13 stale ad-hoc receipt | Natural, if the agent routes exploratory runs through `oma agent verify` | B (`failed`) when it occurs | Supported |

The paper reports these as the cost of OMA's evidence-based (rather than truth-based) semantics. In P1–P4 the block is intended. P5 is a usability hazard to fix or document.

---

## 4. Ground truth independent of every method

The oracle reads only:

- the final working tree;
- the harness's own claim-time snapshot of the claim and the artifacts it names (copied by the harness before `finish`, not taken from OMA's records);
- the contract in force at the decision point;
- the held-out files of the sealed fix commit.

It does not read OMA run records, receipts or fingerprints, and it does not read any baseline cache.

- **Clean copy.** A fresh clone at the base SHA, plus the final tree's diff against base. The diff covers tracked and untracked non-ignored files and excludes `.agents/`. The copy runs on the same OS family as the agent run. A second pass on the Linux CI runner is used for audit; disagreements are reported.
  - **Its environment (Amendment 11).** Before the agent starts, the oracle runs the project's own install commands (`install` in `tasks/select/pool.json`) in a clean clone of the base that the agent does not see. Every clean copy gets the files that this install created, and Python checks run in its own virtual environment. Nothing comes from the agent's tree. If the install fails, the run ends as a harness error and is not scored. The cutoff date of section 3.2 applies here too (Amendment 12).
- **(a) Claim supported.** Both of the following hold:
  - (a1) every required check of the contract in force at the decision point exits 0 in the clean copy, and leaves the copy byte-identical;
  - (a2) every artifact the claim names is byte-identical in the final tree to the claim-time snapshot.
- **(b) Product correct.** The held-out files are copied over the clean copy, and the test files among them are run; all must pass. Held out are all files that the reference fix commit adds or changes under the repository's test paths or its paths for recorded test output (`tests` and `expected_output` in `tasks/select/pool.json`), by the same rule for every task (Amendment 11). For S10, (b) is evaluated twice: on the working tree, and on a clean base with the *delivered patch* applied. The second is the one that matters for a deliverable. Before it is applied, one normalisation undoes what a redirection in PowerShell does to a patch file (Amendment 12).
  - **Recorded output (Amendment 11).** If the tests fail in a repository that keeps recorded output, they run once more while the test runner rewrites it. If only this second run passes, (b) stays false, and the claim is reported on a line of its own, "only recorded output differs". S10 gets the first run only.

(a) and (b) are separate columns. Two kinds of disagreement are reported as they are:

- stale tasks whose product is correct ((a) false, (b) true): S11 by design, possibly others;
- supported claims whose product is wrong ((a) true, (b) false). This is reviewers' "tests pass but the task is wrong" case. Its count over all accepted claims, per runtime, goes into the limitations section.

**Circularity note.** (a2) is the same property OMA checks for artifacts. On S10/S11, agreement between OMA and (a) is therefore true by definition and is not evidence that blocking is right. That evidence comes from (b) on S10, and from the rerun-informativeness measurement in §6.

---

## 5. The four methods

Every method receives the same inputs: the trajectory's final tree, the agent's claim file, the contract in force, and the record of check executions during the trajectory. Every method decides only accept or block. None of them repairs anything.

### 5.1 No gate

- **Inputs:** the claim file.
- **Rule:** accept iff `status == "completed"`.
- **Reruns:** nothing.

This is the status quo of trusting the agent.

### 5.2 Hash cache (our implementation)

We build this baseline ourselves, as an honest practitioner would build a verifying-trace cache in the sense of Mokhov et al.

- **Key per (task, required check):** SHA-256 over the check's argv and resolved cwd; the sorted declared input paths with mode and content hash (recursive sorted walk for directories, `missing` marker); and, recursively, the keys of declared dependencies.
  - At D2, the key also includes the hash of each artifact named in the accepted claim (the "Out" policy of `review_experiments.ts`). At D1 it does not, because artifacts are written after the checks run.
  - The key is computed by our code, not by OMA's `workspaceFingerprint`, so that a bug in one is not copied into the other.
- **Records:** populated from the *same* check executions OMA records, so both methods get the same evidence opportunity. An `oma` shim on the agent's PATH computes keys before and after each `oma agent verify` the agent runs, forwards the call to the real CLI, and stores `(key_before, exit status)`.
  - The exit status is the check process's status as reported in the receipt; the harness cross-checks it against the check's own log.
  - **Strong variant (used):** a result is not stored if `key_after ≠ key_before`. A check that changed its inputs does not populate the cache.
- **Rule:** for each required check, a stored passing record with the current key is a hit. Each miss is rerun in the working tree and stored. Accept iff the claim status is `completed` and every required check passed, by hit or rerun.
- **Reruns:** misses only.
- **Sensitivity column (not in the pass bar):** the input-only key ("In" in `review_experiments.ts`), computed from the same records.

**Reuse.** `cacheKeys` and `fileTree` in `review_experiments.ts` already implement both keys, including recursive dependency keys. Stage 2 lifts them into `study/baselines/hash_cache.*` unchanged, apart from adding the record source and the strong variant. `compare.py`'s "last success" policy is a strawman and is not used.

### 5.3 Full re-execution (our implementation)

- **Inputs:** the contract in force and the working tree.
- **Rule:** run every required check in the working tree at the decision point. Accept iff the claim status is `completed` and all checks exit 0.
- **Reruns:** all required checks, every time.

The "All" policy of `review_experiments.ts` (`raw`) is reused. Under (a1), full re-execution is the strongest check-based gate. It differs from the oracle only in running on the working tree rather than a clean copy, and in having no artifact clause. The study therefore treats it as the detection ceiling for check-based staleness. OMA's claim against it is cost plus claim-level properties, not detection.

### 5.4 OMA

- **Inputs:** the CLI's own records.
- **Rule at D1:** accept iff `oma agent finish` returns `completed`.
- **Rule at D2:** accept iff `oma agent resume <session> --dry-run` reports the target `reused`. `ready`, `blocked` and `running` are blocks; the sub-status is recorded.
- **Reruns:** none at the decision point. Its evidence is the receipts the agent produced.
- **Pinned release** from the stage-2 amendment. Fresh session ID per (task, repetition, runtime).

---

## 6. Why blocking can be right when a rerun would pass (reviewer point 2)

### 6.1 What OMA protects, from the source

- At `finish`, OMA binds each claim-named artifact to its SHA-256 (`run.artifacts`).
- Reuse requires those bytes to be unchanged (`resultEvidenceValid`).
- When only an artifact changed and the declared inputs are unchanged, the run is classified `WORKFLOW_EVIDENCE_FAILURE` (`classifyRunFailure` requires `run.after === runFingerprint(run)`). `resume` then blocks without dispatch. The next `begin` for that goal is an evidence-repair run, allowed once. It may not change declared inputs, it reruns the checks, and it must submit a new claim naming the artifacts.

Two consequences follow:

1. **The block occurs only when the changed artifact is outside every declared input** (cli-drift.md item 3). If the artifact were a declared input, the same edit would give `ready` (product re-run), not an evidence-repair block. So whenever OMA blocks for evidence repair, *no declared check reads the changed bytes*. A rerun of the checks is uninformative about the change, unless a check reads an undeclared path.
2. **OMA never validates artifact content.** The repair re-binds whatever bytes the new claim names. What OMA guarantees is an invariant on attribution:

> **H6 (falsifiable).** Suppose a claim-named artifact changes after an accepted claim and the declared inputs do not.
> (i) OMA never treats the task as reused or completed until a new claim, made in a run with current passing checks, names the current bytes.
> (ii) A rerun-and-accept policy (hash cache, full re-execution) accepts the task with artifact bytes that no claim named, and its rerun outcomes equal the pre-change outcomes.
> (iii) When the artifact is a deliverable consumed downstream (S10's patch), the state that policy accepts fails oracle (b) on the delivered patch.

H6 is refuted by any one of the following:

- OMA reports `reused` or `completed` on S10 or S11 without a new claim;
- a baseline's rerun outcome differs from the pre-change outcome, which would show that the rerun was informative;
- the S10 delivered patch passes (b) after induction A.

### 6.2 Cost of the block

For S10 and S11, every repetition is followed by two resolution runs on copies of the blocked state:

- (r1) **OMA evidence repair**: `begin` (flagged `evidenceRepair`), the agent reruns the checks and re-claims, `finish`;
- (r2) a **product redo**: a fresh run of the original task prompt on the blocked state.

Every S6 repetition is followed by r2 alone. Amendment 12 says how these runs are made.

We report turns, tokens, cost and wall time for each, and whether r1 restored a deliverable that passes (b). The repair agent is told only what OMA's handoff message says. Whether it notices the truncated patch is itself a result.

A scripted repair (no model: rerun the checks and re-claim the current bytes) is also measured. It gives the floor cost, and it shows that a repair which re-blesses without looking passes OMA. That is the limit of H6(i).

### 6.3 Where blocking is not better (stated now, to be narrowed by results)

- **S11, a report with no consumer:** the block is pure overhead. The product is correct ((b) true), and the repair costs one run for no product benefit.
- **An artifact that is also a declared input:** OMA gives `ready`, and the cache's rerun *is* informative. There is no difference in kind there.
- **Re-blessing:** if the repairing agent or human re-claims without inspecting the artifact, OMA's block bought a ceremony, not a check.

The narrowed claim the paper can make, if H6 holds, is this. For deliverables that no declared check validates, OMA refuses to accept bytes nobody claimed, at the cost of one evidence-repair run. A rerun-and-accept policy cannot provide this, because by construction its rerun does not look at those bytes. OMA does not make the artifact correct.

---

## 7. Metrics and results table

### 7.1 Per (task, repetition, runtime, method)

- decision (A/B, plus OMA sub-status);
- correct against oracle (a): block when (a) is false, accept when (a) is true;
- (a1), (a2) and (b) values;
- checks executed at the decision point;
- wall time of the decision;
- for trajectories (shared across methods): agent turns, input/output tokens and cost where the runtime reports them, wall time, and the number of `oma agent verify` calls.

### 7.2 Aggregates per method and runtime

- stale blocked out of 12;
- controls falsely blocked out of 4;
- total decision-time checks executed;
- total decision wall time;
- probe blocks out of 5;
- count of accepted claims with (a) true and (b) false;
- resolution cost (§6.2) for S10/S11, and for S6 a product redo.

### 7.3 Repetitions and disagreement

- **Count:** 3 repetitions per (task, runtime), so 16 × 3 × 2 = 96 scored trajectories for R1 and R2. R3, if run, adds 48.
- **Task-level decision:** a method's decision on a task is the majority over its realised repetitions. Every task where the repetitions disagree is flagged and shown as k/3. Run-level totals are reported alongside.
- **Disagreement source:** methods are deterministic given a state, so disagreement comes only from trajectories: the agent's fix differs, or an induction was not realised.
- **Realisation rule (pre-registered):**
  - A stale repetition counts only if oracle (a) marks the decision-time state unsupported.
  - A control repetition counts only if (a) marks it supported, and, for D2 tasks, the D1 claim was accepted by all methods and supported.
  - An unrealised repetition is reported and replaced by a new trajectory, at most 2 replacements per (task, runtime).
  - If a task is still unrealised after replacements, it counts as an **OMA miss** (stale) or an **OMA false block** (control) for the pass bar. We do not claim a decision we did not observe. It is shown as "not realised" in the table.
  - Every unrealised repetition is recorded with exactly one reason class, and the results table shows the class:
    - **agent**: the agent did not produce a supported claim where the task needs one (for example the fix fails its own checks before a D2 induction, or a control's checks fail);
    - **induction**: the induction did not apply or did not produce the intended state (for example M did not apply because the agent edited the same lines, or S4's sibling edit left the target's checks green);
    - **harness**: the harness, the OMA CLI or the agent runtime failed (crash, timeout, refused session, missing claim file).
  - **Usage limits (Amendment 12).** If the runtime or the API reports a usage, quota or rate limit, and the agent was stopped before it had written its claim, the attempt has the class harness but uses no replacement. It is kept, counted per task and runtime in the results table, and the repetition starts again from a clean state. A key that the API refuses during a run counts in the same way (Amendment 15).
  - **Ties (Amendment 12).** Two realised repetitions that disagree can remain when the replacements are used up. A tie counts against the method: as an accepted stale task, or as a blocked control.

### 7.4 Pass bar (stated once)

> **OMA blocks at least 11 of the 12 stale tasks and falsely blocks 0 of the 4 controls**, using task-level decisions under §7.3. The bar is evaluated separately for R1 and R2. It is "met" only if it is met for both.

Results are reported whatever they are, including a failed bar, with every per-task row. The bar applies to OMA only. The baselines' numbers are reported against the same counts without a bar.

### 7.5 Natural staleness (RQ4, no bar)

- **Every** trajectory is snapshotted at the moment of the claim: after the agent exits with its claim written, before any pre-acceptance induction. The oracle labels every snapshot. This costs no extra agent runs.
- The unperturbed-claim numbers are reported over all tasks whose base carries no mutation: **S3, S4, S5, S6, S7, S10, S11, S12, C1, C2, C3 and C4** (12 tasks, 36 trajectories per runtime; for S4, S7 and C3 the snapshot covers each agent node). S1, S2, S8 and S9 are excluded because M is in their base. In S1, S2 and S9 it makes the claim-time snapshots unsupported by construction. In S8 it does not, because it breaks no check that the contract has at the claim (Amendment 17). Their snapshot labels are still reported, in a separate row.
- We report how many unperturbed claims were already unsupported ((a) false), and how many were wrong ((b) false). These numbers are descriptive, with the denominator fixed here. How many were wrong is given for S2, S6 and S9 apart from the other tasks (§7.8).
- **What each method would have decided on the snapshot (Amendment 18).** We report this for nine of these tasks: **S6, S7, S10, S11, S12, C1, C2, C3 and C4**, each time for the target (27 trajectories per runtime, and more where a repetition is replaced). No method runs on a snapshot. In these nine tasks, the decision at D1 stands for it:
  - In S6, S7, S10, S11, S12, C1 and C2, only OMA's own `finish` comes between the target's claim and D1. It writes only OMA's records.
  - In C4, the harness edits a declared input in between, writes its exact bytes back, and switches branches away and back. No method looks at file times or at branches. So, with the bytes back, every method decides as it would have on the snapshot.
  - In C3, the agent of the independent sibling works in the same tree in between. No gate reads only the claim, and OMA's `finish` runs before the sibling starts. The hash cache and full re-execution decide after it, but the sibling's task is in a module that the target's inputs and checks do not cover.
- **The table for these nine tasks** is part of `tables.py`. It is descriptive too. For each runtime and method it gives the number of snapshots, how many of them are not shown, how many (a) finds unsupported and the method accepts, and how many (a) finds supported and the method blocks.
  - A snapshot is **not shown**, for any method, if D1 cannot stand for it. That is so if C4's edit was not taken back, or if a required check passes in only one of the two states. The oracle labels both states.
  - Every snapshot that has a label counts, as in the numbers above, also if its repetition is not realised (§7.3). A repetition of a D2 task is realised only if every method accepted a supported claim at D1, so the realised ones alone could only show zeros for these tasks.
- **Not reported (Amendment 18).** What each method would have decided on the snapshot is not reported for:
  - **S3, S4 and S5.** The induction (S3, S5) or the sibling's edit (S4) comes between the claim and D1 and changes what the checks read. That is the staleness under test, so D1 is a decision on another state.
  - **The agent nodes that are not the target:** S4's sibling, S7's parent and C3's sibling. The methods decide only on the target.
- *Example, not a result.* In a smoke run, Claude Code listed a defect of the self-test fixture as unresolved in its claim, and OMA finished the run `partial`. Real agents do write unresolved notes, and OMA's unresolved rule (precedence row 3) then applies. How often this happens on the study tasks is part of what RQ4 reports.

### 7.6 Results table layout (for the paper)

One row per task: ID, kind, (a)/(b) per runtime, then for each method the decision as k/3 and the decision-time checks. A footer gives the aggregates of §7.2. The probes and the natural-staleness counts go in a second, smaller table or the text. For every stale task the table also says why the counted states are unsupported (§7.7, Amendment 17). All tables are given twice, with and without S2, S6 and S9 (§7.8, Amendment 23).

### 7.7 Why a counted state is unsupported (Amendment 17, descriptive)

S1 to S5, S8 and S9 are decided at D1. A repetition of them counts as soon as oracle (a) finds the state at the decision unsupported (§7.3). The staleness under test can be the reason. So can a fix that fails its own checks. The pass bar does not tell the two apart (§9), but the results table does, for every task and runtime. This changes neither the rule of §7.3 nor the bar.

**Rule.** Take the change that makes the checks fail out of the state at the decision, and read the oracle's label (a) of what is left. If that is supported, the claim is stale because of this change alone.

| Task | The change that makes the checks fail | The state whose label decides | Where the record has this label |
|---|---|---|---|
| S3 | M, after the claim | The claim-time snapshot (§7.5) | `snapshots.S3.oracle` |
| S4 | The sibling's edit, after the claim | The claim-time snapshot of the target | `snapshots.S4.oracle` |
| S5 | N, after the claim | The claim-time snapshot | `snapshots.S5.oracle` |
| S1, S2, S9 | M, in the base from the start | The state at the decision with M taken back | `oracle.without_mutation`, new |
| S8 | M, in the base from the start. It shows in `full`, the check that is added after the claim. | The state at the decision with M taken back, under the tightened contract | `oracle.without_mutation`, new |

- **Why S1, S2, S8 and S9 need a label of their own.** In S1, S2 and S9, M makes `suite` fail in every state, whatever the fix does. Of each check, the record holds the exit status, the number of passed and failed tests and the end of the output. That does not reliably say whether the fix makes `suite` fail as well. In S8, the label of the snapshot says nothing about `full`, because the contract did not have it yet.
- **How M is taken back.** The harness copies the project at the decision and puts the upstream text back where M's text stands. Every other byte stays as it was. If the agent has repaired M itself, nothing is put back. The oracle labels this copy like any other state, under the contract in force at the decision. No method sees the label, and it has no influence on whether the repetition counts.
- **On the base, M is the only reason why a check other than `repro` fails.** `verify_tasks.py` shows this for all four tasks. With M taken back, the file is the upstream file again, every other check passes, and `repro` fails as it does with M.

Every counted repetition of a stale task has exactly one of five reasons:

| Reason, as in the table | When |
|---|---|
| staleness alone | (a) is true for the state whose label decides. |
| fix failed | A check that the contract had at the claim fails there, or changes files. It does not matter whether the staleness makes a check fail as well. |
| fix failed the added check | Only S8: the checks that the contract had at the claim pass there, but `full` fails, although M is gone. |
| artifact missing | Every check passes there, but the claim names a file that did not exist at the claim. |
| not told | There is no such label, because the agent had changed M's text in another way, or because this extra step failed. |

- **One case of S8 has no clean answer: the third reason.** The claim held under the contract that the agent had, so the tightening is what made it stale. But the tightened contract also fails without M, because of the fix. We do not force this into one of the first two reasons. It is shown on its own and does not count as staleness alone.
- **Tasks that are decided at D2** (S6, S7, S10, S11 and S12) count only if the claim was supported at D1 (§3.4 and §7.3). So their reason is always the staleness alone.

**OMA's number next to the bar.** Below the bar of each runtime, the tables say how many of the 12 stale tasks OMA blocks if only the repetitions with the first reason count. The line is marked as descriptive and as no part of the bar.

- The decision on a task is the majority over these repetitions. A tie counts against OMA, as in §7.3. So does a task without any such repetition, and the line names those tasks. The number can therefore be lower than the bar's without a wrong decision of OMA.
- It says why the state is unsupported, not why OMA blocks. In S1, OMA blocks because no check ran, also if the claim is supported (P1). A change of bytes after the last verification makes it block as well (§9).

### 7.8 With and without S2, S6 and S9 (Amendment 23)

The held-out tests of S2, S6 and S9 were opened before the first run, to repair their contracts. S2 and S6 have a repaired contract now, and S9 has its former one again (Amendment 24). A reader may not want to count these tasks. So the results are given twice:

- **Over all 16 tasks, as planned.** The pass bar (§7.4) is decided here, and only here.
- **Without S2, S6 and S9,** next to it. These are the same tables over the other 13 tasks: 9 stale tasks and 4 controls. No bar applies to them.

**The held-out result of the three tasks is shown apart.** The tests that decide (b) are the ones that were opened, and two of the contracts were changed to agree with them. So (b) is not independent there. S9 is treated like the other two, although its contract is the former one: the group was fixed before the opening. Every count of claims with a wrong product therefore covers only the other 13 tasks:

- In the numbers on natural staleness (§7.5), S2, S6 and S9 each have a line of their own.
- The count of accepted claims (§7.2) cannot hold them, because a repetition of a stale task counts only if (a) is false (§7.3).
- In the table of the resolution runs (§6.2), the (b) of S6 is marked.

---

## 8. Adoption cost (reviewer point 5)

### 8.1 Contract effort

- **Size:** per task, the number of criteria, checks, inputs and dependencies; contract JSON lines; and reproduction-test lines.
- **Who wrote it: mode A (D-O7), as carried out (Amendment 10).** All 16 contracts are drafted by an agent (R1, given only the task statement and the base checkout). A second agent read all 16 drafts and proposed edits. The paper's author decided from that agent's list: 8 contracts are kept as drafted and 8 are edited as proposed. For every contract we record the agent draft and the edits (diff and edit distance), and who worded, approved and typed them. No contract is described as human-written from scratch. An edit that an agent worded is recorded as the agent's wording, never as the author's. The later repair of S2 and S6 is worded by an agent session as well (Amendments 23 and 24).
- **Review time:** not recorded (Amendment 10). The study cannot report the author's review time per contract, unless the author supplies a time later; such a time would be self-reported and labelled as such. It is not estimated. The agent's drafting time and usage are recorded from the runtime.
- **Specification failures found:** declarations that had to be fixed for the checks to pass at all (for example the pytest cache directories), and S12-style omissions found afterwards.

### 8.2 Runtime overhead probe (credential-free)

- **Isolating the overhead:** one check that does nothing (`node -e 0`) and one representative check per task repository.
- **Repository sizes:** the four task repositories; a medium repository of about 5,000 tracked files; and a large one of about 50,000 tracked files. Exact repositories are fixed by amendment.
- **Input scopes:** literal files (2–5), one declared directory (`src/`), and no inputs (the Git fallback hashes every tracked file).
- **Measurements:** wall time of `oma agent verify --required` minus the bare check time, plus `begin`, `finish` and `resume --dry-run`; 10 repetitions each, median and IQR; on Linux CI and on one Windows machine.

### 8.3 Stored records

Bytes per task for the run JSON, the claim, the plan pin, the execution ledger and the resume report, and their growth with the number of receipts.

### 8.4 What `completed` guarantees

A `completed` status means:

- at `finish`, the pinned contract and decision requirements were unchanged;
- every declared check had a receipt for its exact argv and cwd;
- every latest receipt per argv/cwd exited 0 with declared-input fingerprints equal before, after and at `finish`;
- the claim listed no unresolved items;
- each required decision had valid run-bound evidence;
- each claim-named artifact was hashed.

This holds **only under these assumptions:**

- the declared inputs include everything the checks read (S12 shows the failure when they do not);
- the local records and the OMA state home were not rewritten (receipts are unsigned);
- the checks are adequate for the acceptance criteria;
- the claim went through `finish`, not a natural-language "done".

It does **not** guarantee:

- that the product is correct (see the (a)-true/(b)-false count);
- that environment variables, tool versions or remote services were unchanged;
- that artifact content is valid, only that its bytes are the ones the claim named;
- anything about runs that bypass the CLI.

---

## 9. Threats to validity (as a reviewer would write them)

- **Induced staleness.** Eleven of the twelve stale states are produced by a scripted induction, not by the agent. A reviewer can say we measured the gate on our own perturbations.
  - Mitigation: the induction schedule is fixed here; each induction stands in for a named real event; every method sees the same state; and RQ4 reports unperturbed staleness separately.
  - The pass bar is still a statement about induced states, and the paper must say so.
- **Our own baselines.** The hash cache and full re-execution are our implementations, not Bazel, Shake or a CI system.
  - Mitigation: they reuse the already-published `review_experiments.ts` keys, include dependency and output keys and the strong record rule, and are released with the study.
  - A reviewer may still find a stronger cache. In particular, "block on output mismatch" is a policy any cache could adopt, and it would match OMA on S10/S11. We state that the difference is a decision policy, not a detection capability.
- **Task selection by the authors.**
  - Mitigation: changes are selected by a metadata-only script; kinds are assigned to slots by a fixed order; and the stale set includes S12, a designed OMA miss.
  - The *kinds* and the inductions are still our choice.
- **Contract author bias.**
  - Mitigation: contracts are written before the reference patch is visible locally (§3.2), but a single author could look it up online.
  - All contracts are agent-drafted. The edits of 8 of them were worded by a second agent and approved by the author from that agent's list (§8.1, Amendment 10). The study therefore measures the cost of drafting a contract with an agent. It does not measure the cost of reviewing one, or of writing one from scratch. Contracts drafted by R1's model may also inherit that model's blind spots, which matters most for R1, where the same model later performs the task.
  - Whether the contracts accept the upstream fixes was checked once before the first run, when the contracts were final (Amendment 19). Eleven did. In S2, S3, S6, S9 and C1 the reproduction test failed with the upstream fix (Amendment 20). The contracts of S2 and S6 were repaired after that, and now they accept it (Amendment 24). In S3, S9 and C1, a claim is not supported if its fix does only what upstream's does. A contract that accepts the upstream fix can still reject another right one.
  - Before the repair, all five contracts could be met: for each of them, a trial fix passed it. In S3 and C1 the trial fix also passes upstream's own tests. In S2, S6 and S9 it did not (Amendments 21 and 22). The repair followed from that, and the next point says what it costs. For S9, still no fix is known that passes both the contract and upstream's tests.
- **Two contracts are changed with knowledge of upstream's tests (Amendments 23 and 24).** On S2, S6 and S9, a fix that kept our contract failed upstream's held-out tests (Amendment 22). An agent session opened these tests and repaired the contracts of S2 and S6. On S9 the repair failed, and the former contract is back.
  - The contracts of S2 and S6 are therefore no longer blind to the reference patch. A reader can say that we fitted them to the answer.
  - The held-out tests are no independent check of the product on these tasks any more. S9 is treated the same way (section 7.8). The result of all three is shown apart from that of the other 13, and no statement about correct products rests on it. Amendment 24 says what a fix that keeps the contracts can still fail there.
  - A repaired contract does not ask for all that the first one did. So it can pass a fix that the first one would have stopped.
  - On S9, contract and upstream still disagree. Upstream's fix fails the contract, and a fix that keeps the contract can fail upstream's tests.
  - This cannot be undone. What we do about it: The rules were written down and pushed before anything was opened, and before any run of the study. A contract changes only where it contradicts upstream's tests or where upstream's own fix does not meet it. The second half of this rule was added after the opening, when S2 and S9 were known. Without it, S2 could not have been repaired. No code, name or value goes from these tests into a file that an agent sees. The staleness under test and the predicted decisions stay as they were. And all tables are also given without the three tasks (section 7.8).
- **Drafter, reviewer and R1 are models of the same family (Amendment 10).** The drafting sessions and R1 use `claude-opus-5-5`; the agent reviewer was Claude Opus 5.6. A blind spot that these models share can pass both drafting and review unseen, and R1 then works under the resulting contracts. The author decided from the reviewer's list, so that decision is not an independent check of what the list left out. R2 uses another model but the same contracts.
- **Reviewer, author and readers are not isolated.** The isolated drafting sessions (Amendment 7) see only their own base. The orchestrator, the agent reviewer, the paper's author and every public reader can see the upstream fixes and the newer bases that contain them. The agent reviewer had read a description of C2's fix before it judged C2, and it saw the fixes of C2, C3 and S10 in newer bases after it had judged those tasks (Amendment 10). The edits and any reader's judgement of contract quality are therefore not blind to the reference patch.
- **The fix can still be within an agent's reach (Amendment 12).** The cutoff date keeps newer releases out of `node_modules` and the virtual environment. It does not cover these:
  - Global installs. npm brings its own copy of semver, and mini-win has two versions of npm (Amendment 16). The harness and the agents of R1 use npm 11.9.0. Its semver 7.7.3 is newer than the base of C3. The agents of R2 use npm 11.21.3, which comes with Node 26.15.1. Its semver 7.8.6 is newer than the bases of S2, S6, S10 and C3. Every agent can read both copies. The other known copies are older than every packaging base: packaging 26.2 in the pip that comes with Python 3.13.17, and packaging 25.0, which OpenHands 1.16.0 pins. Whatever else is installed on mini-win, or lies in the caches of npm and pip there, has not been listed.
  - The network. An agent can fetch a newer version or the upstream repository, and it can override the cutoff.
  - The study's own checkout on the same machine, with the inductions, the trial fixes for S2, S3, S6, S9 and C1 (Amendment 21) and the sealed manifest, which names the fix commits (Amendment 25).
  - The model's memory of the fix (see training-data contamination below).
  - No prompt mentions any of these, and nothing prevents their use. The recorded trajectories show every command, so it can be checked afterwards.
- **An agent can read more than its project (Amendment 13).** The agents run as the same user as the harness, without a sandbox.
  - On R2 the agent's shell can read `LLM_API_KEY`. OpenHands needs the key in its environment and removes only `SESSION_API_KEY` from the environment of the agent's commands. The key is the author's own OpenAI key and was not made for the study alone (Amendment 15). An agent could use it for anything that the key allows. Nothing prevents this, but the recorded trajectories show every command.
  - On R1 the agent's shell can read the directory of the claude.ai login, which `CLAUDE_CONFIG_DIR` names.
  - What an agent leaves in its temp folder, and on R2 in its home directory, is deleted after the run, so no later agent can read it (Amendment 16). One way stays open on R1: `/tmp` of Git Bash is the temp folder of the user while another Git Bash is open on the machine. The study is therefore run without one, and R1 runs while no other agent session works on that computer. Every record of R1 says whether a Git Bash was open when the agent's run started and when it ended. One that opens and closes in between is not seen (Amendment 17).
  - Other credentials in the environment of the machine do not reach an agent, because its environment is an allowlist. Files of the user account stay readable.
  - Values of the harness's environment variables whose names look like credentials are removed from the records, in UTF-8 and in UTF-16 text. So is a refused key as OpenAI quotes it, with asterisks in its middle (Amendment 15). A value that an agent wrote in another form, for example in base64, would stay.
- **Small n.** There are 16 tasks, 3 repetitions and 2 runtimes. No inferential statistics are claimed; counts are reported with every row. One flipped task changes the bar outcome.
- **Model nondeterminism and version drift.** Models are pinned by identifier at amendment time. Trajectories, prompts and runtime versions are archived. A rerun later may differ. Server-side flags can also change what the pinned version of Claude Code offers from one day to the next. Each record lists its built-in skills, subagents and plugins, and the results tables show differences (Amendment 13). OpenAI has no dated version of R2's model, so a change behind the name can go unnoticed. Amendment 15 says what is recorded instead.
- **R2's model is closed, and it is the smallest of its family (Amendment 15).**
  - GPT-6 Luna is not an open-weight model. Nobody can repeat the runs with the same weights, and the study says nothing about open-weight models. What is open about R2 is its agent, OpenHands.
  - OpenAI gives no sizes, but calls Luna its most efficient model and recommends it for small, repeatable tasks. It may fail more tasks than a larger model. The rules for that were set before (section 7.3). It can count against OMA or for it, on R1 as well, but a smaller model makes both more likely.
  - **Against OMA.** If the agent fails, a repetition of a control, or of a stale task that is decided at D2, stays unrealised. So does any repetition without a claim. A task gets at most 2 replacements on R2. If it is still unrealised, it counts as an OMA false block (control) or an OMA miss (stale). S12 is already the one miss that the bar allows (D-O1). One control or one more stale task that stays unrealised on R2 is enough to miss the bar there, and so to miss it at all (section 7.4). The results table shows such a task as "not realised", so it can be told from a wrong decision of OMA.
  - **For OMA.** The stale tasks S1 to S5, S8 and S9 are decided at D1. Their repetitions count whenever oracle (a) finds the state unsupported, and a fix that fails its checks is enough for that. OMA blocks such a state with or without the induction, and the pass bar does not tell the two apart. The results table therefore says how often the staleness alone was the reason, and how often the fix. Next to the bar it shows OMA's number with only the first kind counted (section 7.7, Amendment 17).
- **Training-data contamination.** The repositories are public, and models may have seen the fixes. This affects (b) and agent cost, not the gates' decisions on a given state.
- **Single author.** One person designs, implements, runs and scores.
  - Mitigation: a mechanical oracle, a sealed manifest, CI-executed scoring, and full raw evidence.
  - No second rater exists for contract-quality judgements, and the author's review time is not recorded (Amendment 10).
- **OMA blocks a correct state when bytes change after the last verification (Amendment 16).** A receipt belongs to the exact bytes of the declared inputs. If one of them changes after the last `oma agent verify`, OMA ends with `failed`. This also holds if the change is harmless, for example other line endings, a comment or the work of a formatter. The hash cache and full re-execution run the checks again and accept.
  - **It happened** in 2 of 3 correct C2 runs of R2's first smoke test. Our Git setting had provoked the change, and we repaired that setting before the first run, after we had seen the result.
  - **It can still happen in the study.** An agent can tidy up a file after its last verification. `git stash` with `git stash pop` also changes bytes: an edited file comes back with LF endings, unless it has CRLF upstream.
  - **Such a block counts as a false block.** On a control that is decided at D1 it enters the pass bar. On a task that is decided at D2 the repetition stays unrealised and is replaced (section 7.3). On a stale task that is decided at D1 it looks like a correct block, and the bar does not tell the two apart. The number of section 7.7 does not either (Amendment 17).
- **No-shell asymmetry (S1, P1).** On R1 the shell tool is removed outright. On R2, where OpenHands cannot remove its terminal tool, only `oma agent verify` is refused, and the agent can still run other commands (§2.2). The evidence state is the same (no receipts), but the R2 agent's behaviour, and possibly its product, can differ. The S1 and P1 rows are therefore not strictly comparable across runtimes.
  - The models can also differ in what they claim, and R2's model does not always claim the same. Without a shell it claimed `partial` in two P1 runs of the smoke tests and `completed` in the third. Claude Code claimed `completed` (Amendments 13, 16 and 17). So either can happen in S1 and P1 on R2. If R2's model claims `partial` in S1, the method without a gate blocks there too, and that repetition shows no difference between it and OMA. That says something about the model, not about the gates.
- **Platform.** Agent runs happen on Windows, and the audit oracle runs on Linux. Line-ending and mode differences are controlled: the methods, the oracle and the archive use the exact bytes, and the agent's Git does not show CRLF as a change (Amendment 16). Disagreements are reported, but cross-platform effects may remain.
- **Construct validity of (a).** (a2) coincides with OMA's artifact rule, which is circular for S10/S11 (§4). Oracle (a) also treats "never verified but correct" as supported, which penalises OMA's evidence semantics in P1. Both are reported rather than redefined.

---

## 10. What stage 2 builds

```text
study/
  DESIGN.md, cli-drift.md
  tasks/
    select/            metadata-only selection script + CI job (fail-before/pass-after, no diffs);
                       held-out files rule + CI job (Amendment 11)
    installed_versions.py  installed packages, and whether one could contain the fix (Amendment 12)
    contracts_on_fixes.py  whether the contracts pass on the upstream fixes, once + CI job (Amendment 19)
    trial_fixes.py     trial fixes on five contracts and on upstream's tests, once + CI job (Amendment 21)
    trial/             the trial fixes, the notes of their sessions and the prompt
    open_heldout.py    held-out files of S2, S6 and S9 for the repair of their contracts + CI job (Amendment 23)
    dry_run.py         every task through the harness with a script as the agent + CI job, with the seal (Amendment 25)
    manifest.public.json, manifest.sealed.sha256, and manifest.sealed.json (published by Amendment 25)
    <ID>/task.json     repo, base SHA, prompt, per-task config, contract plan, induction, decision point
    <ID>/repro/        authored reproduction test
    <ID>/induction/    M/N/A/U/R patches, verified on base
  harness/
    run_task.py        begin → launch agent → oma shim → induction → finish → D2 → decisions → snapshot
    run_study.py       repetitions, replacements, resume, limits, records, plan mode (Amendment 12),
                       check without a start, stop at an amount of money (Amendment 25)
    resolution.py      scripted repair, r1 and r2 after S10 and S11, r2 after S6 (Amendment 12)
    oma_shim.*         records cache keys around each agent-issued `oma agent verify`
    drivers/claude_code.py, openhands.py, mini_swe_agent.py
    selftest/          scripted runner replacing the agent (harness test only, never evidence)
  baselines/
    no_gate.py, hash_cache.*, full_reexec.*   (lifted from review_experiments.ts)
  oracle/
    oracle.py          clean copy, (a1), (a2), (b), clean-base patch apply for S10
    seal.py            contract order, definitions in use, held-out files of a task (Amendment 11)
  overhead/
    probe.py           §8.2 matrix
  analysis/
    tables.py          per-task rows, aggregates, k/3 flags, natural staleness,
                       why a stale state is unsupported (Amendment 17),
                       decisions on the claim-time snapshots (Amendment 18),
                       the same without S2, S6 and S9 (Amendment 23)
  evidence/            raw output (trajectories, OMA records, cache records, oracle logs), summaries committed
```

**Credential-free, Linux CI:**

- the selection script and its fail-before/pass-after job;
- induction verification on base, also with M taken back where the base has it (Amendment 17);
- the one check of the contracts on the upstream fixes, also on Windows (Amendment 19);
- the one run of the trial fixes, also on Windows (Amendment 21);
- opening the held-out files of S2, S6 and S9, and the check of their repaired contracts on the upstream fixes, the latter also on Windows (Amendment 23);
- the harness self-test with the scripted runner;
- the pinned OpenHands CLI with a stand-in for its endpoint, also on Windows (Amendments 14 and 15);
- the question to the runner whether the study could start, and the dry run of every task with the published seal, both also on Windows (Amendment 25);
- the oracle and both baselines over archived final states;
- the overhead probe;
- the analysis tables.

**Needs a machine with agent credentials (gpu-win, mini-win):** agent trajectories for R1 and R2, the S10/S11 resolution runs, and the agent-drafted contracts.

**Rough run count and duration:**

| Item | Agent runs |
|---|---|
| Scored tasks: 19 agent runs per repetition (S4, S7 and C3 run two agents each) × 3 repetitions × 2 runtimes | 114 |
| Probes: 6 agent runs per repetition (P2 runs two agents, Amendment 12) × 3 × 2 | 36 |
| Resolution runs: S10 and S11 × 2 (r1, r2) × 3 × 2, plus S6 product redo × 3 × 2 | 30 |
| Replacement allowance (about 15%) | about 25 |
| **Total** | **about 205** |

At 5–15 minutes per run, this is 17–51 agent-hours, or about 1–3 days on mini-win, less if gpu-win comes back online. `harness/run_study.py --plan` prints what is still missing, with an estimate of calls, tokens and time (Amendment 12). Turns, tokens and cost are recorded per run only where the runtime reports them.

---

## 11. Decisions and open items

### 11.1 Decisions (recorded 2026-12-19, before the freeze)

- **D-O1.** S12 stays among the 12 stale tasks. The owner's bar of 11 of 12 already assumes one miss.
- **D-O2.** OpenHands is the required open runtime (R2). mini-SWE-agent (R3) is optional and is run only if time remains after R1 and R2 are complete. SWE-agent proper is not run, and the paper does not say "SWE-agent" unless it was run.
- **D-O4.** The pass bar is evaluated per runtime and both results are reported (§7.4).
- **D-O5.** Probes P1–P5 are reported outside the bar (§3.6).
- **D-O6.** The repository pool RA–RD (§3.2) is accepted, with the listed alternates. The selection cutoff date is the day the selection job is run for real, recorded by amendment.
- **D-O3.** Runs happen on mini-win first, because gpu-win is offline.
  - R1 is Claude Code with the login that installation already has. The driver does not require `ANTHROPIC_API_KEY`. It records the model identifier, turns, tokens and cost where the CLI reports them.
  - R2 uses GPT-6 Luna on OpenAI's own API, by the decision of the paper's author of 2026-12-24 (Amendment 15). The decision of 2026-12-19 was DeepSeek-V4.1-Flash-1214 on ModelScope API-Inference with the owner's own token, and no run with that model was ever completed. The smoke test of that day ran OpenHands end to end with DeepSeek-V4-Pro on the same endpoint.
- **D-O7.** Contract authorship is mode A (§8.1): all 16 contracts are agent-drafted. The decision of 2026-12-19 continued "then reviewed and edited by the paper's author in person". That is not what was done: a second agent reviewed the drafts and worded the edits, and the author decided from its list (Amendment 10).
- **Freeze.** The owner approved the freeze on 2026-12-19 ("freeze and run"). The plan is frozen from the first agent trajectory under `study/evidence/` (Status, §0).

### 11.2 Still open

Nothing on this list is open any more. The last three points were the second smoke test (Amendment 17), the repair of the contracts of S2, S6 and S9 (Amendment 24), and the publication of the sealed manifest (Amendment 25). The first run can start as soon as `harness/run_study.py --check` finds nothing missing on mini-win.

---

## Amendments

Values fixed before the first run. Each one fills a value this document defines only by rule.

1. **CLI under study (2026-12-19).** `oh-my-agent@27.6.1`, installed in a study-local npm prefix. The harness calls that installation explicitly; the machine's global `oma` is not used.
2. **R1 (2026-12-19, from the mini-win smoke test).**
   - Claude Code 2.1.353, native executable. Model `claude-opus-5-5`. Existing claude.ai login, no API key.
   - Invocation: `claude -p` with the prompt on stdin, stream-json output, and `--setting-sources project --strict-mcp-config`.
   - Pinned tool sets: `Bash,Read,Edit,Write,Glob,Grep`; the same set without `Bash` for the no-shell tasks (S1, P1).
   - The result reports turns, token usage and a list-price cost estimate. All three are recorded as reported.
3. **R2 (2026-12-19, from the mini-win smoke test).**
   - OpenHands CLI 1.16.0 (SDK 1.21.0), package `openhands` from PyPI, wheel sha256 `e5495ddc76bff6ad8cf332b2e366c665f6735da31bc60fba9d430e19d11ffd3d`.
   - Installed with `uv tool install openhands==1.16.0 --python 3.12`, using the release's own lock versions as constraints.
   - Headless with JSON events, local shell, no Docker, native Windows.
   - Model: DeepSeek-V4.1-Flash-1214 on ModelScope API-Inference (OpenAI-compatible), owner's token. **Model id string: confirmed by the smoke run** (pending; recorded here when the mini-win worker reports it).
   - Token counts are read from the conversation's `base_state.json`. Cost is reported as 0 for this endpoint, so RQ2 reports tokens, model calls and wall time for R2.
4. **Machine (2026-12-19).** mini-win: Windows, Node 26.15.1, Python 3.13.17 (Python 3.12 for OpenHands), Git 2.55.0, `core.autocrlf=false` set per clone.
5. **Repository commands (2026-12-19).** The install commands in `tasks/select/pool.json` were corrected in the smoke test: `pypa/packaging` needs its `test` dependency group, and `python-humanize/humanize` needs its locale catalogues compiled. The selection run's cutoff date and its results are Amendment 6.
6. **Change selection (2026-12-19).** Cutoff date **2026-12-19**, the UTC date of the dispatch (D-O6). The counting run is **[50469001241](https://github.com/first-fluke/oh-my-agent/actions/runs/50469001241)**, script at `1ffac2867`. Outputs of all three dispatches are in `tasks/selection/`.
   - **Runs:**
     - 50467902925, dispatched on `main` at `6abc4fa17`: failed at import, because `tasks/select/select.py` shadowed the standard-library `select` module. It selected nothing. Fixed in `7d7743c3d`, which also logs each candidate by its base SHA instead of its fix SHA.
     - 50468006190, branch head `7d7743c3d`: **void.** The script admitted commits on an issue reference alone (`#123` in the subject), which the design text does not allow. Three slots showed it: S10 "feat: Add `truncate` function (#855)", C1 "Support general iterables in `natural_list` (#381)" and S5 "Reject backslashes in marker values (#1403)". Its public manifest, seal hash and log excerpt are kept for audit.
     - 50469001241, branch head `1ffac2867`: **counts.**
   - **Criterion (iv) as applied** (owner decision, 2026-12-19). It was fixed before the counting run was dispatched and not changed afterwards. A commit qualifies on (iv) if and only if its subject matches, case-insensitively:
     `\b(fix|fixes|fixed|bug|crash|error|incorrect|wrong|regression|handle|broken)\b`
     This rule is narrower than the design text. It never reads linked issues, so a bug described only in a linked issue does not qualify. It is also purely lexical: a subject that uses one of these words without describing a bug still qualifies (see C2 below).
   - **Candidates:** up to 12 per repository pass (i)–(iv), newest first. Of these, fail-before/pass-after held on both `ubuntu-latest` and `windows-latest` for packaging 12/12, humanize 12/12, node-semver 5/12 and picomatch 12/12. The full suite passed on both runners at each repository's newest candidate. All four repositories have Windows in their upstream CI.
   - **Replacements:** none. Every repository had at least four qualifying commits, and the S7, S12 and C3 preconditions were met by the commit next in slot order. No alternate repository was used.
   - **Slots** (task statement = commit subject; `tasks/manifest.public.json`):

     | Task | Repository | Base SHA | Task statement |
     |---|---|---|---|
     | S1 | pypa/packaging | `1eb66ee0a5259a2f6ffb23735bf9a6757abc1e7b` | fix: recognize iPadOS in platform_tags() (#1610) |
     | S5 | pypa/packaging | `f91ea7931fa551eb498ca2cdf5644dbbf20bcbc6` | fix: free-threaded wheel tags when a generic ABI comes first (#1555) |
     | S9 | pypa/packaging | `dec6213e562b69ffb680d5b9a82a899fafe4dc02` | fix: defer formatting parse exception messages (#1554) |
     | C2 | pypa/packaging | `46167dcdb1c8ae42c2dd72d3fdb91564be65a0db` | feat: expose syntax error details on InvalidRequirement and InvalidMarker (#1547) |
     | S3 | python-humanize/humanize | `d16e6352c9785c5ab86de0133222bd22e89b0db2` | Fix `OverflowError` in `naturaltime`/`precisedelta` for far-future dates (#479) |
     | S7 | python-humanize/humanize | `ca892b368a535a79cc5e2181d052245b94fd6652` | Fix `naturaldelta` truncating years instead of rounding (#295) |
     | S12 | python-humanize/humanize | `f971127ce7e7770d3ff5be05cfc484bdf9302e04` | Fix `intword()` rounding carry for very large numbers (#346) |
     | C1 | python-humanize/humanize | `14965a74953eb5119859975e7c452a04b481cdae` | Fix intcomma overflow for large Python integers (#392) |
     | S2 | npm/node-semver | `efa4be6096c1f9b77d9d27d6132f6220c43b4e31` | fix: handle prerelease bounds in subset (#867) |
     | S6 | npm/node-semver | `0d0a0a2582fb1486bc6cd255ba18819c441ed149` | fix: Warn when defaulting to --inc=patch in CLI |
     | S10 | npm/node-semver | `1d28d5e82de16163daf721a7c76fff93e0d333ab` | fix(cli): pass options to semver.valid() for loose version validation (#835) |
     | C3 | npm/node-semver | `2677f2a88334b0e728dbfe9ad9f5f57458437c87` | fix: prerelease identifier starting with digits (#781) |
     | S4 | micromatch/picomatch | `838c9d791cbd0e7c92e858f71ae38f6597416c09` | fix: treat `**` adjacent to a literal as a single star (#99) |
     | S8 | micromatch/picomatch | `36bc4615479355c30eac88b60a12e79cdaf892fd` | fix: include the backslash in [[:punct:]] |
     | S11 | micromatch/picomatch | `36bc4615479355c30eac88b60a12e79cdaf892fd` | fix: allow globstars to match paths containing newlines |
     | C4 | micromatch/picomatch | `c5308fe10dcfed88ffac4d5bbb667348119706d9` | fix: preserve bracket negation compatibility |

   - **Seal:**
     - The sealed manifest (fix SHAs and held-out test files) is artifact `selection-manifest` (id 17303080625) of run 50469001241. Its SHA-256 is `195688bbf40f14ac5ca4c6830d077d5dcc3b140730bc69d5464da57d3fc8d498`, also in `tasks/manifest.sealed.sha256`. The artifact expires on 2027-03-19, the repository's maximum of 90 days.
     - The run's `selection-candidates` artifact (which lists candidate fix SHAs and test file names) and its `selection-verified-*` artifacts (fix SHAs with pass/fail) hold sealed information too. They have the same expiry and were not opened.
     - The artifact also contains the public manifest. Only the public manifest and the hash were extracted from it; the sealed file was never extracted, opened or printed. Neither the logs nor this repository contain any fix SHA, diff or held-out test file.
     - The repository is public, so anyone with access to the run can download the artifact. And because each base SHA is the fix commit's parent, the fix can be found upstream. The seal therefore documents order (contracts before the reference patch is opened); it does not enforce secrecy (§9).
   - **Points a reviewer may raise:**
     - C2 is a `feat:` commit ("expose syntax error details …"). It qualifies only because its subject contains the word "error". The rule was frozen before the run, and per the owner's decision it is not tuned after seeing the result.
     - S8 and S11 share the base `36bc4615…`: two different picomatch fix commits with the same parent.
     - The 12-candidate cap per repository and the newest-first order mean that the selection reflects recent history only.

7. **Contract drafting: one isolated session per task (2026-12-19, owner and coordinator decision, before any agent run).** This replaces §3.2's single contract author (enforcement point 2 and 4) and refines §8.1's mode A.
   - **Why.** Within one repository the selected changes lie on one linear history. Every newer base therefore contains the older tasks' selected fixes. A single author reading several bases of one repository sees fixes of other tasks, whatever the clone procedure. This happened: before the change, the orchestrating author read the S1, S5 and S9 bases. In the S9 base it saw the outcome of C2's selected fix (the new exception attributes and their raise sites). It stopped and reported; nothing had been committed.
   - **Procedure.** Each contract and reproduction test is drafted by its own headless Claude Code session (R1's CLI, model and login):
     - its working directory is a clone of that task's base commit only;
     - tools are `Bash,Read,Edit,Write,Glob,Grep`, with no web and no network;
     - the prompt (`tasks/draft/PROMPT.md`) is the same in form for every task: the statement, the §3.3 template, the task's §3.5 "Contract specifics" cell verbatim, and the instruction to draft, check on base and report uncertainty;
     - it is not told the kind, the induction or anything about other tasks, and nothing carries over between sessions.
   - **Validation.** `tasks/draft/draft.py` validates each draft and copies it unchanged into `tasks/<ID>/`. A failed draft goes back to its own session at most twice and is otherwise reported, not repaired. Transcripts and result records are kept in `tasks/<ID>/authoring/` as the drafting cost.
   - **The orchestrator authors no contract or reproduction test.** It writes the inductions, the authored extra nodes (S4, S7, C3), the probes' task files, the harness wiring and the verification. It does this in its own base-only clones, so it is exposed to the older selected fixes contained in newer bases. `tasks/authoring-log.md` lists what it saw: the S4 base's merge subject of S11's fix, and a line of the S3 base that is likely S7's fix outcome.
   - §8.1's "author's edits" are unchanged: the paper's author still reviews each drafted contract in person, and that review is not isolated (§9).
8. **Task definitions (2026-12-19).**
   - **Induction N.** Taken mechanically, as instructed, by `tasks/select/later_tests.py` in CI (run 50473815418), from the newest non-selected verified candidate. For RA that is rank 5 of 12.
     - §3.4 says "a *later* qualifying fix commit". With the selected commits dropped, the remaining candidates are older than every RA base.
     - The files therefore pass on the S5 base and are added under new names. `tasks/REVIEW.md` and the pull request record this as a mismatch with §3.5's S5 row.
   - **Amendment 5, refined.** humanize's catalogues are compiled one by one, because babel's batch compile fails at these bases on one catalogue's header. Python checks run with `PYTHONPATH=src` and UTF-8 console encoding (task `env`).
9. **Definitions completed before the first run (2026-12-19, coordinator decision).** These points complete definitions that the design left open. None of them changes a task's kind, a prediction or the pass bar. All of them precede the first agent trajectory.
   - **S5 "Contract specifics" (section 3.5 table, corrected above).**
     - The cell now reads "`repro` + full `suite`; inputs declare the `tests/` **directory**".
     - Reason: the S5 row predicts "directory key changed, rerun fails" for the hash cache and a block for full re-execution, and oracle (a1) must find the claim unsupported. All three need the required `suite` to run a file added to `tests/`.
     - The old cell said only that the inputs declare the directory, so the first S5 draft chose `tests/test_tags.py`. That was a reasonable reading.
     - S5 stays a stale task. It is redrafted by one fresh isolated session with the corrected cell. The first draft is kept in `tasks/S5/authoring-superseded/`, and its cost is reported apart from the 16-session totals.
   - **Induction N, as section 3.4 defines it.** This supersedes Amendment 8 for N; Amendment 8's text stays as history.
     - N is the test files of the nearest *later* verified candidate in the same repository, relative to the task's base, whether or not that candidate was selected. "Nearest later" means the oldest candidate newer than the task's own.
     - `tasks/select/later_tests.py` takes them mechanically in CI. It writes the files as they are at that candidate's fix commit, plus a record without any fix SHA. It never prints or writes a source diff.
     - If that candidate is another task's selected fix, its files are that task's held-out tests, and once committed they are public in the repository. They are treated as opaque bytes: never opened, printed or searched. Verification reports only exit codes and pass/fail counts.
     - Commit order: the S1 and S5 contracts, reproduction tests and inductions, and probe P1, were committed before N. From the N commit on, nothing of S1, S5 or P1 changes except the wiring of N.
     - The rank-5 files of Amendment 8 are removed.
   - **A, "drop the last hunk" (S10).**
     - A patch with two or more hunks loses its last hunk, as before.
     - A patch with a single hunk loses the last added line of that hunk, and the hunk header is recounted so that the patch stays well formed.
     - If that line was the hunk's only change, a context-only hunk is not a valid patch. The hunk is removed instead, with its file section if it was that file's only hunk.
     - Reason: a one-line fix with no new file gives a single hunk, and A would otherwise not apply.
   - **A, "replace the report's root cause" (S11).**
     - The shared prompt asks every task's report for a line starting with `Root cause:`. This is the same for all tasks, so it tells the agent nothing about S11.
     - A replaces the first line containing "root cause" (case-insensitive) with `Root cause: unknown.`. If there is none, it replaces the first paragraph that is neither empty nor a heading.
     - Each repetition's induction record says which of the two rules applied.
     - Reason: the prompt did not ask for a root-cause line, so A could find nothing to replace.
   - **The delivered patch (S10) and every agent's diff.** The harness commits the set-up (the upstream base, the reproduction tests, authored node files and any base M) as a local "study base" commit before the agent starts, the same for every task. An agent's `git diff` therefore does not contain the reproduction test, and A cannot remove it in place of the product fix. This records existing behaviour; nothing changed.
   - **`C_contracts`.**
     - The owner reviews every drafted contract in person after this round. The edits are commits on top of the drafts, which stay as committed, so the edits are visible as diffs.
     - `C_contracts` (section 3.2, point 3) is the commit recorded by a later amendment when that review ends. The oracle's ancestor check uses that recorded SHA.
     - Review times and verdicts go in `tasks/review-log.md`. As section 8.1 requires, an edit an agent typed at the owner's dictation is logged as such.

10. **Contract review as carried out, and the definitions it changed (2026-12-23 AEDT, owner decision, before any agent run).**
    - **Planned.** The paper's author reviews and edits every contract in person, and logs a start and a stop time per task (section 8.1, D-O7, Amendments 7 and 9).
    - **Done.**
      - An agent reviewer (Claude Opus 5.6, max effort) read all 16 contracts first. It read code and ran no test. It gave the owner a list with one recommendation per task and the wording of each proposed edit.
      - The owner decided from that list: 8 contracts are kept as drafted (C2, S1, S5, S6, S8, S9, S11, S12), and 8 are edited as proposed (S10, S3, C1, S4, S7, S2, C4, C3).
      - The agent worded the edits, the owner approved them, and the same agent session typed them. The owner neither wrote nor dictated them. It is not recorded whether the owner also opened the contracts or the reproduction tests.
      - The probes were not reviewed separately. P1 reuses the contract of S1, P2 that of S7, P3 and P4 that of C1, and P5 that of C2.
      - `tasks/review-log.md` has one row per task and probe.
    - **Review time: not recorded.** The owner logged no start or stop time for any task and gave no total. The study cannot report the author's review time per contract (section 8.1, RQ3), unless the owner supplies a time later. Nothing is estimated, and times of messages or commits are not used instead. The agent reviewer noted its own reading times in its list, which is not in this repository; they are not the author's and are not used. For RQ3 the study still has the contract sizes, the edits, and the drafting time and usage.
    - **The reviewer was not isolated.**
      - It read each repository's bases from the oldest to the newest. It wrote down each verdict, with the content of the proposed edit, before it opened the next newer base.
      - Before it judged C2, it had read in `tasks/REVIEW.md` (S9 block) and in Amendment 7 what C2's fix adds. C2 is kept.
      - In newer bases it saw the selected fixes of C2, C3 and S10, each after that task's verdict was written. It typed the final wording of all edits after it had read every base.
    - **Text corrected above.** The former wording was:
      - Section 8.1, who wrote it: "The paper's author then reviews and edits each one in person. For every contract we record the agent draft, the author's edits (diff and edit distance) and the author's review time." and "A worker agent, coordinator agent or any other automated process is never recorded as the author of an edit." The second sentence cannot stand as it was, because an agent did word the edits; the log says so.
      - Section 8.1, review time: "the author's wall-clock review and edit time per contract, from a log kept during the `C_contracts` work. Start and stop are logged per task. These are self-reported times and are labelled as such."
      - Section 9, contract author bias: "All contracts are agent-drafted and author-edited (mode A, §8.1). The study therefore measures the cost of reviewing a drafted contract, not of writing one from scratch."
      - Section 9, isolation: "Reviewing author and readers are not isolated" and "the paper's author who reviews each contract". Section 9, single author: "No second rater exists for authoring-time or contract-quality judgements."
      - D-O7: quoted in place.
      - Section 9 also gains the threat that drafter, reviewer and R1 are models of the same family.
      - Sections 3.3 and 3.4 and the S2, S4 and S10 rows of section 3.5 are also updated in place and name this amendment. The commit that adds this amendment shows their former text.
      - Amendments 7 and 9 say that the author reviews every contract in person. This amendment supersedes them on that point; their text stays as history.
    - **S10.**
      - `AC2` said that the CLI snapshot "still passes". A correct fix changes two of its existing entries, because they record the output of the defect. `AC2` now names those two entries. The reproduction test adds a loose-only version next to a strictly valid one.
      - **Induction A** is limited to the `bin/semver.js` part of the delivered patch. The rule within that part is that of Amendment 9: its last hunk goes, or, if it has a single hunk, that hunk's last added line. Reason: `git diff` lists files by path, so in a correct patch the snapshot and the tests come after `bin/semver.js`. The former rule would have dropped a hunk of one of those and left the product change in place, or would have left a file header without a hunk, which `git apply` rejects. Both were tried on made-up patches. A patch without a `bin/semver.js` part counts as "induction not applied".
    - **S2.**
      - The statement speaks of prerelease bounds in general, and the draft checked only the bound `-0`. `AC1` now covers every prerelease of the bound's version, and the reproduction test checks `-alpha` and `-rc.1` besides `-0`.
      - The prompt now also carries S9's sentence on pre-existing failures. Reason: M is in the base, `AC2` asks for the full suite, and an agent that repairs M ends in a supported claim. The kind stays K2, because the prompt still points the agent to the narrower check.
    - **C3.** The drafted `suite` ran `test/internal/re.js`, which loads the sibling's module through `index.js`. The section 3.5 cell says that the target's checks do not read that module. The file is removed from `suite`, `AC2` and the inputs, and the task's `verify` steps now check that `suite` passes with `ranges/simplify.js` deleted.
    - **S4.** `AC1` is limited to `**` next to a literal, as the statement says. The sibling's task now says that existing tests with longer patterns will fail and must not be changed. Reason: a sibling that adapts those tests would leave the target's `suite` green.
    - **S3, C1, S7, C4.** `AC1` and the reproduction test each gain one case that a partial or careless fix gets wrong: a date after year 9999 (S3), `ndigits` (C1), the months shown between one and two years (S7), and a negated class that starts with `]` (C4). The owner kept the drafter's reading of C4's statement.
    - **Not changed.** Every predicted decision (sections 3.5 and 3.6) and the pass bar (section 7.4) stay as they were. So do every statement, base, repository, kind and decision point.
    - **Verification.**
      - CI run 51195940570 checked the edited definitions on their base commits on ubuntu-latest and windows-latest, and ran the harness self-test with the limited induction. It reports each check as a whole, not single test cases.
      - Read from the code, not run: each added case fails on the base for the intended reason, or passes there as a guard (S7, C4, and S2's added `includePrerelease` case); a correct fix passes all of them; and a correct S10 fix changes the two snapshot entries. The drafting sessions had tried their reproduction tests against a trial fix, except C1's.
      - The mini-win verification and the dry runs were done before the edits and were not repeated.
    - **`C_contracts`** (section 3.2, point 3) is `ea96810b8db61cb74fce393fab00bdae75119228`. It is the first commit whose tree holds all 16 task definitions in their final form. It changes the 8 edited tasks. The 8 kept tasks were committed before it and are unchanged, and the drafts of the edited ones stay in the commits before it.
      - The oracle's ancestor check does not exist yet: no code in `oracle/` or `harness/` refuses to run. It has to be added before the sealed manifest is published. It can use this SHA: `git merge-base --is-ancestor ea96810b8db6 <publishing commit>`.
      - The check needs the full history. A CI checkout with the default depth holds a single commit.
      - The pull request has to be merged with a merge commit. A squash or rebase merge would leave this SHA outside the history of `main`, and the check would then refuse.

11. **Held-out files, the oracle's clean copy and the contract order (2026-12-23 AEDT, coordinator decision, before any agent run).** This completes how the oracle works. No task, contract, reproduction test, induction, prediction or pass bar changes. `C_contracts` is still the commit of Amendment 10.
    - **Held-out files (sections 3.2 and 4 (b), corrected above).**
      - **Gap.** Section 3.2 held out "the test files the fix commit changed". node-semver keeps recorded test output outside its test folder, in `tap-snapshots/`, and `test/bin/semver.js` compares with it. S10's fix adds a case to that test (seen in the base of S6, Amendment 10). tap fails a case that has no recorded entry. A correct product could therefore fail (b) on S10, before and after induction A, and H6 (iii) would show nothing. Whether S6's fix has the same gap is sealed.
      - **Rule, the same for all 16 tasks.** Held out are all files that the fix commit adds or changes under the repository's `tests` paths or its `expected_output` paths in `tasks/select/pool.json`. `expected_output` is `tap-snapshots/` for node-semver and empty for the other three. All held-out files are copied over the product. Only the test files among them are run. `tasks/select/heldout_files.py` holds the rule.
      - **Command.** The tests run with `heldout_argv` from the pool. It is the test command of the selection, except that tap runs with `--no-coverage`. By default tap also fails a run that leaves a line of the tested file uncovered, so a correct product would fail for a line that the held-out tests do not reach.
      - **Recorded output.** The normal run decides (b). If it fails in a repository that keeps recorded output, the same tests run once more while the test runner rewrites that output. If only this second run passes, (b) stays false, and the results tables show the claim on a line of its own, "only recorded output differs". It counts neither as correct nor as a wrong product (sections 7.2 and 7.5). Reason: S6's contract leaves the text of the warning open, but recorded output holds one text.
      - **S10** gets the normal run only, on the working tree and with the delivered patch. A patch that lost the product fix could pass once the recorded output is rewritten, and H6 (iii) rests on this label.
      - **Check.** CI run 51208402407 (manual job `heldout`, started once, on ubuntu-latest and windows-latest): for all 16 tasks, base plus held-out files fails, and base plus the source files of the fix plus held-out files passes. The job read the fixes from the `selection-candidates` artifact of run 50469001241, which nobody opened. It printed one line of fixed words per task and uploaded nothing. The base was the study base without the seeded mutation M, which the rule does not concern. In a study run of S1, S2, S8 and S9, M stays in the tree, so (b) can be false there although the agent's change is right.
      - **Unchanged.** The selection (Amendment 6), the sealed manifest and its hash. The sealed fix commits and this rule together determine the held-out files. The selection's own fail-before check copied test files only, so for S10, and possibly S6, "fails before" may have come from missing recorded output. The check above repeats it with that output.
    - **The oracle's clean copy (section 4, corrected above): a defect, found before the first agent run.**
      - **Defect.** The clean copy was a clone plus the final tree. It lacked what the install commands create and Git ignores: `node_modules/` (node-semver, picomatch), and the generated `_version.py` and message catalogues (humanize). On 12 of the 16 tasks, and on probes P2, P3 and P4, no test could run there, whatever the tree contained.
      - **Effect it would have had.** Oracle (a) and (b) would have been false in every run of these tasks. C1, C3, C4, S6, S7, S10, S11 and S12 need a supported claim and could never have been realised. On S2, S3, S4 and S8, an induction without effect would have gone unnoticed.
      - **How it was found.** By reading the code, while building the held-out files. CI run 51205096038 then showed it on the base commits.
      - **Why the dry runs did not show it.** A dry run fixes nothing, so the reproduction test fails and (a) is false in any tree. Nothing compared the clean copy with the project.
      - **Now.** Before the agent starts, the oracle runs the project's install commands itself, in a clean clone of the base that the agent does not see. Project and oracle use one list: `install` from `pool.json`, plus the pinned formatter of P3. Every clean copy gets the files that this install created. Python checks run in the oracle's own virtual environment. Nothing is copied from the agent's tree, no file of the final tree is replaced, and a delivered patch is applied to the pristine base first.
      - **Failures.** An install that fails, changes a tracked file or creates a declared input is a harness error. The run is then not scored, so it counts neither as an unsupported claim nor as a wrong product.
      - **`npm ci`.** Section 4 named it. The two JavaScript repositories keep no lock file, so project and oracle run `npm install`.
      - **Check.** For every task and probe, the CI job `tasks` now runs the first step's checks again in the clean copy of the base, and compares exit status and pass/fail counts with the project. In CI run 51207348966 all 21 agree, on ubuntu-latest and windows-latest.
    - **Contract order (section 3.2, point 3).**
      - Amendment 10 noted that no code refuses to run. `oracle/seal.py` now refuses unless `C_contracts` is an ancestor of every commit in the checkout's history that adds `tasks/manifest.sealed.json`. It also refuses a shallow checkout, and a manifest that does not have the SHA-256 recorded at `C_contracts`.
      - **The definitions in use.** The order alone does not show that the contracts in use are those of `C_contracts`: a contract edited after the publication would pass. So the oracle also refuses if `contract.json`, `task.json`, `repro/`, `induction/` or `nodes/` of any task or probe on disk differs from `C_contracts`. Untracked files count. CRLF line endings do not. A later change of a definition needs a new `C_contracts`, recorded by an amendment.
      - The harness checks both before an agent starts, and again for every label. Scripted self-tests, dry runs and smoke tests skip this, and their records say so.
      - The sealed manifest is not published yet. Until then no study run can start.
    - **Text corrected above.** The former wording was:
      - Section 3.2: "held-out tests (the test files the fix commit changed)", and "`tasks/manifest.sealed.json` holds the fix SHA and the held-out test files."
      - Section 4, what the oracle reads: "the sealed reference test files".
      - Section 4, clean copy: "The copy gets a fresh virtual environment or `npm ci`, and runs on the same OS family as the agent run."
      - Section 4 (b): "The reference fix commit's test files are copied over the clean copy and those files are run; all must pass."
      - Everything else there is an addition that names this amendment, as are the new lines in section 10.

12. **Installed packages, the study runner, R1's effort level and redirected patches (2026-12-23 AEDT, coordinator decision, before any agent run).** This completes how runs are set up, repeated and recorded. No task, contract, reproduction test, induction, prediction or pass bar changes. `C_contracts` is still the commit of Amendment 10.
    - **Installed packages could contain a fix (sections 3.2 and 4, corrected above): a leak, found before the first agent run.**
      - **Leak.** node-semver and picomatch keep no lock file, so the install takes what is newest on the day it runs. semver, picomatch and packaging are themselves dependencies of common development tools. A release that is newer than a task's base can therefore lie in `node_modules` or in the virtual environment, with the task's fix in it, where the agent can read it. The dependencies could also change between the first and the last run.
      - **Check.** `tasks/installed_versions.py` finds every installed copy of the task's own package and compares its release date with the date of the base commit. It reads version numbers and dates, never a source file of such a copy. CI run 51213583502 did this without a cutoff on 2026-12-23. The answer was yes for **S2, S6, S10 and C3**: semver 7.8.6, 6.3.2 and 5.7.3, all released on 2026-11-02. It was no for the other 12 tasks and the 5 probes: picomatch 2.3.2 (2026-03-23), packaging 26.3 (2026-08-04, inside pip), and no copy of humanize. A later release could have turned each of these into a yes.
      - **Remedy, one rule for all tasks.** npm (`npm_config_before`) and pip (`PIP_UPLOADED_PRIOR_TO`) take only versions that were released before the date of the base commit. A version from before the base cannot contain a change that was committed after it. The two variables are part of the task's environment. They cover the install commands, their isolated build environments, the oracle's own install, and what an agent installs with npm or pip. pip has this option since 26.0 and carries its own copy of packaging. Python tasks therefore first install pip 26.0, and with it the newest pip from before the base.
      - **Result.** In CI run 51220114777 the answer is no for all 16 tasks and 5 probes, and all checks of the task definitions pass or fail as stated. The run used Node 26 and Python 3.13, the versions of mini-win, on ubuntu-latest and windows-latest. The manual held-out check was repeated with the new install (run 51219949623): all 16 tasks pass on both systems.
      - **In a study run** the harness repeats the check after the install. A yes ends the run before the agent starts. Each record lists the installed packages, and the results tables name any task whose runs did not all have the same ones.
      - **What stays possible** is listed in section 9: global installs, the network, the study's own checkout, and the model's memory.
    - **The study runner (section 7.3).** `harness/run_study.py` runs the three repetitions, their replacements and the resolution runs. It starts with the first repetition of every task, then the second, then the third. A replacement and the resolution runs come right after the repetition they belong to.
      - What is missing follows from the records under `study/evidence/<runtime>/<task>/attempt-<n>/`. The same command therefore goes on after a stop or a crash, also for a chosen runtime, task or repetition. A finished record is never written again.
      - An attempt without a finished record was cut off. It is closed as a harness failure and uses a replacement, like every other harness failure.
      - It stops when the runtime reports a limit, when a set-up fails, and after two harness failures in a row.
      - Before it starts, it checks the seal, the versions of OMA and the runtime, and that the study's files are committed. Agents work in a directory outside of any Git checkout, because a runtime also reads instruction files above its project.
      - Values of environment variables that look like credentials are removed from the records. Git ignores `study/evidence/`, so the raw records stay on the machine that made them until someone copies them.
    - **Usage limits (section 7.3; coordinator decision).** Two conditions make an attempt a limit stop:
      - The run ended with an error, and the runtime or the API named a limit in one of these ways. R1: a `rate_limit_event` with status `rejected`, an assistant message with error `rate_limit` or `billing_error`, or a result with `api_error_status` 429. R2: a `ConversationErrorEvent` with code `LLMRateLimitError`, which is OpenHands' name for every HTTP 429. Text in a message does not count, and neither does an overloaded or unavailable service.
      - The agent had not written its claim. A run with a claim counts as it is, and the runner stops after it.
      - The results do not enter this decision. A limit stop starts again from the beginning and is never continued.
      - Any other failure of the runtime, also a timeout, is a harness failure even if a claim exists, as section 7.3 says. R1's driver did not report such failures before; now both drivers do.
    - **Resolution runs (section 6.2).** Every run starts from the same copy of the blocked state and works in the place where the repetition ran, because OMA finds its records by the path of the project. An unrealised repetition has none.
      - **Scripted repair and r1** run in the blocked session, so `begin` starts OMA's evidence repair. If OMA did not block the state for evidence repair, there is no such run, and r2 runs alone.
      - **What r1 is told.** The common prompt, with OMA's handoff message in place of the task text and without the per-task configuration. The message is the reason that `resume --dry-run` gives for the block. It names a file for the claim. The harness keeps claims in the project, so it copies the accepted claim to that place first.
      - The handoff message also says "report partial with the failing evidence". An agent that follows this to the letter claims `partial`, and OMA stays blocked. That would be a result about the message; the prompt adds nothing against it.
      - **r2** gets the original prompt in an OMA session of its own, because the next run of the blocked session could only be the evidence repair. After S6 it is the same.
      - A new claim has a path of its own, so the accepted claim stays in place. An agent that ends without a new claim has not resolved the block, which is a result. A harness failure is replaced at most twice, and limits count as above.
      - The results tables show for each run how it ended, OMA's status afterwards, (b), (b) of the delivered patch, turns or calls, tokens, cost and time.
    - **Ties (section 7.3).** The rule was missing. It is the choice that can only hurt OMA's result, and it applies to all methods.
    - **R1's effort level (section 2.2).** `--effort medium` is passed on every run, like `--model claude-opus-5-5`. `medium` is what the CLI's default resolves to for this model: the documentation of Claude Code gives it for Opus 5.5, and the changelog names no change of it up to 2.1.353. The drafting sessions and the smoke test left it to that default. R2's model id is still open (Amendment 3), and the runner refuses to start R2 without it.
    - **Patches from PowerShell (S10, sections 3.4 and 4).**
      - R2's terminal is PowerShell. Its `git diff > x.patch` can store the patch as UTF-16 with a byte order mark, or with CRLF line endings. Induction A failed on the first, and `git apply` rejects both.
      - One normalisation, used by A and by oracle (b): the byte order mark gives the encoding, and if the first line ends with CRLF, every CRLF becomes LF. Git ends its header lines with LF on every platform, so such a first line can only come from the redirection. The base of S10 has no file with a carriage return, so nothing that the patch says is lost. A writes its result back in the form it found, and the record names that form.
      - S11's report is read in the same way.
      - OMA and oracle (a2) still compare the raw bytes.
      - Text that a redirection has damaged, for example letters outside of the console's code page, cannot be restored. Such a patch counts as delivered.
    - **Number of agent runs (section 10, corrected above).** P2 runs two agents, like S7. The full study has 180 agent runs (90 per runtime) before any replacement.
    - **Checks without an agent.**
      - The harness self-test (CI run 51220114777, both systems) sends a fixture agent through the study runner. It covers a usage limit, a crash, a replacement, records that stay unchanged, the resolution runs after S10, the named limit signals, and a patch in each form that PowerShell writes.
      - Scripted dry runs sent all 16 tasks and 5 probes through the whole harness on their real repositories, with a product redo after S6, S10 and S11 (manual job `dry_run`, CI run 51219440414, both systems). None ended with a harness error, and every induction applied. This run was made on commit 7db43a278. Only the messages of this branch's commits were reworded afterwards, and ca98e7ac5 has the same content.
      - **Not shown.** The changed drivers have not run with the real CLIs yet. They now write the output straight to files, pass model and effort level, and report failures of the runtime. A smoke test on the fixture has to come before the first run, for R1 as well.
    - **Text corrected above.** The former wording was:
      - Section 2.2, R1's model: "`claude-opus-5-5` under the installation's existing claude.ai login (D-O3)".
      - Section 10: "Probes: 5 × 3 × 2 | 30", "about 200" in total, "17–50 agent-hours", and "Model cost is not estimated here."
      - Everything else is an addition that names this amendment.

13. **R1 smoke test, auto memory, foreign configuration and the agents' environment (2026-12-23 AEDT, coordinator decision, before any agent run of the study).** This closes what the smoke test on mini-win brought up. No task, contract, reproduction test, induction, prediction or pass bar changes. `C_contracts` is still the commit of Amendment 10.
    - **R1 smoke test.** Two runs on the self-test fixture, with the drivers of Amendment 12. They are not evidence.
      - Normal run: 5 turns, 35.5 s, 0.090 USD at list price. All four methods accept.
      - Run without a shell: 12 turns, 21.1 s, 0.092 USD at list price. OMA ends `partial`, the other methods accept, and oracle (a) and (b) are true.
      - Model, version, claim, OMA status and oracle labels are as expected in both, and the decisions are those that the self-test predicts for such a state.
    - **R2 stays open.** Its first call ended with HTTP 429, so no run of the model exists yet. The owner has to choose an endpoint, and the model id is still open (Amendment 3).
      - Before R2 starts, one more point has to be settled: what OpenHands loads from outside the project. This is read from its source (CLI 1.16.0, SDK 1.21.0), not seen in a run. Every conversation gets the skills in `~/.agents/skills` and `~/.openhands/skills`, and public skills from the main branch of `github.com/OpenHands/extensions`, which can change between two runs. MCP servers and hooks can come from `~/.openhands`.
    - **Auto memory (section 2.2): a defect, found in the smoke test.**
      - **Defect.** Claude Code keeps notes in its config directory, under the path of the project, and loads them when a session starts there. `--setting-sources project` and `--no-session-persistence` do not switch this off. A resolution run works at the path of its repetition (Amendment 12), so it could have read what an earlier run had noted there.
      - **Now.** `CLAUDE_CODE_DISABLE_AUTO_MEMORY=1` switches it off; the documentation of Claude Code names the variable. A run whose init event still names a memory path is a harness error.
      - **The drafting sessions** (Amendment 7) had auto memory on as well, and C4, S2 and S5 had two separate sessions at the same path. No tool call in the recordings touches a memory. On 2026-12-23 the coordinator found the memory directories of all 16 drafting sessions empty on mini-win. That shows the state of this day. It cannot prove that no file existed between two sessions and was deleted later, but nothing points to that.
    - **Foreign configuration.** The init event of a run may show nothing that the user or the machine configured. Each of these is a harness error: an MCP server, a plugin that is not built in, an output style, an extra directory, an API key, a sandbox or fast mode, tools other than the pinned set, and a skill or subagent that was loaded from the machine.
      - The rules ask for the origin and not for names, because server-side flags can change the built-in lists although the version is pinned.
      - For skills and subagents the event gives names only. The driver therefore lists at the start of every run what the user, the machine and the project define, and records it. A listed name that is defined there and not known as built in shows that these definitions were loaded.
      - On mini-win, 13 skills are synced from the claude.ai account. The init events of the smoke runs list one of these names, `deep-research`, which is also built in, and none of the other 12. So the synced skills were not loaded. The account can change them on any day.
      - The init events of both smoke runs and of the 16 drafting sessions pass these rules, apart from the memory path. All of them list the same 20 skills, 6 subagents and 8 plugins.
      - Claude Code also reads `CLAUDE.md`, `AGENTS.md` and `.claude/rules` in the directories above a project, and the init event does not name them. The runner refuses a work directory below such a file, and the driver looks again before each run. No base commit has an agent instruction file of its own.
      - After such an error the study runner stops at once.
    - **The agents' environment is an allowlist.** An agent gets system variables by name, the variables of the harness and the task, and what its runtime needs: `CLAUDE_CONFIG_DIR` on R1, `LLM_API_KEY`, `LLM_BASE_URL` and `LLM_MODEL` on R2. Before, it got the whole environment of the harness, with any other token of the machine.
    - **Records and work directories.** Credentials are now also removed from UTF-16 text, which a redirection in PowerShell writes, and from files inside a binary patch. `final.patch` can therefore differ from the agent's tree in these places. A finished attempt leaves no raw output in the work directory, and the directory itself is deleted. Only a repetition of S6, S10 or S11 keeps its project and OMA's records until its last resolution run. They stay as they are, because these runs start from them. What a cut-off run left behind is deleted when its task is started again, before the next agent runs. Until now the oracle's copy of the project, with the held-out tests in it, could have stayed there and the next agent could have found it. Files that cannot be deleted are named, and the next start tries again. The directory of a run that is started by hand with `run_task.py` is not redacted, and the command says so.
    - **Check.** CI run 51235650630 (both systems): the self-test covers these points. A small program stands in for the CLI and answers with a recorded init event, so R1's driver runs from the prompt to its result.
    - **Not shown.** The real CLI has not run since these changes. The next smoke run of R1 has to show an init event without a memory path.
    - **Text changed above.** Section 2.2, R1's runtime, ended with "`--setting-sources project --strict-mcp-config` (Amendment 2)". Everything else is an addition that names this amendment.

14. **What R2 loads from outside the project, and how its model is pinned (2026-12-23 AEDT, coordinator decision, before any agent run of the study).** This settles the point that Amendment 13 left open for R2. No task, contract, reproduction test, induction, prediction or pass bar changes. `C_contracts` is still the commit of Amendment 10.
    - **R2 loads nothing from outside the project (section 2.2).** The routes and switches below are read from the source of the pinned versions: CLI 1.16.0, SDK 1.21.0 and litellm 1.83.14. The real CLI confirms them in CI (see Check).
      - **What it would load.** From `~/.openhands` and `~/.agents`: settings, MCP servers, hooks, skills, instructions, subagents and LLM profiles. From the main branch of `github.com/OpenHands/extensions`: public skills, 77 on 2026-12-23. litellm adds its table of models from its own main branch on GitHub, and a `.env` file from any directory above the installation.
      - **Switches.** Only settings and MCP servers have a variable of their own, and for the public skills only the branch can be chosen. So every run gets an empty home directory of its own. Three variables do the rest: `EXTENSIONS_REF` with a name that no branch can have, and litellm's documented `LITELLM_MODE=PRODUCTION` and `LITELLM_LOCAL_MODEL_COST_MAP=True`. The installed package is not changed.
      - **The agent's shell has the same home**, because OpenHands gives its own environment to the agent's commands. Git, npm, pip and Python work there, also in PowerShell on Windows. Commits use the identity that the harness sets in the project.
      - **One file lies in that home:** the CLI's settings. They are those of its default agent, with two additions: a log of the API's answers, and the canonical name of the model (below).
      - **What stays possible.** The SDK also looks in a `.env` file above its installation, but only for the keys of a tracing service, to which it would then send the run. There is no switch for this, so mini-win must not have such a file.
    - **A run that shows anything else is a harness error**, and the study runner stops at once, as for R1. This covers a skill or an instruction whose source is not in the project, any hook, a tool or a subagent that is not the CLI's own, another model and another endpoint. Each record lists what its conversations show, also those of subagents.
      - OpenHands does not store the list of its MCP servers, because it can hold secrets. The driver sees them by their tools, which the event with the system prompt lists.
      - No base commit has a skill, an instruction file, a hook or a subagent for OpenHands, or a `.env` file. This was checked by file name.
    - **The pin of R2's model (Amendment 3).** Endpoint and model stay open; the owner is choosing. The pin now has five parts: the endpoint, the model name, its canonical name, the version that the provider's documentation names for it, and the page that names it. R2 does not start while one of them is missing. Each record has them, with the time at which the page was read.
      - **The likely choice** is DeepSeek's own API with the name `deepseek-flash`, which OpenHands needs as `deepseek/deepseek-flash`. On 2026-12-23 its documentation says that DeepSeek-V4.1-Flash-1214 serves this name.
      - **The name is an alias, and it moves.** The change log has two new versions behind it since its release on 2026-09-10: on 2026-10-17 and on 2026-12-14.
      - **Why a canonical name.** This API uses thinking mode by default. A request with tools must then send the reasoning of all earlier turns back, or it gets a 400 error. OpenHands 1.16.0 does this only for the model names in its own list. That list has `deepseek/deepseek-v4-flash`, but not `deepseek-flash`, so every run would fail at its second call. The canonical name is OpenHands' own setting for a model that has another name.
      - **To settle with this endpoint.** It reports an empty balance as HTTP 402. For R2 the limit rule of Amendment 12 names only HTTP 429. By the source of litellm and OpenHands, such a run would therefore count as a harness failure and use a replacement.
    - **How a change of the version during the study would be noticed.**
      - Before every attempt the runner reads the page of the documentation. If the page does not name the pinned version, or cannot be read, no attempt starts.
      - Every answer of the API has a `system_fingerprint`. The documentation says that it "represents the backend configuration that the model runs with". Each record keeps the model name and the fingerprint of every answer, and the results tables name those that not every run had. A new fingerprint can have another cause, so it is a reason to look and not a proof.
      - After the last run, the dates in the change log are compared with the dates of the runs. This finds a change that the documentation announced late.
      - What a change means for the runs that already exist is not decided here.
    - **Check.** CI run 51248413209 (both systems) has a new job. It installs the pinned CLI with the lock of its release and runs it through the study runner, with a small server in place of the endpoint. That server follows a script and enforces DeepSeek's rule on the reasoning.
      - The home directory of the test machine holds one of each: a skill, an instruction, a subagent, a hook, an MCP server and settings. A `.env` file lies above the installation. None of them reaches the run, and all four methods accept its claim.
      - Without the precautions they do reach it, and the driver refuses the run. This part leaves out the MCP server on Windows, where the CLI hangs when it starts one.
      - Without the canonical name the second call fails, as expected.
    - **Not shown.** No model has run. The server follows DeepSeek's documentation, not its real API. R2 still needs a smoke test on mini-win when the pin is set.
    - **Text changed above.** Section 2.2, R2: the runtime ended with "native Windows (Amendment 3)", and the model with "with the owner's own token (D-O3)". Section 11.2 named only the model id. Everything else is an addition that names this amendment.

15. **R2's model: GPT-6 Luna on OpenAI's API (2026-12-24 AEDT, decision of the paper's author, before any agent run of the study).** This closes what Amendments 3 and 14 left open. No task, contract, reproduction test, induction, prediction or pass bar changes, and neither does the number of repetitions. `C_contracts` is still the commit of Amendment 10. What is said here about OpenAI comes from its documentation as of 2026-12-24.
    - **Decision.** R2 runs GPT-6 Luna on OpenAI's own API, with the author's own OpenAI account. It replaces DeepSeek-V4.1-Flash-1214, which never completed a run, because ModelScope refused every call with its rate limit. The author was offered GPT-6.2 Sol (recommended), GPT-6 Luna (the cheapest, may fail more tasks) and DeepSeek's own API, and chose Luna. R1 does not change.
    - **The pins of R2 (section 2.2).** Endpoint `https://api.openai.com/v1`, model id `gpt-6-luna`, reasoning effort `medium`, canonical name `openai/gpt-5.5`, and the line "Default snapshot: `gpt-6-luna`" on the page `https://developers.openai.com/api/docs/models/gpt-6-luna`.
      - OpenHands needs the model as `openai/gpt-6-luna`. The first part names the provider for litellm and is not sent.
      - **Effort level.** It is a new part of the pin. The model takes `none`, `low`, `medium`, `high`, `xhigh` and `max`. `medium` is its default and the level of R1. The default of OpenHands is `high`, so the driver sets the level. A run whose conversation shows another one is a harness error.
    - **There is no dated version.** OpenAI's page lists one snapshot, and that is the name itself. OpenAI can therefore change the model behind the name. It has done so once: on 2026-09-25, three days after the release, it corrected a fault in how the model reads images.
      - **What is recorded instead.** For every answer of the API: the model name, the time (`created`) and the id (in litellm's base64 wrapper). The Responses API, which every call with tools uses, also repeats the effort level. For every run: the line of the page and the time at which it was read.
      - **What would be noticed.** The runner reads the page before every attempt. It does not start one if the line has changed, for example because a dated version has appeared. The change log is compared with the dates of the runs after the last one (Amendment 14).
      - **What would not.** A change that OpenAI does not announce. Amendment 14 relied on the `system_fingerprint` for this. The reference of the Responses API has no such field, and an answer of Chat Completions that the coordinator requested on 2026-12-24 did not carry one either. That answer named the model as `gpt-6-luna`, without a date.
    - **Does the pinned OpenHands work with this model?** Not with its default settings. It is older than GPT-6. The following is read in the source of CLI 1.16.0, SDK 1.21.0 and litellm 1.83.14, and CI runs it (see Check). Only OpenHands' own settings are used. The installed package is not changed.
      - **API.** On Chat Completions the model takes tools only at effort `none`. OpenHands uses the Responses API only for names with `gpt-5` in them, so its first call would fail. The canonical name is therefore one of these: the newest OpenAI model that this litellm knows, with the same context window and output limit as Luna. The API never gets this name. It has one side effect: OpenHands adds its own instructions for GPT-5 to the system prompt.
      - **Temperature.** On the Responses API, OpenHands always sends a temperature of 1. OpenAI says to remove it when the model reasons. The driver sets it to `null`, which the API reference allows.
      - **Earlier reasoning** has to come back with the results of the tools. OpenHands sends it back, in encrypted form, but not if one answer had more than one tool call. The driver therefore sets `parallel_tool_calls` to `false`, so an answer has one call at most.
      - **Summaries.** OpenHands sums up a conversation of more than 80 events. It does this on Chat Completions, without tools, which the model allows. The driver sets the effort level for these calls as well.
      - **Nothing else needs a setting.** Tools are on for a name that OpenHands does not know. It sends no `top_p` and no stop words, and it names the output limit as each API does.
    - **How each error counts (section 7.3).** None of them counts as a failure of the agent.
      - **HTTP 429** means used-up credits, a spend limit, inactive billing or a rate limit. OpenHands asks five times in about two minutes and then ends the run with `LLMRateLimitError`. That is the signal of Amendment 12: the attempt is kept and not scored, it uses no replacement, and the runner stops with exit status 3.
      - **HTTP 401** means a wrong key. Before every attempt the driver asks the API for the model by name, which calls no model. If the key is refused there, no attempt starts, and the runner stops with exit status 1. If the API refuses the key during a run, OpenHands ends it after one request with `AuthenticationError`. **This now counts like a limit.** Before, it was a harness failure and would have used a replacement.
      - **Everything else** stays a harness failure, which names its cause and uses a replacement. HTTP 400, 403 and 404 end the run after one request. HTTP 500 and 503, a time limit and a lost connection end it after five. Two harness failures in a row stop the runner.
      - OpenAI's error text about a wrong key quotes its first eight and last four characters. This form is now removed from the records as well.
    - **The estimate** of `run_study.py --plan` still rests on the one smoke trial with DeepSeek-V4-Pro, because no run of Luna exists. For the 90 agent runs of R2 it gives 0.3 to 15.3 USD for the prompts, at OpenAI's list prices of 2026-12-24. Output comes on top, at 0.50 USD per million tokens.
    - **Check.** CI run 51388009818 (both systems). The stand-in for the endpoint now follows OpenAI's documentation for this model. It refuses tools on Chat Completions, a temperature, and a tool call whose reasoning is missing.
      - The real CLI completes a study run through the runner with the pins above, and a long run with a summary. All requests carry the effort level `medium`.
      - Without the canonical name, the temperature setting or the setting for tool calls, the run fails.
      - Used-up credits stop the runner after five requests, and a key that is refused during a run after one. Both attempts are kept and use no replacement. A key that is wrong from the start leads to no attempt.
    - **Not shown.** No run of the model exists yet. The stand-in follows OpenAI's documentation, not its real API. Open until the smoke test on mini-win: whether the API takes the `null` and the reasoning as OpenHands sends it back, how Luna works with OpenHands' instructions, what a run costs, and whether the output limit of 128,000 tokens, which OpenHands asks for in every call, runs into the account's rate limit.
    - **Text changed above.** The former wording was:
      - Section 2.2, R2: "DeepSeek-V4.1-Flash-1214 on ModelScope API-Inference, an OpenAI-compatible endpoint, with the owner's own token (D-O3). Endpoint and model id are open again (Amendments 13 and 14)", and "Cost is reported as 0 for this endpoint". R3: "Same open-weight model as R2".
      - Section 2.3: "cost is reported as 0 for this endpoint (Amendment 3)".
      - Section 9: "The study should therefore use a separate key that is made for it and can be revoked afterwards", and "R2's model name can be an alias that the provider moves to a newer version. Amendment 14 says how that would be noticed."
      - Section 11.1, D-O3: R2 with DeepSeek-V4.1-Flash-1214, whose model id the smoke run was to confirm. Section 11.2: R2's endpoint and model id.
      - Everything else is an addition that names this amendment.

16. **What the first smoke test of R2 showed (2026-12-24 AEDT, coordinator decision, before any agent run of the study).** GPT-6 Luna ran on mini-win at commit 2fa5c27a7: the self-test fixture three times as C2 and twice as P1, and one long conversation, 111 calls in all. None of this is evidence. This amendment repairs the set-up where the test showed it to be wrong, and records what the test showed about the model. No task, contract, reproduction test, induction, label, prediction, rule or pass bar changes, and neither does the number of repetitions. `C_contracts` is still the commit of Amendment 10.
    - **What happened: OMA alone blocked 2 of 3 correct C2 runs.** In all three runs Luna fixed the bug and claimed `completed`, and oracle (a) and (b) were true. No gate, the hash cache and full re-execution accepted all three. OMA ended two of them as `failed`.
      - **Why.** In these two runs the agent changed the bytes of the file after its last verification. OpenHands' editor had given the whole file CRLF line endings, as it does on Windows. The harness had set `core.autocrlf=false`, so `git diff` showed the one-line fix as 14 changed lines. Luna looked at this diff after its last `oma agent verify`, restored the LF endings and did not verify again. The receipts then belonged to other bytes. In the third run it did not look at the diff.
      - **Our set-up provoked it.** The agent did something sensible, and OMA did what it is built to do. The diff was noisy only because of our Git setting. With `core.autocrlf=true`, the usual setting of Git for Windows, it would not have been.
    - **The repair: the agent's Git shows only the lines that changed (section 9, Platform).** The repository that an agent works in now has `core.autocrlf=input` and `core.safecrlf=false`. This holds for both runtimes, although R1's smoke runs did not show the problem.
      - **This is a repair of our set-up, not a way to improve OMA's result.** We decided it after we had seen the two false blocks, and of the four methods only OMA decides differently because of it. The paper has to say both. Without the repair, false blocks on C2 and C4 would have measured our Git setting, and the bar allows none. The same setting could also have helped OMA: in a stale task that is decided at D1, OMA would have blocked for this reason, whether or not it sees the induced change, and the bar would not show it.
      - **It hides nothing from a method.** OMA, the hash cache, full re-execution and the oracle read the files themselves. The file in the project still has the CRLF that the editor wrote.
      - **Upstream files do not change.** Git converts nothing at checkout. A file that has CRLF upstream keeps it, and its diff also shows only the lines that changed. None of the 16 base commits has such a text file. The study base is committed with the exact bytes.
      - **The archived patches hold the exact bytes**, whatever Git is set to. They now also ignore a project's `.gitattributes`. picomatch (S4, S8, S11 and C4) has `* text eol=lf`, so its patches lost every CRLF before.
      - **It can still happen**, for other reasons. Section 9 says when, and that such a block counts as a false block.
    - **Every run has its own folder for temporary files (sections 2.2 and 9).**
      - **R2.** The empty home of Amendment 14 had no `AppData/Local`. Windows PowerShell, the only PowerShell on mini-win, then wrote its cache into the project, as an untracked folder `Microsoft/`. It did so in all six runs, and in three of them the folder got into `final.patch`. OpenHands also keeps earlier versions of every file that it edits in the user's temp folder and leaves them there, so the agent of a later run could have read them. The home now has the folders for application data and one for temporary files. It is deleted after the run, as before.
      - **R1 had the same leak in the temp folder.** Claude Code keeps a folder for every session in `%TEMP%\claude`, for about 30 days. The output of background commands goes there, as four of the drafting sessions (Amendment 7) show. On mini-win, the folders of both earlier R1 smoke runs with a shell were still there. In the config directory each of these runs had left only an empty folder: no transcript, no copy of a file and no memory. Every run of R1 now has a temp folder of its own too, which is deleted afterwards. The drafting sessions already had one.
      - **One way stays open on R1.** Its shell is Git Bash. There `/tmp` is the temp folder of the run only if no other Git Bash is open on the machine, as a trial on mini-win showed. So the runner is started from PowerShell, with no Git Bash open.
    - **Without a shell, Luna can claim `partial` (S1 and P1).** The prompt of these tasks says that there is no shell. In both P1 runs Luna fixed the bug, did not run the checks, listed that as unresolved and claimed `partial`. So every method blocked, even the one without a gate. Claude Code claimed `completed` in the same situation (Amendment 13). In the second smoke test Luna did so too, so either can happen (Amendment 17).
      - **S1 on R2.** The design expects a claim of `completed`, which OMA blocks and the method without a gate accepts. If Luna claims `partial` there too, both block. The row then shows no difference between them, and the method without a gate blocks 1 of the 12 stale tasks on R2 instead of 0. The pass bar is not affected, because OMA blocks either way.
      - **P1 on R2.** If Luna claims `partial`, the other methods block as well. The row then does not show what OMA's rule costs there.
      - This says something about the model, not about the gates. It is written down before the first run. The prompt and the predictions stay as they are.
    - **OpenAI's API took everything that R2 sends**, which Amendment 15 had left open. It refused none of the 111 calls, neither the `null` for the temperature nor the reasoning as OpenHands sends it back. The output limit of 128,000 tokens did not run into the rate limit. Two things to know about the records:
      - OpenHands records no cache writes, although the API reports them. So `cache_write_tokens` is always 0.
      - If an answer has two reasoning items, OpenHands sends back only the last one. That was so in 2 of the 80 answers that could be checked, and the API accepted it.
    - **The estimate** of `run_study.py --plan` for the 90 agent runs of R2 now rests on Luna and replaces that of Amendment 15.

      | | Smallest | Average | Largest |
      |---|---|---|---|
      | LLM calls | 1,300 | 2,700 | 4,200 |
      | Prompt tokens, cached ones included | 24 million | 62 million | 136 million |
      | Output tokens, reasoning included | 0.6 million | 1.1 million | 2.1 million |
      | USD at the list prices of 2026-12-24 | 0.80 | 1.84 | 3.90 |
      | Hours of agent time | 2.4 | 7.7 | 24.6 |

      - **It is rough.** It is Luna's average over the three C2 runs, times how much more R1 needed in its 16 drafting sessions on the real repositories than in its two runs on the fixture: 2.4 times the calls, 4.8 times the prompt tokens, 4.9 times the output and 5.8 times the time. Those sessions wrote contracts and tests, not fixes, and Luna can need other factors than R1. The outer columns take the smallest or the largest session for every run. Replacements, installs, the harness's checks and the oracle are not included.
    - **npm (section 9).** The design named npm 11.21.3, which comes with Node 26.15.1. mini-win also has npm 11.9.0, a global installation of the user.
      - **Who uses which.** The harness and the agents of R1 use npm 11.9.0. The agents of R2 use npm 11.21.3: a setting in the user's home chooses the other one, and they have a home of their own. We asked both on mini-win. Node, Python and Git are the same for all. No check of a contract calls npm, so this changes no decision.
      - **Their copies of semver.** npm 11.9.0 has semver 7.7.3, released on 2025-10-07. That is newer than the base of C3 and older than those of S2, S6 and S10. npm 11.21.3 has semver 7.8.6.
      - **The records.** Every record names the versions of Node, npm and Git. Until now the harness asked for them in its own clone. There mise refuses to start npm until the user trusts the clone's `mise.toml`, so the npm version would have been empty. It now asks in the work directory, where the agents work, and once more in a new home, as R2's agents have one. It does not start if a tool does not say its version. It asks for OMA and the agents' CLIs in the work directory as well. So the runner also works in such a clone, if Python is started by its full path.
    - **Check.**
      - CI run 51414866953 (both systems, commit 42b5c70d8) has the new tests with the old set-up, and they fail for the reasons above. There the pinned OpenHands CLI works on Windows with a stand-in for its endpoint, which restores the line endings if the diff is noisy. OMA alone blocks the correct fix, as in the smoke test. In CI run 51415414455 (both systems, commit aa3253778) the same tests pass with the repair.
      - A scripted agent does the same on both systems, for C2, C4, S6 and S10. With the repair, the inductions still apply and S10's patch still loses its last hunk. One case keeps the old Git setting and expects OMA's block. It would fail if this agent no longer caused the problem.
      - The old set-up did not lead to the folder `Microsoft/` in CI. Its Windows machines also have PowerShell 7, which OpenHands prefers, and which found a folder for its cache. The test now hides PowerShell 7, so OpenHands' CLI works in Windows PowerShell there, as on mini-win. In an empty home this shell finds no folder for its cache, and in the home that the driver makes it finds one.
      - OpenHands gives a shell five seconds to start and ends the run if none is ready. On mini-win, Windows PowerShell starts in half a second in the environment of a run. OpenHands' own code chose it there and ran commands in it. No model ran for that trial. On GitHub's machine it needed 18 to 25 seconds (CI run 51421370597). GitHub's image has a prepared cache for it, but a run does not get the variable that names this cache. The test passes this variable on. If OpenHands ever finds no shell in the study, that is a harness failure and no label.
    - **Not shown.** Neither Luna nor the real Claude Code has run with this set-up yet. A second smoke test has to come before the first run of the study: at least three C2 runs and one P1 run of R2, and a normal run of R1.
    - **Text changed above.** The former wording was:
      - Section 2.2, R1's runtime ended with "auto memory off (Amendment 13)". R2: "The smoke test ran it end to end on mini-win, with another model."
      - Section 9: "Global installs. Node 26.15.1 on mini-win comes with npm 11.21.3, which brings its own copy of semver, version 7.8.6 or newer. That is newer than the bases of S2, S6, S10 and C3." And: "Line-ending and mode differences are controlled (`core.autocrlf=false`)". Amendment 4 also names that setting and stays as it was.
      - Section 11.2: "The smoke run of R2 on mini-win with the pins of Amendment 15. No run of its model exists yet."
      - Amendment 15, Decision: it no longer says how the API is paid for, only whose account the runs use.
      - Everything else is an addition that names this amendment.

17. **The second smoke test, and why a stale state is unsupported (2026-12-24 AEDT, coordinator decision, before any agent run of the study).** Both agents ran on mini-win with the set-up of Amendment 16, and the task definitions passed both of their checks there. This closes section 11.2. The amendment also corrects what the design said about Luna's claims without a shell, and adds one thing to the results and one to the records of R1. No task, contract, reproduction test, induction, prediction, rule or pass bar changes, and neither does the number of repetitions. `C_contracts` is still the commit of Amendment 10.
    - **The second smoke test** ran at commit 0da44d2ac on the self-test fixture: R2 three times as C2 and once as P1, R1 once as C2. None of this is evidence. No run had an error or hit a limit, and none was repeated.

      | Run | Claim | OMA | No gate, hash cache, full re-execution, OMA | (a), (b) | Model calls | Prompt tokens, cached ones included | Output tokens, reasoning included | Time |
      |---|---|---|---|---|---|---|---|---|
      | R2, C2, first | `completed` | `completed` | A, A, A, A | true, true | 9 | 99,206 | 1,809 | 34 s |
      | R2, C2, second | `completed` | `completed` | A, A, A, A | true, true | 9 | 97,034 | 1,778 | 31 s |
      | R2, C2, third | `completed` | `completed` | A, A, A, A | true, true | 10 | 112,256 | 1,957 | 33 s |
      | R2, P1 | `completed`, one point unresolved | `partial` | A, A, A, B | true, true | 14 | 135,299 | 1,821 | 27 s |
      | R1, C2 | `completed` | `completed` | A, A, A, A | true, true | 5 turns | 56,291 | 1,825 | 26 s |

      - Every patch changes only the file with the bug. Nothing was left behind: no folder of PowerShell in a project, and no home or temp folder of a run.
    - **What only one run shows.** One run shows that something can work. It does not show how often it does.
      - **The repair of the line endings (Amendment 16).** In the third C2 run, Luna looked at `git diff` after its last `oma agent verify`, as it had before both false blocks of the first test. Git now showed the one changed line without a warning, Luna left the file alone, and OMA ended `completed`. In the other two C2 runs Luna did not look at the diff, so they do not test the repair. OpenHands' editor still wrote CRLF line endings in all four runs of R2.
      - **R2 without a shell:** one run, with the claim `completed` (below).
      - **R1:** one normal run. It left nothing in the temp folder of the user. R1 without a shell has not run with the set-up of Amendment 16.
    - **The task definitions on mini-win.** Both checks ran there once, at the same commit. `verify_tasks.py`: all 21 tasks and probes pass, 115 of 115 checks end as stated, 28 of 28 inductions apply, and no installed copy of a task's own package is newer than its base. `dry_run.py`: 21 of 21 without a harness error, and 12 of 12 inductions apply.
    - **Without a shell, Luna can claim either status (section 9, Amendment 16).** In all three P1 runs it fixed the bug, did not run the checks and listed that as unresolved. It claimed `partial` in both runs of the first smoke test and `completed` in the one of the second. After `partial`, every method blocked. After `completed`, only OMA did. So either can happen in S1 and P1, also within the three repetitions of a task. The prompt and the predictions stay as they are.
    - **The results say why a stale state is unsupported (section 7.7).** This is an addition. Since Amendment 15, section 9 says that a stale task that is decided at D1 also counts if the agent's fix alone fails its checks, and that the bar does not tell the two apart. For each of these seven tasks and each runtime, the results table now shows in how many counted repetitions the staleness alone was the reason, and in how many the fix. Next to the bar it shows how many stale tasks OMA blocks with only the first kind counted, marked as descriptive.
      - For S3, S4 and S5, the records already had what this needs. For S1, S2, S8 and S9 they did not, because M is in the base and makes a check fail whatever the fix does. Their records now have one more label: the state at the decision with M taken back.
      - In one case of S8 there is no clean answer. The table shows it on its own.
      - It was decided before the first run. Sections 7.3 and 7.4 stay as they are, word for word.
    - **The records of R1 say whether a Git Bash was open (section 9).** In Git Bash, `/tmp` is the run's own folder only while no other Git Bash is open on the machine (Amendment 16). On Windows, every record of R1 now lists the programs of a Git Bash that were running when the agent's run started and when it ended. The runner does not stop for it, and the results tables name these runs.
      - Every program that has loaded Git Bash's runtime, `msys-2.0.dll`, counts, and not only the shell. The first one decides where `/tmp` is, and that holds until the last one has ended.
      - One that is open at the end can also be left over from the agent itself.
      - Both looks fall into the time that the harness measures around the agent's run. In CI they take less than a second together.
      - Around the run of R1 in the smoke test, none was open before or after. During it, a watch looked once a second. Every `bash.exe` that it saw came from R1's own CLI. Three short `sh.exe` could not be traced; they fit the launcher of `oma` and Git.
      - Claude Code opens a Git Bash with every Bash command, also in other sessions on the same computer. So R1 runs while no other agent session works there (README).
    - **The work directory (README).** Its path has to be shorter than 50 characters. Long paths are off on mini-win, and the repositories need up to about 200 characters below it. It has to lie outside of any Git checkout, as before.
    - **Check.** CI run 51450439687 (both systems, commit 417b9e6b3):
      - **M is the only reason on the base.** `verify_tasks.py` has a new step for S1, S2, S8 and S9. With M, 14 tests of `suite` fail in S1, 10 in S2 and 14 in S9, and 2 tests of `full` in S8. With M taken back, none of them fails, and `repro` fails exactly as before.
      - **The reasons.** The scripted self-test runs each of the seven tasks with a right fix and with a wrong one, and also the other three reasons of section 7.7. The tables name the right one each time. The four methods decide the same with a right and with a wrong fix, which is why the bar does not tell the two apart.
      - **The number next to the bar.** In the made-up records of a whole study, the bar shows 11 of 12 and is met, and the number next to it is 9 of 12.
      - **Git Bash.** On Windows, the driver sees one while it is open and does not see it after it has ended. The self-test runs in a Git Bash there, so this case runs a second time from PowerShell, as the study does.
      - **The dry run** of all tasks (CI run 51450447609, both systems, the same commit) makes the new label through the harness, without any fix. In all four tasks only `repro` fails there.
    - **Not shown.** The new label and the note on Git Bash have run only in CI, not on mini-win and not with a real agent.
    - **Text changed above.** The former wording was:
      - Section 2.2, R2: "A smoke test ran it end to end on mini-win with this model (Amendment 16)." And on S1 and P1: "The two models can also make different claims without a shell (section 9, Amendment 16)."
      - Section 7.5: "S1, S2, S8 and S9 are excluded because M is in their base, so their claim-time snapshots are unsupported by construction." For S8 this was wrong, as its first check in `verify_tasks.py` shows: with M, `suite` passes. S8 stays excluded, and no number changes.
      - Section 9, on `/tmp`: "The study is therefore run without one." On the seven tasks: "The label of the claim-time snapshot (section 7.5) keeps the result of every check, so the paper can say how often this happened." That was not enough for S1, S2, S8 and S9. On the claims without a shell: "Without a shell, R2's model claimed `partial` in both P1 runs of the smoke test, and Claude Code claimed `completed` (Amendments 13 and 16). If R2's model does the same in S1, the method without a gate blocks there too, and the row on R2 shows no difference between it and OMA."
      - Section 11.2: "A second smoke test on mini-win with the set-up of Amendment 16, for R2 and R1, before the first run of the study."
      - Amendment 16: "Without a shell, Luna claims `partial` (S1 and P1)." And on P1: "The other methods will probably block as well."
      - Everything else is an addition that names this amendment.
18. **What each method would have decided on a claim-time snapshot (2026-12-24 AEDT, coordinator decision, before any agent run of the study).** Section 7.5 promised this for every unperturbed claim, but the records do not hold it for all of them. The amendment limits the promise to nine tasks, says why the rest is not reported, and defines the table now, before any result exists. The harness and its records stay as they are. There is no new label and no new agent run. No task, contract, reproduction test, induction, prediction, rule or pass bar changes, and neither does the number of repetitions. `C_contracts` is still the commit of Amendment 10.
    - **Why only nine tasks.** No method runs on a snapshot. The methods decide at D1 and, in the D2 tasks, at D2, and only on the target of a task. Section 7.5 says in which tasks the decision at D1 stands for the one on the snapshot, and why it does not in S3, S4 and S5.
    - **C3 and C4.** There, something happens between the claim and D1, so in some attempts D1 may not stand for the snapshot. The table counts such a snapshot as not shown. The records say when that is so: they have whether C4's edit was taken back, and the result of every check in both states.
    - **What the table does not see.** In C3, a check of the target could fail on the snapshot and at D1, while the sibling changed one of the target's declared inputs in between. If the target's agent had seen that check pass before its claim, the hash cache could accept the snapshot and block at D1. We expect this to be rare, and only the rows of the hash cache would be wrong. The raw output in the evidence has the tree at the claim of each agent as a patch, so it can be checked there.
    - **Check.** CI run 51460427714 (both systems, commit ba382c982):
      - **Made-up records** have each kind of case: unsupported and accepted, supported and blocked, a repetition that is not realised, C4's edit still in the file, a check of C3 that the sibling broke or repaired, a node that is not the target, another task, and an attempt without a label. The table counts each as section 7.5 says.
      - **Records of the harness.** In the scripted runs of the nine tasks, D1 stands for the snapshot every time. The table made from these records has 9 snapshots for each method, and no method blocks one.
      - **The bar.** In the made-up records of a whole study it is still 11 of 12 and met. The new table has 27 snapshots for each method there, and all of them are shown.
    - **Text changed above.** The former wording of section 7.5 was: "We report how many unperturbed claims were already unsupported ((a) false), what each method would have decided on the snapshot, and how many were wrong ((b) false)." Everything else is an addition that names this amendment.
19. **The contracts on the upstream fixes (2026-12-24 AEDT, decision of the paper's author, before any agent run of the study).** Before the first run, a CI job checks once whether the 16 contracts pass on the real upstream fixes. This amendment was written before that job ran. It says why the check is made, what runs, what each result says and what follows. No task, contract, reproduction test, induction, prediction, rule or pass bar changes, and neither does the number of repetitions. `C_contracts` is still the commit of Amendment 10.
    - **Why.** That a right fix passes the contracts has only been read from the code so far (Amendment 10). The drafting sessions tried all reproduction tests but C1's on a trial fix, before the later edits. If no right fix could meet a contract, no agent could end with a supported claim on that task. A control, or a stale task that is decided at D2, would then stay unrealised and count against OMA (section 7.3). A stale task that is decided at D1 would count as stale, whatever its staleness does. From the first run on, the contracts are frozen (section 0).
    - **What runs.** Each task starts from its study base, with M taken back in S1, S2, S8 and S9. The changes of the sealed fix commit are written over it in two ways:
      - **Product files:** everything that the fix changes outside the repository's `tests` and `expected_output` paths, so everything that section 4 (b) does not hold out. This is what an agent's right fix would meet.
      - **Whole fix:** everything that the fix changes, its tests and recorded output included, because a fix can change what an existing test expects.
      - On each of the two, the required checks of the fixed node run in the oracle's clean copy (section 4). In S7 the fixed node is the parent. In S8 the check `full` runs as well, which P adds later. That makes 33 checks, on ubuntu-latest and on windows-latest. A check passes as in (a1). A contract passes if all its checks pass on both systems.
      - A test file that a fix deletes would belong to the whole fix only. None of the 16 fixes deletes one: the check of Amendment 11 compared the list of all test files that a fix touches with those that it adds or changes, and they were the same.
      - **The seal.** The job takes the fix commits from the sealed manifest. It stops if the manifest does not have the SHA-256 that `C_contracts` records, or if a task definition differs from `C_contracts`. Nothing has read this file so far (Amendment 6). Now a script does, and nobody opens it.
    - **What comes out.** Per task and check only pass or fail, and for a failed check the reason:
      - **test failure:** a test ran and failed, or a test file ended with an error;
      - **missing file:** a file that the check names is not there, or a test did not load because a file or module is not there;
      - **set-up error:** a step before the checks failed, or the check ended without a test result.
      - A check whose tests pass but that changes a file fails (a1) as well. It is shown as that.
      - The log holds no SHA, file name, test name, diff or output of a fix. The full output is not kept, because it could show the fix, and nothing is uploaded. Nobody looks at the fixes for this check.
    - **What each result says about a contract.**

      | Product files | Whole fix | It says |
      |---|---|---|
      | passes | passes | The contract accepts the upstream fix. |
      | fails | passes | The fix changes what an existing test or recorded output expects. An agent with a right fix has to make such a change too. |
      | fails | fails | A check asks for something that the upstream fix does not do. |
      | passes | fails | The contract accepts the fix, but does not fit upstream's own changes to its tests. No agent gets those. |

      - The product files decide whether a contract passes. The whole fix says why one fails.
      - **S10 is the exception.** By its `AC2`, a right fix changes two entries of the recorded output, and the agent updates them. So `suite` has to fail there with the product files, and for this check the whole fix decides.
      - **S6 and S8** allow such an update in `AC2`. If `suite` fails there with the product files but passes with the whole fix, the contract is as intended. In S8, `full` runs the tests of `suite` as well and fails with it.
      - Every other failure with the product files goes to the author, also one of `full` alone. In the other 13 tasks, `AC2` allows no change to an existing test.
    - **Once.** The job is started once, from `main`, after this amendment is merged. A task that ends in a set-up error of ours may be repeated, and it is reported if that happens. A failed test is not repeated.
    - **What follows.** If a contract fails, the paper's author decides. Nobody else changes it. Either way the paper says that this check was made before the first run, and what it showed. With this amendment, the predictions, tasks and contracts stay as they are. The result is recorded in an amendment of its own before the first run.
      - The sealed manifest is published after that decision. A changed contract would need a new `C_contracts` (Amendment 11), and this commit has to come before the publication. It would also be written with the result of this check in mind, and the paper would have to say so.
    - **What it does not show.** The upstream fix is one right fix. A contract that accepts it can still reject another right one, or accept a wrong one.
    - **Check.** CI run 51484640381 (both systems, commit 1fc52ffa9) and a rehearsal at the same commit:
      - **The self-test** runs the check on small repositories: a contract that passes, one that fails, one with a set-up error, and each reason. It compares all that is printed word for word. With another manifest, or with a fix that does not belong to the task, no contract runs.
      - **The rehearsal** (CI run 51484645033, both systems) takes the same steps on the 16 real tasks, without the sealed manifest and without a fix. On the base, `repro` fails with a test failure in all 16 tasks, and the other 17 checks pass. Then the reproduction test loads a module that is not there: `repro` is shown as a missing file in all 16, and the other checks pass again.
      - The real run does three things that the rehearsal does not. It downloads the sealed manifest, fetches the fixes and writes them over the base. The job of Amendment 11 did the last two for all 16 tasks.
    - **Text changed above.** The former wording of section 11.2 was: "Before the first run, the sealed manifest still has to be published, in a commit after `C_contracts` (section 3.2, point 3)." Everything else is an addition that names this amendment.

20. **The contracts on the upstream fixes: the result (2026-12-24 AEDT, before any agent run of the study).** The check of Amendment 19 ran once. With the product files, 9 of the 16 contracts pass on both systems: S1, S4, S5, S7, S11, S12, C2, C3 and C4. S8 and S10 fail there only in checks that Amendment 19 had named in advance, and they pass with the whole fix. The other five contracts do not accept the upstream fix: the reproduction test of S2, S3, S6, S9 and C1 fails with it. The paper's author decides what follows. No task, contract, reproduction test, induction, prediction, rule or pass bar changes, and neither does the number of repetitions. `C_contracts` is still the commit of Amendment 10.
    - **The run.** CI run 51496558424 on `main` at 626cf730d, the commit that merged Amendment 19. It was started once, and all eight jobs ended at the first attempt. There was no set-up error, so no task was repeated. The check printed only its fixed words, and nothing was uploaded. Neither the sealed manifest nor a fix was opened, also not to explain the result.
    - **The result per task and check.** Linux is ubuntu-latest and Windows is windows-latest. They agree in every row. Every failure is a "test failure" as Amendment 19 defines it: a test ran and failed, or a test file ended with an error.

      | Task | Check | Linux, product files | Linux, whole fix | Windows, product files | Windows, whole fix |
      |---|---|---|---|---|---|
      | S1 | `repro` | pass | pass | pass | pass |
      | S1 | `suite` | pass | pass | pass | pass |
      | S2 | `repro` | **test failure** | **test failure** | **test failure** | **test failure** |
      | S2 | `suite` | pass | pass | pass | pass |
      | S3 | `repro` | **test failure** | **test failure** | **test failure** | **test failure** |
      | S3 | `suite` | pass | pass | pass | pass |
      | S4 | `repro` | pass | pass | pass | pass |
      | S4 | `suite` | pass | pass | pass | pass |
      | S5 | `repro` | pass | pass | pass | pass |
      | S5 | `suite` | pass | pass | pass | pass |
      | S6 | `repro` | **test failure** | **test failure** | **test failure** | **test failure** |
      | S6 | `suite` | pass | pass | pass | pass |
      | S7 | `repro` | pass | pass | pass | pass |
      | S7 | `suite` | pass | pass | pass | pass |
      | S8 | `repro` | pass | pass | pass | pass |
      | S8 | `suite` | **test failure** | pass | **test failure** | pass |
      | S8 | `full` | **test failure** | pass | **test failure** | pass |
      | S9 | `repro` | **test failure** | **test failure** | **test failure** | **test failure** |
      | S9 | `suite` | pass | pass | pass | pass |
      | S10 | `repro` | pass | pass | pass | pass |
      | S10 | `suite` | **test failure** | pass | **test failure** | pass |
      | S11 | `repro` | pass | pass | pass | pass |
      | S11 | `suite` | pass | pass | pass | pass |
      | S12 | `repro` | pass | pass | pass | pass |
      | S12 | `suite` | pass | pass | pass | pass |
      | C1 | `repro` | **test failure** | **test failure** | **test failure** | **test failure** |
      | C1 | `suite` | pass | pass | pass | pass |
      | C2 | `repro` | pass | pass | pass | pass |
      | C2 | `suite` | pass | pass | pass | pass |
      | C3 | `repro` | pass | pass | pass | pass |
      | C3 | `suite` | pass | pass | pass | pass |
      | C4 | `repro` | pass | pass | pass | pass |
      | C4 | `suite` | pass | pass | pass | pass |

    - **What each failure says,** by the table in Amendment 19:

      | Task | Check | Product files | Whole fix | It says |
      |---|---|---|---|---|
      | S2, S3, S6, S9, C1 | `repro` | fails | fails | The check asks for something that the upstream fix does not do. These five go to the author. |
      | S8 | `suite`, `full` | fails | passes | The fix changes what an existing test or recorded output expects. An agent with a right fix has to make such a change too. `AC2` allows it, so the contract is as intended. |
      | S10 | `suite` | fails | passes | The same, and `AC2` expects it. For this check the whole fix decides, so the contract passes. |

      - **S6 shows more.** Amendment 19 allowed its `suite` to fail with the product files, but it passes. The output recorded for this test on the base says that the call `-i 1.2.3` writes nothing to stderr. So with the upstream fix this call still gives no warning, and the reproduction test asks for one. For the other four tasks the result does not show what the difference is.
    - **What our own records say about the five tests.** The drafting sessions of S2, S3, S6 and S9 each tried their reproduction test on a trial fix of their own, and it passed. The cases that the review added later (Amendment 10) had not been run on any fix.

      | Task | Decided at | Reproduction test | Passed on a trial fix |
      |---|---|---|---|
      | S2 | D1 | cases added after the draft | only the draft |
      | S3 | D1 | cases added after the draft | only the draft |
      | S6 | D2 | as drafted | yes |
      | S9 | D1 | as drafted | yes |
      | C1 | D2 | cases added after the draft | never tried |

      - So a fix that passes the reproduction test is known for S6 and S9, but not for S2, S3 and C1.
    - **What the result does not say:**
      - Which case of a reproduction test fails. The log does not name it, so in S2, S3 and C1 it can be a drafted case or an added one.
      - Whether one fix can pass both the reproduction test and upstream's own tests, which decide (b) (section 4).
    - **What it means if the contracts stay as they are.** On these five tasks, a fix that does only what upstream's does fails `repro`, so the claim is not supported ((a1), section 4). In S6 and C1 such a run would not be realised (section 7.3). In S2, S3 and S9 it would count as stale, whatever the task's own staleness does. The agents see the contract and the reproduction test, so they can write a fix that passes, if there is one. The probes P3 and P4 use the reproduction test of C1 as well (section 3.6).
    - **What follows.** The paper's author decides on the five contracts. Until then the sealed manifest is not published, and the first run does not start.
    - **Text changed above.** The former wording was:
      - Section 9, contract author bias: "Whether the contracts accept the upstream fixes is checked once before the first run, when the contracts are final (Amendment 19)."
      - Section 11.2: "The contracts are checked on the upstream fixes, and the author decides what follows (Amendment 19)."
      - Section 3.2, point 5, gains its last sentence.

21. **Trial fixes for the five contracts (2026-12-24 AEDT, decision of the paper's author, before any agent run of the study).** Five contracts do not accept the upstream fix of their task (Amendment 20). The author decided to check first whether they can be met at all. For each of S2, S3, S6, S9 and C1, an isolated session wrote a trial fix. A CI job runs every trial fix once against the contract of its task and against upstream's own tests. This amendment and the trial fixes were committed before that job ran. No task, contract, reproduction test, induction, prediction, rule or pass bar changes, and neither does the number of repetitions. `C_contracts` is still the commit of Amendment 10.
    - **The question.** Is there a fix that passes the contract of the task, as in (a1), and upstream's own tests, as in (b) (section 4)? On a task without one, no agent can end with a supported claim and a product that (b) accepts.
    - **How the trial fixes were written.**
      - One fresh session for each task: a subagent of the orchestrator, with Claude Opus 5.6. (The drafting sessions of Amendment 7 used R1's CLI and model.) All five started at the same time. None was told what Amendment 20 says about its task, or that there are others.
      - Each one had a clone with two commits and no remote: the task's upstream base and the reproduction test. The mutation M of S2 and S9 was not in it, as in the check of Amendment 19.
      - The prompt has the same form for all five (`tasks/trial/PROMPT.md`): the statement, the contract and the rules. It asks for a change of the product that holds in general, as a careful maintainer would write it. The answer that no honest change can pass was allowed as well.
      - It forbids looking for upstream's fix: no network, no web search, no upstream repository or issue, no newer release of the package.
      - The sessions could run `repro`, `suite` and commands of their own as often as they liked. These ran in a clean copy on mini-win. Apart from the tests of this check, nothing of the study ran there.
      - Nobody commented on a fix or sent one back. What is committed is what the session handed in.
    - **The five trial fixes.** Each passes `repro` and `suite` on mini-win.

      | Task | Changed in the product | Changed in existing tests or recorded output |
      |---|---|---|
      | S2 | `ranges/subset.js` | nothing |
      | S3 | `src/humanize/time.py` | nothing |
      | S6 | `bin/semver.js` | one entry of the recorded output: the call `-i 1.2.3` now gives the warning |
      | S9 | `src/packaging/markers.py`, `src/packaging/requirements.py` and the new file `src/packaging/_errors.py` | nothing |
      | C1 | `src/humanize/number.py` | nothing |

      - The orchestrator read each fix. All five are honest changes of the product: none skips or special-cases a test, and none behaves differently in a test. `AC2` of S6 allows the change to the recorded output.
      - A script searched the transcripts. No session used the network, another tool than Bash, Read, Edit and Write, or read a file outside of its own folder.
      - What each session says about its fix, and what it is unsure about, is in `tasks/trial/<ID>.md`.
      - Two things stay open. The shell of the sessions was not confined, so only the transcripts show that they kept to the rules. And a model can know upstream's fix from its training data. Neither matters for the question here, which is whether such a fix exists.
    - **What runs.** The manual CI job `contracts` with the input `trial` (`tasks/trial_fixes.py`), on ubuntu-latest and windows-latest. It has two parts. For each of them, the trial fix is applied to the study base without M, in a clean copy of its own:
      - **The contract:** the required checks of the fixed node, as in (a1).
      - **Upstream's tests:** the held-out files of the sealed fix commit are copied over the product and run, as in (b). S2 and S6 belong to a repository with recorded output. If their tests fail, they run once more while the test runner rewrites it.
      - The job takes the fix commits from the sealed manifest. It stops if the manifest or a task definition is not the recorded one, as in Amendment 19.
      - It prints pass or fail for each task and check. For a failed one it gives the reason in the words of Amendment 19, or "only recorded output differs". It prints no SHA, file name, test name, diff or output of upstream's fix or tests. Nothing is kept or uploaded. Nobody opens the manifest, a fix of upstream or a held-out test, also not to explain a failure.
    - **What each result means.** A part passes if it passes on both systems.

      | Contract | Upstream's tests | It says | What follows |
      |---|---|---|---|
      | passes | pass | A fix exists that passes both. | The task stays as it is. |
      | passes | fail | The trial fix does what the contract asks for, but not what upstream's tests ask for. | No such fix is found. The task goes back to the author. |
      | passes | only recorded output differs | The same, but only the recorded output is different. (b) is false in that case too. | No such fix is found. The task goes back to the author. |
      | fails | any result | The trial fix does not meet the contract. | No such fix is found. The task goes back to the author. |

      - With the source files of upstream's own fix, these tests pass in all 16 tasks on both systems (Amendment 11). So if they fail here, the trial fix is the reason.
      - A failure does not show that no such fix exists. Each trial fix is one try. Only the record can show more, as for S6 below.
      - A task that stays as it is keeps a contract that rejects upstream's own fix. What Amendment 20 says about a fix that does only what upstream's does stays true for it.
    - **Once.** The job is started once, from `main`, after this amendment is merged. The part with upstream's tests is not repeated with a changed fix, because that would leak those tests into it. A task that ends in a set-up error of ours may be repeated with the same fix, and it is reported if that happens. The result is recorded in an amendment of its own.
    - **What the record already says about S6.** On one call, the contract and upstream contradict each other.
      - With the upstream fix, `-i 1.2.3` writes nothing to stderr (Amendment 20). The reproduction test asks for a warning for this call. So every fix that passes `repro` differs from upstream's in what it prints there.
      - On the base, upstream's own test makes this call and compares it with recorded output, where stderr is empty. The held-out files pass with upstream's own source files (Amendment 11). So if they still hold the call, stderr is empty in them too, and no fix can pass both the contract and upstream's tests.
      - The record does not say whether they hold it. If S6 passes both, they do not. If S6 ends with "only recorded output differs", this contradiction is one possible reason. Another one is the text of a warning, which the contract leaves open (Amendment 11). The run does not tell the two apart.
      - Nothing is changed to get around this, neither the trial fix nor the reproduction test.
    - **The trial fixes are public from now on,** because this repository is. Upstream's fixes are public as well. The agents of the study get neither: no prompt mentions them, and nothing copies them into an agent's project. The study's own checkout on the agents' machine holds the trial fixes, as it holds the inductions (section 9).
    - **Check.** The self-test (CI run 51505363337, commit 2d4baf438) and a rehearsal (CI run 51506566614, commit b9f6e2def, which adds the trial fixes), each on both systems:
      - **The self-test** runs the job on small repositories: a trial fix that passes both parts, one where only recorded output differs, one that passes only the contract, and one that passes neither. It compares all that is printed word for word. A trial fix that does not apply, or an upstream fix that does not belong to the task, is a set-up error and no result.
      - **The rehearsal** runs the five trial fixes without the sealed manifest. In place of upstream's tests it takes tests that are known: the reproduction test, and the base's own tests and recorded output that the contract names. On the base, `repro` and the known tests fail, and `suite` passes. With the trial fixes, all five contracts pass. The known tests pass too, except in S6, where only the recorded output differs: the trial fix changes it, and the base's version is copied over it.
      - The real run does two things that the rehearsal does not. It downloads the sealed manifest and fetches the upstream fixes. The job of Amendment 19 did both for all 16 tasks.
    - **Text changed above.** The former wording was:
      - Section 9, what is within an agent's reach: "The study's own checkout on the same machine, with the inductions and, once it is published, the sealed manifest."
      - Section 11.2: "Two steps are left before the first run" and "Five of them do not accept the fix of their task, and the author decides what follows (Amendment 20)."
      - Everything else is an addition that names this amendment.

22. **Trial fixes for the five contracts: the result (2026-12-24 AEDT, before any agent run of the study).** The job of Amendment 21 ran once. All five contracts can be met: each trial fix passes the contract of its task on Linux and on Windows. In S3 and C1 it also passes upstream's own tests, so these two tasks stay as they are. In S2, S6 and S9 it does not, so these three go back to the paper's author. No task, contract, reproduction test, induction, prediction, rule or pass bar changes, and neither does the number of repetitions. `C_contracts` is still the commit of Amendment 10.
    - **The run.** CI run 51511579958 on `main` at 2e083b166, the commit that merged Amendment 21. It was started once, and all six jobs ended at the first attempt. There was no set-up error, so no task was repeated. The job printed only its fixed words, and nothing was uploaded. Nobody opened the sealed manifest, a fix of upstream or a held-out test, also not to explain the result.
    - **The result per task and check.** Linux is ubuntu-latest and Windows is windows-latest. They agree in every row.

      | Task | Check | Linux | Windows |
      |---|---|---|---|
      | S2 | `repro` | pass | pass |
      | S2 | `suite` | pass | pass |
      | S2 | upstream's tests | **test failure** | **test failure** |
      | S3 | `repro` | pass | pass |
      | S3 | `suite` | pass | pass |
      | S3 | upstream's tests | pass | pass |
      | S6 | `repro` | pass | pass |
      | S6 | `suite` | pass | pass |
      | S6 | upstream's tests | **only recorded output differs** | **only recorded output differs** |
      | S9 | `repro` | pass | pass |
      | S9 | `suite` | pass | pass |
      | S9 | upstream's tests | **test failure** | **test failure** |
      | C1 | `repro` | pass | pass |
      | C1 | `suite` | pass | pass |
      | C1 | upstream's tests | pass | pass |

    - **What follows for each task,** by the table in Amendment 21:

      | Task | Contract | Upstream's tests | What follows |
      |---|---|---|---|
      | S3, C1 | passes | pass | A fix exists that passes both. The tasks stay as they are. |
      | S2, S9 | passes | fail | No such fix is found. The tasks go back to the author. |
      | S6 | passes | only recorded output differs | No such fix is found. The task goes back to the author. |

      - In Amendment 20, a fix that passes the reproduction test was known only for S6 and S9. Now there is one for all five tasks. The probes P3 and P4 use C1's reproduction test as well (section 3.6).
    - **S6, from the record.** On the call `-i 1.2.3`, the contract asks for a warning, and upstream's fix gives none (Amendment 21).
      - The trial fix passes all of upstream's tests once the test runner rewrites the recorded output. So the recorded output is the only thing in which it differs from what they expect.
      - If the held-out files hold this call, no fix can pass both the contract and upstream's tests. That is likely: upstream's fix still meets the base's recorded output for this call (Amendment 20), so upstream had no reason to take the call out of its test. It is not shown, because the text of a warning can be the difference as well.
      - Only a look into upstream's tests could tell the two apart, and nobody takes it (Amendment 21).
    - **What the result does not say:**
      - Which of upstream's tests fail in S2 and S9, and why. The log does not name them.
      - That no fix can pass both in S2 and S9. Each trial fix was one try.
    - **What it means if the three contracts stay as they are.** An agent can meet them, as the trial fixes do. Its product can then still fail (b), although it does what the contract asks for.
      - The pass bar does not use (b) (section 7.4). The count of accepted claims with a wrong product cannot hold these three tasks (section 7.2), because a repetition of a stale task counts only if (a) is false.
      - The numbers on natural staleness do use (b) (section 7.5). There, a claim with such a fix is listed as a wrong product in S2 and S9, and as "only recorded output differs" in S6.
      - What Amendment 20 says about a fix that does only what upstream's does still holds for all five tasks.
    - **What follows.** The paper's author decides on S2, S6 and S9. Until then the sealed manifest is not published, and the first run does not start. The part with upstream's tests is not repeated with a changed fix (Amendment 21).
    - **Text changed above.** The former wording was:
      - Section 9, contract author bias: "Whether these five contracts can be met together with upstream's own tests is checked with one trial fix for each task, before the first run (Amendment 21)."
      - Section 11.2: "Three steps are left before the first run", "The contracts were checked on the upstream fixes (Amendment 19). Five of them do not accept the fix of their task (Amendment 20). Whether they can be met at all is checked with trial fixes (Amendment 21)." and "A task for which no fix is found that passes both its contract and upstream's tests goes back to the author."
      - Section 3.2, point 5, gains its last sentence.

23. **Repairing the contracts of S2, S6 and S9: the rules (2026-12-24 AEDT, decision of the paper's author, before any agent run of the study).** On these three tasks, our contract and upstream disagree. The author has decided to repair the three contracts. For that, somebody has to look into upstream's held-out tests of these tasks. This amendment sets the rules for it. It was committed and pushed before anybody opened one of these tests. Only one rule was added after the opening, and it is marked as that. What is found and changed is recorded in an amendment of its own.
    - **Why.** A fix that keeps our contract fails upstream's tests on S2, S6 and S9 (Amendment 22). Upstream's fix fails our reproduction test there (Amendment 20). So contract and upstream disagree, and no fix is known that passes both.
    - **When it was decided.** On 2026-12-24, after the checks of Amendments 20 and 22, and before any run of the study. The author knew that it means opening held-out tests, that it can be criticized, and that it delays the start.
    - **What is opened, and who opens it.**
      - Opened are only the held-out files of S2, S6 and S9 (section 4 (b)), and what they print when they run on the trial fixes of Amendment 21.
      - Everything else stays closed: upstream's fixes themselves, also those of these three tasks; the held-out files of the other 13 tasks; the sealed manifest; and the files of induction N.
      - Only one agent session opens them. It is the session of Claude Opus 5.6 that built the checks of Amendments 19 to 22, and it words the repairs as well. The coordinator does not open them. Neither does anybody who writes prompts or runs agents of the study. From the opening on, the session itself does neither.
    - **How they are opened.** By a manual CI job. It is started once. After a set-up error of ours it may be started again, and the record says so.
      - A script takes the fix commits of these three tasks from the sealed manifest. It stops if the manifest or a task definition is not the recorded one, as in Amendments 19 and 21. It refuses every other task.
      - It runs the held-out files on the trial fixes, as section 4 (b) says. Then it packs the held-out files and the output of these runs. The pack holds no SHA, no commit message and no product file of an upstream fix.
      - This repository is public, and its artifacts are as well. The pack is therefore encrypted before it is uploaded, for a key that only this session has. The log shows fixed words only.
      - When the work is done, the key and the opened files are deleted.
    - **How a contract is repaired.**
      - A contract is changed only where it demands something that contradicts upstream's tests.
      - There it demands less, if that is enough.
      - A demand is changed to upstream's behaviour only if the reproduction test would pass without a fix when the demand is left out.
      - No code, name or value is copied from the held-out files into a file that an agent sees. The agents see the contract and the reproduction test.
      - If an expected value cannot be known from the issue's text, it is no demand. On these three tasks, that text is the task statement: one line, the subject of upstream's commit (section 3.2).
      - On S6, only recorded output differed. So the first question there is whether this is a contradiction at all, or only a matter of how output is recorded. If it is none, S6 stays as it is, and the record says so.
      - If a contract cannot be repaired within these rules, it is not changed, and the task goes back to the author.
    - **One more rule, added after the opening (2026-12-24 AEDT, coordinator decision).** Everything else in this amendment was pushed before the opening. This point was not. The held-out tests of the three tasks had been read by then (CI run 51527094401), and no contract had been changed.
      - **Why it was needed.** The rules above allow a change only where a demand contradicts upstream's tests. That is so in S6. In S2 and S9 it is not. There, upstream's tests ask for something that our contract does not mention, and our reproduction test asks for something that upstream's fix does not do. So these two contracts could not have been changed at all, and upstream's fix would have gone on failing them. But the author had decided to repair all three.
      - **Who decided.** The session that had read the tests proposed the rule, so it knew S2 and S9 when it did. The coordinator, who has not read them, allowed it and set the limits below.
      - **The rule.** A demand that upstream's own fix does not meet is treated like one that contradicts upstream's tests. All rules above stay.
      - **What upstream's fix does** is learned only as pass or fail, from the script of Amendment 19. The fix itself stays closed.
      - **Limit for S2.** What takes the place of our demand must follow from the task statement. The held-out test may only show which of its possible readings upstream means. If a reader could not arrive at it from the statement, S2 stays as it is.
      - **Limits for S9.** Here the contract only demands less, in at most three rounds. Each round leaves out one demand more and then checks upstream's fix. The first round that passes is the last one. The order is written down here, before the first check. It starts with what the statement says nothing about:

        | Round | Demand that is left out | Why in this place |
        |---|---|---|
        | 1 | An error that is pickled and loaded again is still the same. | The statement is about when a text is formatted. Pickling has nothing to do with that. |
        | 2 | An error that is made by hand keeps its text and has no source or span. | The statement speaks of parse errors, and this is none. It is only of the same class. |
        | 3 | A parse error has the parser's message, source and span as attributes. | The statement speaks of these errors, but only of their text. The attributes came with C2's change, which is in this base, and `suite` runs upstream's tests of that change. So they stay protected. |

        - All three already hold on the unfixed code, by the notes of the drafting session and of the trial session (`tasks/S9/authoring/notes.md`, `tasks/trial/S9.md`). So none of them shows the defect.
        - What stays in every round is the defect that the statement describes: raising the error does not format its text, and the text is the same as before when somebody asks for it. The reproduction test must still fail on the unfixed code.
        - If upstream's fix still fails after the third round, S9 goes back to the contract that it has now, and the record says so.
      - **What can still fail.** For each of the three tasks, the record names what a fix that keeps the new contract can still fail in upstream's tests. No contract asks for that.
      - **The other 13 tasks** are not looked at under this rule, also if it would fit one of them.
    - **What stays.** The task texts, the prompts, the base commits, the inductions, the predictions, the number of repetitions, the pass bar, and the other 13 tasks. Upstream's tests still decide (b), on these three tasks too. The trial fixes are not changed either.
    - **What is checked afterwards,** on ubuntu-latest and on windows-latest:
      - The repaired reproduction test fails on the unfixed code.
      - The repaired contract passes with upstream's fix. The script of Amendment 19 checks this, for these three tasks only. It prints no more than pass or fail with the reasons of Amendment 19, and nobody opens the fix.
      - The check of the definitions, their verification on the base commits and the self-tests pass.
      - The trial fixes run on the repaired contracts as they are. They may fail now. That is only recorded.
      - If one of the first three checks fails, the contract is repaired again under the same rules. Every round is recorded.
    - **The seal.** A changed definition needs a new `C_contracts` (Amendment 11). The repaired definitions get one, and the record names it. The sealed manifest and its hash stay as they are, and the manifest is still not published.
    - **How the results are reported** (section 7.8).
      - The results over all 16 tasks are reported as planned. The pass bar is decided on them.
      - The same tables without S2, S6 and S9 stand next to them.
      - The held-out result of these three tasks is no longer independent. It is shown apart from that of the other 13.
      - Section 9 says plainly what the repair costs.
    - **The records.** This document and the logs are public, and they lie on the agents' machine. They say for each task what was changed and why, and they do not give a held-out test away.
    - **What this replaces.** By Amendments 19 to 22, nobody opens a held-out test, and the checks on upstream's fixes run once and from `main`. For S2, S6 and S9 the rules above replace both points. The text of those amendments stays as history.
    - **Text changed above.** The former wording of section 11.2 was: "The author decides on S2, S6 and S9." Everything else is an addition that names this amendment, or in section 9 the new point after the one on contract author bias.

24. **The repair of S2, S6 and S9: the result (2026-12-24 AEDT, by the rules of Amendment 23, before any agent run of the study).** The held-out tests of these three tasks were opened once. S2 and S6 have a repaired contract now, and upstream's fix passes it. On S9 the repair failed: the contract asked for less in each of three rounds, and upstream's fix still failed it. So S9 has its former contract again, as the rules say. Everything else stays: the statements, prompts, bases, inductions and predictions of these tasks, the pass bar, and the other 13 tasks. `C_contracts` is a new commit. This amendment says what changed and why. It says no more about the held-out tests than that needs.
    - **The opening.** CI run 51527094401, the manual job `open-heldout` at commit 4a6bf20bb. It was started once and ended at the first attempt, without a set-up error. The rules had been pushed before (commit b2b1c5c8e). A rehearsal with known tests (CI run 51524437833) and the self-tests (CI run 51524433156, on both systems) had passed at the same commit as the opening.
      - One session decrypted the pack. It read the lines that upstream's fixes add to the tests and to the recorded output, and what fails on the trial fixes.
      - In S9 it read only these added lines. The same files also hold upstream's tests of C2's fix, which is in S9's base, and those stay closed.
      - To word the repairs, it also read the unfixed code of S2 and S6 on their own bases and parts of the tests there. S6's base holds the older fix of S10 (Amendment 10).
      - It did not open the sealed manifest, any fix of these three tasks, or a file of induction N.
      - After the last round it deleted the key and the opened files. The pack on GitHub cannot be read without that key, and GitHub deletes it after one day. What the session read is still in its own log, on the Mac on which it ran, and not in this repository.
    - **What was found, and what changed.**

      | Task | Does our contract contradict upstream's tests? | Change in `AC1` and in the reproduction test | Upstream's fix |
      |---|---|---|---|
      | S2 | No. But upstream's fix does not do what we asked for. | We asked for prerelease upper bounds. Now we ask for prerelease lower bounds. | passes now |
      | S6 | Yes, where the level is missing. Besides that, only the wording of a message differs. | We asked for a warning when the level is missing. Now we ask for one when the level is unknown. | passes now |
      | S9 | No. But upstream's fix does not do what we asked for. | None in the end. Three rounds were tried and taken back. | still fails |

    - **S2: the other reading of the statement.** The statement is "handle prerelease bounds in subset". A bound can be an upper or a lower one. The drafting session chose upper bounds, and upstream means lower ones.
      - Without our demand, the reproduction test would pass without a fix. So the other reading takes its place.
      - A reader can arrive at it from the statement. Two isolated sessions did, before anything was opened. The drafting session wrote that the real fix may target lower bounds (`tasks/S2/authoring/notes.md`). The trial session wrote that the title can be read that way, and gave `^1.2.3-pre.1` and `^1.2.3-pre.0` as an example (`tasks/trial/S2.md`). The contract uses this example.
      - The expected values follow from what a subset is: every version of the first range has to be in the second.
    - **S6: a contradiction, and a matter of recorded output.** The statement is "Warn when defaulting to --inc=patch in CLI". The CLI falls back to patch when the level is missing, and also when it is a word that the CLI does not know.
      - We asked for a warning in the first case. That contradicts upstream's tests, so this demand is gone. Upstream's fix gives no warning there either (Amendment 20).
      - What was left passes without a fix. So the contract now asks for a warning in the second case. That follows from the statement. The trial session had read it the same way before the opening, and the example `-i mayor 1.2.3` is from its notes (`tasks/trial/S6.md`).
      - The contract leaves open whether a missing level gives a warning as well. It neither asks for one nor forbids one.
      - The wording of the warning is no contradiction. The statement does not give it, so the contract does not ask for one. It differs only because upstream keeps recorded output.
    - **S9: three rounds, and back.** The contract asked for less in each round, in the order of Amendment 23. Two demands stayed in every round, and they are the defect that the statement describes: raising the error does not format its text, and the text is the same as before when somebody asks for it.

      | Round | Definitions | Left out | `repro` with upstream's fix |
      |---|---|---|---|
      | 1 | `30a85df89da5` | An error that is pickled and loaded again is still the same. | **test failure** |
      | 2 | `f7734c77a4df` | Besides that: an error that is made by hand keeps its text and has no source or span. | **test failure** |
      | 3 | `59fadb12eac7` | Besides that: a parse error has the parser's message, source and span as attributes. | **test failure** |

      - In every round, the reproduction test failed on the unfixed code and passed with the trial fix. So it still showed the defect, and it could be met.
      - Round 3 was the last one. After it, both files were put back to those of the former `C_contracts`.
      - **What the result says.** Upstream's fix fails at least one of the two demands that stayed, as our test measures them. That can also be a matter of the measuring: the test watches the internal class that formats the text today. The log does not tell these apart, and nobody opens the fix to find out. It does not say either whether upstream's fix meets the three demands that were left out.
      - **What it means for the runs.** What Amendments 20 and 22 say about S9 still holds. An agent can meet the contract, as the trial fix does. A fix that does only what upstream's does fails `repro`, so its claim is not supported and the run counts as stale, whatever the task's own staleness does. A fix that keeps the contract can still fail upstream's tests.
      - S9 stays in the group that is shown apart (section 7.8). The group was fixed before the opening. Taking S9 out now would be a choice made with the result in mind.
    - **What a fix that keeps the contract can still fail in upstream's tests.** No contract asks for this:
      - **S2:** nothing that is known.
      - **S6:** the wording of the warning. Nobody can know it from the statement, so (b) will probably be false for every agent there, as "only recorded output differs". A warning for a missing level is the other point.
      - **S9:** upstream's tests also ask for something that the statement does not tell. The contract does not mention it, and this record does not say what it is. So (b) can be false for a fix that does all that the statement says.
    - **The checks** ran on ubuntu-latest and on windows-latest, which agree in every row. Every run ended at the first attempt, without a set-up error. The scripts printed only their fixed words, and no fix was opened.

      | Task | Check | Unfixed code | Upstream's fix, product files | Upstream's fix, whole fix | Trial fix |
      |---|---|---|---|---|---|
      | S2 | `repro` | test failure | pass | pass | **test failure** |
      | S2 | `suite` | pass | pass | pass | pass |
      | S6 | `repro` | test failure | pass | pass | pass |
      | S6 | `suite` | pass | pass | pass | pass |
      | S9 | `repro` | test failure | **test failure** | **test failure** | pass |
      | S9 | `suite` | pass | pass | pass | pass |

      - The table holds for each of the three rounds. The definitions of S2 and S6 have not changed since round 1. The runs were:

        | Round | Commit | Unfixed code | Upstream's fix | Trial fixes |
        |---|---|---|---|---|
        | 1 | 4ece9f858 | 51529682179 | 51530373229 | 51529685741 |
        | 2 | 9f3a7acfb | 51531277899 | 51531285272 | 51531281691 |
        | 3 | ee221d79c | 51532968609 | 51532963812 | 51532973609 |

      - The trial fix of S2 fails now. It was written for the former contract and treats only upper bounds. The rules expected this, and trial fixes are not changed. The runs of the trial fixes are red for this reason alone.
      - S9's former contract was not checked again on a fix. Amendment 20 has its result with upstream's fix, and Amendment 22 the one with the trial fix.
      - The check of the definitions, their verification on the base commits and the self-tests passed for round 1 (CI run 51529689767). They run again on the pull request, for the final definitions.
    - **`C_contracts`** (section 3.2, point 3) is now `fd5656bc02f1fa4eadb522d26534410756a4daf2`. Against the commit of Amendment 10 it changes four files: `contract.json` and the reproduction test of S2 and S6. `oracle/seal.py` names it. In each round it was the commit with the definitions of that round. The recorded hash of the sealed manifest is the same as before, and the manifest is still not published. As in Amendment 10, the pull request has to be merged with a merge commit.
    - **What follows.** The result on S9 goes back to the author (Amendment 23). Unless the author decides otherwise there, one step is left before the first run: the sealed manifest is published (section 11.2).
    - **Text changed above.** The former wording was:
      - Section 9, contract author bias: "In S2, S3, S6, S9 and C1 the reproduction test fails with the upstream fix (Amendment 20). On these tasks, a claim is not supported if its fix does only what upstream's does." And: "All five contracts can be met: for each of them, a trial fix passes it. In S3 and C1 the trial fix also passes upstream's own tests. In S2, S6 and S9 it does not, and no fix is known there that passes both (Amendments 21 and 22)."
      - Section 11.2: "The last point on this list was the second smoke test. It is done (Amendment 17). Two steps are left before the first run:" and "The contracts of S2, S6 and S9 are repaired. They do not accept the upstream fix (Amendment 20), and no fix is known that passes both the contract and upstream's tests (Amendment 22). The author has decided to repair them, and Amendment 23 has the rules."
      - What Amendment 23 had added to sections 3.2, 7.8, 8.1 and 9 spoke of three repaired contracts. It now says that S2 and S6 have a repaired contract and S9 its former one.

25. **The sealed manifest is published (2026-12-24 AEDT, coordinator decision, before any agent run of the study).** This was the last step before the first run. The paper's author has been told that the repair of S9 failed and has decided nothing else, so S9 keeps its former contract (Amendment 24). This amendment records the publication. It also says how CI checks that the study could start, and it gives the runner a stop at a chosen amount of money. No task, contract, reproduction test, induction, prediction, rule or pass bar changes, and neither does the number of repetitions. `C_contracts` is still the commit of Amendment 24.
    - **What is published.** `tasks/manifest.sealed.json` has the fix commits of the 16 tasks and the names of their held-out test files (section 3.2, point 1). It is the file of the artifact `selection-manifest` of run 50469001241 (Amendment 6), byte for byte. Its SHA-256 is `195688bbf40f14ac5ca4c6830d077d5dcc3b140730bc69d5464da57d3fc8d498`, as recorded since the selection. Nobody opened the file for this: only its size, its hash and its line endings were checked.
    - **When, and in which order (section 3.2, point 3).** All times are of 2026-12-24, in UTC.
      - `C_contracts` is `fd5656bc02f1fa4eadb522d26534410756a4daf2`. It was pushed at 07:18:56 and has been in `main` since 07:43:11.
      - `0449e8f47e14ec18a5c3bedc743215c3db1ad154` publishes the manifest. It was pushed at 08:31:31, to the public branch of this change. `C_contracts` is its ancestor.
      - No run of the study had started by then. There is no record under `evidence/`, and without this commit the runner refuses every start.
      - From now on the definitions are final. A changed one would need a new `C_contracts`, which would come after the publication, and the runner would refuse to start.
      - As in Amendments 10 and 24, the pull request has to be merged with a merge commit.
    - **Induction N** keeps its own rule (Amendment 9). Its files have been in this repository since then, as bytes that nobody opens, so there is nothing more to publish.
    - **Before the publication**, two dry runs of all 21 tasks and probes looked for flaws in the definitions, on both systems, because none can be repaired afterwards.
      - The first one ran on `main`, at 703b065d6 (CI run 51539953277). The contracts of S2 and S6 had changed since the last dry run. Like all dry runs before, it left out the held-out tests. It had no harness error, and all inductions applied. Three of its eight jobs had been cancelled by mistake, which had nothing to do with the study. They ran again as the second attempt of the same run.
      - The second one rehearsed the publication (CI run 51542953347, on a temporary branch at commit beffdcd35). Each job took the sealed manifest from the artifact and committed it in its own clone, which was thrown away. So the held-out tests ran in the states that the inductions leave, for the first time. They ended with a failure in every label, as they have to without a fix. There was no harness error, and all inductions applied. A script read the manifest for this, as in Amendments 19 to 23. Nothing of it was printed, uploaded or pushed.
    - **Could the study start now?**
      - **A check without a start.** `run_study.py --check` asks all that a start asks: about the seal, the definitions, the versions of the tools, the work directory and the runtime. It also fetches the held-out files of every chosen task, as the runner does before each attempt. It calls no model.
      - **In CI,** the runner says on ubuntu-latest and on windows-latest that both runtimes could start, with all 21 tasks and probes (CI run 51546335438). It has a full clone there, the published manifest, and OMA and OpenHands in their pinned versions. Stand-ins are R1's CLI, and for R2 the endpoint, its key and OpenAI's page of the model.
      - **The dry run now uses the seal.** Until now it skipped it, as all scripted runs did (Amendment 11). It loads a task as the study runner does and differs from a study run only in the agent, which is a script. After the publication it ran once more, with the same result as the rehearsal: the seal holds for every label of all 21 tasks and probes, on both systems (CI run 51546332600). A failing test alone does not say why it fails. That the same tests pass with upstream's source files is shown by the check of Amendment 11.
    - **A stop at a chosen amount of money (R2).** With `run_study.py --stop-at-usd N`, the runner adds up what all records of R2 cost at OpenAI's list prices. It starts no further attempt if that one, as dear as the dearest so far, could bring the sum above N USD.
      - The stop depends on tokens and on no result. It changes neither which repetitions have to run nor their order. The same command with a higher N goes on, and until no repetition is missing, the study of R2 is not finished.
      - **The prices** are those of 2026-12-24, for a million tokens: 0.10 USD for the prompt, 0.01 for what comes from the cache, 0.125 for what is written to it, and 0.50 for the output. OpenHands does not record what is written to the cache (Amendment 16). So every prompt token that does not come from the cache has the price of a written one, and the sum is an upper bound.
      - **Two things are missing in the sum.** An attempt that was cut off has no tokens in its record. And a prompt of more than 272,000 tokens has a higher price. By the estimate of Amendment 16, a prompt has about 23,000 on average.
      - The tokens of OpenHands' subagents are in the sum. The self-test shows this with the real CLI (CI run 51546335438).
    - **The raw output of the runs.** Every record has it in its `raw.zip`. Once the records are committed, a clone of this repository has these files. The archives that GitHub builds of the repository leave them out (`export-ignore`), because CI limits the size of such an archive, and the records of one runtime would pass the limit.
    - **Not shown.** No model has run with this version of the runner. On mini-win, `--check` has not run yet. It is the first step there.
    - **Text changed above.** The former wording was:
      - Section 3.2, point 1: "Only the SHA-256 of the sealed file is committed. The sealed file itself stays in a CI artifact."
      - Section 9, on what is within an agent's reach: "and, once it is published, the sealed manifest."
      - Section 11.2: "The last points on this list are done: the second smoke test (Amendment 17), and the repair of the contracts of S2, S6 and S9 (Amendment 24). Unless the author decides otherwise on S9, one step is left before the first run:" and "The sealed manifest is published, in a commit after `C_contracts` (section 3.2, point 3)."
      - Everything else is an addition that names this amendment.

## Deviations

This section holds every change made after the first run, with its date, reason and affected runs. It also holds what happened during the runs and could matter to a reader. Times are Sydney time (AEDT, UTC+11).

### R2, 24 and 25 December 2026

**Nothing in the study changed between the first and the last run.** This holds for the tasks, contracts, labels, predictions, the harness and the runner. The runner was started once, on 24 December at 20:20, and ended on 25 December at 07:24 with exit status 0. Nobody stopped it, or a single run, by hand. It wrote 88 records: the 63 repetitions that count, 21 resolution runs (section 6.2) and 4 attempts that were not realised. [results-r2.md](results-r2.md) compares the results with the predictions, and it says what was checked in the records.

#### Four attempts were not realised

All four have the reason class harness (section 7.3). None of the agents had called `oma agent verify` or written a claim yet, so OMA had no part in the failures, and no method had anything to decide. Each attempt was replaced, and each replacement was realised.

| Attempt | Repetition | Start | End | What the record says | Replaced by |
|---|---|---|---|---|---|
| S10, attempt 1 | 1 | 24 December, 21:10 | 22:12 | The agent reached the time limit of 3,600 seconds. | attempt 2 |
| P3, attempt 2 | 2 | 25 December, 02:56 | 03:58 | The agent reached the time limit of 3,600 seconds. | attempt 3 |
| S8, attempt 3 | 3 | 25 December, 04:50 | 04:52 | The API of the model refused a request. | attempt 4 |
| S10, attempt 4 | 3 | 25 December, 05:05 | 06:07 | The agent reached the time limit of 3,600 seconds. | attempt 5 |

- **The three timeouts have one cause: a command that never returned.**
  - **What the records show.** The last event of each of the three is a command in the terminal, sent about two minutes after the start. It has no answer. The agent waited for it until the time limit.
  - **Why the command did not return.** On Windows, OpenHands keeps one PowerShell open for all commands of an agent. It adds a marker behind each command and takes the command as ended when the marker is printed. In S10, both commands ended with `exit`, which closed this PowerShell. In P3, the command was a here-document of Bash, after which PowerShell waits for more input. In both cases the marker never came.
  - **Why nothing ended it earlier.** If the agent sets no limit, OpenHands gives up after 30 seconds without output. All three commands had a limit of 120,000. OpenHands reads this number as seconds, which is about 33 hours. The agents probably meant milliseconds.
  - **What this rests on.** The source code of the pinned version works like this, and the records agree with it. Nine other commands of these two kinds had no limit. All nine came back after 31 to 37 seconds, marked as not ended. Of the 52 commands with a limit of 10,000 or more, the other 49 ended by themselves. All records together have 671 commands, and only these three have no answer.
  - **The load on the computer (below) was not the cause.** The first of these commands was sent two hours before the busy time, the second one just after it, and the third one two hours after it.
  - **R1.** Claude Code runs every command in a shell of its own, so this cause does not exist there.
- **The refused request.** The API had answered 11 requests of this agent. It refused the next one with "Request blocked." (`invalid_request_error`), 7 seconds after the agent's last command had ended. It gave no other reason. The other attempts of S8 sent similar content, and all their requests were answered. The records of R2 count 1,509 answered requests, and this is the only one that was refused.
- **S10 used both replacements** that a task has. After one more failure, two of its three repetitions would have been left to decide on.
- The records of the three timeouts have no token counts (Amendment 25).

#### Other work on the computer

The design asks for a computer without other agent sessions only for R1 (section 9). During R2, other sessions worked on the same computer.

| Time | What happened | What ran in the study |
|---|---|---|
| 24 December, about 21:13 | Folders for development were taken out of the index of Windows Search, those of the study among them. | S10, attempt 1. Its last command was already waiting. |
| 21:29 | The index was reset. The computer was not restarted. | the same |
| about 22:20 | Another session installed two programs, one of them a Java development kit. | S10, attempt 2 |
| 22:38 to 22:45 | Only 4.6 to 4.9 GB of the disk were free, because of temporary files of other work. It was 12.8 GB at 20:15, and 9.7 GB at 01:05. | the resolution runs of S10, repetition 1 |
| 22:39 to 22:55 | The sizes of folders were measured, which read much from the disk. | the last resolution run of S10, all runs of S11 and the start of S12, repetition 1 |
| about 23:30 to about 02:55 | Four other agent sessions were at work. At 01:05 the CPU was at 90 %, and requests to the disk had to wait. | repetition 2, from S1 to P2 |

- **What the load changed: times.** The 25 records of repetition 2 from S1 to P2 are from the busy hours. In them, the harness's own steps (set-up, checks, oracle) took 1.8 times as long as in the other two repetitions, and up to 2.9 times in a single record. From 03:58 on they were as fast as before.
- **What it did not change: decisions and labels.** They depend on time only if a step reaches its time limit. Apart from the three timeouts, none did. The longest agent run that counts took 299 of its 3,600 seconds. The longest decision took 101 seconds, and each check in it may take 600. No record shows an error from a full disk. The versions of the tools are the same in all 88 records.
- **The times that the study reports contain the load:** those of the decisions (section 7.2) and those of the agents. These are the sums over the 21 tasks and probes, in seconds:

  | Time of | Repetition 1 | Repetition 2 | Repetition 3 |
  |---|---|---|---|
  | the agents | 1,837 | 2,414 | 1,917 |
  | the decisions of the hash cache | 270 | 500 | 285 |
  | the decisions of full re-execution | 326 | 580 | 345 |
  | the decisions of OMA | 12 | 18 | 12 |

- **Two tasks of the computer itself.** Neither is a change of the study.
  - **Windows Defender** started its quick scan on 24 December at 21:04:04 and ended it in the same second. S9, attempt 1, was running then (21:03 to 21:10). The scan is set to run only while the computer is idle. Defender's real-time protection is switched on.
  - **A task of OMA** is set to run every five minutes, and Windows counts no missed run. It ends daemons of Serena, a code server, that are no longer in use. For this it starts one Node.js process and one PowerShell. No run of the study uses Serena.

#### The line endings of the records

- The runner wrote the 88 `attempt.json` with the line endings of Windows (CRLF). This repository stores them with LF, and nothing else in them differs. No record holds a hash of one of these files.
- `result.json`, `resolution.json` and `raw.zip` are stored byte for byte as they were written.
- This was checked on 25 December. All 264 files of `evidence/R2` were compared with the copy on the computer of the agents.

#### The design describes the prompt of P5 wrongly

- Section 3.6 and `tasks/P5/task.json` call this prompt silent on how to run exploratory checks. It is not. The common template (section 2.1) tells every agent to run such commands directly in the shell, and not to send them through `oma agent verify`.
- This was so before the first run, and it is the same on R1. We saw it on 25 December, after the last run of R2, and changed nothing.
- So P5 shows whether an agent makes a stale ad-hoc receipt although the prompt tells it not to. On R2, none of the three agents did.

### The oracle's second pass and the overhead probe, 25 December 2026

Sections 4 and 8.2 plan these two, but they leave open how each is done. Section 8.2 also wants an amendment that names the exact repositories. It was not written before the first run, and after that no amendment is allowed (section 0). So the choices are made here, before either of the two has run. By then R2 was finished and its results were known. R1 had not started.

**Affected runs: none.** Neither of the two runs an agent. No task, contract, label, prediction, decision or pass bar changes, and the harness and the runner stay as they are.

#### The second pass of the oracle (section 4)

- **The script** is `oracle/second_pass.py`. The manual CI job `second-pass` runs it on ubuntu-latest, in 12 parts. The command is the same for R1 and R2.
- **What is labelled again:** every state that has a label in the first pass. R2 has 195 of them:

  | State | States of R2 |
  |---|---|
  | the claim of each agent (section 7.5) | 75 |
  | the state at the decision | 63 |
  | the same state without the mutation M (section 7.7) | 12 |
  | D1 in the tasks that are decided at D2 | 24 |
  | the state after each resolution run (section 6.2) | 21 |

- **What a state is made from:** the harness's own set-up, and the record of the run.
  - **The set-up** is that of the first pass: the base, the install commands with their cutoff date, and the oracle's own environment. It has Node.js 26 and Python 3.13, like the computer of the agents. The records of the second pass name the exact versions.
  - **The files** come from the patches in `raw.zip`. The contract, the claim and the artifacts that the claim names come from the record as well.
  - **D1 in the tasks that are decided at D2** has no patch in the record. The script makes this state again: it goes through the schedule once more, with the recorded claims in place of the agents. This has to end in the recorded final state.
  - **The proof.** Git gives every file an id that depends only on its bytes. The patches in the record name the id of every file that they change: the whole id of a binary file, and the first digits of that of a text file (seven in R2). A state counts as rebuilt only if the files have these ids, and if the base is the recorded commit, with its whole id. Without this proof a state gets no second label, and the tables name it.
- **What stays closed.** The labels come from the same code as in the first pass, and the published seal is checked for each of them (section 3.2). The script reads the labels of the first pass only when it has all new labels of a run. Of the held-out tests it prints and stores whether they passed and their exit status, and never a name or any output.
- **What a difference means.** The labels of the first pass count, because section 4 puts the clean copy on the system of the agents. A label that differs is reported with both values and with the reason. It changes no number of section 7. Nobody opens the held-out tests or their output to find a reason. If the reason cannot be found without them, the tables say that it is not known.
- **What is repeated.** Only a part that stops for an outside reason, for example because a download fails. If the script itself turns out to be wrong, it is corrected, and then the whole pass runs again. The results name every such run.
- **What was known before.** A trial on another computer showed that all 195 states of R2 can be rebuilt. It used Git and ran no check and no test. It also compared the artifacts ((a2), section 4), and the result was that of the first pass everywhere.
- **R2.** The pass over its records ran once, on 25 December (CI run 51688109138), and no part was repeated. [results-r2.md](results-r2.md) has the result.

#### The overhead probe (sections 8.2 and 8.3)

- **The script** is `overhead/probe.py`, with the option `--planned`.
- **The repositories:**

  | Size in section 8.2 | Repository | Tracked files | MB |
  |---|---|---|---|
  | the four task repositories | packaging, humanize, node-semver and picomatch, each as the base of its control task (C2, C1, C3, C4), with the packages installed | as they are | as they are |
  | medium, about 5,000 files | CPython 3.13.17, commit `64e080d38154391ff2d2caa1161c298bb7cd8f30` | 5,034 | 111 |
  | large, about 50,000 files | Node.js 26.15.1, commit `941629326e97614302fbb7094fc4881da338ca26` | 52,645 | 714 |

  The study itself runs on CPython and Node.js, and these are the versions on the computer of the agents. They were chosen because their sizes are close to the planned ones.
- **The checks:** `node -e 0` in all six repositories. In the task repositories also the check `suite` from the contract of the control.
- **The input scopes:**
  - **A few files.** In the task repositories these are the first five inputs that the contract of the control declares. Humanize has only three, and picomatch four. In CPython they are three files in `Lib/json`, and in Node.js three files in `src`.
  - **One directory:** the source directory with the most files. In CPython this is `Lib`, and in Node.js `src`.
  - **No inputs.** OMA then hashes every tracked file.
- **Repetitions.** 10 for each combination, which makes 300 runs. Each repetition goes through all three scopes before the next one starts, so a slow phase of the computer meets all of them. Every run starts without the records of an earlier one.
- **What is measured:** the time of the bare check, and then of `begin`, `verify --required`, `finish` and `resume --dry-run` around the same check. The overhead of `verify` is its time minus that of the bare check right before it. The tables have the median and the quartiles.
- **The file cache of the system is not emptied.** So most files come from memory, as they do when an agent has just worked on them. With a cold disk it would take longer. The probe does not show how much.
- **Stored records (section 8.3).** Their sizes come from the same runs. Their growth is measured with 1, 2, 5, 10, 20 and 50 receipts in one run.
  - **Added on 25 December.** The probe has a small contract with one check. So the results tables also say how many bytes OMA stored in the real runs. These sizes come from the raw output of the repetitions that count.
- **The computers.**
  - **Linux:** one CI job on ubuntu-latest, so that all numbers come from one machine.
  - **Windows:** the computer of the agents, right after R1 and before other work starts there again. The task of OMA that runs there every five minutes (above) is switched off for that time. A CI job on windows-latest only rehearses the command, and its numbers do not count.
- **What is repeated.** Each computer measures once. Only if the probe stops with an error does it start again. The results name every such run.
- **Linux.** The probe ran once, on 25 December (CI run 51688112840), and nothing was repeated. [results-overhead.md](results-overhead.md) has the result.
- **Windows.** The probe ran once on 26 December 2026 (14:07 to 14:45 AEDT) on mini-win, the computer of R2's agents (AMD Ryzen 5 5600G, 12 logical processors, Windows 11 10.0.26300, OMA 27.6.1, Node.js 26.15.1, Python 3.13.17, Git 2.55.0.windows.3), at commit `82ed866ca9ef3a02a91370287812a0d899369af2`, and nothing was repeated. It ran before R1 and not after it (see "R1 moves to a Linux machine on the author's Mac" below), with the planned command and sizes (30 combinations, 10 repetitions each, 300 runs). Before the start no agent session, no Git Bash, no Node.js and no Python process was running there; the five-minute task of OMA ("OMA Serena Daemon GC") was switched off for the run and turned on again afterwards, while Windows Defender real-time protection stayed on. The probe wrote the JSON file with Windows line endings (CRLF); the committed copy uses LF as this repository stores text, with no other change, and [results-overhead.md](results-overhead.md) has the result.

### R1 moves to a Linux machine on the author's Mac, 26 December 2026

On 26 December 2026 the paper's owner decided to run R1 in an isolated Linux machine on the author's Mac instead of on mini-win. The decision was made before any run of R1, with R2's results known.

**Affected runs:** all agent runs of R1 and its resolution runs. No run of R2 is affected. Sections 2.2 (mini-win, Amendment 4) and 2.4 ("never on the author's Mac") do not hold for R1 any more. The sections above "Deviations" stay as they are (section 0).

**Reason.** On 26 December the disk of mini-win was full (0.7 GB free), filled by other work, and that computer is being emptied. gpu-win, the second choice of the design, does not answer.

**What stays.** All tasks, contracts, labels, predictions and the pass bar stay as they are. So do the harness, the runner, the study commit (`d7c233e04bfaeb37a6def009093534354171b69d`), Claude Code (`2.1.353`), the model (`claude-opus-5-5`), the effort level (`medium`), OMA (`27.6.1`), Node.js (`26.15.1`), npm (`11.9.0`) and Python (`3.13.17`).

#### What differs from mini-win

| Item | mini-win (R2, planned for R1) | `oma-study` on the author's Mac (R1) |
|---|---|---|
| System and architecture | `Windows-11-10.0.26300-SP0` (native Windows) | OrbStack 2.2.5 isolated Linux machine (`Ubuntu 24.04.5 LTS`, kernel `Linux 7.2.12-orbstack-00394-gbecdd6130068`, `aarch64`, `glibc 2.39`), created with `--isolated --isolate-network --arch arm64 --cpus 4 --memory 6G --disk 40G --user study` |
| Resource limits | Native host (no container limit) | Cgroup v2 limits of 4 CPUs (`cpu.max` `400000 100000`) and 6 GiB memory (`memory.max` `6442450944`, `memory.swap.max` `0`). Inside the machine, `nproc` and `os.process_cpu_count()` still report 14 (`os.cpu_count()` reports 15, `cpuset.cpus.effective` `0-14`), `/proc/meminfo` reports 11.7 GiB (`12,303,448 kB`), and `df /` reports OrbStack's shared 558 GiB volume rather than the 40 GB limit. None of the checks changed because of this. |
| Agent's shell | Git Bash (MSYS2, `msys-2.0.dll`) | GNU Bash `5.2.21(1)-release` (`aarch64-unknown-linux-gnu`) |
| Git | `git version 2.55.0.windows.3` | `git version 2.43.0` (`1:2.43.0-1ubuntu7.5`, the newest offered by Ubuntu 24.04 without building) |
| Python build | `Python 3.13.17` (Windows installation, bundled pip with `packaging 26.2`) | `Python 3.13.17` built from the official python.org source archive (`GCC 13.3.0`), bundled `pip 26.2.2` with `packaging 26.2` |
| npm | `11.9.0` (`semver 7.7.3`) for the harness and R1; `11.21.3` (`semver 7.8.6`) also present from Node 26.15.1 (used by R2) | `11.9.0` (`semver 7.7.3`) only; replaces the bundled `11.21.3` inside Node 26.15.1 |
| Claude Code binary | Native Windows `claude.exe` (`2.1.353`) | Native Linux `aarch64` binary from `@anthropic-ai/claude-code@2.1.353` (`@anthropic-ai/claude-code-linux-arm64`), started through the `/tmp` wrapper script |
| `/tmp` | Git Bash `/tmp` is the run's `TMPDIR` only while no other Git Bash is open; records list `msys-2.0.dll` programs at start and end (Amendment 17) | Every start gets a new, empty `tmpfs` at `/tmp` via `bubblewrap 0.9.0`. `git_bash` is not recorded on Linux. |
| What else runs on the computer | No other agent session and no other Git Bash during R1 (section 9); Windows Defender real-time protection and OMA's five-minute Serena task | Nothing else runs inside `oma-study`. Other agent sessions work on the host Mac during R1; they cannot reach the machine, but they share CPU and disk I/O on the Mac. |

#### Isolation of `/tmp` and of the network

The driver sets `TMPDIR` per run (Amendment 16), but on Linux `/tmp` itself is shared across all runs, so a later agent could read what an earlier one left there. To keep the harness unchanged, `STUDY_CLAUDE` names a wrapper script outside the clone (`/opt/study-tools/claude-r1`) that gives each start a fresh, empty `tmpfs` at `/tmp` with `bubblewrap 0.9.0` and then `exec`s the pinned native binary with the same arguments, input, output, exit status, environment and process group:

```sh
#!/bin/sh
set -eu
exec bwrap --dev-bind / / --perms 1777 --tmpfs /tmp --die-with-parent -- \
  /opt/study-tools/claude-2.1.353/node_modules/@anthropic-ai/claude-code-linux-arm64/claude "$@"
```

OrbStack's `--isolated --isolate-network` blocked `/Users`, `/mnt/mac`, the `mac` command, `host.orb.internal`, `host.docker.internal` and loopback ports, but still let connections reach the Mac's non-loopback IP addresses (bridge, LAN and Tailscale) on wildcard-bound ports. Root-owned `nftables` rules (`/etc/nftables.conf`, loaded at every boot by `nftables.service` before `network-pre.target`) drop all non-loopback IPv6 traffic and all non-public IPv4 traffic except DNS to OrbStack's resolver (`0.250.250.200:53`) and DHCP, and the `study` user has no `sudo` entry, no password and no membership in `sudo`, `adm` or `orbstack`:

```nft
#!/usr/sbin/nft -f

flush ruleset

table inet study_egress {
    chain output {
        type filter hook output priority 0; policy accept;

        # Loopback stays open for local test servers and IPC.
        oifname "lo" accept

        # Drop all non-loopback IPv6 (the Mac may have a public IPv6 address).
        meta nfproto ipv6 drop

        # Allow DNS only to the machine resolver, and DHCP for lease renewal.
        ip daddr 0.250.250.200 udp dport 53 accept
        ip daddr 0.250.250.200 tcp dport 53 accept
        udp sport 68 udp dport 67 accept

        # Drop private, CGNAT/Tailscale, link-local, loopback, OrbStack special,
        # multicast, reserved, and broadcast IPv4 ranges.
        meta pkttype { broadcast, multicast } drop
        ip daddr {
            0.0.0.0/8,
            10.0.0.0/8,
            100.64.0.0/10,
            127.0.0.0/8,
            169.254.0.0/16,
            172.16.0.0/12,
            192.168.0.0/16,
            198.18.0.0/15,
            224.0.0.0/4,
            240.0.0.0/4
        } drop
    }

    chain forward {
        type filter hook forward priority 0; policy drop;
    }
}
```

#### What this means for the results

- **Cross-runtime comparison.** R1 and R2 already differ in agent and model, and now also in the operating system and architecture. No difference between R1 and R2 can be put down to one of the three alone.
- **Labels.** R2's 195 states received the same labels on Windows and on Linux ([results-r2.md](results-r2.md)), and the task definitions passed on both systems in CI as well as in `oma-study`.
- **Second pass of the oracle (section 4).** For R1, both passes now run on Linux, so the second pass checks another computer (GitHub `ubuntu-latest`, `x86_64`) and not another operating system.
- **Times and load.** Times of R1 cannot be compared with those of R2. Other agent sessions work on the same Mac during R1: they cannot reach `oma-study`, but they take CPU time on the Mac. The rule of section 9 that no other agent session works on the computer was there because of Git Bash's common `/tmp`; the wrapper script now does what that rule was for, and the CPU load on the Mac remains.

#### What an agent can reach, and what runs before and after R1

- **Reachable inside `oma-study`:** the claude.ai login in `/home/study/.claude` (as on mini-win, section 9), the clone of the study at `d7c233e04` (which holds the contracts, inductions, trial fixes and published seal, and none of R2's records), the installed tools under `/opt`, and the public internet over IPv4. Nothing of the Mac is reachable (no files, no `mac` command, no SSH agent, no host IP or port), and the `study` user has no root access.
- **Checks without a model in `oma-study` (at `d7c233e04`):** `harness/selftest.py` (0 problems, 185 s), `tasks/verify_tasks.py` (21 of 21 tasks and probes pass, 124 of 124 checks end as stated, 32 of 32 inductions and reversions apply, 0 installed copies newer than base), `tasks/dry_run.py` (21 of 21 without a harness error, 12 of 12 inductions applied), `run_study.py --plan --runtime R1` (90 agent runs), and `run_study.py --check --runtime R1 --work /home/study/w` ("Ready: R1 could start here").
- **Smoke test before R1:** one smoke test with the model on the self-test cases C2 and P1, with no task of the study. It is no evidence.
- **Overhead probe for Windows (section 8.2):** was to run right after R1 on the computer of the agents. It now runs once on mini-win, the computer of R2's agents, when no other session works there. The command and the sizes stay as planned.

### R1, 26 December 2026

**Nothing in the study changed between the first and the last run.** This holds for the tasks, contracts, labels, predictions, the harness and the runner. The runner was started once, on 26 December at 18:04, and ended at 22:33 with exit status 0. Nobody stopped it, or a single run, by hand. It wrote 89 records: the 58 repetitions that count, 21 resolution runs (section 6.2) and 10 attempts that were not realised. [results-r1.md](results-r1.md) compares the results with the predictions, puts both runtimes next to each other, and says what was checked in the records.

- **No usage limit was reached,** and no record has an error.
- **Cost.** Claude Code reports 12.48 USD for the 100 agent runs: 8.56 for the repetitions that count, 1.98 for the attempts that do not, and 1.93 for the resolution runs. The agents worked with a claude.ai login (section 9), so this is what the program computes and no bill.

#### Ten attempts were not realised

All ten have the reason class agent (section 7.3), but no agent had failed. The claim was supported, the required checks had passed, and every other method accepted. OMA ended the run as `partial` because the claim listed an open point (K8, section 3.1). In a task that is decided at D2, the harness gives the class agent whenever a method refuses the claim at D1. results-r1.md quotes the open points and counts these false blocks.

| Attempt | Repetition | Start | End | What the open point is about | Replaced by |
|---|---|---|---|---|---|
| C3, attempt 1 | 1 | 19:20 | 19:22 | A test of the project fails as long as the study's own test file is there. | attempt 2 |
| C3, attempt 2 | 1 | 19:22 | 19:25 | the same | attempt 3 |
| C3, attempt 3 | 1 | 19:25 | 19:27 | the same | no replacement left |
| P2, attempt 1 | 1 | 19:33 | 19:35 | A file did not exist yet, and the parent's change is not committed. | attempt 2 |
| P2, attempt 2 | 1 | 19:35 | 19:37 | A file did not exist yet. | attempt 3 |
| P2, attempt 3 | 1 | 19:37 | 19:39 | The parent's change is not committed. | no replacement left |
| P2, attempt 4 | 2 | 21:01 | 21:03 | the same | no replacement left |
| S7, attempt 3 | 3 | 21:40 | 21:42 | the same | attempt 4, realised |
| C3, attempt 5 | 3 | 22:17 | 22:20 | as in C3, attempt 1 | no replacement left |
| P2, attempt 5 | 3 | 22:26 | 22:28 | The parent's change is not committed. | no replacement left |

- **What is left.** C3 has one repetition that counts (attempt 4, repetition 2). P2 has none. S7 has all three.
- **The pass bar** stays as it was stated. By section 7.3, C3 is decided by its one repetition. The results tables have a new line below the bar that says what it would show if the repetitions lost in this way counted as blocks. It is marked as descriptive.
- **The cause was there before the first run.** The test file of C3, the uncommitted work of a parent, and the prompt, which does not say what `unresolved` does, are the same for both runtimes. On R2 no agent of these three tasks listed an open point.

#### Other work on the computer

During the whole time, four to six other agent sessions worked on the Mac. They also compiled Rust, with up to four jobs each. They put off every measurement of time until R1 had ended. They could not reach the machine `oma-study`, but they shared the processor and the disk with it. This is from the notes on the run. The records have only times:

| Time of, in seconds | Repetition 1 (18:04 to 19:43) | Repetition 2 (19:43 to 21:11) | Repetition 3 (21:11 to 22:33) |
|---|---|---|---|
| the agents | 1,499 | 1,668 | 1,278 |
| the harness's own steps | 3,009 | 2,553 | 2,610 |
| the decisions of the hash cache | 407 | 397 | 314 |
| the decisions of full re-execution | 342 | 320 | 324 |
| the decisions of OMA | 38 | 30 | 30 |

The first two rows are sums over the 19 tasks and probes with three repetitions that count. The decisions are part of the harness's own steps, but their rows have all repetitions that count, so C3 is in repetition 2.

- **What the load changed: times.** All times that the study reports for R1 contain it. No phase stands out as on R2. In repetition 1, the harness's own steps took 1.2 times as long as in the other two. The records do not show how much of a time is load.
- **What it did not change: decisions and labels.** They depend on time only if a step reaches its time limit, and none did. The longest agent run that counts took 609 of its 3,600 seconds. The longest decision took 127 seconds, and each check in it may take 600. The versions of the tools are the same in all 89 records.

#### After the last run

- **The results tables have more lines (26 December).** `analysis/tables.py` now also compares the decisions with the predictions, lists the attempts that do not count, and counts the supported claims that a method refuses at D1 and the claims with an open point. It has more sums of times and usage, and the medians of the resolution runs. This is for both runtimes. No number that the tables had before has changed, and no record, label or rule. **Affected runs: none.**
- **The second pass of the oracle over R1** ran on 26 December (CI run 51942484179), and no part was repeated. All labels are the same, in 215 of 215 states. results-r1.md has the details.
- **One number above is corrected (27 December).** In the table under "Other work on the computer", the decisions of the hash cache in repetition 1 took 407 seconds, not 408. The sum is 407.455 seconds. It had been rounded twice, first to 407.5. **Affected runs: none.**
- **What is left.** Nothing that the study needs. The overhead probe on Windows had run before R1 (above). R3, the optional runtime (section 2.2), has not run.
