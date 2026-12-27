#!/usr/bin/env bash
# Lets a build of crates/ take the crates of `ty` from the cache, before the
# first command of Cargo.
#
# They all use `salsa`, which is a copy in this repository. Cargo builds such a
# folder again when its files are newer than what it has made of them, and with
# it whatever uses it. A checkout makes every file new, and the cache leaves out
# what lies in crates/. So here Cargo gets the copy from another folder, in which
# the times stay the same. A copy that has changed gets a folder with another
# name.
set -euo pipefail

root=$(dirname "$0")/../..
home=${CARGO_HOME:-$HOME/.cargo}
folder=$home/salsa-$(git -C "$root" rev-parse --short HEAD:crates/vendor/salsa)
cp -R "$root/crates/vendor/salsa" "$folder"
find "$folder" -exec touch -t 202601010000 {} +
if [ "${OS-}" = Windows_NT ]; then folder=$(cygpath --mixed "$folder"); fi
printf '[patch.crates-io]\nsalsa = { path = "%s" }\n' "$folder" >> "$home/config.toml"
