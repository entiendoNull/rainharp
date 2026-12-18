"""Fit the Dragonkin and bake weapon samples in the same space as the skin."""

import io
import json
import struct
import sys
from math import cos, pi, sin, tau
from pathlib import Path

import actor
import mesh
import numpy as np
from motion import angles, check_contacts, smooth, solve, rotate
from PIL import Image
from pursuit import BOUND
from scipy.interpolate import PchipInterpolator
from scipy.spatial.transform import Rotation as R

source = Path(sys.argv[1]).read_bytes()
l = struct.unpack_from("<I", source, 12)[0]
doc = json.loads(source[20 : 20 + l])
skin = doc["skins"][0]
view = doc["bufferViews"][doc["accessors"][skin["inverseBindMatrices"]]["bufferView"]]
bind = np.frombuffer(source, "<f4", 24 * 16, 28 + l + view["byteOffset"]).reshape(
    -1, 4, 4
)
P = np.linalg.inv(bind)[:, 3, :3].astype(float)
P[:, 2] -= 0.19
names = [doc["nodes"][n]["name"] for n in skin["joints"]]
parents = [
    None,
    0,
    1,
    2,
    3,
    0,
    5,
    6,
    7,
    0,
    9,
    10,
    11,
    12,
    13,
    14,
    11,
    16,
    17,
    17,
    11,
    20,
    21,
    22,
]
tail = [
    [0, 0.97, -0.12],
    [0, 0.8, -0.165],
    [0, 0.63, -0.23],
    [0, 0.46, -0.32],
    [0, 0.30, -0.46],
]
P = np.vstack((P, tail))
rig = list(
    zip(
        names + ["Tail" + str(i) for i in range(5)],
        parents + [0, 24, 25, 26, 27],
        P.tolist(),
    )
)
model = np.load(sys.argv[2])
assert names == model["names"].tolist()
tex = doc["bufferViews"][doc["images"][1]["bufferView"]]
start = 28 + l + tex["byteOffset"]
rgb = np.asarray(Image.open(io.BytesIO(source[start : start + tex["byteLength"]])))
body = model["positions"] * 0.01 - [0, 0, 0.19]
x, y, z = body.T
colour = (rgb[tuple((model["uv"].T[::-1].clip(0, 1) * 2047).astype(int))] / 255) ** 2.2
weights = np.pad(model["weights"], ((0, 0), (0, 5)))
t = (abs(x) < 0.125) & (z < -0.083) & (y < 1.01)
weights[t] = 0
u = np.clip((1.06 - y[t]) / 0.168, 0, 5)
for i, j in enumerate([0, 24, 25, 26, 27, 28]):
    weights[t, j] = np.maximum(0, 1 - abs(u - i)) if i < 5 else np.clip(u - 4, 0, 1)
# The source hand is cupped. Close the distal claws across the haft.
grip = np.array([-0.704, 0.941, 0.16])
hand = weights[:, 23] > 0.55
bend = np.clip((0.929 - y[hand]) / 0.13, 0, 1)
body[hand, 0] += bend * 0.053
body[hand, 1] += bend**2 * 0.096
body[hand, 2] -= bend**2 * 0.079
copper = (0.49, 0.217, 0.061)
gold = (0.86, 0.47, 0.128)
jade = (0.024, 0.59, 0.37)
dark = (0.029, 0.064, 0.067)


# The haft bends beyond the knuckles, putting the edge ahead of the fist.
tool = angles(-32, 36)


