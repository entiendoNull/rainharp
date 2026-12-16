"""Tailored rain cape, braided hair and jewellery in the actor's rest pose."""

from math import cos, pi, sin, tau

import numpy as np
from mesh import add, curve, grid, group, meshes, mul, orb, ring, tube
from motion import JOINTS

gold = (0.93, 0.48, 0.115)
silver = (0.99, 0.852, 0.56)
bronze = (0.41, 0.148, 0.054)
oxblood = (0.48, 0.022, 0.043)
gem = (0.036, 0.76, 0.62)


def cape():
    for side in (-1, 1):
        group("Cape")

        def panel(u, v, side=side):
            x = side * (0.002 + 0.042 * v**3 + u * (0.194 + 0.071 * v))
            z = -v * (0.688 + 0.13 * (1 - u) + 0.067 * sin(pi * u))
            return (
                x,
                -0.123 - v * 0.166 + 0.047 * u * u + 0.023 * sin(14 * u + 1.3 * v) * (0.4 + v),
                z + 1.364,
            )

        grid(
            "Wool",
            [[panel(i / 24, j / 24) for i in range(25)] for j in range(25)],
            oxblood,
            False,
            lambda j, i: 0.78 + 0.21 * cos(i * 0.58) + 0.08 * sin(j * 0.8),
        )

        def stitch(pts, width, c):
            tube("Gold", [add(panel(u, v), (0, -0.006, 0)) for u, v in pts], width, c, 5)

        for u in [0.038, 0.94]:
            stitch([(u, j / 28) for j in range(29)], 0.0044, gold)
        for v in [0.88, 0.95, 0.975]:
            stitch([(i / 36, v) for i in range(37)], 0.0038, gold if v != 0.88 else bronze)
        for j in range(6):
            stitch(
                [((j + t / 22) / 6, 0.924 + 0.03 * cos(t * pi / 11)) for t in range(23)],
                0.003,
                silver,
            )
        for k in range(3):
            stitch(
                [
                    (
                        0.028 + (0.34 + k * 0.23) * sin(pi * t / 32),
                        0.077 + (0.39 + 0.105 * k) * t / 32,
                    )
                    for t in range(33)
                ],
                0.0038,
                gold,
            )
        stitch(
            [(0.08 + 0.76 * t / 28, 0.61 + 0.256 * sin(pi * t / 56)) for t in range(29)],
            0.006,
            bronze,
        )


def mantle():
    group("Chest")

    # The velvet throat guard closes the inside of the folded cloth.
    def throat(a, t):
        radius = 0.124 - 0.055 * t
        z = 1.309 + 0.155 * t - 0.027 * max(0, sin(a)) ** 4
        return radius * cos(a), (0.135 - 0.066 * t) * sin(a), z

    grid(
        "Wool",
        [[throat(tau * i / 64, t / 10) for i in range(64)] for t in range(11)],
        (0.024, 0.068, 0.084),
    )
    for v in (0.87, 0.98):
        tube("Gold", [throat(tau * i / 64, v) for i in range(65)], 0.0024, gold, 6)

    # Bias-cut folds sweep diagonally from the clasp to the high collar.
    def fold(i, t, a):
        front = max(0, sin(a))
        fan = cos(3 * a + 0.35 * i + 1.6 * t)
        r = 0.255 - 0.047 * i - 0.035 * t + 0.014 * sin(pi * t) + 0.004 * fan
        h = (
            1.274
            + 0.054 * i
            + 0.087 * t
            - 0.062 * front**3
            + 0.018 * sin(2 * a + 0.72 * i) * front
            + 0.009 * cos(3 * a + 0.5)
        )
        depth = 0.176 - 0.018 * i - 0.015 * t + 0.009 * sin(pi * t) + 0.004 * fan
        return r * cos(a), depth * sin(a), h

    for i in range(3):
        grid(
            "Wool",
            [[fold(i, j / 16, tau * k / 112) for k in range(112)] for j in range(17)],
            mul(oxblood, 0.67 + 0.20 * i),
            True,
            lambda j, k: (
                0.57
                + 0.38 * sin(j * pi / 16)
                + 0.07 * cos(k * 0.55 + j * 0.12)
                + 0.045 * cos(k * 2.7 + j * 0.5)
            ),
        )
        for t in (0.035, 0.115, 0.925):
            tube(
                "Gold",
                [fold(i, t, tau * k / 112) for k in range(113)],
                0.0026 if t == 0.925 else 0.0016,
                gold if t != 0.115 else bronze,
                6,
            )
    for side in (-1, 1):
        curve(
            "Gold",
            [(0.175 * side, 0.093, 1.345), (0.1 * side, 0.20, 1.29), (0, 0.18, 1.276)],
            0.0038,
            gold,
            7,
            24,
        )
    for i, (r, c) in enumerate(
        [(0.032, bronze), (0.027, gold), (0.023, (0.018, 0.09, 0.127)), (0.016, gem)]
    ):
        orb("Gold", (0, 0.176 + i * 0.005, 1.276), r, c, 18, 0.38, 1.42)
    for side in (-1, 1):
        for j in range(3):
            curve(
                "Gold",
                [
                    (0, 0.195, 1.232),
                    (0.045 * side, 0.19, 1.256 + j * 0.008),
                    (0.03 * side, 0.178, 1.293 + j * 0.015),
                ],
                0.0024,
                gold,
                6,
                16,
            )
    # Back yoke sits above both moving shoulders.
    grid(
        "Wool",
        [
            [
                (
                    u * (0.21 - 0.114 * v),
                    -0.143 + 0.065 * v + 0.061 * u * u,
                    1.293 + 0.16 * v - 0.025 * cos(pi * u),
                )
                for u in np.linspace(-1, 1, 39)
            ]
            for v in np.linspace(0, 1, 12)
        ],
        mul(oxblood, 0.89),
        False,
    )


