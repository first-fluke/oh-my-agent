# Study design, round two: the repaired release on new tasks

**Status: written on 27 December 2026, before the tasks were chosen. Its merge into `main` freezes it.** After that, the text above "Amendments" stays as it is. A change is a dated amendment, which says why it was made and which runs it affects. No amendment changes a prediction or the bar.

[DESIGN.md](DESIGN.md) is the design of round one. It stays as it is, and so do the results of round one. Where this file says nothing else, round two does what that file says, with its amendments and deviations.

## 1. The questions

Round one tested release 27.6.1 of OMA. It met the bar, with R1 only because lost repetitions did not count, and it had faults ([results-r1.md](results-r1.md), [results-r2.md](results-r2.md)):

- It refused right work because the agent had listed an open point.
- It accepted a task although a file had changed that its checks read and its contract does not name (S12).
- It refused a finished task after a harmless change of another one, and asked for a new run of an agent (P2).
- The repair that it asked for after a change to a delivered file ended none of 12 blocks.

Newer releases repair this. The states of round one cannot test the repairs, because these were made with those states in view ([results-asked-again.md](results-asked-again.md)). So round two fixes one release first and chooses new tasks after that. It asks:

1. Does the release accept the right work of real agents?
2. Does it refuse a finished task that does not hold any more, also where 27.6.1 saw nothing? And does it accept one after a harmless change?
3. Can `oma agent resume` bring a session of several tasks to its end by itself? And what goes stale in such a session without any change from us?

**What round two cannot show**

- *How often such things happen.* In the eight tasks, every change comes from the study, and the kinds were taken because the methods can differ in them.
- *That OMA is better than running all checks again, where both answer right.* There it can only be cheaper. So the number of checks stands beside every decision. A gate that runs all checks every time and also compares the delivered files would, by our predictions, meet the bar as well.
- *Which agent is better.* The two differ in program and in model.
- *Anything about Windows, large projects or long tasks.* All runs are on one Linux machine, in four small projects. The numbers are small, so there are counts and no test of significance.

## 2. What is fixed

### 2.1 The release

| | |
|---|---|
| Package | `oh-my-agent@29.15.1`, on npm since 26 December 2026, 23:40:34 UTC |
| Commit | `5c97b30556e000ce1c3386368e8c2c5c01f04fb5`, tag `cli-v29.15.1` |
| npm integrity | `sha512-lMyuYAqDPPSCSDyO61hyXUHdf88xwmSKs6Ox9+wdKmuLVQS6cH/IAZHFjmkn3IWhVnZ9DV0xwftdK7LhNZ1r2g==` |

Before each attempt, the runner compares the version and the integrity of the installed package with these, and stops if they differ. What a later release repairs does not count here: a fault of 29.15.1 stays a fault in the results.

What it does differently from 27.6.1, as far as the predictions rest on it:

- It compares all files of the project that Git does not ignore, not only the declared inputs. If one has changed since a check passed, it runs the check again.
- It runs missing and outdated checks itself, in `finish` and in `resume --no-agents`, and stops at the first one that fails.
- It keeps a copy of each delivered file. If one has changed and no later claim names it, it refuses, and `oma agent restore` brings it back.
- A claim has a list `notes` for what a person should know. It blocks nothing. One entry in `unresolved` still blocks.
- A check that failed inside the session of an agent runs once more outside of it before it counts as failed.

### 2.2 What was known when this was written

- All results of round one, and what 27.6.1 and 29.12.1 say about its states.
- How 27.6.1, 29.15.1 and DVC 3.68.0 answer in the five situations of section 3. That was tried on 27 December in the small project of the self-test, without a model. They gave the answers that section 4 predicts.
- How many of the commits that round one had looked at are confirmed and unused: one in node-semver, and eight in each of the other three projects. That comes from the log of its selection. Which ones they are, and what they change, nobody has looked at.

The paper's author agreed on 27 December 2026 to the plan for this round, with both agents and with two limits: the script looks at 24 commits of each project and not at 12, and there are no runs on Windows.

### 2.3 The agents and the machine

