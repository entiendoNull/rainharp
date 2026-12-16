"""Rainharp's messenger. Parts are in rest space about each joint."""

from math import cos, pi, sin

from mesh import add, curve, grid, group, lathe, mul, orb, ring, tube
from palace import bronze, gold

ink = (0.037, 0.055, 0.091)
wool = (0.034, 0.139, 0.185)
oxblood = (0.48, 0.022, 0.043)
lining = (0.17, 0.007, 0.024)
leather = (0.087, 0.039, 0.028)
skin = (0.78, 0.41, 0.254)
hair = (0.8, 0.59, 0.31)
silver = (0.95, 0.85, 0.58)
gem = (0.08, 0.94, 0.71)


def traveller():
    group("Elf.body")
    zero = (0, 0, 0)
    # Hip is 91 cm above the ground.
    lathe(
        "cloth",
        zero,
        [
            (-0.22, 0.21),
            (-0.17, 0.213),
            (-0.07, 0.168),
            (0.12, 0.133),
            (0.30, 0.16),
            (0.41, 0.21),
            (0.49, 0.19),
            (0.525, 0.08),
        ],
        wool,
        22,
        0.735,
        flute=0.075,
    )
    for h, r, w, c in [
        (-0.22, 0.22, 0.022, gold),
        (-0.172, 0.215, 0.012, bronze),
        (0.015, 0.162, 0.083, leather),
        (0.026, 0.164, 0.009, bronze),
        (0.086, 0.161, 0.015, gold),
    ]:
        lathe("trim", zero, [(h, r), (h + w, r)], c, 24, 0.81)
    orb("trim", (0.0, 0.137, 0.063), 0.04, gold, 12, 0.3, 1.3)
    orb("trim", (0.158, -0.03, 0.024), 0.08, leather, 12, 0.82, 1.4)
    lathe("cloth", zero, [(0.42, 0.085), (0.535, 0.056), (0.65, 0.069)], skin, 14, 0.91)
    # Layered cowl and shoulder seams.
    for i in range(3):
        h = 0.435 + i * 0.049
        lathe(
            "cloth",
            zero,
            [
                (h - 0.1, 0.178 - i * 0.017),
                (h - 0.052, 0.259 - i * 0.024),
                (h - 0.01, 0.245 - i * 0.027),
                (h + 0.04, 0.139 - i * 0.026),
            ],
            mul(oxblood, 0.56 + i * 0.31),
            26,
            0.69,
            flute=0.063,
        )
    for side in (-1, 1):
        curve(
            "trim",
            [(side * 0.215, 0, 0.42), (side * 0.172, 0.17, 0.387), (0, 0.151, 0.361)],
            0.009,
            gold,
        )
    orb("trim", (0, 0.158, 0.361), 0.032, gold, 12, 0.43, 1.38)
    orb("trim", (0, 0.167, 0.361), 0.022, gem, 12, 0.41, 1.4)

    group("Elf.head")
    lathe(
        "cloth",
        zero,
        [
            (-0.077, 0.039),
            (-0.043, 0.071),
            (0.024, 0.094),
            (0.105, 0.094),
            (0.163, 0.07),
            (0.19, 0.012),
        ],
        skin,
        20,
        1.08,
    )
    orb("cloth", (0, 0.1, 0.019), 0.014, skin, 10, 1.44, 1.86)
    curve(
        "cloth",
        [(-0.022, 0.092, -0.025), (0, 0.104, -0.03), (0.022, 0.092, -0.025)],
        0.0037,
        lining,
    )
    orb("cloth", (0, -0.021, 0.096), 0.114, hair, 18, 1.11, 1.07)
    for side in [-1, 1]:
        a = side
        tube(
            "cloth",
            [(a * 0.082, 0.006, 0.02), (a * 0.109, -0.008, 0.036), (a * 0.183, -0.058, 0.113)],
            [0.034, 0.027, 0.001],
            skin,
            9,
        )
        orb("trim", (a * 0.115, -0.008, 0.011), 0.009, gold, 8, 1, 1.8)
        orb("cloth", (a * 0.039, 0.098, 0.041), 0.016, ink, 10, 0.4, 0.52)
        curve(
            "cloth",
            [(a * 0.018, 0.1, 0.057), (a * 0.043, 0.097, 0.076), (a * 0.069, 0.079, 0.062)],
            0.005,
            bronze,
        )
        for k in range(7):
            x = 0.039 + k * 0.01
            curve(
                "cloth",
                [
                    (a * 0.009, 0.091, 0.156),
                    (a * (x + 0.054), 0.085, 0.137),
                    (a * x, 0.032, -0.085 - 0.012 * k),
                ],
                0.012,
                mul(hair, 0.66 + 0.09 * k),
                6,
                9,
            )
            curve(
                "cloth",
                [
                    (a * 0.036, 0.055, 0.187),
                    (a * (x + 0.055), -0.122, 0.102),
                    (a * 0.038, -0.127, -0.065),
                ],
                0.024,
                mul(hair, 0.59 + 0.09 * k),
            )
        curve(
            "trim",
            [(0, 0.106, 0.109), (a * 0.086, 0.118, 0.123), (a * 0.111, -0.032, 0.053)],
            0.0065,
            gold,
        )
    for k in range(17):
        q = (0.019 * sin(2.4 * k) - 0.042 * k / 17, -0.124 - 0.008 * k, 0.027 - 0.022 * k)
        orb("cloth", q, 0.039 - 0.0013 * k, mul(silver, 0.92 if k % 2 else 0.63), 8, 1, 1.42)
        if k in [3, 14]:
            ring("trim", q, 0.037 - 0.0011 * k, 0.007, gold, 14)

    for side in (-1, 1):
        suffix = "L" if side < 0 else "R"
        group("Elf.cape" + suffix)

        def panel(u, v):
            x = side * (0.003 + 0.065 * v**3 + u * (0.21 + 0.068 * v))
            z = -v * (0.688 + 0.13 * (1 - u) + 0.067 * sin(pi * u))
            return (
                x,
                -0.033 - v * 0.145 + 0.064 * u * u + 0.023 * sin(14 * u + 1.3 * v) * (0.4 + v),
                z,
            )

        grid(
            "cloth",
            [[panel(i / 24, j / 24) for i in range(25)] for j in range(25)],
            oxblood,
            False,
            lambda j, i: 0.78 + 0.21 * cos(i * 0.58) + 0.08 * sin(j * 0.8),
        )

        def stitch(pts, width, c):
            tube("trim", [add(panel(u, v), (0, -0.006, 0)) for u, v in pts], width, c, 5)

        for u in [0.038, 0.94]:
            stitch([(u, j / 28) for j in range(29)], 0.006, gold)
        for v in [0.88, 0.95, 0.975]:
            stitch([(i / 36, v) for i in range(37)], 0.005, gold if v != 0.88 else bronze)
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
                0.005,
                gold,
            )
        stitch(
            [(0.08 + 0.76 * t / 28, 0.61 + 0.256 * sin(pi * t / 56)) for t in range(29)],
            0.006,
            bronze,
        )
        group("Elf.sleeve" + suffix)
        lathe(
            "cloth",
            zero,
            [(-0.31, 0.062), (-0.21, 0.059), (-0.116, 0.068), (0.002, 0.078), (0.053, 0.028)],
            ink,
            16,
        )
        lathe(
            "cloth",
            zero,
            [(-0.126, 0.089), (-0.056, 0.099), (0.028, 0.088), (0.067, 0.041), (0.067, 0.001)],
            wool,
            18,
            1.07,
        )
        ring("trim", (0, 0, -0.118), 0.091, 0.011, gold, 22)
        group("Elf.arm" + suffix)
        lathe(
            "cloth",
            zero,
            [(-0.257, 0.046), (-0.192, 0.045), (-0.091, 0.065), (-0.032, 0.067), (0.023, 0.054)],
            leather,
            14,
        )
        for z, r in [(-0.207, 0.048), (-0.084, 0.066), (-0.042, 0.067)]:
            ring("trim", (0, 0, z), r, 0.008, gold, 16)
        orb("cloth", (0, 0.006, -0.28), 0.046, leather, 12, 1.25, 1.65)
        orb("cloth", (-side * 0.03, 0.042, -0.269), 0.021, leather, 10, 1, 1.93)
        group("Elf.thigh" + suffix)
        lathe(
            "cloth",
            zero,
            [
                (-0.438, 0.054),
                (-0.379, 0.069),
                (-0.288, 0.079),
                (-0.153, 0.093),
                (-0.06, 0.091),
                (0.028, 0.083),
            ],
            ink,
            16,
            1.12,
        )
        group("Elf.shin" + suffix)
        lathe(
            "cloth",
            zero,
            [
                (-0.43, 0.052),
                (-0.354, 0.05),
                (-0.309, 0.047),
                (-0.184, 0.069),
                (-0.102, 0.073),
                (-0.044, 0.076),
                (0.026, 0.077),
            ],
            leather,
            16,
            1.1,
        )
        for z, r in [(-0.345, 0.055), (-0.115, 0.079), (-0.055, 0.084), (0.018, 0.081)]:
            ring("trim", (0, 0, z), r, 0.006, bronze, 16)
        group("Elf.boot" + suffix)
        lathe(
            "cloth",
            (0, 0.046, 0),
            [
                (-0.085, 0.001),
                (-0.085, 0.057),
                (-0.065, 0.066),
                (-0.018, 0.066),
                (0.011, 0.045),
                (0.032, 0.009),
            ],
            leather,
            16,
            2.14,
        )
        lathe("cloth", (0, 0.046, 0), [(-0.085, 0.064), (-0.064, 0.066)], ink, 16, 2.14)
        orb("trim", (0, -0.054, -0.032), 0.048, bronze, 12, 0.57, 0.97)
