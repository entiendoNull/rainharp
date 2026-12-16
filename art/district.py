"""Silk market, riding road and the burned sanctuary. Blender coordinates, Z up."""

from math import cos, pi, sin, tau
from random import choice, seed
from random import uniform as rand

from grove import bark, copper, crown, garden, leaf, moss, rock, spring, tree
from mesh import add, curve, grid, group, lathe, mul, orb, patch, radial, ring, tube
from palace import (
    bridge,
    bronze,
    gold,
    ivory,
    jade,
    light,
    pearl,
    pillar,
    pin,
    slate,
    spire,
)

wine = (0.42, 0.022, 0.038)
ochre = (0.89, 0.32, 0.052)
pine = (0.027, 0.16, 0.148)
silks = [wine, pine, ochre, (0.061, 0.11, 0.32)]
umber = (0.113, 0.044, 0.023)
ash = (0.124, 0.142, 0.155)


def tack():
    group("@rein")
    tube("hide", [(0, 0, 0), (0, 1.012, 0)], 0.008, umber, 6)
    group("@tack")
    for s in (-1, 1):

        def hem(i, j, s=s):
            u = i / 9 - 1
            a = 1.42 * j / 16
            return (
                s * (0.311 + 0.024 * u) * sin(a),
                -0.015 - 0.407 * u,
                1.064 + 0.392 * cos(a) + 0.045 * u * u,
            )

        grid("cloth", [[hem(i, j) for i in range(19)] for j in range(17)], wine, False)
        for j in (14, 16):
            tube("trim", [hem(i, j) for i in range(19)], 0.008, gold, 5)
        for i in (0, 18):
            tube("trim", [hem(i, j) for j in range(17)], 0.009, bronze)
        orb("hide", (0.29 * s, 0.287, 1.266), 0.107, umber, 12, 1.36, 1.14)
        orb("trim", (0.40 * s, 0.296, 1.29), 0.032, gold, 8, 0.95, 1.1)
        tube("hide", [(s * 0.264, -0.13, 1.42), (s * 0.400, -0.144, 1.089)], 0.017, umber)
        tube(
            "trim",
            [
                (s * 0.400 + d, -0.144, h)
                for d, h in [
                    (-0.075, 0.913),
                    (-0.063, 1.05),
                    (0, 1.09),
                    (0.063, 1.05),
                    (0.075, 0.913),
                    (-0.075, 0.913),
                ]
            ],
            0.009,
            gold,
        )
    orb("hide", (0, 0, 1.455), 0.213, umber, 14, 1.48, 0.26)
    orb("hide", (0, 0.294, 1.489), 0.221, umber, 14, 0.31, 0.26)


def silk(x, y, s, c, stall=True):
    # Three lengths of silk stretched from a high ridge to scalloped brass piping.
    for a in (-1, 1):
        q = (x + a * 2.18, y, 0)
        pillar(q, 0.104, 3.37, 8)
        pin(add(q, (0, 0, 3.37)), 0.129)
        orb("window", add(q, (0, 0, 2.52)), 0.087, light, 8, 1, 1.68)
        tube("gold", [add(q, (0, 0, 2.69)), add(q, (0, 0, 3.35))], 0.02, bronze)
    for i in range(9):

        def point(u, v, i=i):
            a = (u + i) / 9
            h = 3.36 + 1.12 * v - 0.57 * sin(a * pi) - 0.46 * sin(v * pi) + 0.04 * cos(u * tau)
            return (x + 4.4 * (a - 0.5), y + s * 3.13 * v, h)

        rows = [[point(j / 6, v / 8) for j in range(7)] for v in range(9)]
        fringe = [add(point(j / 6, 0), (0, 0, -0.17 - 0.23 * sin(j * pi / 6))) for j in range(7)]
        grid("cloth", [fringe] + rows, c if i % 2 == 0 else mul(c, 0.74), False)
        tube("gold", fringe, 0.017, gold, 5)
        tube("gold", [row[0] for row in rows], 0.013, bronze, 5)
        orb("gold", add(fringe[3], (0, 0, -0.046)), 0.04, gold, 6, 1, 2.1)
    if not stall:
        return
    for i in range(5):
        p = (x + (i - 2) * 0.77, y + 0.28 * s, 0)
        lathe("bark", p, [(0, 0.36), (0.75, 0.46), (0.83, 0.44), (0.83, 0.001)], bark, 8)
        ring("gold", add(p, (0, 0, 0.78)), 0.438, 0.023, bronze, 12)
        for k in range(14):
            a = k * 2.4
            q = radial(p, 0.081 * k**0.5, a, 0.904 + 0.151 * (1 - k / 14))
            orb("cloth", q, 0.089, [ochre, spring, wine, ivory, copper][i], 7, 1, 1.1)
        for k in range(2):
            q = add(p, (0, s * 1.52, 0))
            lathe(
                "stone",
                add(q, (0, 0, k * 0.83)),
                [(0, 0.19), (0.12, 0.21), (0.49, 0.29), (0.67, 0.128), (0.735, 0.16)],
                jade if k else ivory,
                10,
            )


