"""Intervals are between drawable presentations, including any long gaps."""

import itertools
import statistics
import sys
from math import ceil
from pathlib import Path

rows = [x.split() for x in Path(sys.argv[1]).read_text().splitlines()]
live = sorted(float(t) for t, w, h, _ in rows if float(t) > 0)
if len(live) < 2:
    raise SystemExit("fix: run on a visible Metal display")
print(
    "drawable sizes", sorted({(w, h) for _, w, h, _ in rows}), "unpresented", len(rows) - len(live)
)
start = live[0] + 5
if live[-1] < start + 60:
    raise SystemExit("fix: keep the game visible for a full minute after warm-up")
ms = [(b - a) * 1000 for a, b in itertools.pairwise(live) if a < start + 60 and b > start]
print(
    f"{Path(sys.argv[1]).stem} {len(ms)} intervals over {sum(ms) / 1000:.2f} s, {1000 / statistics.mean(ms):.2f} fps, median {statistics.median(ms):.2f} ms, p95 {sorted(ms)[ceil(0.95 * len(ms)) - 1]:.2f} ms, max {max(ms):.2f} ms, {100 * sum(v < 20 for v in ms) / len(ms):.2f}% under 20 ms"
)
