#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
dest=$(mktemp -d "$PWD/target/return.XXXXXX")
echo "$dest"
bin="target/$(git -C engine rev-parse HEAD)/release/rainharp"
"$bin" --held --ticks 4800 --input tests/quest.input --hash >"$dest/whole"
for at in 858 1302 1923 2194 2377 2416 2568 2672 2950 3790; do
    awk -v t="$at" '$1<t' tests/quest.input >"$dest/start"
    # The native host opens with no physical keys down. Restore those held
    # across this checkpoint so their up events still reach the simulation.
    {
        echo "$at lock granted"
        awk -v t="$at" '$2=="key" {key[$3]=$4} END {for(k in key) if(key[k]=="down") print t,"key",k,"down"}' "$dest/start"
        awk -v t="$at" '$1>=t' tests/quest.input
    } >"$dest/end"
    "$bin" --held --ticks "$at" --input "$dest/start" --save "$dest/checkpoint-$at"
    "$bin" --held --load "$dest/checkpoint-$at" --ticks "$((4800-at))" --input "$dest/end" --hash >"$dest/resumed-$at"
    # A resumed recording contains only the audio after the checkpoint.
    diff <(head -1 "$dest/whole") <(head -1 "$dest/resumed-$at") || { echo "fix: compare the resumed input at tick $at"; exit 1; }
done
head -1 "$dest/whole"
