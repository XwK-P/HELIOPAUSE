#!/usr/bin/env bash
# Tests main from nothing and packs what Cargo built for it, also if a check fails: docs/tech/07, section 8.
set -euo pipefail

sudo apt-get update -q && sudo apt-get install -yq libasound2-dev
cargo xtask fetch
passed=true
cargo xtask verify || passed=false
# Our own crates are built again wherever this is unpacked, because their files are newer there.
rm -rf target/*/incremental target/*/*/incremental
tar -cf - target | zstd -q -T0 -10 -o "$RUNNER_TEMP/$MACHINE.tar.zst"
ls -l "$RUNNER_TEMP/$MACHINE.tar.zst"
[[ $passed == true ]]