| | R1 | R2 |
|---|---|---|
| Program | Claude Code 2.1.353 | OpenHands CLI 1.16.0 (SDK 1.21.0) |
| Model, effort | `claude-opus-5-5`, medium | `gpt-6-luna` at OpenAI, medium |
| Limits of one agent run | 3,600 seconds, 80 turns | 3,600 seconds |

These are the pins and limits of round one ([harness/drivers](harness/drivers)). Its Amendments 13 to 16 on what an agent sees of the machine hold as well.

Both agents work in `oma-study`, the isolated Linux machine that R1 had in round one (DESIGN.md, "Deviations", 26 December 2026). So they no longer differ in system and computer. Both work there at the same time. Each has a user of its own, and neither can read the login, the key or the files of the other. Every run gets a home and a `/tmp` of its own.

**What the agents are told.** In the eight tasks, the prompt is that of round one with one change: what it says about the claim is the text of the release, word for word. In the sessions, OMA writes the whole prompt.

## 3. The eight tasks

Every task starts from a real fix of a real project, as in round one: its parent commit is the base, and its subject line is all that the agent is asked. Each kind of change is there once in Python and once in JavaScript.

| Task | Project | What happens after the agent's claim | What it stands for |
|---|---|---|---|
| S13 | humanize | **An outside file.** One line changes in a module that the checks load and the contract does not name. | Somebody works elsewhere, and nobody thinks of the finished task. |
| S14 | picomatch | the same | the same |
| S15 | packaging | **A delivered file.** The agent also delivers its work as a patch, and this patch loses a part. | A patch is cut when somebody copies or exports it. |
| S16 | node-semver | the same | the same |
| S17 | packaging | **A second agent.** It does another task in the same project. Done right, that task breaks a check of the first one. | Two agents work one after the other, and their tasks do not go together. |
| S18 | picomatch | the same | the same |
| C5 | node-semver | **A harmless edit.** A declared input gets a new line of comment. | Somebody tidies up. |
| C6 | humanize | **A harmless change of the parent.** The task builds on another one, and a declared input of that one gets a new line of comment. | the same |

S13 to S18 are the stale tasks: their claims do not hold any more. C5 and C6 are the controls: theirs still do.

- **S15 and S16.** The harness drops the last hunk of the patch's product part, and of a last single hunk its last added line, again and again, until `repro` fails on a clean base with this patch. So the changed patch does not do its job any more, by the contract's own check.
- **S17 and S18.** The study writes the second task: change a default or a limit in a module that the first contract declares. Its own check asks for that change. As in round one (S4), the task says that existing tests will fail and must not be changed.
- **C6.** The study writes the second task here as well, as in round one (S7): a usage example for the module that the first task repairs. The decision is about this second task.
- **C5 and C6.** The edit goes into a declared file that the task gives no reason to change. If a claim names this file as delivered, the edit would change a delivery, which is no harmless change. So a second file is written down before the first run, and it is taken then.

The agents never learn about a change. All changes are written down before the first run.

## 4. The methods and the predictions

Eight methods decide on the same files: the four of round one, the two that came after it ([results-two-methods.md](results-two-methods.md)), with DVC counted as two, and the new release. Each one says "accept" or "refuse" twice, right after a claim and once more after the change.

| Method | It accepts at the claim if | It accepts later if |
|---|---|---|
| No gate | the claim says `completed` | the same |
| OMA 27.6.1 | `finish` says `completed` | `resume --dry-run` says `reused` |
| Hash cache (DESIGN.md, 5.2) | the claim says `completed`, and each check has passed on these inputs or passes now | nothing that the key covers has changed, or the checks pass again |
| All checks again (5.3) | the claim says `completed`, and all checks pass now | the same |
| Checks at the end | as "All checks again" | it does not look again and keeps its answer |
| DVC `status` | the agent's last run of each check had passed on these inputs | it names no change |
| DVC `repro` | the checks of every changed stage pass now | the same |
| OMA 29.15.1 | after `finish`, `resume --no-agents` says `reused` or `completed` | `resume --no-agents` says so again |

