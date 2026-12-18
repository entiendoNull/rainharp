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


def fist(count):
    # The bind pose wraps a hilt. Curl the fingertips into the empty
    # palm from the little finger in, then wrap the thumb outside.
    node = FIRST
    for i, (name, path, bends) in enumerate(DIGITS):
        thumb = name == "Thumb"
        turns = [(4, 0, 3), (6, 0, 1)] if thumb else [(0, 0, z) for z in (-8, -15, -11)]
        delay = 5 if thumb else 3 - i
        close = [
            smooth((t - delay) / 10) * smooth((count - 1 - t - delay) / 13)
            for t in range(count)
        ]
        rotations = [
            Rotation.from_euler("XYZ", np.outer(close, turn), degrees=True)
            for turn in turns
        ]
        tip = np.array(path[-1])
        for (ring, _), rotation in reversed(list(zip(bends, rotations))):
            pivot = path[ring]
            tip = pivot + rotation.apply(tip - pivot)
        if thumb:
            assert tip[:, 0].max() < -0.03
        else:
            assert tip[:, 1].min() > 0 and tip[15:-18, 1].min() > 0.02, name
        for rotation in rotations:
            yield node, rotation.as_quat()
            node += 1


def finger_keys(clip, count):
    if clip == "spin":
        yield from fist(count)
        return
    for left in (True, False):
        if clip.startswith("stroke-"):
            if left != (clip == "stroke-left"):
                continue
            amount = [
                0.88 * smooth((t - 13) / 26) * smooth((146 - t) / 28)
                for t in range(count)
            ]
        elif clip.startswith("mount-"):
            near = left == (clip == "mount-left")
            end = 74 if near else 47
            amount = [
                0.88 * smooth(t / 14) * smooth((end + 9 - t) / 11) for t in range(count)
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
        else:
            continue
        start = 0 if left else len(HINGES) // 2
        for i in range(len(HINGES) // 2):
            turn = HINGES[start + i][3]
            rotation = Rotation.from_euler("XYZ", turn, degrees=True).as_rotvec()
            yield (
                FIRST + start + i,
                Rotation.from_rotvec(np.outer(amount, rotation)).as_quat(),
            )
