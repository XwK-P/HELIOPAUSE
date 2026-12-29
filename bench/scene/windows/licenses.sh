#!/bin/bash
# Prints the license of every library inside the program for a target, with the text that came with it.
set -euo pipefail
cd "$(dirname "$0")/../../.."

cargo tree --locked --package helio-game --target "$1" --edges normal,no-proc-macro --prefix none --format '{p}|{l}|{r}' | sed 's, (\*)$,,' | sort -u | while IFS='|' read -r package license source; do
  read -r name version rest <<< "$package"
  # Ours are the ones with a path behind the version.
  [[ $rest == *"("* ]] && continue
  printf '\n==== %s %s: %s\n%s\n' "$name" "${version#v}" "$license" "$source"
  texts=("${CARGO_HOME:-$HOME/.cargo}"/registry/src/*/"$name-${version#v}"/{LICEN[CS]E,COPYING,NOTICE,license}*)
  for text in "${texts[@]}"; do
    if [ -f "$text" ]; then printf '\n'; cat "$text"; fi
  done
done
