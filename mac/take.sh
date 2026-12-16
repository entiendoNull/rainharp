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
if [[ ${RAINHARP_INPUT:-} == tests/quest.input ]]; then dest=target/quest-$size; frames=1350; fi
cargo build --locked --release --example walk --target-dir "target/$pin"
"target/$pin/release/examples/walk" "${size%x*}" "${size#*x}" "$frames" |
    ffmpeg -y -loglevel error -f rawvideo -pix_fmt rgba -s "$size" -r 30 -i - -pix_fmt yuv420p -c:v libx264 -preset fast -crf 15 "$dest.silent.mp4"
ffmpeg -y -loglevel error -i "$dest.silent.mp4" -f f32le -ar 48000 -ac 2 -i target/walk.f32 -c:v copy -c:a aac -b:a 192k -movflags +faststart "$dest.mp4"
cp target/ward.tsv "$dest.ward.tsv"
cp target/walk.tsv "$dest.tsv"
rm "$dest.silent.mp4"