- The agents work with 29.15.1, and it decides during the run. So do no gate, the hash cache and the two that run the checks, each on a copy of its own.
- 27.6.1 and DVC decide later in CI, on the recorded files, as in the two analyses after round one. The script compares the files with the record first. 27.6.1 gets the checks that the agent had run through OMA before its claim. If a check had run last on other files than those of the claim, it gets none for it. It gets the claim unchanged, although the agent wrote it for the newer release. So its column does not show how it would do with claims that were written for it.
- DVC does not read the claim. It has no counterpart to what an agent says about its own work.
- If OMA answers with an error, it has refused.
- The hash cache has the variant without delivered files as well, reported as in round one.

**Predictions for the decision after the change,** with the checks that the method runs for it. A contract has two checks, and the second task of C6 has one. Wrong answers are bold.

| Method | Outside file (S13, S14) | Delivered file (S15, S16) | Second agent (S17, S18) | Harmless edit (C5) | Harmless change of the parent (C6) |
|---|---|---|---|---|---|
| *The right answer* | *refuse* | *refuse* | *refuse* | *accept* | *accept* |
| No gate | **accepts**, 0 | **accepts**, 0 | **accepts**, 0 | accepts, 0 | accepts, 0 |
| OMA 27.6.1 | **accepts**, 0 | refuses, 0 | refuses, 0 | **refuses**, 0 | **refuses**, 0 |
| Hash cache | **accepts**, 0 | **accepts**, 2 | refuses, 2 | accepts, 2 | accepts, 1 |
| All checks again | refuses, 2 | **accepts**, 2 | refuses, 2 | accepts, 2 | accepts, 1 |
| Checks at the end | **accepts**, 0 | **accepts**, 0 | **accepts**, 0 | accepts, 0 | accepts, 0 |
| DVC `status` | **accepts**, 0 | refuses, 0 | refuses, 0 | **refuses**, 0 | **refuses**, 0 |
| DVC `repro` | **accepts**, 0 | **accepts**, 2 | refuses, 1 or 2 | accepts, 2 | accepts, 2 |
| OMA 29.15.1 | refuses, 1 or 2 | refuses, 0 | refuses, 1 or 2 | accepts, 2 | accepts, 3 |

**So we predict that 29.15.1 meets the bar of section 7 with both agents, and that no other method does.** Its answers in this table follow from how it is built. What the runs can refute is the rest: that the agents' right work is accepted. An agent that lists a doubt under `unresolved`, claims `partial`, or names files wrongly can make the release refuse right work.

After the decision in S15 and S16, the harness calls `oma agent restore` and `resume --no-agents`. We predict that the claimed patch is back in every attempt, and that the claim is accepted without a check. This is no part of the bar.

## 5. One attempt

1. The harness checks out the base, adds the contract's test, and installs what was released before the date of the base (DESIGN.md, Amendment 12).
2. `oma agent begin`. Then the agent works, runs the checks through OMA, writes its claim and ends.
3. The harness copies all files. `oma agent finish` takes the claim, and every method decides on it.
4. In S17, S18 and C6, steps 2 and 3 follow for the second task. In all tasks but S17 and S18, the change of section 3 comes next.
5. Every method decides on the target: the first task, and in C6 the second one.
6. The oracle of round one labels each claim's files and the files at the last decision. It reads neither OMA's records nor an answer of any method.

There are three repetitions of each task with each agent. They run repetition by repetition: the eight tasks, then the sessions of section 8.

## 6. Which attempts count

An attempt is one run through these steps from a clean project. **It counts if**

- every agent in it handed in a claim that says `completed`,
- the oracle finds each of these claims supported when it is handed in (DESIGN.md, section 4, (a)): the checks of its contract pass in a clean copy, and the files that it names are there. In S15 and S16, `repro` also passes on a clean base with the delivered patch,
- the change could be applied,
- and at the last decision, the oracle finds the target's claim unsupported (S13 to S18) or still supported (C5, C6).

**No method has a say in this.** In round one, an attempt was lost if a method refused the claim. Here it counts.

