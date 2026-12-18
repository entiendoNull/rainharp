#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
dest=$(mktemp -d "$PWD/target/return.XXXXXX")
echo "$dest"
bin="target/$(git -C engine rev-parse HEAD)/release/rainharp"
case "${1:-quest}" in
    vhar) export RAINHARP_VHAR=1; clip=tests/vhar.input; ticks=1688; checkpoints=(338 739 894 931 1061 1443 1570) ;;
    ford) clip=tests/ford.input; ticks=2620; checkpoints=(2390 2460 2520) ;;
    range) clip=tests/range.input; ticks=2510; checkpoints=(2110 2133 2205) ;;
    hall) clip=tests/hall.input; ticks=2644; checkpoints=(276 535 756 968 1122 1400 1820 2185) ;;
    showcase) clip=tests/showcase.input; ticks=4100; checkpoints=(1645 2235 2450 3786 3850 3920) ;;
    quest) clip=tests/quest.input; ticks=2780; checkpoints=(731 780 1321 1910 2051 2134 2194 2231 2310 2325 2377 2442 2459 2460 2486 2567) ;;
    pasture) clip=tests/pasture.input; ticks=4080; checkpoints=(2512 2778 2848 3110 3350 3670) ;;
    steel) clip=tests/steel.input; ticks=3000; checkpoints=(2180 2288 2370 2444 2461 2462 2463 2465 2491 2580 2800 2890) ;;
    crossing) clip=tests/crossing.input; ticks=5400; checkpoints=(1831 1951 3087 3187 3687 4350 4970 5120) ;;
    *) echo "fix: use ./tests/return.sh quest, showcase, crossing, vhar, pasture, steel, ford, range or hall"; exit 1 ;;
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