def hair():
    group("Head")
    for side in (-1, 1):
        for j in range(2):
            curve(
                "Gold",
                [
                    (0, 0.1015, 1.621 + j * 0.006),
                    (0.071 * side, 0.113, 1.652 + j * 0.004),
                    (0.077 * side, 0.008, 1.602 + j * 0.008),
                ],
                0.0026 if not j else 0.0012,
                gold,
                6,
                36,
            )
        curve(
            "Gold",
            [(0, 0.105, 1.622), (0.047 * side, 0.107, 1.62), (0.068 * side, 0.054, 1.651)],
            0.00154,
            silver,
            6,
            25,
        )
        tube(
            "Gold",
            [
                (0.089 * side, 0.012, 1.569),
                (0.097 * side, 0.015, 1.535),
                (0.096 * side, 0.016, 1.516),
            ],
            [0.002, 0.004, 0.0002],
            gold,
            7,
        )
        orb("Gold", (0.096 * side, 0.015, 1.54), 0.0037, gem, 10, 0.88, 1.92)
    for r, y, c in [(0.008, 0.104, gold), (0.005, 0.108, gem)]:
        orb("Gold", (0, y, 1.621), r, c, 12, 0.55, 1.39)
    group("Braid")

    def core(v):
        return (-0.023 * v, -0.074 - 0.184 * v - 0.012 * sin(pi * v), 1.613 - 0.507 * v)

    # Three flattened strands cross in front, then pass behind their neighbours.
    for strand in range(3):
        for fibre in range(5):
            points = []
            sizes = []
            for j in range(145):
                v = j / 144
                a = tau * (4.06 * v + strand / 3) + 0.082 * (fibre - 2)
                r = (0.026 - 0.011 * v) * min(1, (1.03 - v) * 10)
                points.append(
                    add(core(v), (r * sin(a), 0.53 * r * sin(2 * a), 0.004 * (fibre - 2)))
                )
                sizes.append(r * (0.525 if fibre == 2 else 0.323))
            tube(
                "Hair",
                points,
                sizes,
                mul((0.95, 0.679, 0.325), (0.27, 0.58, 0.68, 0.94, 0.46)[fibre]),
                7,
            )
    for v in [0.152, 0.174, 0.829, 0.844, 0.88]:
        ring("Gold", core(v), 0.038 - 0.015 * v, 0.0045, gold, 28)


def harness():
    # A saddle behind the guard, fixed to the mantle. Its two bronze
    # cheeks leave the top open as the right hand lifts the hilt away.
    group("Chest")
    leather = (0.104, 0.042, 0.016)
    path = [
        (0.205, -0.045, 1.361),
        (0.174, -0.108, 1.393),
        (0.145, -0.169, 1.356),
        (0.103, -0.187, 1.291),
        (0.057, -0.153, 1.187),
        (0.041, -0.104, 1.157),
    ]
    tube("Leather", path, [0.021, 0.031, 0.038, 0.033, 0.024, 0.009], leather, 12)
    for side in (-1, 1):
        edge = [(x + side * 0.017, y - 0.024, z - side * 0.011) for x, y, z in path[1:-1]]
        tube("Gold", edge, 0.0029, bronze, 6)
        catch = [
            (0.14 + side * 0.036, -0.129, 1.37 - side * 0.024),
            (0.14 + side * 0.052, -0.177, 1.36 - side * 0.033),
            (0.143 + side * 0.049, -0.224, 1.357 - side * 0.034),
            (0.146 + side * 0.042, -0.234, 1.36 - side * 0.028),
        ]
        tube("Gold", catch, [0.015, 0.014, 0.009, 0.005], bronze, 10)
        orb("Gold", catch[-1], 0.008, gold, 10)
    orb("Gold", (0.106, -0.221, 1.289), 0.023, gold, 12, 0.43, 1.28)
    orb("Gold", (0.106, -0.229, 1.289), 0.013, gem, 12, 0.46, 1.36)


