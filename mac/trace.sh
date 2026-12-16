#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
dest=$(mktemp -d "$PWD/target/cadence.XXXXXX")
bin="target/$(git -C engine rev-parse HEAD)/release/rainharp"
echo "$dest"
caffeinate -di xcrun xctrace record --no-prompt --template "Activity Monitor" --instrument Display \
    --time-limit 67s --env RAINHARP_WALK=1 --output "$dest/walk.trace" --target-stdout "$dest/live.log" \
    --launch -- "$PWD/$bin" --seconds 69 --size 960x540
xcrun xctrace export --input "$dest/walk.trace" --xpath '/trace-toc/run[@number="1"]/data/table[@schema="displayed-surfaces-interval"]' > "$dest/display.xml"
python3 mac/swaps.py "$dest/display.xml"
