"""The eastern reach, between the root walk and the last cistern."""

from math import cos, pi, sin, tau
from random import choice, seed
from random import uniform as rand

import hart
from grove import (
    bark,
    copper,
    crown,
    garden,
    leaf,
    leaf_blade,
    moss,
    rock,
    spring,
    tree,
)
from mesh import add, curve, grid, group, lathe, mul, orb, patch, radial, ring, tube
from palace import bronze, gold, ivory, light, pearl, pillar, pin, slate

foam = (0.65, 0.95, 0.94)
blue = (0.11, 0.26, 0.31)
lichen = (0.38, 0.42, 0.31)
amber = (0.97, 0.54, 0.088)


def bank(x, y):
    if x < 8:
        return y
    return 1 + (1 if y > 1 else -1) * max(abs(y - 1), 12.8 if x < 23 else 15)


def court(p, r, count, h):
    lathe(
        "stone",
        p,
        [(-4, r * 0.65), (-0.83, r * 0.9), (-0.33, r), (-0.06, r), (-0.06, 0.001)],
        slate,
        72,
    )
    for i in range(count):
        radius = r / count
        n = 8 + i * 5
        for j in range(n):
            a = tau * (j + 0.5 * (i % 2)) / n
            rows = []
            for d, z in ((0.002, -0.07), (0.018, h), (0.982, h), (0.998, -0.07)):
                rows.append(
                    [
                        radial(
                            p, (i + d) * radius, a + tau * (1 - k / 6) / n + 0.0015 * (k / 3 - 1), z
                        )
                        for k in range(7)
                    ]
                )
            grid(
                "stone",
                rows,
                mul(blue if i in (0, 3, count - 1) else lichen, rand(0.72, 1.14)),
                False,
            )
    for d in (1, 3, 4, count - 1):
        ring("gold", add(p, (0, 0, h)), r * d / count, 0.019, bronze, 124)
    for j in range(24):
        a = tau * j / 24
        for k in (-1, 1):
            curve(
                "gold",
                [
                    radial(p, r * 0.36, a, 0.003),
                    radial(p, r * 0.58, a + k * 0.162, 0.003),
                    radial(p, r * 0.85, a, 0.003),
                ],
                0.011,
                gold,
                4,
                10,
            )
        for k in range(3):
            leaf_blade(
                radial(p, r * 0.84, a, 0.008),
                a + (k - 1) * 0.52,
                0.38,
                0.046,
                0.006,
                gold,
                "gold",
                0.006,
            )


def seed_lamp(p, size):
    for k in range(6):
        a = tau * k / 6
        curve(
            "gold",
            [p, radial(p, 0.38 * size, a, 0.43 * size), add(p, (0, 0, 1.15 * size))],
            0.026 * size,
            gold,
        )
    orb("window", add(p, (0, 0, 0.49 * size)), 0.115 * size, light, 9, 1, 3.3)
    pin(add(p, (0, 0, 1.08 * size)), 0.053 * size)


def arch(x):
    for k in (-1, 1):
        p = (x, 1 + k * 2.54, 0)
        pillar(p, 0.25, 3.28, 16)
        for j in (-1, 1):
            a = add(p, (j * 0.27, 0, 2.1))
            for offset, mat, r, c in [
                (0, "stone", 0.177, pearl),
                (-0.19, "gold", 0.036, gold),
                (0.33, "gold", 0.044, bronze),
            ]:
                curve(
                    mat,
                    [
                        a,
                        (x + j * 0.33, 1 + k * (2.48 + offset), 4.75 + offset),
                        (x + j * 0.14, 1, 5.86 + offset),
                    ],
                    r,
                    c,
                    9,
                    20,
                )
            curve(
                "gold",
                [
                    add(p, (j * 0.23, 0, 2.1)),
                    (x + j * 0.24, 1 + k * 1.1, 4.52),
                    (x + j * 0.14, 1, 5.86),
                ],
                0.035,
                gold,
            )
        pin(add(p, (0, 0, 3.28)), 0.25)
        seed_lamp(add(p, (-0.48, 0, 1.54)), 0.68)
        garden(p, 26, 0.67)
        for i in range(8):
            a = rand(0.07, 1.44)
            crown(
                (x + 0.1, 1 + k * 2.45 * cos(a), 3.72 + 2.42 * sin(a)),
                rand(0.28, 0.65),
                choice([spring, leaf, copper]),
                0.23,
            )
    seed_lamp((x, 1, 4.46), 1.27)
    pin((x, 1, 5.93), 0.29)