def market(court, arch, lamp):
    group("Silk market")
    # Ample room to walk between the stalls and around the marquetry.
    for i in range(14):
        for j in range(13):
            x = 29 + i * 2
            y = -12 + j * 2
            if (x - 41) ** 2 + y * y < 61:
                continue
            base = mul(ivory if (i + j) % 3 else (0.48, 0.50, 0.396), rand(0.67, 0.94))
            rows = [
                [(x + a, y + b, z) for a, b in [(d, d), (2 - d, d), (2 - d, 2 - d), (d, 2 - d)]]
                for d, z in ((0.002, -0.154), (0.012, -0.037), (0.999, -0.037))
            ]
            grid("stone", rows, base)
    court((41, 1, 0), 9.46, 10, -0.005)
    arch(56)
    for s in (-1, 1):
        group("South arcade" if s < 0 else "North arcade")
        y = 1 + s * 12
        for i in range(5):
            x = 31.6 + 5.22 * i
            silk(x, y, s, silks[(i + s) % 4], i != 2)
            if i == 2:
                garden((x, y + s * 1.3, 0), 42, 1.63)
                tree(x, y + s * 2.77, -3, 2.1, 24, copper if s < 0 else leaf, 0.18)
            else:
                spire((x, y + 4.6 * s, -0.37), 2.08, rand(6.7, 12.7), 2)
        bridge(30, y + 1.47 * s, 6.12, 24, 0.87, 1.12, 5)
        for x in (29, 55.3):
            for d in (4.7, 9.3):
                q = (x, 1 + d * s, -0.41)
                spire(q, 1.71, rand(6.0, 11.0), 2, True)
                garden((x, 1 + d * s, 0), 31, 1.34)
                lamp(add(q, (0, 0, 1.4)), 1.02)
        for x in (32, 49):
            tree(x, 1 + s * 18, -3, 2.84, 29, leaf if s < 0 else spring, 0.21)
        for x in (34, 48):
            p = (x, 1 + s * 6.37, 0)
            lathe(
                "stone",
                p,
                [(-0.33, 1.17), (0.11, 1.01), (0.55, 1.18), (0.63, 1.2), (0.63, 0)],
                pearl,
                24,
            )
            ring("gold", add(p, (0, 0, 0.57)), 1.19, 0.033, bronze, 36)
            garden(add(p, (0, 0, 0.64)), 51, 1.02)
            pillar(add(p, (0, 0, 0.52)), 0.16, 2.23)
            lamp(add(p, (0, 0, 2.81)), 1.18)
    group("Gilded bridle")
    silk(40, -3.52, -1, pine, False)
    for x in (37.85, 42.15):
        for y in (-6.28, -4.58):
            tube("bark", [(x, y, 0), (x, y, 1.49)], 0.088, umber)
            pin((x, y, 1.49), 0.088)
        for h in (0.56, 1.1):
            tube("bark", [(x, -6.27, h), (x, -3.55, h)], 0.064, bark)
        for j in range(3):
            orb(
                "moss",
                (x + rand(-0.47, 0.47), rand(-6.07, -5.27), 0.31),
                0.48,
                (0.61, 0.39, 0.11),
                8,
                1,
                0.79,
            )
    # Drooping swags and weighted streamers high above the two ends of the street.
    for x in (32, 51):

        def cord(u, x=x):
            return x + 0.56 * sin(pi * u), 1 + 24 * (u - 0.5), 8.83 - 3.52 * sin(pi * u)

        tube("gold", [cord(i / 42) for i in range(43)], 0.032, bronze)
        for j in range(1, 36):
            a = cord((j - 0.43) / 36)
            b = cord((j + 0.43) / 36)
            c = add(cord(j / 36), (0.26, 0, -0.68 - 0.24 * cos(j * pi)))
            grid(
                "cloth",
                [[a, b], [add(c, (-0.02, -0.061, 0)), add(c, (0, 0.061, 0))]],
                silks[j % 4],
                False,
            )
            tube("gold", [a, c, b], 0.014, gold, 4)
            orb("gold", c, 0.047, gold, 6, 1, 1.9)


