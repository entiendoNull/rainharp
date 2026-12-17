"""Both flanks share the stirrup, ground and saddle constraints."""

import numpy as np
from dawn import GRIP, mix, stowed
from motion import JOINTS, SHIN, THIGH, angles, smooth, solve, rotate
from scipy.interpolate import PchipInterpolator
from scipy.spatial.transform import Rotation as R

# Rider metres in Rowan's ground frame. Positive X is his left.
HEIGHT = 0.8075 / 1.09
IRON = np.array([0.34, HEIGHT + 0.261, 0.116])
CANTLE = np.array([0.115, 1.565, -0.29])


def keys(*rows):
    data = np.array(rows)
    return PchipInterpolator(data[:, 0], data[:, 1:])


def transitions(rest, seat):
    for side, name in [(1, "mount-left"), (-1, "mount-right")]:
        roots, q = swing(side, rest, seat)
        carried = stowed(roots, q, "mount")
        # Move the continuous part of the root track into Place. Exact blends
        # Place across a clip change, so both sides must meet in the same frame.
        for key in range(len(roots)):
            step = 1 - smooth((key - 29) / 43)
            lift = smooth((key - 31) / 23)
            roots[key] -= (
                np.array([side * 0.72 * step, 0.8075 * lift, -0.10 * step]) / 1.09
            )
        yield name, roots, q, carried


