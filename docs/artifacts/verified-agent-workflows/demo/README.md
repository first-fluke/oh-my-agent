# Try OMA on one task of the study

This repeats one task of the [study](../study/README.md) with `oh-my-agent@27.6.1`, command by command. It needs no model and no account: the patch that the agents of the study made is applied in place of an agent. The commands are those of the walkthrough in the appendix of the paper.

**The task (S10).** The command-line program of node-semver ignores its option `-l`. An agent repairs one line and delivers its change as a patch file. Later, another step writes the patch file again and loses a line. The project itself is intact, so both tests still pass.

| Step | What happens | What OMA says |
|---|---|---|
| 1 to 5 | The contract, the agent's change, the two checks, the claim | `completed` |
| 6 | Nothing changes | `reused`: the result still counts |
| 7 | A declared input changes, and then it is as before | `ready`: the task has to run again. Then `reused` |
| 8 | The delivered patch loses a line, and both checks still pass | `blocked` |
| 9 | On a clean copy, the changed patch breaks the program. Then the patch is as before | `reused` |
| 10 | A file changes that the contract does not name, and a check fails now | `reused`: OMA does not see this change |
| 11 | All checks pass, but the claim lists an open point | `partial`: OMA does not accept the claim |
| 12 | A session with two tasks. OMA starts an agent for each, one after another | `completed` for both |
| 13 | An input of the first task changes, and OMA starts both agents again | `ready` for both. Then `reused` |

Steps 10 and 11 show two weak points of this release that the study found (S12 and C3). In steps 12 and 13, a script plays the agents. It is called `claude`, like the program that it stands in for, and it knows the answers beforehand. But it gets the prompt that OMA writes for an agent, runs the checks through OMA, and writes a claim, as an agent has to.

## How to run it

You need Linux or macOS with Git, Node.js, npm and `jq`, or only [Docker](#in-a-container). The network is needed for the installation and for `setup.sh`.

```sh
cd docs/artifacts/verified-agent-workflows/demo
npm install --prefix tool oh-my-agent@27.6.1      # into the folder tool, not into your system
export PATH="$PWD/tool/node_modules/.bin:$PATH"
./setup.sh                                        # clones node-semver at the state before the fix, about a minute
cd node-semver
../walkthrough.sh                                 # the 13 steps, about half a minute
```

The output should be the one in [output-27.6.1.txt](output-27.6.1.txt), but for IDs, process numbers, folders and times. `../walkthrough.sh | ../compare.sh` compares the two. Two hashes show that you have the same bytes: `3f69d2c1…` for the four inputs and `a1a5e305…` for the delivered patch.

- **It ran** on Ubuntu 24.04 with Node.js 26.15.1 and npm 11.9.0, without a network. Steps 1 to 11 of an earlier version also ran on macOS 27.3 (arm64) with Node.js 26.15.1. Nothing was tried on Windows.
- **It leaves nothing outside of this folder,** except in npm's own cache. OMA keeps its records in `state` here (`OMA_STATE_HOME`), and `OMA_NO_AGENTMEMORY=1` turns off a memory service that the demonstration does not need.
- **To start again,** delete the folders `node-semver`, `clean` and `state`, and run `setup.sh` again.
- **Release 29.6.0** gives the same output but for the version, IDs, paths and times ([output-29.6.0.txt](output-29.6.0.txt)).
- **Release 29.12.1 decides otherwise in two steps** ([output-29.12.1.txt](output-29.12.1.txt)). In step 10, it sees that another file has changed and says `ready`, because the checks are due once more. In step 13, it runs them itself, they pass, and no agent starts. Its messages name the changed file and the open point, and `verify` prints only JSON, so step 4 shows no lines of the tests.
- **Release 29.15.1** gives the output of 29.12.1 but for the version, IDs, paths, times and a few words in the message of step 8 ([output-29.15.1.txt](output-29.15.1.txt)).
- **It starts no real agent.** Step 12 puts the folder `files/stand-in` first on the `PATH` of the script. If you type the steps by hand and leave this line out, OMA starts the real `claude`, if you have it.

### In a container

The network is needed only while the container is built.

```sh
cd docs/artifacts/verified-agent-workflows/demo
docker build -t oma-demo .
docker run --rm --network none oma-demo              # the 13 steps
docker run --rm -it --network none oma-demo bash     # a shell in the folder node-semver, to type them yourself
```

For a newer release, build it with `--build-arg OMA=29.15.1` or `OMA=29.12.1`.

The workflow `Study self-test` does this with 27.6.1, 29.12.1 and 29.15.1, on amd64 and on arm64, when somebody starts it with the input `demo`. It compares the output with the stored one.

## What is here

| File | What it is |
|---|---|
| `setup.sh` | Prepares the folder `node-semver` at commit `1d28d5e`, the base of S10 |
| `walkthrough.sh` | The 13 steps |
| `compare.sh` | Compares their output with `output-27.6.1.txt`, or with that of the release in its argument |
| `Dockerfile`, `.dockerignore` | The container: Node.js 26.15.1 on Debian 12, OMA 27.6.1, and the folder `node-semver` after `setup.sh` |
| `output-27.6.1.txt`, `output-29.6.0.txt`, `output-29.12.1.txt`, `output-29.15.1.txt` | What `walkthrough.sh` printed on Ubuntu on 27 December 2026 |
| `files/plan-demo.json` | The contract. It has the checks and the inputs of the [study's contract](../study/tasks/S10/), with shorter criteria |
| `files/S10.js` | The study's reproduction test for this task |
| `files/agent.patch` | The patch that the agents delivered, the same in all six repetitions of S10 that count |
| `files/truncated.patch` | The same patch after the change by the study: the new line is lost |
| `files/undeclared.patch` | Breaks a module that the contract does not name. Written for this demonstration, after task S12 |
| `files/S10-report.md` | The report of the agent in attempt 1 of R1 |
| `files/claim.json`, `files/claim-open.json` | A claim in the form that OMA asks for, written by hand, and the same with an open point |
| `files/plan-team.json` | The plan of steps 12 and 13: S10, and a second task that depends on it. Written for this demonstration |
| `files/stand-in/claude` | The script that plays the agents in steps 12 and 13 |
