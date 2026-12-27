#!/bin/zsh
# Films the clips in demo/clips from the app itself. Needs Xcode's command line tools and ffmpeg.
set -e
cd "${0:A:h}"; mkdir -p ../../mac/.build ../clips
swiftc -O ../../mac/Sources/*.swift main.swift -o ../../mac/.build/record
swiftc -O ../../mac/Sources/*.swift ../../mac/App/Customise.swift window/main.swift -o ../../mac/.build/window
../../mac/.build/window ../media/window.png </dev/null
for shot in walk chair dance kneel stretch dress cast; do ../../mac/.build/record ../clips/$shot.mp4 $shot </dev/null & done
wait
