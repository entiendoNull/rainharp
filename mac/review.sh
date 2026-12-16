#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
. ./mac/toolchain.sh
pin=$(git -C engine rev-parse HEAD)
test -s target/walk.tsv || ./mac/take.sh
mesh=$(find "target/$pin/release/build/rainharp" -name terrace.mesh | head -1)
test -f "$mesh" || { echo "fix: run ./mac/take.sh first";exit 1; }
/Applications/Blender.app/Contents/MacOS/Blender --factory-startup --background --python-exit-code 1 --python art/review.py -- "$mesh"
