"""Distance-matched footfalls adapted from Rimewatch for Rainharp, in Y-up rig space."""

from functools import lru_cache
from math import cos, sin, tau

import numpy as np
from scipy.interpolate import CubicSpline
from scipy.spatial.transform import Rotation as R


def rotate(start, end):
    axis = np.cross(start, end)
    return R.from_rotvec(
        axis / np.linalg.norm(axis) * np.arctan2(np.linalg.norm(axis), start @ end)
    )


def solve(a, b, delta, pole):
    length = np.linalg.norm(delta)
    axis = delta / length
    bend = pole - axis * (axis @ pole)
    reach = min(length, np.linalg.norm(a) + np.linalg.norm(b) - 0.0001)
    d = (a @ a - b @ b + reach * reach) / (2 * reach)
    elbow = axis * d + bend / np.linalg.norm(bend) * np.sqrt(a @ a - d * d)
    upper = rotate(a, elbow)
    lower = rotate(b, axis * reach - elbow)
    return upper, lower, elbow + lower.apply(b)


def angles(yaw, pitch, roll=0):
    return R.from_euler("YXZ", [yaw, pitch, roll], degrees=True)


def smooth(t):
    x = min(1, max(0, t))
    return x * x * (3 - 2 * x)


def check_contacts(roots, q, legs, stride, support, sole):
    """Reconstruct the sole from the exported local keys plus actor travel."""
    height, rear, front = sole
    for start, j, offset, a, b in legs:
        rot = R.from_quat(q[:, 0])
        ankle = roots + rot.apply(offset)
        for k, bone in [(j, a), (j + 1, b)]:
            rot = rot * R.from_quat(q[:, k])
            ankle += rot.apply(bone)
        rot = rot * R.from_quat(q[:, j + 2])
        ankle[:, 2] += np.arange(61) * stride / 60
        contact = np.arange(start, start + int(60 * support) + 1) % 60
        heel, toe = [ankle + rot.apply([0, -height, z]) for z in (rear, front)]
        for p in (heel, toe):
            assert p[:, 1].min() > -0.001
            planted = contact[p[contact, 1] < 0.000001]
            assert len(planted) > 3
            # The second leg can cross the clip boundary during stance.
            marks = p[planted].copy()
            marks[planted < start, 2] += stride
            assert np.ptp(marks, axis=0).max() < 0.001
        assert np.minimum(heel[contact, 1], toe[contact, 1]).max() < 0.001


# Metres per cycle, support fraction, contact lead, heel and toe angles.
GAITS = [
    ("hero-gait", 1.54, 0.53, 0.195, 16, 43),
    ("hero-jog", 3.0, 0.235, 0.078, 13, 51),
    ("hero-run", 4.0, 0.175, 0.052, 10, 52),
]
BOOT = (0.092, -0.078, 0.143)
SOLE_OFFSET = 0.051  # Measured outwards from the ankle on the fitted elf.
THIGH = np.array([0, -0.382, 0])
SHIN = np.array([0, -0.349, 0])


# Begin the heel roll early enough to pass over a nearly straight leg.
def roll_fraction(support):
    return 0.70 if support > 0.5 else 0.62


def plant(p, stride, support, lead, heel, push):
    height, rear, front = BOOT
    # Roll onto the sole, then release the heel while the toe is planted.
    roll = max(0, 1 - (1 - p / support) / roll_fraction(support))
    pitch = -heel * max(0, 1 - p / (support * 0.29)) ** 2 + push * roll**2 * (2 - roll)
    pivot = front if pitch > 0 else rear
    y, z = angles(0, pitch).apply([0, height, -pivot])[1:]
    return np.array([y, z + pivot + stride * (lead - p), pitch])


@lru_cache(None)
def recovery(pace):
    # Shape the ankle path in rig metres. The heel folds up behind the
    # body and drops again before the shin swings forward under the knee.
    _, distance, support, lead, heel, push = GAITS[pace]
    stride = distance / 1.09
    lift = plant(support, stride, support, lead, heel, push)
    land = plant(0, stride, support, lead, heel, push)
    passing = [
        [
            [0.191, -0.38, 44],
            [0.195, -0.23, 39],
            [0.162, 0.010, 20],
            [0.133, 0.23, -7],
            [0.127, 0.291, -17],
        ],
        [
            [0.306, -0.439, 66],
            [0.337, -0.33, 59],
            [0.253, -0.08, 33],
            [0.173, 0.178, 4],
            [0.175, 0.268, -13],
        ],
        [
            [0.368, -0.496, 73],
            [0.418, -0.39, 66],
            [0.31, -0.125, 40],
            [0.215, 0.198, 6],
            [0.196, 0.291, -11],
        ],
    ][pace]
    # Match the forward component of the ankle velocity on each side of
    # the plant. The toe and heel pivots are stationary in world space.
    toe_rate = push * (1 - support) / (roll_fraction(support) * support)
    heel_rate = 2 * heel * (1 - support) / (0.29 * support)
    back = -stride * (1 - support) + lift[0] * np.deg2rad(toe_rate)
    front = -stride * (1 - support) + land[0] * np.deg2rad(heel_rate)
    up = [0.21, 0.6, 0.71][pace]
    down = [0.13, 0.34, 0.44][pace]
    return CubicSpline(
        [0, 0.16, 0.32, 0.52, 0.71, 0.87, 1],
        [lift, *passing, land],
        bc_type=((1, [up, back, toe_rate]), (1, [-down, front, heel_rate])),
    )