def kit(style):
    mesh.meshes.clear()
    dye = [(0.018, 0.19, 0.16), (0.38, 0.083, 0.024), (0.13, 0.14, 0.29)][style]

    def bead(j, p, r, c, a=1, b=1):
        mesh.orb(j, p, r, c, 10, a, b)

    def rod(j, p, q, r, c):
        mesh.tube(j, [p, q], r, c, 10)

    for row in range(5):
        h = 1.48 - 0.087 * row
        j = [11, 10, 10, 9, 9][row]
        for k in range(16):
            a = (k + 0.5 * (row % 2)) * tau / 16

            def scale(d, f, lift=0, row=row, a=a, h=h):
                return (
                    (0.273 - 0.016 * row + lift) * sin(a + d),
                    h + f,
                    (0.205 - 0.009 * row + lift) * cos(a + d) - 0.015,
                )

            points = [
                scale(-0.207, 0.045),
                scale(0.207, 0.045),
                scale(0.187, -0.036, 0.01),
                scale(0, -0.093, 0.022),
                scale(-0.187, -0.036, 0.01),
            ]
            for m in range(5):
                mesh.grid(
                    j,
                    [[points[m], points[(m + 1) % 5]], [scale(0, -0.015, 0.034)] * 2],
                    copper if (k + row) % 4 else (0.22, 0.194, 0.093),
                    False,
                )
            mesh.tube(j, points[2:], 0.005, gold, 5)
    for j, side in [(13, 1), (21, -1)]:
        for i in range(2 + (style == 2)):
            bead(
                j,
                (side * (0.275 + 0.043 * i), 1.523 - 0.05 * i, -0.005),
                0.143 - 0.013 * i,
                copper if not i else dark,
                0.43,
                1.08,
            )
        bead(j, (side * 0.28, 1.514, 0.143), 0.039, jade, 1, 0.6)
    for i in range(6):
        path = [
            (
                0.224 * sin(a),
                1.023 + 0.015 * i + 0.008 * sin(18 * a + pi * i),
                0.177 * cos(a),
            )
            for a in np.linspace(0, tau, 109)
        ]
        mesh.tube(0, path, 0.011, dye if i % 3 else gold, 5)
    for j, h, r in [(11, 1.475, 0.067), (0, 1.061, 0.059)]:
        bead(j, (0, h, 0.206), r * 1.25, gold, 1, 0.5)
        bead(j, (0, h, 0.237), r, jade, 1, 0.55)
    for j in [2, 6, 14, 22]:
        a, b = P[j], P[j + 1]
        for i in range(5):
            q = a + (b - a) * (0.52 + i * 0.075)
            rod(
                j,
                q,
                q + (b - a) * 0.078,
                0.097 - 0.005 * i,
                gold if i in (0, 4) else dye,
            )
    # The bind haft follows the palm, along local Z. The edge has two bevels.
    length = [1.36, 1.08, 1.46][style]

    def at(a, b=0, c=0):
        return grip + tool.apply([b, c, a])

    # A short counterweight clears the elbow. The bronze cutting edge starts
    # at the collar so the near part can still bite at grappling distance.
    collar = 0.36 * length
    heel = grip - [0, 0, 0.172]
    guard = grip + [0, 0, 0.154]
    rod(23, heel, guard, 0.029, (0.124, 0.054, 0.018))
    bead(23, heel, 0.052, jade)
    rod(23, guard - [0, 0, 0.037], guard, 0.065, gold)
    mesh.tube(23, [guard, at(0.26), at(collar + 0.06)], 0.041, copper, 10)
    for d in [collar - 0.058, collar]:
        rod(23, at(d), at(d + 0.035), 0.048, gold)
    width = [0.107, 0.145, 0.12][style]
    for side in (-1, 1):
        outline = [
            (0.36, 0.29),
            (0.45, 0.68),
            (0.68, 0.61),
            (0.86, 1.04),
            (0.94, 0.73),
            (1, 0.012),
        ]
        rim = [at(u * length, side * width * w) for u, w in outline]
        for face in (-1, 1):
            mesh.grid(
                23,
                [
                    [v, at(u * length, 0, 0.033 * face * w)]
                    for v, (u, w) in zip(rim, outline)
                ],
                jade if style == 2 else copper,
                False,
            )
        mesh.tube(23, rim, 0.008, gold, 5)
    bead(23, at(collar + 0.038), 0.047, jade)
    if style == 1:
        bead(14, P[14] + [0.11, -0.10, 0.016], 0.209, copper, 0.99, 0.32)
        bead(14, P[14] + [0.13, -0.10, 0.077], 0.088, jade, 0.99, 0.48)
    v = []
    idx = []
    w = []
    for (_, j), (vs, ix) in mesh.meshes.items():
        idx.extend(len(v) + np.asarray(ix))
        v += vs
        w.extend([j] * len(vs))
    col = colour.copy()
    vest = (abs(x) < 0.25) & (y > 1.0) & (y < 1.589)
    col[vest] = dark + col[vest] * 0.21
    col[~vest] *= [[0.82, 1.0, 0.88], [1.16, 0.85, 0.58], [0.59, 0.98, 1.29]][style]
    return length, {
        "Scales": (body, model["normals"], col, weights, model["index"]),
        "Gold": (*np.asarray(v).transpose(1, 0, 2), np.eye(len(P))[w], np.array(idx)),
    }