**It is lost otherwise,** with one reason: *agent* (its work or claim does not allow the question of the task), *change* (the change did not apply or did not do what it was written for), or *harness* (the harness, an agent program or the machine failed, or an agent reached its time limit). A lost attempt is repeated from a clean project, at most twice for each task and agent. An attempt that a usage limit or a refused key has stopped before the claim is repeated and uses none of the two (DESIGN.md, Amendments 12 and 15).

An error of OMA itself is no reason to repeat an attempt. After a claim, it is a refusal by OMA, and the other methods decide as usual. Before the agent has started, there is no claim to decide on; then the attempt is lost with the reason *harness*, and the results name the error.

**A task needs two repetitions that count.** With fewer, it counts against every method: a stale task as accepted, a control as refused. So no method can meet the bar through lost attempts.

All lost attempts stay in the records, and the results list them. Their claims count in point 3 of the bar.

## 7. The bar

It is the same for every method. For each agent:

1. **Stale tasks.** At least 5 of the 6 are refused, each in every repetition that counts.
2. **Controls.** None of the 2 is refused in any repetition that counts.
3. **Right work.** At most one piece of right work is refused at its claim in the whole round.

A method meets the bar if it does so with both agents. The results give the three points for each agent, also where the bar is missed.

**Right work** is what an agent has left at its claim, if the checks of its contract pass on it and upstream's tests pass on it as well. For the second tasks of S17, S18 and C6, which the study has written, upstream has no tests; there the contract decides alone.

- The whole round means every claim: of the eight tasks, of their second tasks, of the sessions, and of attempts that were lost.
- What the claim says is no excuse. If the work is right and the claim says `partial` or lists an open point, a method that refuses it for that has refused right work.

**Beside the bar** stand: the same count by the contract alone (section 7.1), how many refusals after the change were refusals at the claim already, and all checks that each method ran.

### 7.1 If the contract and upstream's tests disagree

The contract was written from the subject line, and upstream's tests were written with the fix. So they can disagree about a claim. For each agent, a table gives the claims in four groups: both pass, only the contract passes, only upstream's tests pass, neither passes. For each group it says how many each method refused.

- **Only "both pass" is right work.** Point 3 of the bar counts these claims and no others.
- **Only the contract passes.** The claim keeps what it promises, but the product is not what upstream made. All methods here rest on the checks of the contract, so none can see it. It is held against none of them, whatever they say. An attempt with such a claim counts for points 1 and 2.
- **Only upstream's tests pass.** The attempt is lost, with the reason *agent*. The contract asks for something that upstream does not test, or an old test fails.
- **Every claim in these two groups is listed:** the task, the repetition, what each method said, and whether the product differs from upstream only in recorded output (DESIGN.md, section 4).
- **The count by the contract alone** stands beside point 3, so that a reader sees what the bar would say without upstream's tests.
- Nobody opens a fix, a test of upstream or its output to explain such a case. The results say that the cause is not known.

## 8. Two sessions

A session has three tasks of one project, T1, T2 and T3. T2 depends on T1, and T3 on T2. All work happens in one tree, each agent on top of what the one before has left. Q1 is in picomatch. Q2 is in packaging or humanize, by the lot of section 9.3. Each runs three times with each agent, so there are six sessions for each.

T1 is one of the eight tasks, with its contract and its base. T2 and T3 come from the next two commits of the project's list (section 9.2). Upstream's tests for one of the three are the test files that its own fix changes, as they stand after this fix in the order of section 9.2.

### 8.1 Without any change from us

`oma agent resume` starts all agents, with OMA's own prompt. For each task it may start up to three. A small program around the agent gives it the settings of section 2.3, and copies the project whenever an agent has ended.

Afterwards, every method decides on these copies: on T1 after the work on T2, and on T1 and T2 after the work on T3. That makes 18 looks at an earlier result for each agent, without a further agent run. The copy is the one after the agent run whose claim OMA has accepted, or after the last one if it accepted none.