def road():
    for k in range(7):
        group("Copperwood " + str(k))
        x0 = 57 + 16 * k

        def centre(x):
            return 1 - 2.45 * sin(tau * (x - 58) / 56)

        # A soft verge of ferns gives way to shale and charcoal further in.
        palette = [leaf, spring, moss] if k < 3 else [copper, umber, moss]
        dirt = (0.29, 0.21, 0.115) if k < 4 else (0.16, 0.128, 0.09)
        for j in range(16):
            x = x0 + j
            for side in (-1, 1):

                def pt(u, v, side=side, x=x):
                    return (
                        x + u,
                        centre(x + u) + side * v,
                        -0.042 + max(0, v - 5.1) * (0.35 + 0.19 * sin((x + u) * 2.1 + v)),
                    )

                for a, b in [(0, 2.73), (2.73, 5.1), (5.1, 8.4), (8.4, 18)]:
                    patch(
                        "rock" if b < 5 else "moss",
                        [pt(0, a), pt(1, a), pt(1, b), pt(0, b)],
                        mul(dirt if b < 5 else moss, rand(0.73, 1.09)),
                    )
                if j % 2 == 0:
                    y = centre(x) + side * rand(5.1, 5.78)
                    garden((x, y, 0), 12, 0.92)
                    rock(
                        (x, y + side * 0.81, -0.32),
                        rand(0.51, 1.25),
                        rand(0.62, 1.78),
                        1,
                        ash,
                        7,
                    )
                for _ in range(5):
                    a = rand(0.27, 4.76)
                    q = (x + rand(0, 1), centre(x) + side * a, -0.02)
                    rock(
                        q,
                        rand(0.048, 0.22),
                        rand(0.027, 0.051),
                        0.6,
                        choice([slate, ash, umber]),
                        5,
                    )
                for _ in range(12):
                    p = (x + rand(0, 1), centre(x) + side * rand(1.38, 4.88), 0.003)
                    a = rand(0, tau)
                    patch(
                        "leaves",
                        [
                            p,
                            radial(p, 0.08, a - 0.36, 0.012),
                            radial(p, 0.122, a, 0.014),
                            radial(p, 0.06, a + 0.6, 0.008),
                        ],
                        choice(palette),
                    )
        for s in (-1, 1):
            for i in range(2):
                x = x0 + 4 + 8 * i
                y = centre(x) + s * rand(7.78, 9.1)
                tree(
                    x,
                    y,
                    -4.0,
                    rand(1.17, 2.26),
                    rand(17.0, 25.0),
                    choice(palette),
                    0.107,
                )
                for j in range(4):
                    p = (x + rand(-4, 4), y + rand(4.0, 8.0) * s, -3)
                    rock(p, rand(2, 4.6), rand(7, 18), 1, slate if k < 4 else ash, 8)
                    crown(
                        (p[0], y, rand(5.77, 9.84)),
                        rand(2.61, 4.35),
                        choice(palette),
                        0.18,
                    )
                for j in range(3):
                    a = (x + rand(-3, 3), y - 2.76 * s, 0)
                    crown(
                        add(a, (0, 0, rand(0.3, 1.73))),
                        rand(0.78, 1.43),
                        choice(palette),
                        0.25,
                    )
        if k in (0, 2, 4, 6):
            x = x0 + 6
            y = centre(x)
            for s in (-1, 1):
                p = (x, y + s * 5.36, 0)
                pillar(p, 0.36, 4.36 if k < 5 else 1.64)
                if k < 5:
                    curve(
                        "stone",
                        [add(p, (0, 0, 3.32)), (x, y + s * 4.05, 6.32), (x, y, 6.92)],
                        0.32,
                        slate,
                    )
                    tube("gold", [(x, y, 6.91), (x, y, 5.92)], 0.026, bronze)
                    orb("window", (x, y, 5.89), 0.174, light, 9, 1, 2.19)
                    for j in range(6):
                        a = rand(1, 5)
                        curve(
                            "moss",
                            [
                                (x, y + a * s, 6.77 - a * 0.12),
                                (x + 0.25, y + a * s, 5.45),
                                (x, y + a * s, rand(4.05, 5.45)),
                            ],
                            0.043,
                            moss,
                            4,
                        )
    group("Stone rill")
    patch(
        "rock",
        [(54, -6, -0.084), (62, -6, -0.084), (62, 8, -0.084), (54, 8, -0.084)],
        slate,
    )
    for i in range(32):
        x = 56 + 3.5 * i
        patch(
            "stone",
            [
                (x, 0.645, 0.009),
                (x + 3.5, 0.645, 0.009),
                (x + 3.5, 1.355, 0.009),
                (x, 1.355, 0.009),
            ],
            (0.05, 0.085, 0.081),
        )
        for s in (-1, 1):
            y = 1 + s * 0.4
            tube(
                "rock",
                [(x, y, -0.041), (x + 3.47, y, -0.041)],
                0.086,
                mul(slate, rand(0.64, 1.17)),
                7,
            )


