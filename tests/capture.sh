#!/bin/bash
# Compare real bindings on the first opening, including a return from Escape.
set -euo pipefail
cd "$(dirname "$0")/.."
dest=$(mktemp -d "$PWD/target/capture.XXXXXX")
echo "$dest"
bin="target/$(git -C engine rev-parse HEAD)/release/rainharp"
for variant in plain left right middle J K again confirm; do
    awk '$1<1044' tests/quest.input >"$dest/$variant.input"
    {
        echo '1044 lock lost'
        echo '1047 lock granted'
        case "$variant" in
            left)   printf '1047 button MouseLeft down\n1048 button MouseLeft up\n';;
            middle) printf '1047 button MouseMiddle down\n1048 button MouseMiddle up\n';;
            right|again) printf '1047 button MouseRight down\n1048 button MouseRight up\n';;
            J) printf '1047 key KeyJ down\n1048 key KeyJ up\n';;
            K|confirm) printf '1047 key KeyK down\n1048 key KeyK up\n';;
        esac
        case "$variant" in
            again) printf '1052 button MouseLeft down\n1053 button MouseLeft up\n';;
            confirm) printf '1052 key KeyJ down\n1053 key KeyJ up\n';;
        esac
    } >> "$dest/$variant.input"
    "$bin" --held --ticks 1074 --input "$dest/$variant.input" --hash >"$dest/$variant.out"
    echo "$variant $(head -1 "$dest/$variant.out")"
done
diff "$dest/plain.out" "$dest/middle.out"
diff "$dest/right.out" "$dest/K.out"
diff "$dest/again.out" "$dest/confirm.out"
if cmp -s "$dest/left.out" "$dest/J.out"; then
    echo "Left recapture also attacks. Use the middle button, or press and release the right button."
else
    diff "$dest/left.out" "$dest/plain.out"
fi
