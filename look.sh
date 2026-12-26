#!/bin/bash
# ./look.sh fire|night CAMERA out.png [extra]; not committed
mode=$1; cam=$2; out=$3; shift 3
if [ $mode = fire ]; then t="--from 0 --at 4 --fps 12 --settle 6"; else t="--from -4 --at -1 --settle 30"; fi
HELIO_KEEP=/home/user/keep HELIO_SHADERS=crates/helio-render/shaders timeout 400 ./target/release/helio-shot --firing 14 --camera $cam $t --size 960x540 --out $out "$@" 2>&1 | grep -v llvmpipe
