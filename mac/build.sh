#!/bin/bash
# Build, test and package Desktop Mascot.app next to this script.
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p .build
swiftc -O Sources/*.swift Tests/main.swift -o .build/test & t=$!
swiftc -O Sources/*.swift App/*.swift -o .build/app & a=$!
wait $t; wait $a
# Every check for every character, side by side.
runs=()
for who in original blazer buns bob ponytail pip; do
    .build/test ".build/moves-$who.png" "$who" > ".build/test-$who.log" 2>&1 & runs+=("$!:$who")
done
bad=0
for r in "${runs[@]}"; do
    if wait "${r%%:*}"; then echo "${r#*:}: $(grep -c '^ok' ".build/test-${r#*:}.log") checks passed"; else echo "${r#*:}: FAILED"; grep -v '^ok' ".build/test-${r#*:}.log" || true; bad=1; fi
done
[ $bad = 0 ]
app="Desktop Mascot.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp .build/app "$app/Contents/MacOS/DesktopMascot"
[ -f AppIcon.icns ] && cp AppIcon.icns "$app/Contents/Resources/"
cat > "$app/Contents/Info.plist" <<'P'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleName</key><string>Desktop Mascot</string>
<key>CFBundleIdentifier</key><string>local.desktop-mascot</string>
<key>CFBundleExecutable</key><string>DesktopMascot</string>
<key>CFBundleIconFile</key><string>AppIcon</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>1.0</string>
<key>CFBundleVersion</key><string>1</string>
<key>LSMinimumSystemVersion</key><string>14.0</string>
<key>LSUIElement</key><true/>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
P
codesign --force --sign - "$app"
echo "Built $PWD/$app"