# Rig-local metres. The pelvis unwinds first, then the shoulder, fist and edge.
# After the cut the elbow folds before the hand returns to guard.
def stroke(rising):
    # Opposite vertical tracks share a planted stance and crossing key.
    d = 1 if rising else -1
    # frame, hip yaw, chest yaw, wrist x/y/z relative to the hips, blade yaw/pitch/roll
    # fmt: off
    keys = np.array([
        [0,   0,   0, -.420, .084,          .265,    6, -39,        12],
        [12,-14, -32, -.511, .305-.123*d,   .086,  -51, -22+31*d, 11*d],
        [18,-18, -47, -.579, .336-.153*d,   .015,  -75, -14+35*d, 14*d],
        [21, -6, -37, -.615, .324-.158*d,   .089,  -72, -12+33*d, 14*d],
        [24, 11,  -3, -.535, .290-.120*d,   .440,  -45, -10+19*d, 26*d],
        [27, 21,  35, -.148, .226,          .615,    7,  -4,      26*d],
        [30, 24,  57,  .203, .246+.134*d,   .548,   51,  -2-16*d, 26*d],
        [34, 20,  64,  .365, .259+.190*d,   .425,   74,   1-19*d, 12*d],
        [38, 15,  54,  .310, .270+.152*d,   .371,   73,  -7-14*d, 14*d],
        [44,  5,  21, -.064, .270+.068*d,   .488,   36, -38-12*d,    9],
        [50,  0,   2, -.370, .132,          .344,   10, -41,        12],
        [56,  0,   0, -.420, .084,          .265,    6, -39,        12],
    ])
    # fmt: on
    return PchipInterpolator(keys[:, 0], keys[:, 1:], axis=0)


cuts = {"cleave": stroke(False), "rise": stroke(True)}


def sole(j):
    return P[j + 2, 1], -0.07, 0.182


