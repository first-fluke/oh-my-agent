#!/bin/bash
# Compares what walkthrough.sh prints with output-27.6.1.txt, for example: ../walkthrough.sh | ../compare.sh
# IDs, process numbers, folders and times are new in every run, so they do not count. The exit status is 1 if anything else differs.
set -o pipefail
cd "$(dirname "$0")" || exit 2
plain() {
  sed -E -e 's/[0-9a-f]{8}-([0-9a-f]{4}-){3}[0-9a-f]{12}/<ID>/g' -e 's/time=[0-9.]+ms/time=<time>/' \
    -e 's/PID [0-9]+/PID <number>/' -e 's|Inspect [^ ]*/agent-runs/|Inspect <folder>/agent-runs/|' -e 's/\(from "[^"]*"\)/(from <folder>)/'
}
plain | diff <(plain < output-27.6.1.txt) - && echo "The same as output-27.6.1.txt, but for IDs, process numbers, folders and times."
