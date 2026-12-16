"""Measure distinct on-screen swaps for Rainharp in an Instruments export."""

import math
import statistics
import sys
import xml.etree.ElementTree as ET

tree = ET.parse(sys.argv[1])
ids = {x.get("id"): x for x in tree.iter() if x.get("id")}


def value(item):
    return ids[item.get("ref")] if "ref" in item.attrib else item


columns = [c.findtext("mnemonic") for c in tree.iter("col")]
starts = set()
for row in tree.iter("row"):
    data = list(map(value, row))
    if any("rainharp (" in x.get("fmt", "").lower() for x in data):
        starts.add(int(data[columns.index("start")].text))
stamps = sorted(starts)
if len(stamps) < 2:
    sys.exit("fix: export displayed-surfaces-interval after a visible walk")
deltas = [(b - a) / 1e6 for a, b in zip(stamps, stamps[1:])]
duration = sum(deltas) / 1000
p95 = sorted(deltas)[math.ceil(0.95 * len(deltas)) - 1]
short = sum(d < 20 for d in deltas) / len(deltas)
print(f"{len(deltas)} intervals in {duration:.3f} s, {len(deltas) / duration:.2f} fps")
print(
    f"Median {statistics.median(deltas):.3f} ms, p95 {p95:.3f} ms, max {max(deltas):.3f} ms, {100 * short:.2f}% under 20 ms"
)
print("Gaps greater than two refresh periods")
for i, d in enumerate(deltas):
    if d > 34:
        print(f"{(stamps[i] - stamps[0]) / 1e9:.3f} s  {d:.3f} ms")
if duration < 60 or len(deltas) / duration < 57 or short < 0.95:
    sys.exit("fix: inspect coverage and long gaps before qualifying this run")
