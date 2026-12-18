"""Running on clawed feet. Positions are in each skeleton's bind space."""

from math import cos, sin, tau

import numpy as np
from motion import angles, check_contacts, smooth, solve
from scipy.interpolate import CubicSpline


class Stride:
    def __init__(self, distance, support, reach, push, recovery):
        self.distance = distance
        self.support = support
        self.reach = reach
        self.push = push
        # The toe leaves and returns at ground speed. Fold the heel early,
        # then lead with the knee before opening the shin for touchdown.
        speed = distance * (1 - support)
        self.swing = CubicSpline(
            [0, 0.18, 0.36, 0.58, 0.79, 1],
            [[0, reach - support * distance, push], *recovery, [0, reach, 0]],
            bc_type=((1, [0, -speed, 0]), (1, [0, -speed, 0])),
        )

    def foot(self, phase, x, sole):
        height, _, front = sole
        u = max(0, (phase - self.support) / (1 - self.support))
        if u:
            y, z, pitch = self.swing(u)
        else:
            y = 0
            z = self.reach - self.distance * phase
            pitch = self.push * smooth((phase / self.support - 0.51) / 0.49)
        roll = angles(0, pitch)
        toe = [x * (1 + 0.22 * sin(tau * u / 2) ** 2), y, z + front]
        return toe + roll.apply([0, height, -front]), roll

    def check(self, roots, q, positions, legs, sole):
        assert np.allclose(roots[0], roots[-1])
        assert np.allclose(np.abs((q[0] * q[-1]).sum(1)), 1)
        for start, j in zip((0, len(q) // 2), legs):
            hip, knee, ankle = positions[j : j + 3]
            leg = (start, j, hip - positions[0], knee - hip, ankle - knee)
            check_contacts(roots, q, [leg], self.distance, self.support, sole(j))


# The Ashbound's lower leg is almost twice the length of its thigh.
# The shorter support in the charge gives it more time off the ground.
CHASE = Stride(
    4.38 / (1.36 * 0.84), 0.26, 0.26, 29,
    [[0.10, -0.91, 48], [0.235, -0.82, 55], [0.22, -0.31, 32], [0.11, 0.26, 7]],
)
CHARGE = Stride(
    8.1 / (1.53 * 0.84), 0.17, 0.30, 40,
    [[0.16, -0.97, 52], [0.24, -0.87, 58], [0.22, -0.29, 38], [0.14, 0.34, 8]],
)
BOUND = Stride(
    2.8, 0.27, 0.24, 34,
    [[0.11, -0.67, 55], [0.17, -0.56, 59], [0.17, -0.19, 38], [0.09, 0.24, 8]],
)


def ash_run(rig, stride, phase):
    p = rig.P
    fast = stride is CHARGE
    t = tau * phase
    drive = cos(t + 0.46)
    load = cos(t - 0.58)
    dip = cos(2 * t - tau * stride.support)
    root = p[0] + [-0.019 * load, -0.126 - 0.041 * dip, 0]
    hip = angles(8 * drive, 5, -2 * load)
    ribs = angles(-11 * drive, 19 + 10 * fast + 1.8 * dip, 2.5 * load)
    neck = angles(-5 * drive, 10 + 3 * fast, load)
    head = angles(-1.5 * drive, 3 + fast + 0.6 * dip)
    rotations = [hip, hip.inv() * ribs, ribs.inv() * neck, neck.inv() * head]
    for side, j in [(-1, 4), (1, 10)]:
        k = (phase + (0.5 if side > 0 else 0)) % 1
        foot, roll = stride.foot(k, side * 0.096, rig.CLAW)
        start = root + hip.apply(p[j] - p[0])
        thigh, shin, reached = solve(
            p[j + 1] - p[j], p[j + 2] - p[j + 1], foot - start, np.array([side * 0.1, 0, 1])
        )
        assert np.linalg.norm(start + reached - foot) < 0.001, (phase, side, start + reached - foot)
        rotations.extend([hip.inv() * thigh, thigh.inv() * shin, shin.inv() * roll])

        # Pump across the ribs on the opposite plant. Let the elbow open
        # behind the hip and the long fingers trail the forearm.
        arm = side * cos(t + 0.55)
        curl = side * cos(t + 0.16)
        swing = -11 + (35 + 5 * fast) * arm
        yaw = -side * (11 + 8 * arm)
        upper = angles(yaw, -swing, -side * 6)
        lower = angles(yaw, -swing - 72 - 9 * curl, -side * 5)
        hand = angles(yaw, -swing - 63 - 8 * side * cos(t - 0.18), -side * 6)
        rotations.extend([ribs.inv() * upper, upper.inv() * lower, lower.inv() * hand])
    return root * rig.SCALE, np.array([r.as_quat() for r in rotations])
