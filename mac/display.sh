#!/bin/bash
# Keep the observer in a separate bundle and give it the normal Mac launch path.
set -euo pipefail
cd "$(dirname "$0")/.."
. ./mac/toolchain.sh
pin=$(git -C engine rev-parse HEAD)
dir="$(mktemp -d "$PWD/target/display.XXXXXX")"
echo "$dir"
app="$dir/Rainharp Timing.app"
mkdir -p "$app/Contents/MacOS"
cp mac/Info.plist "$app/Contents/Info.plist"
plutil -replace CFBundleIdentifier -string local.rainharp.timing "$app/Contents/Info.plist"
xcrun clang -O2 -fobjc-arc -c mac/display.m -o "$dir/display.o"
cargo rustc --release --locked --target-dir "target/$pin" --bin rainharp -- -C "link-arg=$dir/display.o"
cp "target/$pin/release/rainharp" "$app/Contents/MacOS/Rainharp"
cargo build --release --locked --target-dir "target/$pin" --bin rainharp
status=0
for route in "${@:-walk}"; do
    case "$route" in
        hall) mode=RAINHARP_HALL ;;
        market) mode=RAINHARP_MARKET ;;
        walk) mode=RAINHARP_WALK ;;
        ride) mode=RAINHARP_RIDE ;;
        fight) mode=RAINHARP_FIGHT ;;
        *) echo "fix: use ./mac/display.sh walk hall market fight ride"; exit 1 ;;
    esac
    touch "$dir/$route.log"
    caffeinate -di open -W -n --stderr "$dir/$route.log" --env "$mode=1" \
        --env "RAINHARP_DISPLAY=$dir/$route.tsv" "$app" --args --seconds "${SECONDS_TO_RECORD:-70}" --size 960x540
    python3 mac/display.py "$dir/$route.tsv" || status=1
done
exit "$status"
