#!/bin/bash
# Make mac/AppIcon.icns and the menu bar pictures from art/icon.svg and art/menu-icon.svg. Needs rsvg-convert (brew install librsvg).
set -euo pipefail
cd "$(dirname "$0")/.."
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
set="$tmp/AppIcon.iconset"; mkdir "$set"
for s in 16 32 128 256 512; do
    rsvg-convert -w $s art/icon.svg -o "$set/icon_${s}x$s.png"
    rsvg-convert -w $((s * 2)) art/icon.svg -o "$set/icon_${s}x$s@2x.png"
done
iconutil -c icns "$set" -o mac/AppIcon.icns
rsvg-convert -w 18 art/menu-icon.svg -o mac/MenuIcon.png
rsvg-convert -w 36 art/menu-icon.svg -o mac/MenuIcon@2x.png
