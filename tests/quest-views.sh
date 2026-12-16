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
for at in 176 305 477 621 806 940 1020 1310 1460 1860 2060 2251 2485; do
    awk -v t="$at" '$1<t' tests/hall.input >"$dest/hall$at.input"
    args+=(--shot "hall$at:$at:$dest/hall$at.input")
done
for size in 1280x800 1920x1080; do
    ./game inspect --size "$size" "${args[@]}" --report --json --out "$dest/$size" >"$dest/$size.json"
done
python3 - "$dest" <<'PY'
from pathlib import Path
import json
import subprocess
import sys
dest=Path(sys.argv[1])
def check_paving(path):
    # Shaded flagstones just beyond the old 12 m cliff tint on the east ramp.
    rgb = subprocess.check_output([
        "ffmpeg", "-v", "error", "-i", path, "-vf", "crop=iw*.04:ih*.07:iw*.46:ih*.53",
        "-frames:v", "1", "-f", "rawvideo", "-pix_fmt", "rgb24", "-"
    ])
    green = (sum(rgb[1::3]) - sum(rgb[2::3])) / (len(rgb) // 3)
    assert green < 8, f"{path} green cast {green:.1f}. fix: keep cliff moss off the paving"

def snapshots(size):
    shots=json.loads((dest/f"{size}.json").read_text())["shots"]
    assert len(shots)==50
    for shot in shots:
        report=json.loads(Path(shot["look_report"]["path"]).read_text())
        assert not report["truncated"]
        assert any(row["on_screen"] and row["owner"].endswith(":Traveller") for row in report["seen"]),shot["name"]
        hall=shot["name"].startswith("hall")
        if hall and shot["ticks"]==2060:
            check_paving(shot["png"])
        people = {row["owner"] for row in report["seen"] if row["on_screen"] and ":Citizen " in row["owner"]}
        if hall and shot["ticks"] in (940,1020):
            assert len(people)==2,shot["name"]
        if not hall and shot["ticks"] in (814,940,1280,1440,3492):
            assert any(row["on_screen"] and row["owner"].endswith(":Rowan") for row in report["seen"]),shot["name"]
        if shot["ticks"]==53:
            assert not people
        if not hall and shot["ticks"] in (724,814,940):
            assert len(people)>=3,shot["name"]
        enemies = [row for row in report["seen"] if row["owner"].endswith(":Ashbound")]
        if not hall and 1924 <= shot["ticks"] <= 2613:
            assert any(row["on_screen"] for row in enemies),shot["name"]
        else:
            assert not enemies,shot["name"]
        assert shot["metrics"]["clipped_white_pct"]<5,shot["name"]
    return [(s["name"],s["ticks"],s["hash"]) for s in shots]
assert snapshots("1280x800")==snapshots("1920x1080")
print("50 matching states, peaceful High Walk, traveller and Ashbound in frame during the fight, under 5% clipped white at both sizes")
PY
