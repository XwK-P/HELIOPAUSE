#!/usr/bin/env bash
# How far a change moved our flights: flies them with main on this machine and holds the change's sheet of Linux beside it.
# It runs in the folder of main, where compare.sh has left the sheets.
set -euo pipefail
mkdir -p moved/same-bits-linux-after moved/same-bits-linux-before
cp sheets/same-bits-linux/same-bits.txt moved/same-bits-linux-after/
cargo run --quiet --release --locked --package conformance-same-bits -- fly moved/same-bits-linux-before/same-bits.txt
# It says no where something differs, and that is why we ask.
cargo run --quiet --release --locked --package conformance-same-bits -- compare moved || true