def gloves():
    from dawn import GRIP

    # Authored in hilt space, then carried by the wrist. The source elf
    # has neither finger joints nor a closed-hand shape.
    for side, j in [(-1, 8), (1, 14)]:
        group("Glove")
        wrist = np.array(JOINTS[j][2]) + GRIP

        def at(x, y, z):
            a, b, c = wrist + [side * x, y, z]
            return (-a, c, b)

        hide = (0.118, 0.052, 0.025)
        seam = (0.32, 0.154, 0.052)
        orb("Leather", at(0.014, 0.053, 0.001), 0.039, hide, 14, 1.14, 1.01)
        orb("Leather", at(0.027, 0.018, 0.001), 0.022, hide, 14, 2.1, 1.68)
        tube(
            "Leather",
            [at(0.012, 0.042, 0.001), at(0.012, 0.059, 0.001), at(0.014, 0.077, 0.001)],
            [0.036, 0.046, 0.039],
            hide,
            16,
        )
        for y in [0.054, 0.064]:
            tube(
                "Gold",
                [
                    at(0.012 + 0.045 * cos(tau * i / 28), y, 0.001 + 0.045 * sin(tau * i / 28))
                    for i in range(29)
                ],
                0.0017,
                bronze,
                6,
            )
        for i, z in enumerate([0.033, 0.011, -0.011, -0.032]):
            arc = [-0.59, -0.34, 0, 0.42, 0.80, 1.16, 1.55, 1.92, 2.31, 2.68, 3.0, 3.35, 3.54]
            finger = [
                at(0.030 * cos(a), -0.031 * sin(a), z + 0.003 * sin(a + i * 0.58)) for a in arc
            ]
            widths = [
                0.013,
                0.014,
                0.014,
                0.013,
                0.012,
                0.011,
                0.012,
                0.011,
                0.011,
                0.010,
                0.009,
                0.007,
                0.002,
            ]
            tube(
                "Leather",
                finger,
                [r * (0.88 if i == 3 else 1.0) for r in widths],
                mul(hide, 1.12 - 0.06 * i),
                10,
            )
            orb("Leather", at(0.029, 0.006, z), 0.014, hide, 10, 0.88, 1.16)
        # Opposing thumb folds over the index finger and the next pad.
        tube(
            "Leather",
            [
                at(*v)
                for v in [
                    (0.012, 0.052, 0.018),
                    (-0.009, 0.042, 0.03),
                    (-0.026, 0.028, 0.04),
                    (-0.039, 0.014, 0.035),
                    (-0.042, 0.002, 0.023),
                    (-0.042, -0.009, 0.012),
                    (-0.04, -0.013, 0.009),
                ]
            ],
            [0.019, 0.02, 0.018, 0.016, 0.014, 0.011, 0.002],
            hide,
            12,
        )
        for z in [-0.02, 0, 0.02]:
            curve(
                "Leather",
                [at(0.046, 0.036, z * 0.56), at(0.051, 0.025, z), at(0.048, 0.011, z)],
                0.0014,
                seam,
            )
        orb("Gold", at(0.05, 0.052, 0), 0.007, gold, 10, 1.06, 1.24)


def finery():
    cape()
    mantle()
    hair()
    gloves()
    harness()
    parts = {}
    for (part, mat), (vertices, index) in meshes.items():
        p, n, col = np.asarray(vertices).transpose(1, 0, 2)
        p = p[:, [0, 2, 1]] * [-1, 1, 1]
        n = n[:, [0, 2, 1]] * [-1, 1, 1]
        w = np.zeros((len(p), len(JOINTS)))
        if part == "Glove":
            w[np.arange(len(w)), np.where(p[:, 0] < 0, 8, 14)] = 1
        elif part in ("Braid", "Cape"):
            braid = part == "Braid"
            offset = 23 if braid else 15 + 4 * (p[:, 0] > 0).astype(int)
            level = (JOINTS[23 if braid else 15][2][1] - p[:, 1]) / (0.133 if braid else 0.188)
            level = level.clip(0, 2 if braid else 3)
            for i in range(3 if braid else 4):
                w[np.arange(len(w)), offset + i] = np.maximum(0, 1 - np.abs(level - i))
        else:
            w[:, 1 if part == "Chest" else 2] = 1
        parts.setdefault(mat, []).append((p, n, col, w, np.array(index)))

    def join(batches):
        count = 0
        for p, _, _, _, indices in batches:
            indices += count
            count += len(p)
        return tuple(np.concatenate(b) for b in zip(*batches))

    return {mat: join(batches) for mat, batches in parts.items()}
