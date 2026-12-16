"""Re-key the approved Ashbound and export the same sweep to the contact test."""

import json
import struct
import sys
from pathlib import Path

import numpy as np
from scipy.spatial.transform import Rotation

BASE = Path(__file__).resolve().parents[1]
SOURCE = BASE.parent / "rimewatch"
sys.path.insert(0, str(SOURCE / "art"))
import ashbound as a

# The rear hip loads first. Hold the high elbow, then let the chest
# lead the wrist across the front foot. Both ankles use the original IK.
base = a.strike
offset = a.curve(
    {
        0: [0] * 14,
        12: [-0.009, -0.025, -0.014, -4, -8, -4, -6, -5, -11, 11, 9, 6, 6, -3],
        18: [-0.007, -0.041, -0.027, -6, -13, -6, -5, -2, -18, 14, 9, 17, 5, -4],
        22: [0, -0.026, 0, 1, -5, 2, -2, 2, -5, 7, 0, 2, 2, 0],
        26: [0, 0, 0.017, 1, 1, 0, 2, 0, -1, 0, 0, 0, 0, 0],
        31: [0, -0.026, 0.018, 2, 8, 2, 3, 1, 7, -9, -3, -9, 4, 0],
        37: [0, -0.027, 0.028, 2, 9, 5, 4, 3, 3, -14, 7, -4, 4, 4],
        48: [0, -0.016, 0, 0, 2, 2, 0, 1, 0, -3, 3, 0, 2, 0],
        56: [0] * 14,
    }
)
a.strike = lambda f: base(f) + offset(f)


def sweep(root, rot):
    # Outer wrist and the two long talons in model space.
    pts = np.array([a.P[9], [-0.45, 0.79, 0.16]])
    for joint in (9, 8, 7, 1, 0):
        origin = a.P[joint]
        pts = Rotation.from_quat(rot[joint]).apply(pts - origin) + origin
    return root + (pts - a.P[0]) * a.SCALE


def export():
    glb = bytearray((SOURCE / "assets/warden.glb").read_bytes())
    size = struct.unpack_from("<I", glb, 12)[0]
    doc = json.loads(glb[20 : 20 + size])
    for name in ("ash-low", "ash-low-reverse"):
        clip = next(c for c in doc["animations"] if c["name"] == name)
        frames = [a.pose(name, f) for f in range(57)]
        roots, q = map(np.array, zip(*frames))
        if name == "ash-low":
            table = np.array([sweep(*pose) for pose in frames])
            (BASE / "assets/claw.bin").write_bytes(table.astype("<f4").tobytes())
        for f in range(1, len(q)):
            dots = (q[f] * q[f - 1]).sum(1)
            assert np.min(np.abs(dots)) > 0.91
            q[f, dots < 0] *= -1
        for channel in clip["channels"]:
            target = channel["target"]
            data = (
                roots if target["path"] == "translation" else q[:, target["node"] - 1]
            )
            ac = doc["accessors"][clip["samplers"][channel["sampler"]]["output"]]
            view = doc["bufferViews"][ac["bufferView"]]
            pos = 28 + size + view.get("byteOffset", 0) + ac.get("byteOffset", 0)
            raw = data.astype("<f4").tobytes()
            assert len(raw) == view["byteLength"]
            glb[pos : pos + len(raw)] = raw
    (BASE / "assets/ashbound.glb").write_bytes(glb)


if __name__ == "__main__":
    export()
