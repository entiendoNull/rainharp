"""Both flanks share the stirrup, ground and saddle constraints."""

import numpy as np
from dawn import GRIP, mix, palm, stowed
from motion import JOINTS, SHIN, THIGH, angles, rotate, smooth, solve
from scipy.interpolate import PchipInterpolator
from scipy.spatial.transform import Rotation as R

# Rider metres in Rowan's ground frame. Positive X is his left.
HEIGHT = 0.8075 / 1.09
# Ankle target with the ball of the boot on the tread in district.tack.
IRON = np.array([0.327, 0.999, 0.055])
CANTLE = np.array([0.115, 1.569, -0.29])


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


def hinge(up, bend):
    across = np.cross(up, bend)
    across /= np.linalg.norm(across)
    return R.from_matrix(np.stack([across, up, np.cross(across, up)], axis=1))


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
        (16, -37, 5, 0),
        (30, -23, 5, 6),
        (46, -24, 11, -2),
        (55, -18, 18, -16),
        (62, -6, 15, -18),
        (76, 1, 6, -5),
        (90, 0, 0, 0),
    )
    chest = keys(
        (0, -2 * s - 70, 0.8, 0.55 * s),
        (1, -2 * s - 70, 0.8, 0.55 * s),
        (15, -59, 18, 3),
        (30, -54, 25, 2),
        (42, -36, 38, 7),
        (56, -22, 65, -12),
        (63, -15, 61, -9),
        (71, -6, 48, -5),
        (79, 2, 19, -4),
        (90, 0, 4, 0),
    )
    lead = mirror * (start + facing.apply([s * 0.066, 0.092, s * 0.045]))
    push = mirror * (start + facing.apply([-s * 0.066, 0.092, -s * 0.045]))
    # Lift outside the rail, draw the toe behind the hoop, then slide it
    # forward over the tread before lowering the heel.
    near = keys(
        (0, *lead),
        (6, *lead),
        (14, 0.693, 0.236, 0.061),
        (22, 0.645, 0.525, 0.165),
        (29, 0.595, 0.702, 0.088),
        (35, 0.565, 0.818, 0.075),
        (39, 0.541, 0.949, 0.029),
        (42, 0.501, 1.035, -0.032),
        (45, 0.395, 1.082, -0.035),
        (48, 0.324, 1.048, 0.022),
        (51, 0.325, 1.010, 0.050),
        (54, *IRON),
        (90, *IRON),
    )
    # Clear the far upright before threading the other toe.
    far = keys(
        (0, *push),
        (31, *push),
        (36, 0.556, 0.223, -0.223),
        (43, 0.498, 0.721, -0.425),
        (48, 0.531, 1.176, -0.587),
        (54, 0.442, 1.617, -0.735),
        (60, 0.094, 1.744, -0.775),
        (65, -0.273, 1.728, -0.732),
        (71, -0.552, 1.401, -0.381),
        (76, -0.410, 1.082, -0.096),
        (78, -0.343, 1.038, -0.045),
        (80, -0.330, 1.018, 0.009),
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
    # At the crest the knee points down, even when the leg is straight.
    arc = keys(
        (0, -0.008, 0, 1),
        (32, -0.008, 0, 1),
        (41, 0.14, -0.45, 0.96),
        (49, 0.78, -0.82, 0.18),
        (59, -0.08, -1, 0),
        (66, -0.85, -0.83, 0.16),
        (73, -0.83, -0.22, 0.69),
        (83, -0.38, 0, 1),
        (90, -0.38, 0, 1),
    )
    pommel = keys(
        (0, 0.93, 0.8, 0.01),
        (7, 0.753, 0.926, 0.194),
        (14, 0.47, 1.30, 0.324),
        (21, 0.249, 1.512, 0.293),
        (25, 0.13, 1.519, 0.214),
        (72, 0.13, 1.519, 0.214),
    )
    cantle = keys(
        (7, 0.53, 1.14, -0.29),
        (12, 0.46, 1.55, -0.32),
        (15, 0.29, 1.616, -0.32),
        (18, *CANTLE),
        (43, *CANTLE),
        (48, -0.065, 1.704, -0.25),
        (54, -0.24, 1.735, -0.045),
        (62, -0.206, 1.738, 0.226),
        (72, -0.145, 1.747, 0.38),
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
                turn = smooth((t - 6) / 31)
                foot = angles(sign * (-64 + 73 * turn), -5 * turn)
                pole = [
                    sign
                    * (
                        0.008 * (1 - turn)
                        + 0.38 * smooth((t - 22) / 10) * smooth((49 - t) / 6)
                        + 0.38 * turn * smooth((t - 44) / 12)
                    ),
                    0.54 * smooth((t - 9) / 13) * smooth((55 - t) / 15),
                    1,
                ]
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
            # The hinge fixes the twist that a two-point IK solve leaves free.
            if planted:
                lift = smooth((t - 6) / 12) * smooth((59 - t) / 13)
            else:
                lift = smooth((t - 32) / 14) * smooth((83 - t) / 12)
            up = b.apply([0, 1, 0])
            shin = hinge(up, a.apply(THIGH))
            a = mix(a, rotate(up, a.apply([0, 1, 0])) * shin, lift)
            b = mix(b, shin, lift)
            foot = mix(foot, shin, lift * 0.79)
            if planted:
                toe = angles(
                    sign * (3 + 6 * smooth((t - 42) / 7)),
                    44 - 49 * smooth((t - 42) / 12),
                )
                foot = mix(foot, toe, smooth((t - 29) / 10))
            else:
                foot = mix(foot, angles(sign * 9, -5), smooth((t - 70) / 8))
            q[leg : leg + 3] = [hips.inv() * a, a.inv() * b, b.inv() * foot]

            if (planted and t > 72) or (not planted and t < 13):
                continue
            arm = leg + 3
            shoulder = (
                hip + hips.apply([0, 0.202, 0]) + back.apply([sign * 0.195, 0.293, 0])
            )
            goal = mirror * (pommel(t) if planted else cantle(t))
            a, b = np.diff([JOINTS[j][2] for j in range(arm, arm + 3)], axis=0)
            if planted:
                pole = [s * 0.96, 0.7, 0.78]
                reach = smooth((t - 2) / 20)
            else:
                pole = [
                    s * (0.92 - 1.95 * smooth((t - 40) / 16)),
                    0.46 - 0.8 * smooth((t - 40) / 14),
                    -0.83,
                ]
                reach = smooth((90 - t) / 14)

            # Fix the palm against the leather first. Solve to the wrist so
            # rising elbows cannot roll the glove over on the saddle.
            pitch = 8 + (9 if planted else 2) * smooth((t - 38) / 12)
            hand = angles(s * (152 if planted else 28), 0, sign * (90 - pitch))
            if not planted:
                hand = mix(hand, angles(s * 15, 18, s * 24), smooth((t - 43) / 9))
                hand = mix(hand, angles(s * 15, -55, s * 12), smooth((t - 53) / 13))
            target = goal - shoulder - hand.apply(GRIP)
            upper, lower, _ = solve(a, b, target, pole)
            elbow = hinge(-upper.apply(a) / np.linalg.norm(a), lower.apply(b))
            upper = rotate(elbow.apply(a), upper.apply(a)) * elbow
            lower = rotate(hand.apply(b), lower.apply(b)) * hand
            hold = [back.inv() * upper, upper.inv() * lower, lower.inv() * hand]
            for j in range(3):
                q[arm + j] = mix(q[arm + j], hold[j], reach)
        frames.append(R.concatenate(q).as_quat())

    # Ease the elbow through the reach. Leave every contact key fixed.
    q = np.array(frames)
    rear, front = (6, 12) if s > 0 else (12, 6)
    far_arm = slice(rear, rear + 3)
    raised = R.from_quat(q[13, far_arm])
    for t in range(1, 13):
        q[t, far_arm] = mix(first[far_arm], raised, smooth(t / 13)).as_quat()
    for start, end in ((rear, 18), (front, 25)):
        data = q[: end + 1, start : start + 3]
        for _ in range(14):
            left = R.from_quat(data[:-2].reshape(-1, 4))
            mid = R.from_quat(data[1:-1].reshape(-1, 4))
            right = R.from_quat(data[2:].reshape(-1, 4))
            data[1:-1] = (
                mix(mid, mix(left, right, 0.5), 0.5).as_quat().reshape(-1, 3, 4)
            )

    # Reach around the haunch on approach and release the front hand last.
    for t in range(1, 14):
        back = R.from_quat(q[t, 0]) * R.from_quat(q[t, 1])
        steer = angles(-s * 23 * smooth(t / 6) * smooth((14 - t) / 7), 0)
        q[t, rear] = (back.inv() * steer * back * R.from_quat(q[t, rear])).as_quat()
    near_arm = slice(front, front + 3)
    braced = R.from_quat(q[72, near_arm])
    for t in range(73, 91):
        q[t, near_arm] = mix(braced, last[near_arm], smooth((t - 72) / 18)).as_quat()

    for arm, contact, grip in (
        (front, slice(25, 73), pommel(25)),
        (rear, slice(18, 44), CANTLE),
    ):
        point, glove = palm(roots, q, arm)
        sign = 1 if arm == 12 else -1
        assert np.linalg.norm(point[contact] - mirror * grip, axis=1).max() < 0.001
        assert glove[contact].apply([sign, 0, 0])[:, 1].min() > 0.94
        wrist = R.from_quat(q[:, arm + 2])
        assert wrist.apply([0, -1, 0])[:, 1].max() < -0.4
        ankle = R.from_quat(q[:, arm - 1])
        assert ankle.apply([0, 1, 0])[:, 1].min() > 0.7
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
