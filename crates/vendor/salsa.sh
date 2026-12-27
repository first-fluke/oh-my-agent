#!/usr/bin/env bash
# Makes `salsa/` anew: the crate as it is published, with what `salsa.patch` changes, and without its tests, benches and
# examples, which no build reads. CI does the same and compares.
set -euo pipefail

version=0.29.0
# The `checksum` that Cargo.lock has for this version as long as nothing takes its place.
hash=9843d333573a320f84e919104645308e096fb1baa25338880e37074f9eace430

cd "$(dirname "$0")"
new=$(mktemp -d)
trap 'rm -rf "$new"' EXIT
curl -fsSL --retry 3 --output "$new/crate" "https://static.crates.io/crates/salsa/salsa-$version.crate"
echo "$hash  $new/crate" | shasum -a 256 --check --quiet
tar -xzf "$new/crate" -C "$new"
rm -rf salsa
mkdir salsa
mv "$new/salsa-$version"/{Cargo.toml,LICENSE-APACHE,LICENSE-MIT,README.md,src} salsa
patch --strip 1 --fuzz 0 --directory salsa < salsa.patch