def boot(p, pace, side):
    _, distance, support, lead, heel, push = GAITS[pace]
    if p <= support:
        y, z, pitch = plant(p, distance / 1.09, support, lead, heel, push)
    else:
        y, z, pitch = recovery(pace)((p - support) / (1 - support))
    # Plant nearer the centre line at speed, giving the passing boot
    # clearance only while it is off the ground.
    half_width = (0.064, 0.050, 0.045)[pace]
    swing = max(0, (p - support) / (1 - support))
    clearance = (0.006, 0.014, 0.020)[pace] * sin(tau * 0.5 * swing) ** 2
    x = half_width - SOLE_OFFSET + clearance
    return np.array([side * x, y, z]), angles(0, pitch)


def check_stride(roots, q, legs, pace):
    # Include the loop seam in the smoothness checks. The hips should
    # rise once per step, and the thigh should stay well below horizontal.
    y = roots[:-1, 1]
    assert np.count_nonzero((y > np.roll(y, 1)) & (y >= np.roll(y, -1))) == 2
    # Standing hip height in this rig is .85 m.
    assert y.min() > 0.80 and y.max() < 0.86
    hip = R.from_quat(q[:-1, 0])
    soles = []
    for _, j, offset, a, b in legs:
        upper = hip * R.from_quat(q[:-1, j])
        thigh = upper.apply(a)
        assert np.max(np.arctan2(thigh[:, 2], -thigh[:, 1])) < np.deg2rad((43, 49, 56)[pace])
        knee = roots[:-1] + hip.apply(offset) + thigh
        bend = np.roll(knee, -1, axis=0) - 2 * knee + np.roll(knee, 1, axis=0)
        assert np.linalg.norm(bend, axis=1).max() < 0.016
        shin = upper * R.from_quat(q[:-1, j + 1])
        foot = shin * R.from_quat(q[:-1, j + 2])
        centre = [np.sign(offset[0]) * SOLE_OFFSET, -BOOT[0], 0]
        soles.append(knee + shin.apply(b) + foot.apply(centre))
    # Keep a boot width of clearance between centres as the legs pass.
    # The ankle joints themselves can cross the centre line at speed.
    spacing = soles[1][:, 0] - soles[0][:, 0]
    assert spacing.min() > 0.10 and spacing.max() < 0.15, (pace, spacing.min(), spacing.max())


# The bind pose and all keys are in the same rig space. Positive X is the
# traveller's left. The engine scales the entire figure by 1.09 at placement.
JOINTS = [("Hips", None, [0, 0.85, 0]), ("Chest", 0, [0, 1.052, 0]), ("Head", 1, [0, 1.458, 0])]
for side, tag in [(-1, "R"), (1, "L")]:
    n = len(JOINTS)
    JOINTS.extend(
        [
            ("Thigh." + tag, 0, [side * 0.117, 0.823, 0]),
            ("Shin." + tag, n, [side * 0.117, 0.441, 0]),
            ("Boot." + tag, n + 1, [side * 0.117, 0.092, 0]),
            ("Shoulder." + tag, 1, [side * 0.195, 1.345, 0]),
            ("Elbow." + tag, n + 3, [side * 0.213, 1.068, 0]),
            ("Wrist." + tag, n + 4, [side * 0.216, 0.846, 0.012]),
        ]
    )
for side, tag in [(-1, "R"), (1, "L")]:
    for j in range(4):
        JOINTS.append(
            (
                f"Cape.{tag}.{j}",
                1 if j == 0 else len(JOINTS) - 1,
                [side * 0.115, 1.369 - 0.188 * j, -0.124 - 0.034 * j],
            )
        )
