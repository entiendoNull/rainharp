#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
. ./mac/toolchain.sh
mkdir -p target/views
head -3 tests/look.input > target/views/walk
head -4 tests/look.input > target/views/side
for size in 1920x1080 1280x800; do
    ./game inspect --size "$size" --shot start:20 --shot walk:67:target/views/walk \
        --shot side:95:target/views/side --shot reverse:148:tests/look.input \
        --report --json --out "target/views/$size" > "target/views/$size.json"
done
