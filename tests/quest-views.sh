#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
. ./mac/toolchain.sh
dest=target/quest-views
mkdir -p "$dest"
args=()
for at in 53 305 638 730 780 800 863 954 1340 1700 1880 1990 2040 2075 2108 2133 2150 2170 2208 2240 2298 2333 2380 2416 2480 2559 2710; do
    awk -v t="$at" '$1<t' tests/quest.input >"$dest/$at.input"
    args+=(--shot "at$at:$at:$dest/$at.input")
done
for at in 2400 2720 3020 3110 3180 3370 3740 3900 4360 4670; do
    awk -v t="$at" '$1<t' tests/crossing.input >"$dest/road$at.input"
    args+=(--shot "road$at:$at:$dest/road$at.input")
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
        if not hall and shot["ticks"] in (730,780,800,863,1340,1700,2040,2075,2720,3180,3900,4360):
            assert any(row["on_screen"] and row["owner"].endswith(":Rowan") for row in report["seen"]),shot["name"]
        if shot["ticks"]==53:
            assert not people
        if not hall and shot["ticks"] in (730,780,800):
            assert len(people)>=3,shot["name"]
        enemies = [row for row in report["seen"] if ":Ashbound " in row["owner"]]
        visible = len({row["owner"] for row in enemies if row["on_screen"]})
        if hall or shot["ticks"] < 1700:
            assert not enemies,shot["name"]
        if shot["name"].startswith("at") and 2108 <= shot["ticks"] <= 2480:
            assert visible >= (2 if shot["ticks"] in (2133,2170,2298) else 1),shot["name"]
        if shot["name"]=="road3180":
            assert visible>=3,shot["name"]
        assert shot["metrics"]["clipped_white_pct"]<5,shot["name"]
    return [(s["name"],s["ticks"],s["hash"]) for s in shots]
assert snapshots("1280x800")==snapshots("1920x1080")
print("50 matching states, peaceful High Walk, both patrols, fight and ride, under 5% clipped white at both sizes")
PY
