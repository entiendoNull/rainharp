#!/bin/bash
# Compare real bindings on the first opening, including a return from Escape.
set -euo pipefail
cd "$(dirname "$0")/.."
dest=$(mktemp -d "$PWD/target/capture.XXXXXX")
echo "$dest"
bin="target/$(git -C engine rev-parse HEAD)/release/rainharp"
for variant in plain left right middle J R again confirm; do
    awk '$1<2194' tests/quest.input >"$dest/$variant.input"
    {
        echo '2194 lock lost'
        echo '2197 lock granted'
        case "$variant" in
            left)   printf '2197 button MouseLeft down\n2198 button MouseLeft up\n';;
            middle) printf '2197 button MouseMiddle down\n2198 button MouseMiddle up\n';;
            right|again) printf '2197 button MouseRight down\n2198 button MouseRight up\n';;
            J) printf '2197 key KeyJ down\n2198 key KeyJ up\n';;
            R|confirm) printf '2197 key KeyR down\n2198 key KeyR up\n';;
        esac
        case "$variant" in
            again) printf '2202 button MouseLeft down\n2203 button MouseLeft up\n';;
            confirm) printf '2202 key KeyJ down\n2203 key KeyJ up\n';;
        esac
    } >> "$dest/$variant.input"
    "$bin" --held --ticks 2224 --input "$dest/$variant.input" --hash >"$dest/$variant.out"
    echo "$variant $(head -1 "$dest/$variant.out")"
done
diff "$dest/plain.out" "$dest/middle.out"
diff "$dest/right.out" "$dest/R.out"
diff "$dest/again.out" "$dest/confirm.out"
if cmp -s "$dest/left.out" "$dest/J.out"; then
    echo "Left recapture also attacks. Middle recaptures without a combat action."
else
    diff "$dest/left.out" "$dest/plain.out"
fi
