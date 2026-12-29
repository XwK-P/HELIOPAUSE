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

# Windows itself draws Direct3D 12 in software. For Vulkan the machine's own Chrome has a driver that does. Vulkan looks
# for drivers in the registry only when it runs as an administrator, and a throwaway machine of GitHub's does.
if [ "${GITHUB_ACTIONS:-}" = true ]; then
  for driver in "/c/Program Files/Google/Chrome/Application"/*/vk_swiftshader_icd.json; do
    [ -f "$driver" ] || continue
    MSYS_NO_PATHCONV=1 reg add 'HKLM\SOFTWARE\Khronos\Vulkan\Drivers' /v "$(cygpath -w "$driver")" /t REG_DWORD /d 0 /f
    export PATH="$PATH:$(dirname "$driver")"
    ls "$(dirname "$driver")" | grep -i vulkan
  done
fi

time cmd //c start-speed-test.cmd --quick --window 640x360 --inside 320x180 < /dev/null
cat heliopause-result.txt
for interface in Dx12 Vulkan; do
  if [ "$(grep -c "^Check .*, $interface " heliopause-result.txt)" != 2 ]; then echo "$interface did not finish."; exit 1; fi
done
