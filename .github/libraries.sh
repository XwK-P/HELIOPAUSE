#!/usr/bin/env bash
# Tests main from nothing, keeps what was found about each row, and packs the libraries that Cargo compiled for it, also if
# a check fails: docs/tech/07, section 8.
set -euo pipefail

passed=true
# Runs one of our commands and keeps its results under the name that comes first.
check() {
  local results="$RUNNER_TEMP/results"
  cargo xtask "${@:2}" || passed=false
  mkdir -p "$results"
  mv out/conformance/results.json "$results/$1.json" || passed=false
}

source .github/ready.sh
cargo xtask fetch
check quick verify
# The pictures of the slow tests are drawn on Linux only.
[[ $RUNNER_OS != Linux ]] || check slow conform --slow
# Our flights as this machine computes them. The job `compare` reads it.
cargo run --quiet --release --locked --package conformance-same-bits -- fly "$RUNNER_TEMP/results/same-bits.txt" || passed=false
# The scripts beside our documents, also those that `verify` leaves out.
[[ $MACHINE != linux ]] || cargo xtask scripts --all || passed=false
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
