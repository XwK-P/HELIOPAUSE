#!/bin/bash
# Builds the speed test for a Windows PC: one zip that anybody can unpack and start. On Windows, in Git's bash:
#
#   bench/scene/windows/pack.sh FOLDER    leaves heliopause-speed-test.zip in that folder
set -euo pipefail
mkdir -p "$1"
out=$(cd "$1" && pwd)
here=$(cd "$(dirname "$0")" && pwd)
cd "$here/../../.."

# With Microsoft's own library inside, because a fresh Windows doesn't have it.
target=x86_64-pc-windows-msvc
export RUSTFLAGS="-C target-feature=+crt-static"
cargo build --locked --profile play --target $target --package helio-game

kit=$(mktemp -d)
mkdir "$kit/program" "$kit/licenses"
cp "target/$target/play/heliopause.exe" "$kit/program/"
# Windows wants its own line ends, and the repository holds everybody's files byte by byte.
for file in start-speed-test.cmd read-me.txt; do sed 's/$/\r/' "$here/$file" > "$kit/$file"; done
echo "This build: ${HELIO_BUILD:-$(git rev-parse HEAD)}" | sed 's/$/\r/' >> "$kit/read-me.txt"

cp LICENSE "$kit/licenses/HELIOPAUSE.txt"
cp LICENSES/MIT-minimal-agx.txt crates/helio-ui/fonts/*-OFL.txt "$kit/licenses/"
"$here/licenses.sh" $target > "$kit/licenses/libraries.txt"
cp "$(rustc --print sysroot)/share/doc/rust/COPYRIGHT-library.html" "$kit/licenses/rust-standard-library.html"

rm -f "$out/heliopause-speed-test.zip"
(cd "$kit" && /c/Windows/System32/tar.exe -a -cf "$(cygpath -w "$out")\\heliopause-speed-test.zip" *)
rm -r "$kit"
ls -l "$out"