def ruin():
    group("Ash hollow")
    p = (177, 1, 0)
    # Faults radiate from a buried spring. Dark slabs give the storm a surface to rake.
    lathe("rock", p, [(-1, 15), (-0.062, 14), (-0.062, 0.001)], umber, 64)
    for i in range(10):
        n = 6 + i * 4
        for j in range(n):
            a = (j + 0.37 * (i % 2)) * tau / n
            rows = [
                [radial(p, (i + f) * 1.12, a + (1 - v / 5) * tau / n, h) for v in range(6)]
                for f, h in ((0, -0.08), (0.016, -0.009), (0.984, -0.009), (1, -0.08))
            ]
            grid(
                "rock",
                rows,
                mul(
                    choice([ash, (0.134, 0.136, 0.128), (0.17, 0.142, 0.128)]),
                    rand(0.61, 1.18),
                ),
                False,
            )
    for i in range(37):
        a = i * tau / 37
        if abs(a - pi) < 0.49 or cos(a) > 0.8:
            continue
        point = radial(p, 10.36, a)
        rock(add(point, (0, 0, -1.7)), rand(0.68, 1.77), rand(1.9, 3.3), 1, ash, 8)
        garden(point, 9, 0.85)
        if i % 3 == 0:
            q = radial(p, 11.45, a)
            h = rand(2.25, 8.42)
            lathe(
                "rock",
                q,
                [
                    (0, 0.92),
                    (0.42, 0.89),
                    (0.52, 0.67),
                    (h - 0.19, 0.49),
                    (h, 0.62),
                    (h, 0.02),
                ],
                slate,
                14,
                flute=0.21,
            )
            ring("gold", add(q, (0, 0, h - 0.23)), 0.59, 0.061, bronze, 24)
        q = radial(p, rand(15, 21), a, -4)
        rock(q, rand(2.6, 5.6), rand(8.0, 23.0), 1, ash, 9)
        if i % 2:
            # Bald, heat-split trees silhouetted against the cliffs.
            q = radial(p, 12.6, a, -1)
            mid = radial(q, 1.6, a + pi, 6.0)
            top = radial(mid, 2.2, a + 1.8, rand(6, 15))
            tube(
                "bark",
                [q, mid, top],
                [1.69, 0.99, 0.12],
                (0.054, 0.031, 0.023),
                15,
                0.38,
            )
            for k in range(8):
                b = k * 2.4
                end = radial(mid, rand(3.21, 6.64), b, rand(1.26, 6.98))
                fork = radial(mid, 2.32, b + 0.37, 1.35)
                tube("bark", [mid, fork, end], [0.41, 0.25, 0.016], umber, 8, 0.32)
                tube(
                    "bark",
                    [
                        fork,
                        radial(fork, 1.04, b - 1, 2.44),
                        radial(fork, 2, b - 0.56, 3.1),
                    ],
                    [0.18, 0.081, 0.013],
                    umber,
                    7,
                )
                if k % 3 == 0:
                    crown(end, rand(1.2, 2.89), choice([copper, umber]), 0.22)
    for s in (-1, 1):
        for i in range(7):
            a = s * rand(0.29, 2.55)
            start = radial(p, 10, a, -0.26)
            tube(
                "bark",
                [start, radial(p, 9, a + 0.12, 0.37), radial(p, 6.4, a + 0.26, -0.12)],
                [0.72, 0.21, 0.013],
                umber,
                9,
                0.27,
            )
    for x, d in [(183.7, 5.8), (171.8, 7.6)]:
        for s in (-1, 1):
            q = (x, 1 + d * s, 0)
            lathe(
                "rock",
                q,
                [
                    (0, 0.64),
                    (0.18, 0.58),
                    (0.25, 0.39),
                    (0.93, 0.26),
                    (1.2, 0.56),
                    (1.27, 0.53),
                    (1.24, 0),
                ],
                ash,
                18,
                flute=0.22,
            )
            for h, r in ((0.22, 0.47), (0.92, 0.33), (1.22, 0.58)):
                ring("gold", add(q, (0, 0, h)), r, 0.045, bronze)
            for i in range(8):
                a = tau * i / 8
                tube(
                    "gold",
                    [
                        radial(q, 0.3, a, 0.8),
                        radial(q, 0.63, a, 1.26),
                        radial(q, 0.52, a, 1.69),
                    ],
                    [0.06, 0.044, 0.005],
                    bronze,
                )
            for _ in range(19):
                a = rand(0, tau)
                rock(
                    radial(q, rand(0.06, 0.48), a, 1.23),
                    rand(0.061, 0.155),
                    rand(0.06, 0.16),
                    1,
                    choice([umber, ash]),
                    6,
                )
    for i in range(90):
        a = rand(-2.6, 2.6)
        start = radial(p, rand(9.4, 11.4), a, 0)
        end = radial(p, rand(8.0, 9.2), a + 0.09, 0.02)
        tube(
            "vein",
            [start, add(start, (0.21, 0.1, 0.18)), end],
            [0.009, 0.025, 0.004],
            ochre,
            4,
        )
        for j in range(7):
            q = radial(p, rand(8.0, 10.4), a + rand(-0.12, 0.12), -0.028)
            rock(
                q,
                rand(0.04, 0.31),
                rand(0.054, 0.26),
                rand(0.42, 1.5),
                choice([ash, umber, slate]),
                5,
            )
    # Keep the channel bed dry until the sluice opens.
    patch(
        "rock",
        [
            (168, 0.644, 0.008),
            (185, 0.644, 0.008),
            (185, 1.356, 0.008),
            (168, 1.356, 0.008),
        ],
        (0.062, 0.076, 0.08),
    )


def build(court, arch, lamp):
    seed(627)
    market(court, arch, lamp)
    road()
    ruin()
    tack()
