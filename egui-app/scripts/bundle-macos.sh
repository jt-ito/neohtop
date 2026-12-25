#!/usr/bin/env bash
# Builds NeoHtop.app from a release binary.
# Usage: scripts/bundle-macos.sh [path/to/neohtop] [output dir]
set -euo pipefail
BIN="${1:-target/release/neohtop}"
OUT="${2:-target/bundle}"
VERSION="$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)"
APP="$OUT/NeoHtop.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$BIN" "$APP/Contents/MacOS/NeoHtop"
cp assets/icon/NeoHtop.icns "$APP/Contents/Resources/NeoHtop.icns"
cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>NeoHtop</string>
  <key>CFBundleDisplayName</key><string>NeoHtop</string>
  <key>CFBundleIdentifier</key><string>com.neohtop.app</string>
  <key>CFBundleVersion</key><string>$VERSION</string>
  <key>CFBundleShortVersionString</key><string>$VERSION</string>
  <key>CFBundleExecutable</key><string>NeoHtop</string>
  <key>CFBundleIconFile</key><string>NeoHtop</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>LSApplicationCategoryType</key><string>public.app-category.utilities</string>
</dict>
</plist>
PLIST
echo "$APP"
