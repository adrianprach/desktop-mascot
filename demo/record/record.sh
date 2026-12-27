#!/bin/zsh
# Films the clips in demo/clips from the app itself. Needs Xcode's command line tools and ffmpeg.
set -e
cd "${0:A:h}"; mkdir -p ../../mac/.build ../clips
swiftc -O ../../mac/Sources/*.swift main.swift -o ../../mac/.build/record
swiftc -O ../../mac/Sources/*.swift ../../mac/App/{Customise,Room,Welcome}.swift window/main.swift -o ../../mac/.build/window
../../mac/.build/window ../media/window.png ../clips </dev/null
cp ../clips/who-original.png ../../docs/welcome.png   # for the README
for shot in walk chair dance kneel stretch phone can twirl pen shiver paper rest dress pip mira cast; do ../../mac/.build/record ../clips/$shot.mp4 $shot </dev/null &
  while (( ${#jobstates} >= 4 )); do sleep 0.2; done   # four at a time
done
wait
