#!/bin/bash
# Prints the license of every library inside the program for a target, with its text. Where a library came without one,
# the text is in the folder `licenses` beside this file, or it is Apache's, which stands once at the end.
set -euo pipefail
cd "$(dirname "$0")/../../.."
kept=bench/scene/windows/licenses

cargo tree --locked --package helio-game --target "$1" --edges normal,no-proc-macro --prefix none --format '{p}|{l}|{r}' | sed 's, (\*)$,,' | sort -u | while IFS='|' read -r package license source; do
  read -r name version rest <<< "$package"
  # Ours are the ones with a path behind the version.
  [[ $rest == *"("* ]] && continue
  printf '\n==== %s %s: %s\n%s\n' "$name" "${version#v}" "$license" "$source"
  found=
  for text in "${CARGO_HOME:-$HOME/.cargo}"/registry/src/*/"$name-${version#v}"/{LICEN[CS]E,COPYING,NOTICE,license}* "$kept/$name.txt"; do
    if [ -f "$text" ]; then printf '\n'; cat "$text"; found=yes; fi
  done
  if [ -z "$found" ] && [[ $license != *Apache-2.0* ]]; then echo "$name came without the text of its license" >&2; exit 1; fi
  if [ -z "$found" ]; then printf '\nUsed under the Apache License, version 2.0. Its text stands at the end.\n'; fi
done
printf '\n==== Apache License, version 2.0\n\n'
cat "$(rustc --print sysroot)/share/doc/rust/licenses/Apache-2.0.txt"
