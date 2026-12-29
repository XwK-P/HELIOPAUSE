#!/usr/bin/env bash
# Whether these machines computed our flights alike: compare.sh <the commit they flew> <machine> ...
# Their sheets lie in handed/results-<machine>/. They are only read, and the comparison says which one is missing.
set -euo pipefail
for machine in "${@:2}"; do
  mkdir -p "sheets/same-bits-$machine"
  cp "handed/results-$machine/same-bits.txt" "sheets/same-bits-$machine/" || true
done
SAME_BITS="$PWD/sheets" SAME_BITS_COMMIT="$1" SAME_BITS_OF="${*:2}" cargo xtask conform TST-07