for j in range(3):
    JOINTS.append(
        (f"Braid.{j}", 2 if j == 0 else len(JOINTS) - 1, [0, 1.596 - 0.133 * j, -0.09 - 0.062 * j])
    )


JOINTS.extend([("Upper lids", 2, [0, 1.589, 0.095]), ("Lower lids", 2, [0, 1.579, 0.095])])


def pose(phase, pace):
    t = tau * phase
    standing = pace < 0
    if standing:
        root = np.array([0.008 + 0.004 * sin(t), 0.842 + 0.001 * sin(t), 0])
        hip = angles(3.2, 0, -0.8)
        ribs = angles(-2 + 1.4 * sin(t), 0.8 - 0.76 * sin(t), 0.55)
        head = angles(-4 + 5 * sin(t - 0.45), 1.2 + 1.4 * cos(t), 1 + 0.9 * sin(t))
    else:
        load = sin(t + 0.48 * pace)
        drive = t + (0.12, 0.77, 0.94)[pace]
        hip = angles(
            (10, 12, 14)[pace] * cos(drive + 0.10), 1 + pace * 1.6, -(1.35, 1.8, 1.9)[pace] * load
        )
        bounce = -cos(2 * t - (-0.03, 1.24, 1.07)[pace])
        root = np.array(
            [
                -(0.024, 0.018, 0.013)[pace] * load,
                (0.824, 0.829, 0.829)[pace] + (0.009, 0.021, 0.024)[pace] * bounce,
                0,
            ]
        )
        ribs = angles(
            -(8 + pace * 3) * cos(drive), (2, 5, 8)[pace] - 1.2 * sin(2 * t - 0.6), 2.5 * load
        )
        head = angles(-2 * cos(t - 0.65), 1 + pace * 1.6 - 1.2 * sin(2 * t - 1), 0.7 * load)
    rotations = [hip, hip.inv() * ribs, ribs.inv() * head]
    for side in (-1, 1):
        start = hip.apply([side * 0.117, -0.027, 0])
        if standing:
            target = [side * 0.066, 0.092, side * 0.045]
            rot = angles(side * 6, 0)
            a, b, wrist = 7 + side * 2 + 1.1 * cos(t), 15 + 1.9 * sin(t), 1.5
        else:
            target, rot = boot((phase + (0.5 if side > 0 else 0)) % 1, pace, side)
            swing = side * cos(drive - 0.21)
            follow = side * cos(drive - 0.53)
            a = (10, 18, 22)[pace] - (16 + pace * 11) * swing
            b = (20, 51, 75)[pace] + (7 + pace * 3) * follow
            wrist = side * 4 * sin(t - 0.76)
        thigh, shin, end = solve(THIGH, SHIN, target - root - start, [side * 0.008, 0, 1])
        assert np.linalg.norm(root + start + end - target) < 0.001, (pace, phase, side)
        upper = angles(-side * 8, a, side * 4)
        lower = angles(0, -b, side * 2)
        rotations.extend(
            [
                hip.inv() * thigh,
                thigh.inv() * shin,
                shin.inv() * rot,
                upper,
                lower,
                angles(0, wrist, -side * 3),
            ]
        )
    # Lead from the shoulders. The weight of the embroidered hem and braid
    # makes their lower joints follow the turn later.
    for side in (-1, 1):
        for j in range(4):
            wave = t - j * 0.86 + side * 0.55
            if standing:
                # The cut of the cloth already flares by about twelve degrees.
                # Follow the back down to the belt, then let the hem fall plumb.
                pitch = (-3.9, -2.5, -4.4, -5.1)[j] + 0.34 * sin(wave)
                rotations.append(
                    angles(
                        0.42 * sin(wave - 0.5),
                        pitch,
                        (-1.35 if not j else -0.26) * side + 0.36 * cos(wave),
                    )
                )
            else:
                wind = (1.0, 1.4, 1.86)[pace]
                pitch = ((7, 17, 26)[pace] if j == 0 else 1.6 * wind) + wind * 2.7 * sin(wave)
                rotations.append(
                    angles(1.9 * wind * sin(wave - 0.5), pitch, 1.6 * side + 1.3 * cos(wave))
                )
    for j in range(3):
        wave = t - j * 0.76
        pitch = (1.0, -4.5, -10.5)[j] if standing else (1.6, 4.7, 7.0)[pace]
        rotations.append(
            angles(
                0,
                pitch + (0.62 if standing else 1.5) * cos(wave),
                (1.2 if standing else 2.6) * sin(wave),
            )
        )
    return root, [r.as_quat() for r in rotations]


