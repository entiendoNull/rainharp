#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
. ./mac/toolchain.sh
dest=target/quest-views
mkdir -p "$dest"
args=()
for at in 53 250 269 430 774 786 798 822 904 945 1019 1034 1052 1107 1248 1263 1418 1433 1447 1463 1491 1511 1878 2192 2562; do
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
    assert len(shots)==25
    for shot in shots:
        report=json.loads(Path(shot["look_report"]["path"]).read_text())
        assert not report["truncated"]
        assert any(row["on_screen"] and row["owner"].endswith(":Traveller") for row in report["seen"]),shot["name"]
        enemies = [row for row in report["seen"] if row["owner"].endswith(":Ashbound")]
        if 774 <= shot["ticks"] <= 1463:
            assert any(row["on_screen"] for row in enemies),shot["name"]
        else:
            assert not enemies,shot["name"]
        assert shot["metrics"]["clipped_white_pct"]<5,shot["name"]
    return [(s["ticks"],s["hash"]) for s in shots]
assert snapshots("1280x800")==snapshots("1920x1080")
print("25 matching states, traveller and Ashbound in frame during the fight, under 5% clipped white at both sizes")
PY
