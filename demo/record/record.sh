#!/bin/zsh
# Films the clips in demo/clips from the app itself. Needs Xcode's command line tools and ffmpeg.
set -e
cd "${0:A:h}"; mkdir -p ../../mac/.build ../clips
swiftc -O ../../mac/Sources/*.swift main.swift -o ../../mac/.build/record
swiftc -O ../../mac/Sources/*.swift ../../mac/App/{Customise,Room,Welcome}.swift window/main.swift -o ../../mac/.build/window
../../mac/.build/window ../media/window.png ../clips </dev/null
# For the README: the women, with the men and Bram below.
ffmpeg -loglevel error -y -i ../clips/who-original.png -i ../clips/who-rei.png -i ../clips/who-bram.png -filter_complex "[1]scale=682:-2[a];[2]scale=682:-2,pad=iw+16:ih:16:0:white[b];[a][b]hstack,pad=iw:ih+16:0:16:white[c];[0][c]vstack" -frames:v 1 ../../docs/welcome.png
for shot in walk chair dance kneel stretch phone can twirl pen shiver paper rest dress pip mira rei sora zephyr kaelen bram cast; do ../../mac/.build/record ../clips/$shot.mp4 $shot </dev/null &
  while (( ${#jobstates} >= 4 )); do sleep 0.2; done   # four at a time
done
wait