def pose(name, f, length):
    run = name == "bound"
    move = name == "wade" or run
    phase = f / 60
    wave = sin(tau * phase)
    strike = name in cuts
    if strike:
        hip_yaw, chest_yaw, wx, wy, wz, swing, pitch, roll = cuts[name](f)
    else:
        hip_yaw = 5 * wave * move
    load = smooth(f / 18) * smooth((25 - f) / 7) if strike else 0
    hit = smooth((f - 17) / 11) * smooth((53 - f) / 22) if strike else 0
    recoil = smooth(f / 10) * smooth((36 - f) / 21) if name == "reel" else 0
    fall = smooth(f / 29) if name == "sink" else 0
    step = wave if move else 0
    if run:
        step = -cos(tau * phase + 0.42)
        hip_yaw = 7 * step
    root = P[0] + [
        0.036 * step,
        0.008 * sin(tau * f / 120)
        if not move and not strike
        else -0.027 * cos(tau * 2 * phase) * move,
        0.0,
    ]
    root += [
        -0.052 * load + 0.049 * hit,
        -0.073 - 0.08 * load - 0.063 * hit - 0.52 * fall,
        0.162 * hit - 0.098 * load - 0.087 * recoil,
    ]
    if run:
        root[0] = 0.017 * cos(tau * phase - 0.62)
        root[1] = P[0, 1] - 0.095 - 0.032 * cos(tau * (2 * phase - BOUND.support))
    rot = [R.identity() for _ in P]
    rot[0] = angles(hip_yaw, 0, 2 * step + 3 * load - 3 * hit)
    for j, side in [(1, 1), (5, -1)]:
        k = (phase + (0 if side == 1 else 0.5)) % 1
        if run:
            target, foot_roll = BOUND.foot(k, side * 0.112, sole(j))
        else:
            span = 0.497
            z = 1.36 * (span * 0.5 - k + smooth((k - span) / (1 - span)))
            lift = sin(pi * max(0, (k - span) / (1 - span))) ** 2 if move else 0
            target = P[j + 2].copy()
            target[0] = side * (0.174 if move else 0.247)
            target[1] += 0.135 * lift
            target[2] += z if move else side * 0.114
            foot_roll = angles(0, 24 * lift)
        hip = root + rot[0].apply(P[j] - P[0])
        a, b, delta = solve(
            P[j + 1] - P[j],
            P[j + 2] - P[j + 1],
            target - hip,
            np.array([side * 0.16, 0, 1]),
        )
        assert np.linalg.norm(delta + hip - target) < (0.002 if strike or run else 0.018), (
            name,
            f,
            j,
            delta + hip - target,
        )
        rot[j] = rot[0].inv() * a
        rot[j + 1] = a.inv() * b
        rot[j + 2] = b.inv() * foot_roll
    yaw = chest_yaw - hip_yaw if strike else -8 * step
    if run:
        yaw = -16 * step
    lean = 9 + 7 * run + 9 * hit - 24 * recoil + 66 * fall
    for i in [9, 10, 11]:
        rot[i] = angles(yaw / 3, lean / 3)
    rot[16] = angles(
        -chest_yaw * 0.80 if strike else -yaw * 0.54 + 6 * sin(phase * pi), -lean * 0.55
    )
    if run:
        rot[16] = angles(7 * step, -lean * 0.75)
    if strike:
        rot[20] = angles(-8 * load + 9 * hit, 0, 4 * load)
        rot[12] = angles(7 * load - 8 * hit, 0, -4 * hit)
    for i in range(5):
        rot[24 + i] = angles(
            -0.18 * cuts[name](max(0, f - 2 * i))[1]
            if strike
            else 6 * sin(phase * tau - i * 0.69) * (1 if move else 0.46) - yaw * 0.125,
            23 if i == 0 else 3,
        )

    def world(j):
        if not j:
            return root, rot[0]
        a = parents[j]
        p, r = world(a)
        return p + r.apply(P[j] - P[a]), r * rot[j]

    for j, side in [(13, 1), (21, -1)]:
        shoulder, basis = world(j - 1)
        shoulder += basis.apply(P[j] - P[j - 1])
        wrist = root + np.array(
            [
                side * (0.42 + 0.083 * load),
                0.084 + 0.14 * load + 0.18 * recoil,
                0.265 + 0.126 * step * side,
            ]
        )
        if run:
            # Give the free hand the longer arc. Keep the heavy haft clear
            # of the lead knee, with a small delayed roll at the wrist.
            pump = side * step
            wrist = root + [
                side * (0.37 - 0.055 * pump),
                0.11 + 0.105 * pump + 0.064 * pump**2,
                0.255 + (0.236 if side > 0 else 0.147) * pump,
            ]
        elif strike and side < 0:
            wrist = root + [wx, wy, wz]
        elif side > 0:
            wrist[1] -= 0.118
            if strike:
                # The free arm opens with the turn of the chest.
                guard = shoulder + basis.apply(
                    [0.148 + 0.144 * hit, -0.333 + 0.115 * load, 0.264 - 0.246 * hit]
                )
                wrist += (guard - wrist) * max(load, hit)
        upper = P[j + 1] - P[j]
        lower = P[j + 2] - P[j + 1]
        open_out = max(load, hit) if side < 0 else 0
        pole = [side * (0.82 - 0.58 * open_out), -1, -0.62 + 0.20 * open_out]
        a, b, _ = solve(
            upper, lower, basis.inv().apply(wrist - shoulder), np.array(pole)
        )
        rot[j] = a
        forearm = rotate(lower, a.inv().apply(b.apply(lower)))
        rot[j + 1] = forearm
        if side < 0:
            goal = angles(swing, pitch, roll) if strike else angles(6, -39, 12)
            if run:
                goal = angles(-3 + 4 * step, -37 + 6 * cos(tau * phase + 0.1), 10)
            base = basis * a * forearm
            local = base.inv() * goal * tool.inv()
            # Share pronation with the forearm about its own long axis.
            # This leaves the elbow bend and the position of the hand unchanged.
            axis = lower / np.linalg.norm(lower)
            v = local.as_quat(canonical=True)
            twist = 2 * np.arctan2(v[:3] @ axis, v[3])
            turn = R.from_rotvec(axis * np.clip(twist, -0.94, 0.94) * (1 - 0.48 * fall))
            rot[22] = forearm * turn
            rot[23] = turn.inv() * local
    wrist, r = world(23)
    handle = wrist + r.apply(grip - P[23])
    return (
        root,
        np.array([a.as_quat() for a in rot]),
        [handle, handle + (r * tool).apply([0, 0, length])],
    )


