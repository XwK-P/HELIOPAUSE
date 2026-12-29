#!/bin/bash
# Unpacks the speed test and starts it as a person would, on a machine without a graphics card. It shows that the
# program starts, draws and writes its result, and says nothing about speed.
#
#   bench/scene/windows/try.sh FOLDER-WITH-THE-ZIP EMPTY-FOLDER
set -euo pipefail
mkdir -p "$2"
zip="$(cd "$1" && pwd)/heliopause-speed-test.zip"
cd "$2"
/c/Windows/System32/tar.exe -xf "$(cygpath -w "$zip")"

# Windows itself draws Direct3D 12 in software. For Vulkan the machine's own Chrome has a driver that does.
for driver in "/c/Program Files/Google/Chrome/Application"/*/vk_swiftshader_icd.json; do
  [ -f "$driver" ] || continue
  export VK_DRIVER_FILES; VK_DRIVER_FILES=$(cygpath -w "$driver")
  export PATH="$PATH:$(dirname "$driver")"
done
echo "Vulkan driver: ${VK_DRIVER_FILES:-none}"

time cmd //c start-speed-test.cmd --quick --window 640x360 --inside 320x180 < /dev/null
cat heliopause-result.txt
grep -q '^Recommended .*Dx12' heliopause-result.txt || grep -q 'Check .*Dx12' heliopause-result.txt
