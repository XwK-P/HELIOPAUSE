#!/bin/bash
# Builds HELIOPAUSE.app from this checkout. On a Mac:
#
#   tools/mac-app.sh          builds target/HELIOPAUSE.app
#   tools/mac-app.sh --run    builds it and starts it
#
# Needs Apple's command line tools and Rust, and says how to get them. Xcode itself isn't needed.
set -euo pipefail
cd "$(dirname "$0")/.."

stop() { echo "$1" >&2; exit 1; }

[ "$(uname -s)" = Darwin ] || stop "This builds the Mac version, which takes a Mac."
xcode-select -p >/dev/null 2>&1 || stop "Apple's command line tools are missing. Get them with: xcode-select --install"
export PATH="$HOME/.cargo/bin:$PATH"
command -v cargo >/dev/null || stop "Rust is missing. Get it from https://rustup.rs, then start this again."

# The first build takes some minutes, later ones less than one.
cargo build --locked --profile play --target-dir target --package helio-game

version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
app=target/HELIOPAUSE.app
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources/licenses"
cp target/play/heliopause "$app/Contents/MacOS/heliopause"
cp LICENSE LICENSES/MIT-minimal-agx.txt crates/helio-ui/fonts/*-OFL.txt "$app/Contents/Resources/licenses/"

# The icon in every size that macOS asks for.
sizes=$(mktemp -d)/heliopause.iconset
mkdir "$sizes"
for size in 16 32 128 256 512; do
  sips --resampleHeightWidth $size $size crates/helio-game/icon.png --out "$sizes/icon_${size}x${size}.png" >/dev/null
  sips --resampleHeightWidth $((2 * size)) $((2 * size)) crates/helio-game/icon.png --out "$sizes/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil --convert icns "$sizes" --output "$app/Contents/Resources/heliopause.icns"
rm -r "$(dirname "$sizes")"

cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleName</key><string>HELIOPAUSE</string>
  <key>CFBundleDisplayName</key><string>HELIOPAUSE</string>
  <key>CFBundleIdentifier</key><string>game.heliopause.HELIOPAUSE</string>
  <key>CFBundleExecutable</key><string>heliopause</string>
  <key>CFBundleIconFile</key><string>heliopause</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>LSMinimumSystemVersion</key><string>12.0</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.simulation-games</string>
  <key>LSSupportsGameMode</key><true/>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSDocumentsFolderUsageDescription</key><string>Benchmark results are saved in Documents/HELIOPAUSE.</string>
</dict></plist>
PLIST
plutil -lint -s "$app/Contents/Info.plist"

# Signed for this Mac only. Sending it to another one takes an Apple developer account.
codesign --force --sign - "$app"
codesign --verify --strict "$app"

echo
echo "$PWD/$app ($(du -sh "$app" | cut -f1 | tr -d ' '))"
echo "Start it:       open $app"
echo "Benchmark:      $app/Contents/MacOS/heliopause --benchmark --out target/benchmark"
echo "The take:       open $app --args --take"
[ "${1:-}" != --run ] || open "$app"