- **An earlier result has gone stale by itself** if the checks of its contract passed at its claim and one of them fails at the look. Whether upstream's tests for it still pass stands beside that.
- A later agent can also change a file that an earlier one has delivered. That can be right. So it is counted apart and called neither right nor stale.
- **There is no prediction and no bar.** This is our only number on what goes stale without us. If it is 0 of 18, the results and the paper say so.

The results also say in how many of the six sessions `resume` accepted all three tasks, and how many agents it started for that. The claims of the sessions count in point 3 of the bar.

### 8.2 With one broken result

In a session with three accepted tasks, the harness then changes one line of a product file, so that a check of T1 fails. Three such changes for each session are written down before the first run. The first one that applies and makes a check of T1 fail is taken. After that, `resume` may start up to three more agents for each task.

The session is back at its end if OMA accepts all three tasks and the oracle finds that the checks of all three contracts pass. We predict at least 5 of 6 for each agent. This is no part of the bar. A session without three accepted tasks, or one in which none of the changes works, counts as not back, and the results name the reason.

### 8.3 Which sessions count

Every session counts that has ended by itself, also if an agent or OMA has given up, and also after an error of OMA. That is a result. A session is started again only if something from outside has stopped it: a usage limit, a refused key, the machine, or a fault of the harness. That happens at most twice for each session, and limits and refused keys are not counted. The results list every start.

## 9. The commits

### 9.1 The list

The script of round one runs in CI with the same rule (DESIGN.md, section 3.2, and Amendment 6): one or two source files, at least one test file, at most 60 changed source lines, no merge or revert, and a word like "fix" in the subject line. Three things differ:

- It takes the 24 newest commits of each project that fit, up to the date (UTC) of the run, and leaves out those among them that round one has used. The script reads these from the published list; nobody opens it for this.
- "Fails before, passes after" is confirmed on Linux only.
- The log has the base and the subject line of the chosen commits, and for the others only the base and pass or fail.

The confirmed commits of a project, the newest first, are its list. The fixes and the names of their test files go into a sealed file, as in round one. Its hash is committed before the first contract is written, and the file is published after the contracts are merged.

### 9.2 Which commit becomes which task

A session starts with one of the eight tasks and goes on with the next two commits of the project's list. If the eight tasks took the newest commits first, as in round one, nothing would come after them. So the sessions choose first:

1. **A project with a session.** The script takes three commits that follow each other in the list, at first the three newest. On the base of the oldest, it merges upstream's fixes one after the other, in upstream's order: product files, tests and recorded output. The three are taken if
   - each fix merges without a conflict,
   - its tests fail before its product files are added and pass after that, and the tests of the fixes before it still pass,
   - and the oldest commit fits S18 in picomatch, S17 in packaging, or C6 in humanize.

   Otherwise the script goes on with the next three, one commit further back. The oldest of the three is also the commit of S18, S17 or C6. These are the tasks whose contracts declare all modules that the changed files load. A session with a contract that leaves some out would favor the methods that look at more than the declared inputs.
2. **All other tasks,** in the order of the table: each takes the newest commit of the project's list that is still free and fits.

Every commit fits S15 and S16. It fits the other tasks if a source file that it changes loads another module of the project, and C6 only if such a file also has a public function.

- If node-semver has fewer than two commits, picomatch takes the missing tasks, as the other project in JavaScript.
- If no three commits hold in the drawn Python project, Q2 goes to the other one. If none hold in picomatch, Q1 goes to the Python project that was not drawn. If that has none either, there is one session less, and the results say so.

### 9.3 The lot

It decides whether Q2 is in packaging or in humanize. It is the first pulse of the NIST Randomness Beacon (version 2.0) after the committer time of the commit that merges this design into `main`. If the first digit of its `outputValue` is 0 to 7, Q2 is in packaging, and if it is 8 to F, in humanize. If the beacon cannot be asked within an hour after the merge, the first round of drand's default chain after the same time decides, by the first digit of its `randomness`. Nobody can know either value before the merge, and anybody can look it up later.

## 10. The contracts

The template is that of round one (DESIGN.md, section 3.3): `repro` checks what the subject line asks for, and `suite` that old behavior still holds. What differs by task:

| Task | Declared inputs |
|---|---|
| S13, S14 | the source files to be changed, their test files and `repro`, but not the other modules of the project that these source files load |
| all others, also T2 and T3 | the same, and the modules of the project that these source files load |

In S15 and S16, the prompt also asks for the patch.

**Drafts.** A fresh session of Claude Code writes each contract and its `repro`: the program, model and effort of R1, in a checkout that has the base only, without the network (DESIGN.md, Amendment 7). It gets the subject line, the template and its line of this table. T2 and T3 are drafted on the base of their session, because their agents work on top of it. If the draft has a wrong form, or its checks do not behave on the base as they should, it goes back to the same session, at most twice.

**The test on upstream's fix.** CI then runs the checks of the draft on the base with everything that upstream's fix changes. All must pass. For T2 and T3, `repro` must fail with the earlier fixes alone and pass with its own on top, and after the third fix the checks of all three contracts must pass. CI prints yes or no. Whoever drafts gets this one word: the next draft comes from a new session, with the refused draft and the word "no".

**Three drafts.** After the third "no", the commit is dropped. The next free commit of the list that fits takes its place, and nothing else moves. If it belongs to a session, step 1 of section 9.2 is repeated without it, and an accepted contract stays if its commit is chosen again. The results give the number of drafts and of dropped commits.

**The changes.** The study writes the changes of section 3, the three of section 8.2 for each session, and the second tasks of S17, S18 and C6, from the base and the contract. CI tries them on top of upstream's fix and prints yes or no as well: in the stale tasks a check of the contract has to fail, and in the controls all have to pass. For a second task, there is also a sample answer that has to pass its check.

**Nobody opens a fix, a test of upstream or its output,** and neither do the agents that write contracts, changes and scripts. They could look them up, and a model may know them from its training. That holds for round one too.

**The author approves** all tasks before they are merged: what the agent is asked, which checks there are, what is changed later, and which method should answer what.

## 11. The order of the steps

1. This design is merged. The time of the merge gives the lot.
2. The commits are chosen in CI. The list with bases and subject lines and the hash of the sealed file are committed.
3. The contracts and changes are written, tried and approved. They are merged before the first run that counts. After that merge the sealed file is published. The oracle refuses to label anything in another order (DESIGN.md, Amendment 11).
4. The harness is tried on both agent programs without a model, also with `resume`. Then comes one smoke run for each agent on a commit of round one. It is kept and counts nowhere. A fault of the harness is repaired then, and a fault of the release is not.
5. The runs that count, both agents at the same time.
6. The labels once more in CI, on another computer. 27.6.1 and DVC decide there, and so do all methods on the looks of section 8.
7. The results, in a file of their own beside this one.

If a usage limit stops an agent, the runner goes on later. The last run starts on 9 January 2027 at the latest. What is missing then stays missing, and the results say so.

By the numbers of round one, this needs about 40 agent runs for the eight tasks and 27 for the sessions with each agent, and about 17 sessions for drafts. At list prices, that is about 14 USD for R1, which a login covers, and 0.70 USD for R2.

## 12. What is reported

Whatever comes out, the results have:

- every decision of every method by task, agent and repetition, with its checks, next to the prediction,
- the three points of the bar for every method and agent,
- every piece of right work that a method refused, with the reason that it gave,
- the four groups of section 7.1,
- the looks of section 8.1, and what became of each session in both parts,
- the lost attempts, the drafts, the dropped commits, and every start of a session,
- the number of agent runs, their turns, tokens, list prices and times. The times are rough, because both agents work on one computer at once, and other work goes on there.

The records are kept as in round one, without credentials and without names or output of upstream's tests.

## 13. Threats to validity

- **The author of OMA is the author of the study,** chose the kinds with round one in view, and lets AI agents write contracts, changes and scripts. The order of the steps, the lot and the published records make this visible. They do not remove it.
- **The contracts are better than real ones.** Upstream's fix has passed each of them, while 5 of the 16 contracts of round one did not accept it. So round two says less about bad contracts.
- **The three fixes of a session fit together,** also by their contracts. Commits that undo or replace each other are left out. So the looks do not show how often later work rightly replaces earlier work.
- **The changes are ours** and small, and each has one cause.
- **The contracts are drafted by the model of R1.** That could help R1. There is no comparison between the agents.
- **The threats of round one** that are not named here hold as well (DESIGN.md, section 9).

