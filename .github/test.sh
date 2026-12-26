#!/usr/bin/env bash
# What each machine of the merge job does with what main would be: checks it out, tests it and leaves the results in a
# folder. It runs a stranger's code, so the job that starts it can only read. All in one function, because bash reads a
# script while it runs it, and checking out replaces this file.
set -euo pipefail

all() {
  local results="$RUNNER_TEMP/results" from="https://github.com/$GITHUB_REPOSITORY/releases/download/libraries" fast=()
  mkdir -p "$results"
  git update-ref refs/remotes/origin/main "$MAIN"
  git fetch --quiet candidate.bundle candidate
  rm candidate.bundle
  # The id was made by the job that judged the change. No other commit can have it.
  git checkout --quiet --detach "$COMMIT"
  sudo apt-get update -q && sudo apt-get install -yq libasound2-dev
  # Last night's libraries and reference data. Cargo builds again what doesn't fit, and a checksum judges each file, so
  # without them it only takes longer.
  curl --fail --silent --show-error --location "$from/$MACHINE.tar.zst" | tar --zstd -xf - || rm -rf target
  mkdir -p ~/.cache/heliopause
  curl --fail --silent --show-error --location "$from/fetched.tar" | tar -xf - -C ~/.cache/heliopause || true
  cargo xtask fetch
  [[ $CHECKS == full ]] || fast=(--fast)
  echo "Commit $COMMIT, the $CHECKS checks" | tee "$results/verify.txt"
  cargo xtask verify "${fast[@]}" 2>&1 | tee -a "$results/verify.txt"
  [[ $CHECKS != full ]] || cp out/conformance/results.json "$results/"
}

all
exit
