"""Finger hinges for bracing, balancing and casting."""

from math import cos, sin

import numpy as np
from dawn import GRIP
from motion import JOINTS, smooth
from scipy.spatial.transform import Rotation

KNUCKLES = [0.033, 0.011, -0.011, -0.032]


def digits():
    # Each hinge sits on a ring of the leather tube, in grip coordinates.
    arc = [-0.59, -0.34, 0, 0.42, 0.80, 1.16, 1.55, 1.92, 2.31, 2.68, 3.0, 3.35, 3.54]
    # Spread at the knuckles. Leave the two outside fingers a little curled.
    turns = [
        ("Index", -13, 37, 61, 58),
        ("Middle", -3, 35, 62, 57),
        ("Ring", 6, 30, 58, 51),
        ("Little", 16, 22, 51, 43),
    ]
    for i, (name, spread, base, mid, tip) in enumerate(turns):
        z = KNUCKLES[i]
        path = [
            (0.030 * cos(a), -0.031 * sin(a), z + 0.003 * sin(a + i * 0.58))
            for a in arc
        ]
        yield name, path, [(2, (spread, 0, base)), (5, (0, 0, mid)), (8, (0, 0, tip))]
    yield (
        "Thumb",
        [
            (0.012, 0.052, 0.018),
            (-0.009, 0.042, 0.03),
            (-0.026, 0.028, 0.04),
            (-0.039, 0.014, 0.035),
            (-0.042, 0.002, 0.023),
            (-0.042, -0.009, 0.012),
            (-0.04, -0.013, 0.009),
        ],
        [(0, (-21, 14, 43)), (2, (-51, 7, 0))],
    )


DIGITS = list(digits())
FIRST = len(JOINTS) + 1  # Dawn follows the body joints in the exported skin.


def hinges():
    node = FIRST
    for wrist, side, suffix in [(14, 1, "L"), (8, -1, "R")]:
        pivot = np.add(JOINTS[wrist][2], GRIP)
        for name, path, bends in DIGITS:
            parent = wrist
            for i, (ring, turn) in enumerate(bends):
                point = pivot + np.multiply(path[ring], [side, 1, 1])
                yield (
                    f"{name}.{suffix}.{i}",
                    parent,
                    point,
                    np.multiply(turn, [1, side, side]),
                )
                parent = node
                node += 1


HINGES = list(hinges())


def bind_digit(index, wrist, weights):
    _, path, bends = DIGITS[index]
    first = FIRST + sum(len(d[2]) for d in DIGITS[:index])
    if wrist == 8:
        first += len(HINGES) // 2
    rings = weights.reshape(len(path), -1, weights.shape[1])
    rings[:, :, wrist] = 1
    for i, (ring, _) in enumerate(bends):
        rings[ring] *= 0.5
        rings[ring, :, first + i] = 0.5
        rings[ring + 1 :] = 0
        rings[ring + 1 :, :, first + i] = 1


def opening(clip, count):
    for left in (True, False):
        if clip.startswith("mount-"):
            near = left == (clip == "mount-left")
            end = 74 if near else 47
            amount = [
                0.64 * smooth(t / 14) * smooth((end + 9 - t) / 11) for t in range(count)
            ]
        elif not left:
            continue
        elif clip in ("brace", "shove", "dawn-shove"):
            amount = [
                smooth(t / 11) if clip == "brace" else smooth((t - 2) / 8)
                for t in range(count)
            ]
            if clip == "shove":
                amount = [v * (1 - smooth((t - 13) / 13)) for t, v in enumerate(amount)]
        elif clip != "spin":
            continue
        start = 0 if left else len(HINGES) // 2
        for i in range(len(HINGES) // 2):
            turn = HINGES[start + i][3]
            if clip == "spin":
                # Stagger the release across the knuckles. The outer
                # fingers soften first as the arm drops back to guard.
                finger = i // 3
                delay = (0, 1, 2, 3, 0)[finger]
                spread = (0.97, 0.96, 0.94, 0.93, 0.90)[finger]
                amount = [
                    spread
                    * smooth((t - 6 - delay) / 23)
                    * smooth((75 - t - delay) / 19)
                    * (1 - 0.08 * smooth((t - 43) / 13))
                    for t in range(count)
                ]
            rotation = Rotation.from_euler("XYZ", turn, degrees=True).as_rotvec()
            yield (
                FIRST + start + i,
                Rotation.from_rotvec(np.outer(amount, rotation)).as_quat(),
            )
