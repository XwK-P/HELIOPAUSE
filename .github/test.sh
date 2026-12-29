#!/usr/bin/env bash
# What each machine of the merge job does with what main would be: checks it out, tests it and leaves the results in a
# folder. It runs a stranger's code, so the job that starts it can only read. All in one function, because bash reads a
# script while it runs it, and checking out replaces this file.
set -euo pipefail

all() {
  local results="$RUNNER_TEMP/results" from="https://github.com/$GITHUB_REPOSITORY/releases/download/libraries" checks=(verify)
  mkdir -p "$results"
  echo "Commit $COMMIT, the $CHECKS checks${PART:+, part $PART of the slow ones}" | tee "$results/verify.txt"
  if [[ -n ${PART:-} ]]; then
    checks=(conform "--slow=$PART")
    [[ $CHECKS == full ]] || return 0
  elif [[ $CHECKS == fast ]]; then
    checks+=(--fast)
  fi
  source .github/ready.sh
  # The libraries that main has. If they can't be fetched, that isn't the fault of the change, and no check is blamed for it.
  cargo fetch --quiet --locked
  git update-ref refs/remotes/origin/main "$MAIN"
  git fetch --quiet candidate.bundle refs/heads/candidate
  rm candidate.bundle
  # The id was made by the job that judged the change. No other commit can have it.
  git checkout --quiet --detach "$COMMIT"
  # The same for those that the change brings along. Whatever else Cargo finds wrong with them, the checks say.
  if ! cargo fetch --quiet --locked 2> "$RUNNER_TEMP/fetch.txt"; then
    cat "$RUNNER_TEMP/fetch.txt"
    ! grep -qE 'failed to download|download of .* failed|successful HTTP response' "$RUNNER_TEMP/fetch.txt" || exit 1
  fi
  # Last night's libraries and reference data. Cargo builds again what doesn't fit, and a checksum judges each file, so
  # without them it only takes longer.
  curl --fail --silent --show-error --location "$from/$MACHINE.tar.zst" | tar --zstd -xf - || rm -rf target
  mkdir -p ~/.cache/heliopause
  curl --fail --silent --show-error --location "$from/fetched.tar" | tar -xf - -C ~/.cache/heliopause || true
  cargo xtask fetch
  cargo xtask "${checks[@]}" 2>&1 | tee -a "$results/verify.txt"
  [[ $CHECKS == full ]] || return 0
  cp out/conformance/results.json "$results/"
  [[ ${PART:-} != slow ]] || return 0
  # Our flights as this machine computes them. `settle` compares it with the others.
  if ! cargo run --quiet --release --locked --package conformance-same-bits -- fly "$results/same-bits.txt" 2>&1 | tee -a "$results/verify.txt"; then
    echo "FAIL  the flights that are compared between machines" | tee -a "$results/verify.txt"
    exit 1
  fi
}

all
exit