def check_drape(rotations, standing):
    # The centre fold runs from the yoke down to the embroidered hem.
    # Measure its drop after composing all four joints with the chest.
    chest = R.from_quat(rotations[:, 0]) * R.from_quat(rotations[:, 1])
    for start in [15, 19]:
        rest = np.array(JOINTS[start][2])
        rot = chest
        drop = np.zeros((len(rotations), 3))
        for j in range(start, start + 4):
            rot = rot * R.from_quat(rotations[:, j])
            target = (
                np.array(JOINTS[j + 1][2]) if j < start + 3 else np.array([rest[0], 0.57, -0.29])
            )
            drop += rot.apply(target - rest)
            rest = target
        depth = -drop[:, 2] * 1.09
        if standing:
            assert depth.min() > 0.025 and depth.max() < 0.085, (depth.min(), depth.max())
            assert np.ptp(depth) < 0.038
        else:
            assert depth.min() > 0.17, depth.min()


def clips():
    for pace, (name, distance, support, *_) in enumerate([("rest", 0, 0), *GAITS], -1):
        frames = 240 if pace < 0 else 60
        roots, q = map(np.array, zip(*(pose(i / frames, pace) for i in range(frames + 1))))
        check_drape(q, pace < 0)
        if pace >= 0:
            legs = [
                (0, 3, [-0.117, -0.027, 0], THIGH, SHIN),
                (30, 9, [0.117, -0.027, 0], THIGH, SHIN),
            ]
            check_contacts(roots, q, legs, distance / 1.09, support, BOOT)
            check_stride(roots, q, legs, pace)
        assert np.abs((q[1:] * q[:-1]).sum(2)).min() > cos(tau / 24)
        yield name, roots, q
    for name, length in (("upwell", 38), ("sweep", 34), ("sidestep", 24)):
        roots, q = map(np.array, zip(*(gesture(name, i, length) for i in range(length + 1))))
        if name == "sweep":
            # Socket for the rod, at the base of the traveller's right palm.
            rot = R.identity(len(q))
            point = roots.copy()
            for j in [0, 1, 6, 7, 8]:
                if j:
                    point += rot.apply(np.subtract(JOINTS[j][2], JOINTS[JOINTS[j][1]][2]))
                rot = rot * R.from_quat(q[:, j])
            (point + rot.apply([0, -0.047, 0.035])).astype("<f4").tofile("assets/hand.bin")
        yield name, roots, q


def gesture(name, frame, length):
    root, rotations = pose(0, -1)
    t = frame / length
    strength = smooth(t * 4.8) * smooth((1 - t) * 3.1)
    f = smooth((frame - 6) / 12)
    if name == "sweep":
        twist = -44 + 92 * f
        pitch = 4 + 9 * f
        a, b = -52 - 24 * f, -51 + 29 * f
        roll = -36 + 53 * f
        other = 33 - 27 * f
    elif name == "upwell":
        twist = -24 + 37 * f
        pitch = 9 - 16 * f
        a, b = -22 - 55 * f, -58 + 22 * f
        roll = -19
        other = -45 * f
    else:
        twist, pitch, a, b, roll, other = -22, 27, 38, -41, -32, -40
    root += np.array([-0.031, -0.123 if name == "sidestep" else -0.048, 0.049]) * strength
    rot = list(R.from_quat(rotations))
    rot[1] = angles(twist * strength, pitch * strength, 4 * strength) * rot[1]
    rot[2] = angles(-twist * strength * 0.72, -pitch * strength * 0.72) * rot[2]
    rot[6] = angles(2, (a - 6) * strength, roll * strength) * rot[6]
    rot[7] = angles(0, (b + 15) * strength, 0) * rot[7]
    rot[12] = angles(0, other * strength, 26 * strength) * rot[12]
    rot[13] = angles(0, -20 * strength) * rot[13]
    for side, j in ((-1, 3), (1, 9)):
        target = np.array([side * 0.066, 0.092, side * 0.045])
        if name == "sidestep":
            flight = sin(min(1.0, frame / 19) * tau * 0.5)
            target += np.array([side * 0.077, 0.146 + side * 0.078, -side * 0.414]) * flight
        delta = target - root - rot[0].apply([side * 0.117, -0.027, 0])
        thigh, shin, _ = solve(THIGH, SHIN, delta, [side * 0.008, 0, 1])
        rot[j : j + 3] = [
            rot[0].inv() * thigh,
            thigh.inv() * shin,
            shin.inv() * angles(side * 6, 0),
        ]
    for j in (15, 19, 23):
        rot[j] = (
            angles(
                -twist * 0.39 * strength, (15 if name == "sidestep" else 7) * strength, 5 * strength
            )
            * rot[j]
        )
    return root, R.concatenate(rot).as_quat()