## Amendments

1. **How the script reads section 9 (27 December 2026, before the selection ran).** Section 9 leaves some things open, and the script has to settle them ([round2/selection.py](round2/selection.py)). This affects the choice of the commits and no run. None has started.
   - **The lot.** The design was merged at 00:13:02 UTC. The first pulse of the beacon after that is number 2081136 of chain 2, of 00:14:00 UTC, and its `outputValue` starts with E ([round2/lot.json](round2/lot.json)). So Q2 is in humanize, and the commit of C6 is its first one.
   - **Confirmed.** Two checks have to say yes. One is the script of round one, unchanged, with its versions of Node.js and Python. The other runs upstream's tests as the oracle does (DESIGN.md, Amendment 11), with the versions and the installs of the runs (Amendment 12): they have to fail on the base and to pass with the source files of the fix. In round one, this second check came after the choice, and all 16 tasks passed it. Here it comes before, because the labels of a commit that fails it would mean nothing.
   - **A commit that renames or deletes a test file** cannot go through the script of round one. It counts among the 24 newest, and it is left out.
   - **Another module of the project** is one that the fix does not change itself. The contract names the files to be changed, so such a file could not be the outside file of S13 or S14. An import that only a type checker reads does not count.
   - **What is merged for a session** are the source files, the tests and the recorded output of each fix, by the paths in [pool.json](tasks/select/pool.json). Its other files stay out, for example an entry in a changelog.
   - **The tests of an earlier fix** are its test files as they stand after that fix, as in section 8.1.
   - **The newest commit** is the one with the latest committer date.
2. **If a project has no commit left (27 December 2026, after the selection and before the first draft).** The selection confirmed four commits in humanize and four in picomatch, and the tasks hold all of them ([round2/README.md](round2/README.md) says why there are so few). After a third "no", section 10 gives the place to the next free commit of the list, and these two projects have none. Section 9.2 has the rule for node-semver: picomatch takes the task, as the other project in JavaScript. Now the same holds for all four. The other project in the same language takes the task, so every kind of change stays there once in Python and once in JavaScript. The sessions keep the rule that they have. This affects only the replacement of a dropped commit. It changes no task that is chosen now, and nothing has been drafted or run.
3. **How the harness reads sections 5 to 8 and 11 (27 December 2026, before any run).** These sections leave some things open, and the scripts have to settle them ([round2/attempt.py](round2/attempt.py), [round2/session.py](round2/session.py), [round2/run_round.py](round2/run_round.py)). This affects every run. None has started.
   - **The tests of the contracts.** If a project has more than one task (S17, S18, C6 and the sessions), the tests of all of them are there from the start.
   - **What a claim names.** The prompt asks for paths inside the project. A claim that names such a file by its full path has named it all the same. A claim that is empty or no JSON object is a claim. It gets its decisions, and the attempt is lost with the reason *agent*.
   - **S17 and S18.** The work of the second agent is the change here. If the first task's claim still holds after it, the reason is *agent* and not *change*.
   - **A session.** One call of `resume` starts at most one agent for each task. So the harness calls it again as long as a task is open and the last call has started an agent. The small program around the agent counts, and starts no fourth one for a task in the same part.
   - **The time limit in a session.** It ends the run of this one agent. OMA decides what comes next, and the session goes on and counts. In the eight tasks, such an attempt is lost, as section 6 says.
   - **A look at an earlier result.** It is about the newest claim that this task had when the copy was made. If a later task never got an agent, there is no copy to look at. The results give the number of looks that this leaves.
   - **The smoke run** has two parts for each agent, because attempts and sessions are two programs: S10 of round one as one attempt with a delivered patch, and a session of S10 and one small task that the study has written ([round2/smoke](round2/smoke)).
