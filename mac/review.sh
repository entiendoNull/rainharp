#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
. ./mac/toolchain.sh
pin=$(git -C engine rev-parse HEAD)
track=target/traveller-1920x1080.tsv
clip=tests/traveller.input
if test "${1:-}" = quest; then
    track=target/quest-1920x1080.tsv
    clip=tests/quest.input
elif test "${1:-}" = pasture; then
    track=target/pasture-1920x1080.tsv
    clip=tests/pasture.input
elif test "${1:-}" = hall; then
    track=target/hall-1920x1080.tsv
    clip=tests/hall.input
fi
test -s "$track" || RAINHARP_INPUT="$clip" ./mac/take.sh
mesh=$(ls -t "target/$pin/release/build/rainharp/"*/out/terrace.mesh | head -1)
test -f "$mesh" || { echo "fix: run ./mac/take.sh first";exit 1; }
/Applications/Blender.app/Contents/MacOS/Blender --factory-startup --background --python-exit-code 1 --python art/review.py -- "$track" "$mesh"