def walk():
    group("Rootwork")
    for k in (-1, 1):
        tree(18, 1 + k * 7.9, -2.1, 1.98, 21, copper if k < 0 else leaf, 0.51)
        for j in (-1, 1):
            tube(
                "bark",
                [
                    (18, 1 + k * 7.9, 3.8),
                    (18 + j * 1.53, 1 + k * 5, 1.39),
                    (18 + 3 * j, 1 + k * 3.1, 0.2),
                    (18 + 6 * j, 1 + k * 2.58, -0.12),
                    (18 + 12 * j, 1 + k * 2.12, -0.49),
                    (18 + 15 * j, 1 + k * 2, -1),
                ],
                [1.23, 0.99, 0.69, 0.58, 0.47, 0.12],
                bark,
                20,
                0.31,
            )
            for i in range(5):
                x = 18 + j * (4.5 + 2 * i)
                a = (x - j, 1 + k * 2.46, 0.06)
                b = (x + j, 1 + k * 2.46, 0.06)
                curve("bark", [a, (x, 1 + k * 2.7, 1.21), b], 0.084, bark, 8)
                curve("gold", [a, (x, 1 + k * 2.52, 1.24), b], 0.023, gold)
                garden((x, 1 + k * 2.51, 0.02), 13, 0.51)
        tube(
            "bark",
            [
                (18, 1 + k * 7, 4.5),
                (19, 1 + k * 4, 7.46),
                (17.3, 1 + k * 2, 8.35),
                (17, 1 - k * 4, 9.3),
            ],
            [0.93, 0.77, 0.48, 0.12],
            bark,
            16,
            0.22,
        )
        for i in range(15):
            crown(
                (rand(14, 22), 1 + k * rand(0, 6), rand(7.4, 8.86)),
                rand(0.78, 1.9),
                choice([copper, spring, leaf]),
                0.36,
            )
    group("Leaf court")
    court((18, 1, 0), 5.18, 7, -0.018)
    for k in (-1, 1):
        for i in range(9):
            a = k * (0.59 + i * 0.24)
            p = radial((18, 1, 0), 5.1, a)
            garden(p, 14, 0.62)
            if i % 2 == 0:
                pillar(p, 0.14, 0.59)
                seed_lamp(add(p, (0, 0, 0.6)), 0.77)
    group("Pilgrim stones")
    for i in range(28):
        x = 5 + i
        for k in (-1, 1):
            a = 0.314 + rand(0.01, 0.02)
            b = 2.46
            color = mul(ivory if (i % 6) else lichen, rand(0.67, 0.92))
            rows = []
            for d, z in ((0.003, -0.139), (0.024, -0.008), (0.976, -0.008), (0.997, -0.139)):
                rows.append([(x + (1 - d if k > 0 else d), 1 + k * u, z) for u in (a, b)])
            grid("stone", rows, color, False)
            for s in (-1, 1):
                curve(
                    "gold",
                    [
                        (x + 0.05, 1 + k * 0.5, 0.002),
                        (x + 0.52, 1 + k * (0.55 + s * 0.13), 0.002),
                        (x + 0.95, 1 + k * 0.5, 0.002),
                    ],
                    0.009,
                    bronze,
                    4,
                    6,
                )
            if i % 3 == 0:
                for j in range(5):
                    leaf_blade(
                        (x + 0.57, 1 + k * 1.96, 0.008),
                        pi + (j - 2) * 0.65,
                        0.42,
                        0.063,
                        -0.004,
                        bronze,
                        "gold",
                        0.008,
                    )
    for i in range(12):
        x = 5.52 + i * 3.46
        patch(
            "stone",
            [
                (x, 0.645, 0.009),
                (x + 3.46, 0.645, 0.009),
                (x + 3.46, 1.355, 0.009),
                (x, 1.355, 0.009),
            ],
            (0.045, 0.109, 0.137),
        )

    def bend(d, z):
        arc = [radial((5.52, 2.15, z), 1.15 - d, -pi / 2 - j * pi / 48) for j in range(25)]
        return arc + [(4.37 + d, 3.38, z)]

    grid("stone", [bend(-0.355, 0.009), bend(0.355, 0.009)], (0.045, 0.109, 0.137), False)
    for k in (-1, 1):
        for d, c, r in [(0.348, gold, 0.024), (0.404, bronze, 0.013)]:
            tube("gold", [(47.0, 1 + k * d, 0.018)] + bend(k * d, 0.018), r, c)
    for i in range(36):
        x = 5.91 + 1.16 * i
        for k in (-1, 1):
            curve(
                "gold",
                [(x - 0.24, 1, 0.022), (x, 1 + k * 0.046, 0.022), (x + 0.24, 1 + k * 0.24, 0.022)],
                0.014,
                gold,
            )
    for x in (8, 28):
        arch(x)


