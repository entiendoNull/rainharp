#!/bin/bash
# Open a live preview of the Ashbound finisher without running a capture.
set -euo pipefail
cd "$(dirname "$0")/.."
source mac/toolchain.sh
pin=$(git -C engine rev-parse HEAD)
dir="target/manual-$pin"
app="$PWD/target/Rainharp Spin.app"
bin="$app/Contents/MacOS"
case "${1:-}" in
    --compare) test -x "$bin/spin" || { echo "fix: run ./mac/spin.sh once before comparing builds"; exit 1; } ;;
    "") ;;
    *) echo "fix: run ./mac/spin.sh [--compare]"; exit 1 ;;
esac
cargo build --locked --release --example spin --target-dir "$dir"
mkdir -p "$bin"
xcrun swiftc -parse-as-library -O mac/Spin.swift -o "$bin/Rainharp.next"
cp mac/Info.plist "$app/Contents/Info.plist"
plutil -replace CFBundleIdentifier -string local.rainharp.spin "$app/Contents/Info.plist"
plutil -replace CFBundleName -string "Rainharp Spin" "$app/Contents/Info.plist"
cp "$dir/release/examples/spin" "$bin/spin.next"
if [ "${1:-}" = --compare ]; then
    if ! cmp -s "$bin/spin.next" "$bin/spin"; then
        mv -f "$bin/spin" "$bin/previous"
    fi
else
    rm -f "$bin/previous"
fi
mv "$bin/spin.next" "$bin/spin"
mv "$bin/Rainharp.next" "$bin/Rainharp"
open -n "$app"