def swing(s, rest, seat):
    start = np.array([s * 0.72, 0, -0.10]) / 1.09
    mirror = np.array([s, 1, 1])
    facing = angles(-s * 70, 0)
    root = keys(
        (0, *(mirror * (facing.apply(rest[0][0]) + start))),
        (9, 0.637, 0.792, -0.100),
        (20, 0.597, 0.815, -0.092),
        (28, 0.572, 0.780, -0.100),
        (32, 0.560, 0.800, -0.103),
        (40, 0.488, 1.173, -0.084),
        (49, 0.325, 1.562, -0.070),
        (56, 0.205, 1.673, -0.043),
        (62, 0.126, 1.677, -0.022),
        (70, 0.032, 1.647, -0.013),
        (80, 0, 1.578, -0.012),
        (90, 0, HEIGHT + 0.85, -0.012),
    )
    # Turn into the saddle, load the standing leg, then lift the outside hip.
    pelvis = keys(
        (0, s * 3.2 - 70, 0, -s * 0.8),
        (1, s * 3.2 - 70, 0, -s * 0.8),
        (16, -49, 5, 0),
        (31, -62, 9, 3),
        (46, -41, 13, -2),
        (55, -18, 18, -16),
        (62, -6, 15, -18),
        (76, 1, 6, -5),
        (90, 0, 0, 0),
    )
    chest = keys(
        (0, -2 * s - 70, 0.8, 0.55 * s),
        (1, -2 * s - 70, 0.8, 0.55 * s),
        (15, -59, 18, 3),
        (30, -72, 31, 2),
        (42, -36, 38, 7),
        (56, -22, 65, -12),
        (63, -15, 61, -9),
        (71, -6, 48, -5),
        (79, 2, 19, -4),
        (90, 0, 4, 0),
    )
    lead = mirror * (start + facing.apply([s * 0.066, 0.092, s * 0.045]))
    push = mirror * (start + facing.apply([-s * 0.066, 0.092, -s * 0.045]))
    near = keys(
        (0, *lead),
        (6, *lead),
        (13, 0.682, 0.345, 0.051),
        (21, 0.513, 0.802, 0.018),
        (26, 0.391, 1.046, 0.009),
        (30, *IRON),
        (90, *IRON),
    )
    far = keys(
        (0, *push),
        (31, *push),
        (36, 0.556, 0.223, -0.223),
        (43, 0.498, 0.721, -0.425),
        (49, 0.468, 1.151, -0.615),
        (55, 0.334, 1.550, -0.747),
        (60, 0.092, 1.701, -0.765),
        (65, -0.224, 1.669, -0.650),
        (70, -0.431, 1.411, -0.262),
        (77, -0.394, 1.056, 0.002),
        (83, -IRON[0], *IRON[1:]),
        (90, -IRON[0], *IRON[1:]),
    )
    boot = keys(
        (0, -76, 0, 0),
        (31, -76, 0, 0),
        (40, -52, 30, 0),
        (53, -41, 54, 10),
        (61, -19, 43, 23),
        (72, -13, 7, 10),
        (83, -9, -5, 0),
        (90, -9, -5, 0),
    )
    # Rotate the free knee's pole over the rump before flexing on the other side.
    arc = keys(
        (0, -0.008, 0, 1),
        (32, -0.008, 0, 1),
        (42, 0.39, 0, 1),
        (49, 1, 0.08, 0.23),
        (54, 0.7, 0.62, 0),
        (59, 0.05, 1, 0),
        (65, -1, 0.65, 0),
        (72, -1, 0.12, 0.58),
        (83, -0.38, 0, 1),
        (90, -0.38, 0, 1),
    )
    pommel = keys(
        (0, 0.93, 0.8, 0.01),
        (7, 0.753, 0.926, 0.194),
        (14, 0.47, 1.30, 0.324),
        (21, 0.249, 1.512, 0.293),
        (25, 0.13, 1.509, 0.214),
        (72, 0.13, 1.509, 0.214),
        (81, 0.16, 1.645, 0.31),
        (90, 0.112, 1.788, 0.378),
    )
    cantle = keys(
        (0, 0.418, 0.78, -0.056),
        (7, 0.366, 1.105, -0.31),
        (13, 0.30, 1.45, -0.33),
        (18, *CANTLE),
        (43, *CANTLE),
        (51, 0.015, 1.674, -0.118),
        (67, -0.12, 1.735, 0.341),
        (90, -0.112, 1.788, 0.378),
    )
    roots = root(np.arange(91)) * mirror
    frames = []
    first = R.from_quat(rest[1][0])
    first[0] = facing * first[0]
    last = R.from_quat(seat[1][0, : len(first)])
    for t, hip in enumerate(roots):

        def mirrored(curve, t=t):
            yaw, pitch, roll = curve(t)
            return angles(yaw * s, pitch, roll * s)

        q = list(mix(first, last, smooth((t - 15) / 65)))
        hips, back = mirrored(pelvis), mirrored(chest)
        q[0], q[1] = hips, hips.inv() * back
        q[2] *= angles(
            -s * 19 * smooth(t / 15) * smooth((66 - t) / 27),
            -19 * smooth(t / 25) * smooth((83 - t) / 23),
        )
        for leg, sign in ((3, -1), (9, 1)):
            planted = sign == s
            if planted:
                ankle = mirror * near(t)
                turn = smooth((t - 6) / 24)
                foot = angles(sign * (-64 + 73 * turn), -5 * turn)
                pole = [sign * (0.008 + 0.372 * turn), 0, 1]
            else:
                ankle = mirror * far(t)
                foot = mirrored(boot)
                pole = arc(t) * mirror
            pivot = angles(-s * 70 * (1 - smooth((t - (6 if planted else 31)) / 19)), 0)
            pole = pivot.apply(pole)
            thigh = hip + hips.apply([sign * 0.117, -0.027, 0])
            a, b, reached = solve(
                THIGH, SHIN, pivot.inv().apply(ankle - thigh), pivot.inv().apply(pole)
            )
            a, b, reached = pivot * a, pivot * b, pivot.apply(reached)
            if planted or t <= 31 or t >= 83:
                assert np.linalg.norm(thigh + reached - ankle) < 0.001, (
                    t,
                    sign,
                    ankle,
                    thigh,
                    reached,
                )
            q[leg : leg + 3] = [hips.inv() * a, a.inv() * b, b.inv() * foot]

            arm = leg + 3
            shoulder = (
                hip + hips.apply([0, 0.202, 0]) + back.apply([sign * 0.195, 0.293, 0])
            )
            goal = mirror * (pommel(t) if planted else cantle(t))
            a, b = np.diff([JOINTS[j][2] for j in range(arm, arm + 3)], axis=0)
            if planted:
                pole = [s * 0.6, -0.65, 1]
                reach = smooth(t / 10) * smooth((88 - t) / 16)
            else:
                pole = [s * (0.92 + 0.8 * smooth((t - 26) / 12)), -0.24, -1]
                reach = smooth(t / 7) * smooth((76 - t) / 19)
            # Solve to the palm, including the glove in the forearm
            # length. Carry its roll from the sleeve through the brace.
            wrist = angles(sign * 23, -8 if planted else 7, sign * 11)
            target = goal - shoulder
            lever = b + wrist.apply(GRIP)
            upper, lower, reached = solve(a, lever, target, pole)
            upper = rotate(back.apply(a), upper.apply(a)) * back
            lower = rotate(upper.apply(lever), lower.apply(lever)) * upper
            hand = lower * wrist
            if (planted and 25 <= t <= 72) or (not planted and 18 <= t <= 43):
                assert np.linalg.norm(reached - target) < 0.001, (
                    s,
                    t,
                    sign,
                    np.linalg.norm(target),
                    shoulder,
                    goal,
                )
            hold = [back.inv() * upper, upper.inv() * lower, lower.inv() * hand]
            for j in range(3):
                q[arm + j] = mix(q[arm + j], hold[j], reach)
        frames.append(R.concatenate(q).as_quat())

    # Ease the elbow through the reach. Leave every contact key fixed.
    q = np.array(frames)
    for start, end in ((6, 18 if s > 0 else 25), (12, 25 if s > 0 else 18)):
        data = q[: end + 1, start : start + 3]
        for _ in range(14):
            left = R.from_quat(data[:-2].reshape(-1, 4))
            mid = R.from_quat(data[1:-1].reshape(-1, 4))
            right = R.from_quat(data[2:].reshape(-1, 4))
            data[1:-1] = (
                mix(mid, mix(left, right, 0.5), 0.5).as_quat().reshape(-1, 3, 4)
            )
    for j in (8, 14):
        axis = np.subtract(JOINTS[j][2], JOINTS[j - 1][2])
        glove = R.from_quat(q[:, j]).apply(GRIP)
        assert (glove @ axis).min() > 0.92 * np.linalg.norm(axis) * np.linalg.norm(GRIP)
    jumps = np.abs((q[1:] * q[:-1]).sum(2))
    assert jumps.min() > np.cos(np.deg2rad(12)), (
        np.unravel_index(jumps.argmin(), jumps.shape),
        np.degrees(2 * np.arccos(jumps.min())),
    )
    assert np.allclose(q[0], first.as_quat()) and np.allclose(q[-1], last.as_quat())
    return roots, q


