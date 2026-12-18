"""Re-key the approved Ashbound and export the same sweep to the contact test."""

import json
import struct
import sys
from pathlib import Path

import numpy as np
from pursuit import CHARGE, CHASE, ash_run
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


# A low guard while circling the rider. The charge steps out of this
# stance, compresses over the leading hock and drives through that foot.
guard = [-.025, -.19, .035, -11, -18, 30, -5, 6, 12, 26, 48, 34, 15, 41]
ready = a.curve({
    0: guard,
    14: [-.062, -.229, .071, -17, -25, 34, -9, 8, 4, 33, 54, 46, 19, 34],
    33: [.043, -.175, .038, 9, 12, 25, 6, 5, 37, 17, 47, 13, 27, 38],
    45: [.028, -.221, .059, 3, 5, 33, 8, 8, 29, 21, 28, 17, 32, 54],
    56: guard,
})
launch = a.curve({
    0: guard,
    12: [-.092, -.215, -.041, -16, -24, 21, -6, 3, 4, 36, 34, 46, 19, 45],
    26: [.055, -.342, .19, -25, -34, 39, -11, 6, -23, 38, 42, 48, 9, 39],
    40: [.018, -.38, .138, -27, -43, 48, -9, 12, -43, 46, 53, 56, 12, 24],
    50: [.032, -.29, .21, -19, -25, 43, -4, 8, -16, 29, 36, 49, 8, 36],
    56: guard,
})


def preparation(name, f):
    # Reuse the planted-leg solver, with a single forward plant for launch.
    charging = name == "ash-launch"
    key = launch(f) if charging else ready(f)
    original = a.strike
    try:
        a.strike = lambda _: key
        root, q = a.pose("strike", min(f, 26) if charging else 0)
    finally:
        a.strike = original
    if charging and f > 44:
        end, push = ash_run(a, CHARGE, 0.5)
        t = a.ramp(f, 44, 56)
        root += (end - root) * t
        start = Rotation.from_quat(q)
        delta = start.inv() * Rotation.from_quat(push)
        q = (start * Rotation.from_rotvec(t * delta.as_rotvec())).as_quat()
    return root, q


# Swing the whole arm around the loaded shoulder. The forearm trails
# through the cut and overtakes the elbow as the ribs stop turning.
arc = a.curve({
    0: [0, 0, 0],
    10: [-22, -9, -6],
    18: [-78, -31, -6],
    21: [-63, -21, -13],
    24: [-27, -6, -12],
    26: [7, 0, -6],
    28: [33, 1, 3],
    32: [72, 6, 12],
    36: [78, 4, 17],
    47: [16, 0, 5],
    56: [0, 0, 0],
})


def rake(name, f):
    root, q = a.pose("ash-low", f)
    yaw, lift, lag = arc(f)
    upper = Rotation.from_euler("YX", [yaw, lift], degrees=True)
    ribs = Rotation.from_quat(q[0]) * Rotation.from_quat(q[1])
    shoulder = ribs * Rotation.from_quat(q[7])
    q[7] = (ribs.inv() * upper * shoulder).as_quat()
    whip = Rotation.from_euler("Y", lag, degrees=True)
    q[8] = (shoulder.inv() * whip * shoulder * Rotation.from_quat(q[8])).as_quat()
    return a.mirror(root, q) if name.endswith("-reverse") else (root, q)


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
    # Reuse unused tracks of matching length in the approved file.
    replacements = {"strike": "ash-launch", "ash-reverse": "ash-ready"}
    runs = {"ash-rush": ("ash-rush", CHASE, 60), "ash-right": ("ash-charge", CHARGE, 36)}
    for clip in doc["animations"]:
        source = clip["name"]
        if source in runs:
            name, stride, period = runs[source]
            frames = [ash_run(a, stride, f / period) for f in range(period + 1)]
        elif source in (*replacements, "ash-low", "ash-low-reverse"):
            name = replacements.get(source, source)
            sample = preparation if source in replacements else rake
            frames = [sample(name, f) for f in range(57)]
        else:
            continue
        clip["name"] = name
        roots, q = map(np.array, zip(*frames))
        if source in runs:
            stride.check(roots / a.SCALE, q, a.P, (4, 10), lambda _: a.CLAW)
        if name == "ash-low":
            table = np.array([sweep(*pose) for pose in frames])
            # Measure the actual tip on both sides of the planted lead foot.
            claw = table[:, 1] * 1.53
            assert claw[18, 1] > 2.45 and claw[18, 2] < 0., "load behind the shoulder"
            assert claw[23, 0] < -1.15 and claw[30, 0] > 1., "cut across the body"
            assert 1.9 < claw[26, 2] < 2.3 and 1. < claw[26, 1] < 1.5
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
    header = json.dumps(doc, separators=(",", ":")).encode()
    header += b" " * (-len(header) % 4)
    glb[20 : 20 + size] = header
    struct.pack_into("<II", glb, 8, len(glb), len(header))
    (BASE / "assets/ashbound.glb").write_bytes(glb)


if __name__ == "__main__":
    export()
