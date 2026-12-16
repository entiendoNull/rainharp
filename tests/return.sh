#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
dest=$(mktemp -d "$PWD/target/return.XXXXXX")
echo "$dest"
bin="target/$(git -C engine rev-parse HEAD)/release/rainharp"
"$bin" --held --ticks 2700 --input tests/quest.input --hash >"$dest/whole"
for at in 773 1044 1227 1266 1418 1522 1800; do
    awk -v t="$at" '$1<t' tests/quest.input >"$dest/start"
    { echo "$at lock granted"; awk -v t="$at" '$1>=t' tests/quest.input; } >"$dest/end"
    "$bin" --held --ticks "$at" --input "$dest/start" --save "$dest/checkpoint-$at"
    "$bin" --held --load "$dest/checkpoint-$at" --ticks "$((2700-at))" --input "$dest/end" --hash >"$dest/resumed-$at"
    # A resumed recording contains only the audio after the checkpoint.
    diff <(head -1 "$dest/whole") <(head -1 "$dest/resumed-$at") || { echo "fix: compare the resumed input at tick $at"; exit 1; }
done
head -1 "$dest/whole"
