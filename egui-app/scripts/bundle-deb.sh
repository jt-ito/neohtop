#!/usr/bin/env bash
# Builds the Ubuntu / Debian package from a release binary.
# Usage: scripts/bundle-deb.sh [path/to/neohtop] [output dir]
set -euo pipefail
BIN="${1:-target/release/neohtop}"
OUT="${2:-target/bundle}"
VERSION="$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)"
ARCH="$(dpkg --print-architecture)"
ROOT="$(mktemp -d)"
trap 'rm -rf "$ROOT"' EXIT
chmod 755 "$ROOT"
install -Dm755 "$BIN" "$ROOT/usr/bin/neohtop"
install -Dm644 packaging/linux/neohtop.desktop "$ROOT/usr/share/applications/neohtop.desktop"
for size in 128 512; do
  install -Dm644 "assets/icon/neohtop-$size.png" "$ROOT/usr/share/icons/hicolor/${size}x$size/apps/neohtop.png"
done
install -Dm644 LICENSE "$ROOT/usr/share/doc/neohtop/copyright"
mkdir -p "$ROOT/DEBIAN" "$OUT"
# The window libraries are opened while running, so no tool finds them by itself.
cat > "$ROOT/DEBIAN/control" <<CONTROL
Package: neohtop
Version: $VERSION
Architecture: $ARCH
Maintainer: jt-ito <jt-ito@users.noreply.github.com>
Installed-Size: $(du -sk "$ROOT/usr" | cut -f1)
Depends: libc6 (>= 2.35), libgcc-s1, libasound2 | libasound2t64, libgl1, libegl1, libxkbcommon0, libxkbcommon-x11-0, libwayland-client0, libwayland-egl1, libx11-6, libx11-xcb1, libxcursor1, libxi6, libxrandr2
Recommends: xdg-desktop-portal, xdg-utils
Section: utils
Priority: optional
Homepage: https://github.com/jt-ito/neohtop
Description: System monitor and disk cleaner
 Shows processes and what the computer is doing, finds what fills the
 disks, and removes duplicate files.
CONTROL
dpkg-deb --root-owner-group --build "$ROOT" "$OUT/NeoHtop-Ubuntu-$ARCH.deb"
