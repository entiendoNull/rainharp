#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
. ./mac/toolchain.sh
pin=$(git -C engine rev-parse HEAD)
size=${1:-1920x1080}
dest=target/terrace-$size
if [[ ${RAINHARP_BLOOM:-0} == 1 ]]; then dest=target/with-bloom-$size; fi
if [[ -n ${RAINHARP_INPUT:-} ]]; then dest=target/traveller-$size; fi
frames=450
rate=30
quality=15
if [[ ${RAINHARP_INPUT:-} == tests/ford.input ]]; then dest=target/ford-$size; frames=1310; rate=60; quality=18; fi
if [[ ${RAINHARP_INPUT:-} == tests/range.input ]]; then dest=target/range-$size; frames=1255; rate=60; quality=18; fi
if [[ ${RAINHARP_INPUT:-} == tests/showcase.input ]]; then dest=target/showcase-$size; frames=2050; rate=60; quality=18; fi
if [[ ${RAINHARP_INPUT:-} == tests/quest.input ]]; then dest=target/quest-$size; frames=1390; rate=60; quality=18; fi
if [[ ${RAINHARP_INPUT:-} == tests/pasture.input ]]; then dest=target/pasture-$size; frames=2040; rate=60; quality=18; fi
if [[ ${RAINHARP_INPUT:-} == tests/steel.input ]]; then dest=target/steel-$size; frames=1500; rate=60; quality=18; fi
if [[ ${RAINHARP_INPUT:-} == tests/crossing.input ]]; then dest=target/crossing-$size; frames=2700; quality=18; fi
if [[ ${RAINHARP_INPUT:-} == tests/vhar-ford.input ]]; then export RAINHARP_VHAR=1; dest=target/vhar-ford-$size; frames=430; rate=60; quality=17; fi
if [[ ${RAINHARP_INPUT:-} == tests/vhar.input ]]; then export RAINHARP_VHAR=1; dest=target/vhar-$size; frames=844; quality=17; fi
if [[ ${RAINHARP_INPUT:-} == tests/hall.input ]]; then dest=target/hall-$size; frames=1322; rate=60; quality=18; fi
cargo build --locked --release --example walk --target-dir "target/$pin"
RAINHARP_RATE="$rate" "target/$pin/release/examples/walk" "${size%x*}" "${size#*x}" "$frames" |
    ffmpeg -y -loglevel error -f rawvideo -pix_fmt rgba -s "$size" -r "$rate" -i - -pix_fmt yuv420p -c:v libx264 -preset fast -crf "$quality" "$dest.silent.mp4"
ffmpeg -y -loglevel error -i "$dest.silent.mp4" -f f32le -ar 48000 -ac 2 -i target/walk.f32 -c:v copy -c:a aac -b:a 192k -movflags +faststart "$dest.mp4"
cp target/ward.tsv "$dest.ward.tsv"
cp target/walk.tsv "$dest.tsv"
rm "$dest.silent.mp4"
