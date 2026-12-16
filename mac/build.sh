#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
. ./mac/toolchain.sh
pin=$(git -C engine rev-parse HEAD)
grep -Fq "engine = \"$pin\"" Cargo.toml && test -z "$(git -C engine status --porcelain)" || { echo 'fix: link a clean checkout of the recorded engine pin' >&2; exit 1; }
cargo build --locked --release --bin rainharp --target-dir "target/$pin"
app=target/Rainharp.app/Contents
mkdir -p "$app/MacOS"
mkdir -p "$app/Resources"
cp assets/AUDIO.md "$app/Resources/Audio Credits.md"
cp mac/Info.plist "$app/"
cp "target/$pin/release/rainharp" "$app/MacOS/Rainharp.next"
mv "$app/MacOS/Rainharp.next" "$app/MacOS/Rainharp"
plutil -lint "$app/Info.plist"