for style in range(3):
    length, parts = kit(style)
    clips = []
    contacts = []
    for name, end in [
        ("rest", 120),
        ("wade", 60),
        ("bound", 60),
        ("cleave", 56),
        ("rise", 56),
        ("reel", 36),
        ("sink", 34),
    ]:
        roots, q, edge = map(
            np.asarray, zip(*(pose(name, f, length) for f in range(end + 1)))
        )
        # Check both planted claws in travelling space with the hero's sole test.
        # The two ankle bind heights differ slightly on the imported mesh.
        if name == "bound":
            BOUND.check(roots, q, P, (1, 5), sole)
        elif name == "wade":
            for start, j in [(0, 1), (30, 5)]:
                leg = (start, j, P[j] - P[0], P[j + 1] - P[j], P[j + 2] - P[j + 1])
                check_contacts(
                    roots, q, [leg], 1.36, 0.497, sole(j)
                )
        # Local rotations relative to the imported A pose, including wind-up and recoil.
        for joint, limit in [
            (13, 75),
            (21, 75),
            (14, 115),
            (22, 115),
            (15, 75),
            (23, 75),
        ]:
            angle = np.degrees(R.from_quat(q[:, joint]).magnitude())
            assert angle.max() < limit, (name, joint, angle.argmax(), angle.max())
        assert np.allclose(np.linalg.norm(edge[:, 1] - edge[:, 0], axis=1), length)
        if name in ("cleave", "rise"):
            # Test the working edge, not just the tip, through the crossing.
            mid = edge[:, 0] * 0.32 + edge[:, 1] * 0.68
            assert np.all(np.diff(mid[23:32, 0]) > 0)
            assert abs(mid[27, 0]) < 0.12 and 0.98 < mid[27, 1] < 1.4
            assert (mid[30, 1] - mid[24, 1]) * (1 if name == "rise" else -1) > 0.42
            contacts.append(edge)
            print(style, name, edge[27].round(2))
        for f in range(1, len(q)):
            dot = (q[f] * q[f - 1]).sum(1)
            assert abs(dot).min() > (0.99 if name in cuts else 0.92), (
                name,
                f,
                abs(dot).argmin(),
                abs(dot).min(),
            )
            q[f, dot < 0] *= -1
        clips.append((f"fen{style}-{name}", roots, q, None))
    actor.write(parts, f"assets/fen{style}.glb", clips, rig)
    Path(f"assets/fen{style}.bin").write_bytes(
        np.array(contacts, dtype="<f4").tobytes()
    )
