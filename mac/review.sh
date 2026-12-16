#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
. ./mac/toolchain.sh
pin=$(git -C engine rev-parse HEAD)
track=target/traveller-1920x1080.tsv
test -s "$track" || RAINHARP_INPUT=tests/traveller.input ./mac/take.sh
mesh=$(ls -t "target/$pin/release/build/rainharp/"*/out/terrace.mesh | head -1)
test -f "$mesh" || { echo "fix: run ./mac/take.sh first";exit 1; }
/Applications/Blender.app/Contents/MacOS/Blender --factory-startup --background --python-exit-code 1 --python art/review.py -- "$track" "$mesh"