def pivots(rest):
    # The actor supplies the yaw. During each half step the supporting
    # ankle stays fixed in the street while the opposite foot lifts.
    for sign, name in [(1, "turn-right"), (-1, "turn-left")]:
        roots = np.repeat(rest[0][:1], 17, axis=0)
        q = np.repeat(rest[1][:1], 17, axis=0)
        for t in range(1, 16):
            yaw = sign * 70 * smooth(t / 16)
            hip = R.from_quat(q[t, 0])
            roots[t, 1] -= 0.016 * np.sin(np.pi * t / 16)
            for leg, side in ((3, -1), (9, 1)):
                u = smooth((t - (8 if side == sign else 0)) / 8)
                foot = angles(yaw - sign * 70 * u, 0)
                ankle = foot.apply([side * 0.066, 0.092, side * 0.045])
                ankle[1] += 0.073 * np.sin(np.pi * u)
                thigh = roots[t] + hip.apply([side * 0.117, -0.027, 0])
                a, b, _ = solve(
                    THIGH, SHIN, ankle - thigh, foot.apply([side * 0.008, 0, 1])
                )
                q[t, leg : leg + 3] = R.concatenate(
                    [hip.inv() * a, a.inv() * b, b.inv() * foot * angles(side * 6, 0)]
                ).as_quat()
        yield name, roots, q, stowed(roots, q, "mount")
