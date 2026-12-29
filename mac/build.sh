#!/bin/bash
# Build, test and package openwaifu.app next to this script. --no-checks skips the tests, which update.sh does.
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p .build
checks=1; [ "${1:-}" = --no-checks ] && checks=0
t=; [ $checks = 0 ] || { swiftc -O Sources/*.swift Tests/*.swift -o .build/test & t=$!; }
swiftc -O Sources/*.swift App/*.swift -o .build/app & a=$!
[ -z "$t" ] || wait $t
wait $a
if [ $checks = 1 ]; then
# Every check for every character, side by side.
runs=(); at_once=$(( $(sysctl -n hw.ncpu) - 1 ))
for who in original blazer buns bob ponytail pip mira rei sora zephyr kaelen damian bram; do
    while [ "$(jobs -rp | wc -l)" -ge "$at_once" ]; do sleep 0.2; done
    .build/test ".build/moves-$who.png" "$who" > ".build/test-$who.log" 2>&1 & runs+=("$!:$who")
done
bad=0
for r in "${runs[@]}"; do
    if wait "${r%%:*}"; then echo "${r#*:}: $(grep -c '^ok' ".build/test-${r#*:}.log") checks passed"; else echo "${r#*:}: FAILED"; grep -v '^ok' ".build/test-${r#*:}.log" || true; bad=1; fi
done
[ $bad = 0 ]
fi
# Put together aside and swapped in at the end, so a failed build never harms the app already there.
app=".build/openwaifu.app"; rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp .build/app "$app/Contents/MacOS/openwaifu"
"$app/Contents/MacOS/openwaifu" --pictures "$app/Contents/Resources"   # the characters, for the welcome and settings windows
[ -f AppIcon.icns ] && cp AppIcon.icns "$app/Contents/Resources/"
cp MenuIcon.png MenuIcon@2x.png "$app/Contents/Resources/"
cat > "$app/Contents/Info.plist" <<'P'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleName</key><string>openwaifu</string>
<key>CFBundleIdentifier</key><string>local.desktop-mascot</string>
<key>CFBundleExecutable</key><string>openwaifu</string>
<key>CFBundleIconFile</key><string>AppIcon</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>1.0</string>
<key>CFBundleVersion</key><string>1</string>
<key>LSMinimumSystemVersion</key><string>14.0</string>
<key>LSUIElement</key><true/>
<key>NSHighResolutionCapable</key><true/>
<key>NSAppleEventsUsageDescription</key><string>Your character checks whether the page in front is social media, to nudge you after 20 minutes. The address is not stored or sent.</string>
</dict></plist>
P
codesign --force --sign - "$app"
rm -rf openwaifu.app; mv "$app" openwaifu.app
echo "Built $PWD/openwaifu.app"
