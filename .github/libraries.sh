#!/usr/bin/env bash
# Tests main from nothing and packs the libraries that Cargo compiled for it, also if a check fails: docs/tech/07, section 8.
set -euo pipefail

source .github/ready.sh
cargo xtask fetch
passed=true
cargo xtask verify && cargo xtask conform --slow || passed=false
# Our own crates are built again wherever this is unpacked, because their files are newer there.
cargo clean --workspace --locked
rm -rf target/*/incremental
# Whoever passes on a library passes on its license too.
mkdir -p target/licenses
(cd "$CARGO_HOME"/registry/src/*/ && find . -mindepth 2 -maxdepth 2 -type f \
  \( -iname 'licen[cs]e*' -o -iname 'unlicense*' -o -iname 'copying*' -o -iname 'copyright*' -o -iname 'notice*' \) -print0 |
  tar --null -cf - -T -) | tar -xf - -C target/licenses
tar -cf - target | zstd -q -T0 -10 -o "$RUNNER_TEMP/$MACHINE.tar.zst"
ls -l "$RUNNER_TEMP/$MACHINE.tar.zst"
[[ $passed == true ]]
