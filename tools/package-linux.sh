#!/usr/bin/env bash
# Builds dist/aperture-linux-x86_64.tar.gz from a release build:
#   cargo build --release --bin aperture-display --bin aperture
#   tools/package-linux.sh [build dir] [output dir]
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
build="${1:-$root/target/release}"
out="${2:-$root/dist}"
pkg="$out/aperture"
for exe in aperture-display aperture; do
    [ -x "$build/$exe" ] || { echo "missing build output: $build/$exe"; exit 1; }
done
[ -e "$pkg" ] && { echo "$pkg already exists; choose a fresh output dir"; exit 1; }
mkdir -p "$pkg/defaults" "$pkg/linux" "$pkg/assets/brand" "$pkg/docs/reference"
for exe in aperture-display aperture; do
    install -m 755 "$build/$exe" "$pkg/$exe"
    strip "$pkg/$exe" 2>/dev/null || true
done
cp "$root/windows/defaults/trofeo.conf" "$pkg/defaults/trofeo.conf"
install -m 755 "$root/linux/install.sh" "$root/linux/uninstall.sh" "$pkg/"
cp "$root/linux/README.txt" "$pkg/README.txt"
cp "$root/linux/99-aperture-lcd.rules" "$pkg/linux/"
cp "$root/assets/studio-icon.png" "$pkg/assets/brand/aperture.png"
cp "$root/assets/OFL.txt" "$root/assets/Inter-OFL.txt" "$pkg/assets/"
cp "$root/LICENSE" "$root/NOTICE.md" "$pkg/"
for name in CONFIGURATION.md MIGRATION.md VALIDATION.md CANVAS.md; do cp "$root/docs/$name" "$pkg/docs/"; done
cp "$root/docs/reference/OPTIONS_GUIDE.md" "$pkg/docs/reference/"
tar -C "$out" --owner=0 --group=0 -czf "$out/aperture-linux-x86_64.tar.gz" aperture
(cd "$out" && sha256sum aperture-linux-x86_64.tar.gz)
