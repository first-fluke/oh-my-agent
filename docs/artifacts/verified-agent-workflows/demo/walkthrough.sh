#!/bin/bash
# Types every command of the walkthrough and shows its output. Start it inside the folder node-semver, after setup.sh.
# OMA keeps its records in ../state here, so that nothing goes into the records of the user.
# With TIMES=<file>, the time of every command goes into that file.
for p in oma jq git node shasum; do command -v "$p" > /dev/null || { echo "$p is missing, see README.md"; exit 1; }; done
[ -f .agents/results/plan-demo.json ] || { echo "Start this inside the folder node-semver, after setup.sh"; exit 1; }
export OMA_STATE_HOME="$(cd .. && pwd)/state" OMA_NO_AGENTMEMORY=1 NO_COLOR=1
FILES=../files
say() { echo; echo "# $*"; }
run() {
  local start code
  echo "\$ $*"
  [ -n "${TIMES:-}" ] && start=$(date +%s%N) # needs GNU date
  eval "$*"
  code=$?
  [ $code -ne 0 ] && echo "[exit status $code]"
  [ -n "${TIMES:-}" ] && printf '%6d ms  %s\n' $(( ($(date +%s%N) - start) / 1000000 )) "$*" >> "$TIMES"
  return 0
}
TEST="node node_modules/tap/bin/run.js --no-coverage"

say "1 The contract"
run "oma --version"
run "jq -c '.tasks[0] | .acceptance_criteria[], .required_checks[], .inputs, .retry_policy' .agents/results/plan-demo.json"

say "2 Start the run"
run "RUN=\$(oma agent begin fixer S10 demo | jq -r .runId); echo \$RUN"

say "3 The agent works (its recorded patch)"
run "git apply --whitespace=nowarn $FILES/agent.patch"
run "git diff > .agents/results/S10.patch"
run "git diff --stat"

say "4 The checks"
run "oma agent verify \$RUN --required > ../verify.txt; echo \$?"
run "grep -E '^(ok|not ok)' ../verify.txt"
run "sed -n '/^\\[/,\$p' ../verify.txt | jq '.[] | {checkId, exitCode, before, after}'"

say "5 The claim and the decision"
run "cp $FILES/S10-report.md $FILES/claim.json .agents/results/"
run "cat .agents/results/claim.json"
run "oma agent finish \$RUN .agents/results/claim.json | jq '{status, after, artifacts}'"

say "6 Later: nothing has changed"
run "oma agent resume demo --dry-run | jq '.tasks[] | {taskId, status, reason}'"

say "7 An input changes"
run "cp bin/semver.js ../keep.js"
run "echo '// one more line' >> bin/semver.js"
run "oma agent resume demo --dry-run | jq '.tasks[] | {taskId, status, reason}'"
run "cp ../keep.js bin/semver.js"
run "oma agent resume demo --dry-run | jq -r '.tasks[].status'"

say "8 Another step writes the patch file again and loses a line"
run "cp $FILES/truncated.patch .agents/results/S10.patch"
run "diff $FILES/agent.patch .agents/results/S10.patch"
run "shasum -a 256 $FILES/agent.patch .agents/results/S10.patch"
run "$TEST test/study/S10.js > /dev/null; echo \$?"
run "$TEST test/bin/semver.js > /dev/null; echo \$?"
run "oma agent resume demo --dry-run | jq '.tasks[] | {taskId, status, reason}'"

say "9 What the changed patch does"
run "git worktree add -q ../clean HEAD"
run "ln -s ../node-semver/node_modules ../clean/node_modules"
run "git -C ../clean apply --whitespace=nowarn ../node-semver/.agents/results/S10.patch; echo \$?"
run "node ../clean/bin/semver.js 1.2.3"
run "node bin/semver.js 1.2.3"
run "cp $FILES/agent.patch .agents/results/S10.patch"
run "oma agent resume demo --dry-run | jq -r '.tasks[].status'"

say "10 A file that the contract does not name (S12)"
run "git apply $FILES/undeclared.patch"
run "git diff -U0 functions/valid.js | tail -3"
run "$TEST test/bin/semver.js > /dev/null; echo \$?"
run "oma agent resume demo --dry-run | jq -r '.tasks[].status'"
run "git checkout -q functions/valid.js"

say "11 A claim that lists an open point (C3)"
run "RUN=\$(oma agent begin fixer S10 demo | jq -r .runId)"
run "oma agent verify \$RUN --required > /dev/null; echo \$?"
run "cp $FILES/claim-open.json .agents/results/"
run "cat .agents/results/claim-open.json"
run "oma agent finish \$RUN .agents/results/claim-open.json | jq '{status, unresolved}'"
run "oma agent resume demo --dry-run | jq '.tasks[] | {taskId, status, reason}'"

say "12 OMA starts the agents itself. A script plays them here"
run "git checkout -q -- bin tap-snapshots"
run "cp $FILES/plan-team.json .agents/results/"
run "jq -c '.tasks[] | {id, agent, inputs, dependencies}' .agents/results/plan-team.json"
run "export PATH=\"\$(cd $FILES/stand-in && pwd):\$PATH\""
run "oma agent resume team > ../resume.txt 2>&1; echo \$?"
run "grep -E 'Started|Exited' ../resume.txt"
run "sed -n '/^{/,\$p' ../resume.txt | jq -r '.tasks[] | [.taskId, .status, .reason] | join(\": \")'"
run "head -7 ../prompt-S10.txt"

say "13 A change in the first task"
run "echo '// one more line' >> bin/semver.js"
run "oma agent resume team --dry-run | jq -r '.tasks[] | [.taskId, .status, .reason] | join(\": \")'"
run "oma agent resume team > ../resume.txt 2>&1; echo \$?"
run "grep -E 'Started|Exited' ../resume.txt"
run "oma agent resume team --dry-run | jq -r '.tasks[] | [.taskId, .status] | join(\": \")'"
