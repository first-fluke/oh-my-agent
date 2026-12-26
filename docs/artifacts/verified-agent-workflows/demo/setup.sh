#!/bin/bash
# Prepares the demonstration in the folder node-semver next to this script. Needs Git, Node.js, npm and the network.
# The commit is the state of node-semver before the fix of task S10. The steps copy the report and the claims, because an
# agent writes them after `begin`. Newer releases of OMA refuse a claim file from before that.
set -eu
cd "$(dirname "$0")"
for p in git node npm; do command -v "$p" > /dev/null || { echo "$p is missing, see README.md"; exit 1; }; done
git clone -q https://github.com/npm/node-semver
cd node-semver
git checkout -q 1d28d5e82de16163daf721a7c76fff93e0d333ab
npm install --no-fund --no-audit --loglevel=error
mkdir -p test/study .agents/results
cp ../files/S10.js test/study/
cp ../files/plan-demo.json .agents/results/
git add test/study
git -c user.name=demo -c user.email=demo@example.org commit -qm "add the reproduction test of S10"
echo "Ready. Now: cd node-semver"
