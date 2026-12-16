#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
. ./mac/toolchain.sh
dest=target/quest-views
mkdir -p "$dest"
args=()
for at in 53 250 269 430 724 814 873 940 1102 1170 1280 1440 1720 1825 1924 1936 1948 1972 2054 2095 2169 2184 2202 2257 2398 2413 2568 2583 2597 2613 2641 2661 3028 3492 4044 4221 4690; do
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
    assert len(shots)==37
    for shot in shots:
        report=json.loads(Path(shot["look_report"]["path"]).read_text())
        assert not report["truncated"]
        assert any(row["on_screen"] and row["owner"].endswith(":Traveller") for row in report["seen"]),shot["name"]
        if shot["ticks"] in (814,940,1280,1440,3492):
            assert any(row["on_screen"] and row["owner"].endswith(":Rowan") for row in report["seen"]),shot["name"]
        if shot["ticks"]==53:
            assert not any(row["on_screen"] and ":Citizen " in row["owner"] for row in report["seen"])
        if shot["ticks"] in (724,814,940):
            assert sum(row["on_screen"] and ":Citizen " in row["owner"] for row in report["seen"])>=3,shot["name"]
        enemies = [row for row in report["seen"] if row["owner"].endswith(":Ashbound")]
        if 1924 <= shot["ticks"] <= 2613:
            assert any(row["on_screen"] for row in enemies),shot["name"]
        else:
            assert not enemies,shot["name"]
        assert shot["metrics"]["clipped_white_pct"]<5,shot["name"]
    return [(s["ticks"],s["hash"]) for s in shots]
assert snapshots("1280x800")==snapshots("1920x1080")
print("37 matching states, traveller and Ashbound in frame during the fight, under 5% clipped white at both sizes")
PY
