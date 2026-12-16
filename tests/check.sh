#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
dest=$(mktemp -d "$PWD/target/replay.XXXXXX")
bin="target/$(git -C engine rev-parse HEAD)/release/rainharp"
printf '1 lock granted\n2 key KeyW down\n28 key KeyW up\n' > "$dest/route"
"$bin" --held --ticks 35 --input "$dest/route" --hash --save "$dest/checkpoint" > "$dest/before"
"$bin" --held --ticks 30 --load "$dest/checkpoint" --hash > "$dest/after"
"$bin" --held --ticks 65 --input "$dest/route" --hash > "$dest/whole"
test "$(head -1 "$dest/whole")" = "$(head -1 "$dest/after")"
./game inspect --report --json --size 960x540 --shot start:1 --shot walk:65:"$dest/route" --out "$dest/shots" > "$dest/log.json"
cat "$dest/whole"
shasum "$dest"/shots/*.png
