#!/usr/bin/env bash
# The sources of `ty` for a build of crates/, before the first command of Cargo.
#
# Cargo fetches a commit with everything that came before it, and for Ruff that
# is 190 MB in place of 17, in every cache as well. So this puts the commit alone
# into the folder where Cargo looks first. If Cargo ever looks somewhere else,
# the build only takes longer.
set -euo pipefail

# Some paths of Ruff are too long for Windows.
git config --global core.longpaths true

ruff=https://github.com/astral-sh/ruff
lock=$(dirname "$0")/../../crates/Cargo.lock
commit=$(sed -n "s|^source = \"git+$ruff?rev=.*#\(.*\)\"$|\1|p" "$lock" | head -n 1)
folder=${CARGO_HOME:-$HOME/.cargo}/git/db/ruff-b18f69e2b025fac7
git init --quiet --bare "$folder"
if ! git -C "$folder" cat-file -e "$commit" 2>/dev/null; then
  git -C "$folder" fetch --quiet --depth 1 "$ruff" "+$commit:refs/commit/$commit"
fi
