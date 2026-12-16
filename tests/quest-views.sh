#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
. ./mac/toolchain.sh
dest=target/quest-views
mkdir -p "$dest"
args=()
for at in 53 250 430 822 904 945 1019 1052 1107 1248 1263 1407 1464 1486 1878 2192 2562; do
    awk -v t="$at" '$1<t' tests/quest.input >"$dest/$at.input"
    args+=(--shot "at$at:$at:$dest/$at.input")
done
for size in 1280x800 1920x1080; do
    ./game inspect --size "$size" "${args[@]}" --report --json --out "$dest/$size" >"$dest/$size.json"
done
python3 - "$dest" <<'PY'
from pathlib import Path
import json
import sys
dest=Path(sys.argv[1])
def snapshots(size):
    shots=json.loads((dest/f"{size}.json").read_text())["shots"]
    assert len(shots)==17
    for shot in shots:
        report=json.loads(Path(shot["look_report"]["path"]).read_text())
        assert not report["truncated"]
        assert any(row["on_screen"] and row["owner"].endswith(":Traveller") for row in report["seen"]),shot["name"]
        enemies = [row for row in report["seen"] if row["owner"].endswith(":Ashbound")]
        if 822 <= shot["ticks"] <= 1407:
            assert any(row["on_screen"] for row in enemies),shot["name"]
        else:
            assert not enemies,shot["name"]
        assert shot["metrics"]["clipped_white_pct"]<5,shot["name"]
    return [(s["ticks"],s["hash"]) for s in shots]
assert snapshots("1280x800")==snapshots("1920x1080")
print("17 matching states, traveller and Ashbound in frame during the fight, under 5% clipped white at both sizes")
PY
