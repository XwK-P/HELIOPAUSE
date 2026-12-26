#!/bin/bash
# not committed: run the checks, then commit
export CARGO_BUILD_JOBS=2
cargo clippy --release -p helio-shape --all-targets 2>&1 | grep -A8 -E "^(error|warning: [^uw])" | head -60
if ! cargo test --release -p helio-shape > out/test.txt 2>&1; then
  grep -E "^error|panicked" -A6 out/test.txt | cut -c1-900; exit 1
fi
git add crates && git commit -qm "$1

Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_015kwLCSdcmZohPC7n7MpYCa"
git log --oneline | head -1