def springhouse():
    group("The seal")
    p = (47, 1, 0)
    lathe(
        "stone",
        p,
        [(0, 1.08), (0.24, 1), (0.29, 0.83), (0.97, 0.57), (1.2, 0.81), (1.25, 0)],
        pearl,
        24,
    )
    for z, r in [(0.21, 1), (0.93, 0.63), (1.21, 0.82)]:
        ring("gold", add(p, (0, 0, z)), r, 0.042, gold)
    for j in (0, 1):
        ringpath = [
            (
                47 + 0.35 * j,
                1 + (1.71 + 0.15 * j) * cos(a * tau / 76),
                2.72 + (1.71 + 0.15 * j) * sin(a * tau / 76),
            )
            for a in range(77)
        ]
        tube("gold", ringpath, 0.073, gold, 9)
    for j in range(16):
        a = tau * j / 16
        b = (47, 1 + 1.68 * cos(a), 2.72 + 1.68 * sin(a))
        orb("window", b, 0.061, light, 7)
        for k in [-1, 1]:
            curve(
                "gold",
                [
                    b,
                    (47, 1 + 1.09 * cos(a + k * 0.38), 2.72 + 1.09 * sin(a + k * 0.38)),
                    (47, 1 + 0.66 * cos(a), 2.72 + 0.66 * sin(a)),
                ],
                0.025,
                bronze,
            )
    group("@lock")
    lathe(
        "gold",
        (0, 0, 0),
        [(-1, 0.018), (-0.4, 0.31), (0, 0.39), (0.57, 0.24), (1, 0.006)],
        gold,
        16,
        0.42,
        pi / 2,
        0.27,
    )
    orb("window", (-0.19, 0, 0), 0.132, foam, 9, 1, 2.5)


def glade():
    group("Cistern")
    p = (39, 1, 0)
    court(p, 9.46, 10, -0.005)
    for i in range(32):
        a = i * tau / 32
        if abs(a - pi) < 0.33:
            continue
        pos = radial(p, 9.67, a)
        rock(add(pos, (0, 0, -1.7)), rand(0.73, 1.29), rand(1.8, 2.25), 1, slate, 8)
        garden(pos, 19, 0.9)
        if i % 4 == 0 and i:
            pillar(pos, 0.31, 1.13)
            seed_lamp(add(pos, (0, 0, 1.14)), 1.09)
    group("Copperwood")
    for j in (-1, 1):
        for x, y, r, h in [(32, 10.8, 1.3, 19), (40, 13.2, 2.9, 25), (50, 6.6, 2.44, 24)]:
            tree(x, 1 + y * j, -3, r, h, choice([leaf, amber, copper]), 0.48)
        for i in range(17):
            a = j * rand(0.12, 2.51)
            base = radial(p, rand(12.4, 14.1), a, -3)
            z = rand(3.43, 7.4)
            rock(base, rand(1.48, 3.04), z, 1, slate, 10)
            crown(
                add(base, (0, 0, z - 0.2)),
                rand(1.46, 2.53),
                choice([spring, leaf, moss, copper]),
                0.34,
            )
        for i in range(10):
            crown(
                (rand(35, 51), 1 + j * rand(4, 10), rand(7, 12)),
                rand(1.73, 3.21),
                choice([leaf, copper, moss]),
                0.36,
            )
        for i in range(4):
            q = (50.6 + i * 0.3, 1 + j * (2.7 + i * 2.1), 0)
            pillar(q, 0.47, 8 - i * 0.8)
            pin(add(q, (0, 0, 8 - i * 0.8)), 0.42)
    tube(
        "bark",
        [(50, -5, 1), (50, -3, 6.7), (49, 2, 9.4), (50, 7, 5)],
        [1.6, 1.22, 0.81, 1.3],
        bark,
        20,
        0.3,
    )
    for i in range(20):
        crown(
            (rand(48, 52), rand(-6, 8), rand(6.7, 10.2)),
            rand(0.74, 2.12),
            choice([spring, copper, leaf]),
            0.36,
        )
    springhouse()


def build():
    seed(618)
    walk()
    glade()
    hart.build()
