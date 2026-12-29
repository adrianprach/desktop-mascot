#!/bin/bash
# Build and package universal macOS release artifacts (arm64 + x86_64, macOS 14+):
#   <out-dir>/openwaifu-<version>-macos-universal.dmg
#   <out-dir>/openwaifu-<version>-macos-universal.zip
# Usage: ./mac/package.sh [version] [--with-checks] [--out-dir <dir>]
set -euo pipefail
cd "$(dirname "$0")"

version="1.0.0"
checks=0
out_dir="../dist"

while [ $# -gt 0 ]; do
    case "$1" in
        --with-checks)
            checks=1
            shift
            ;;
        --out-dir)
            out_dir="$2"
            shift 2
            ;;
        --version)
            version="$2"
            shift 2
            ;;
        -*)
            echo "Unknown option: $1" >&2
            exit 2
            ;;
        *)
            version="$1"
            shift
            ;;
    esac
done

version="${version#v}"
mkdir -p .build "$out_dir"
out_dir="$(cd "$out_dir" && pwd)"

echo "Packaging openwaifu $version for macOS universal (arm64 + x86_64)"

swiftc -O -target arm64-apple-macosx14.0 Sources/*.swift App/*.swift -o .build/app-arm64 & p_arm=$!
swiftc -O -target x86_64-apple-macosx14.0 Sources/*.swift App/*.swift -o .build/app-x86_64 & p_x64=$!
t=""
if [ "$checks" -eq 1 ]; then
    swiftc -O Sources/*.swift Tests/*.swift -o .build/test & t=$!
fi

wait "$p_arm"
wait "$p_x64"
[ -z "$t" ] || wait "$t"

lipo -create -output .build/app .build/app-arm64 .build/app-x86_64
lipo -info .build/app

if [ "$checks" -eq 1 ]; then
    runs=()
    at_once=$(( $(sysctl -n hw.ncpu) - 1 ))
    [ "$at_once" -ge 1 ] || at_once=1
    for who in original blazer buns bob ponytail pip mira rei sora zephyr kaelen damian bram; do
        while [ "$(jobs -rp | wc -l)" -ge "$at_once" ]; do sleep 0.2; done
        .build/test ".build/moves-$who.png" "$who" > ".build/test-$who.log" 2>&1 &
        runs+=("$!:$who")
    done
    bad=0
    for r in "${runs[@]}"; do
        if wait "${r%%:*}"; then
            echo "${r#*:}: $(grep -c '^ok' ".build/test-${r#*:}.log") checks passed"
        else
            echo "${r#*:}: FAILED"
            grep -v '^ok' ".build/test-${r#*:}.log" || true
            bad=1
        fi
    done
    [ "$bad" -eq 0 ]
fi

app=".build/openwaifu.app"
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp .build/app "$app/Contents/MacOS/openwaifu"
"$app/Contents/MacOS/openwaifu" --pictures "$app/Contents/Resources"
[ -f AppIcon.icns ] && cp AppIcon.icns "$app/Contents/Resources/"
cp MenuIcon.png MenuIcon@2x.png "$app/Contents/Resources/"

cat > "$app/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleName</key><string>openwaifu</string>
<key>CFBundleIdentifier</key><string>local.desktop-mascot</string>
<key>CFBundleExecutable</key><string>openwaifu</string>
<key>CFBundleIconFile</key><string>AppIcon</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>${version}</string>
<key>CFBundleVersion</key><string>${version}</string>
<key>LSMinimumSystemVersion</key><string>14.0</string>
<key>LSUIElement</key><true/>
<key>NSHighResolutionCapable</key><true/>
<key>NSAppleEventsUsageDescription</key><string>Your character checks whether the page in front is social media, to nudge you after 20 minutes. The address is not stored or sent.</string>
</dict></plist>
EOF

sign_id="${MACOS_SIGN_IDENTITY:--}"
if [ "$sign_id" = "-" ]; then
    codesign --force --sign - "$app"
else
    codesign --force --options runtime --timestamp --sign "$sign_id" "$app"
fi

dmg_stage=".build/dmg-stage"
rm -rf "$dmg_stage"
mkdir -p "$dmg_stage"
ditto "$app" "$dmg_stage/openwaifu.app"
ln -s /Applications "$dmg_stage/Applications"

dmg_path="$out_dir/openwaifu-$version-macos-universal.dmg"
zip_path="$out_dir/openwaifu-$version-macos-universal.zip"
rm -f "$dmg_path" "$zip_path"

hdiutil create -volname "openwaifu $version" -srcfolder "$dmg_stage" -ov -format UDZO "$dmg_path"
ditto -c -k --sequesterRsrc --keepParent "$app" "$zip_path"

rm -rf "$dmg_stage"

echo ""
echo "Artifacts:"
for artifact in "$dmg_path" "$zip_path"; do
    size="$(du -h "$artifact" | cut -f1)"
    hash="$(shasum -a 256 "$artifact" | cut -d' ' -f1)"
    echo "  $artifact ($size) sha256:$hash"
done
