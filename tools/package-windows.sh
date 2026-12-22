#!/usr/bin/env bash
# Same package as tools/package.ps1, from a cross-compiled build:
#   cargo build --release --target x86_64-pc-windows-gnu --bin aperture-display --bin aperture
#   tools/package-windows.sh <build dir> <output dir>
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"; build="$1"; out="$2"; pkg="$out/aperture-windows"
[ -e "$pkg" ] && { echo "$pkg already exists"; exit 1; }
mkdir -p "$pkg/docs/reference" "$pkg/assets/brand"
cp -r "$root/windows/." "$pkg/"
cp "$build/aperture-display.exe" "$build/aperture.exe" "$root/LICENSE" "$root/NOTICE.md" "$pkg/"
for n in CONFIGURATION MIGRATION VALIDATION CANVAS COMMUNITY-FEEDBACK; do cp "$root/docs/$n.md" "$pkg/docs/"; done
cp "$root/docs/reference/OPTIONS_GUIDE.md" "$pkg/docs/reference/"
cp "$root/assets/OFL.txt" "$root/assets/Inter-OFL.txt" "$pkg/assets/"
cp "$root/assets/brand/aperture.ico" "$pkg/assets/brand/"
(cd "$pkg" && zip -qr ../aperture-windows.zip .)
