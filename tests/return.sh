#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
dest=$(mktemp -d "$PWD/target/return.XXXXXX")
echo "$dest"
bin="target/$(git -C engine rev-parse HEAD)/release/rainharp"
case "${1:-quest}" in
    hall) clip=tests/hall.input; ticks=2644; checkpoints=(276 535 756 968 1122 1400 1820 2185) ;;
    quest) clip=tests/quest.input; ticks=4800; checkpoints=(858 1302 1923 2194 2377 2416 2568 2672 2950 3790) ;;
    *) echo "fix: use ./tests/return.sh quest or ./tests/return.sh hall"; exit 1 ;;
esac
"$bin" --held --ticks "$ticks" --input "$clip" --hash >"$dest/whole"
for at in "${checkpoints[@]}"; do
    awk -v t="$at" '$1<t' "$clip" >"$dest/start"
    # The native host opens with no physical keys down. Restore those held
    # across this checkpoint so their up events still reach the simulation.
    {
        echo "$at lock granted"
        awk -v t="$at" '$2=="key" {key[$3]=$4} END {for(k in key) if(key[k]=="down") print t,"key",k,"down"}' "$dest/start"
        awk -v t="$at" '$1>=t' "$clip"
    } >"$dest/end"
    "$bin" --held --ticks "$at" --input "$dest/start" --save "$dest/checkpoint-$at"
    "$bin" --held --load "$dest/checkpoint-$at" --ticks "$((ticks-at))" --input "$dest/end" --hash >"$dest/resumed-$at"
    # A resumed recording contains only the audio after the checkpoint.
    diff <(head -1 "$dest/whole") <(head -1 "$dest/resumed-$at") || { echo "fix: compare the resumed input at tick $at"; exit 1; }
done
head -1 "$dest/whole"
