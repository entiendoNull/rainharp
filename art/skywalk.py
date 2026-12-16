"""One continuous set of cross sections for the masons and the traveller."""

import itertools
from math import atan2, ceil, dist, hypot, pi, sin, sqrt, tau
from pathlib import Path
from random import choice, seed
from random import uniform as rand

from grove import copper, crown, garden, leaf, leaf_blade, moss, rock, spring, tree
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
from reach import court, seed_lamp

# East, north, elevation and half-width, from the kiln to the Root Walk.
STATIONS = [
    (-4.65, 6.62, 0, 1.77),
    (-5.85, 8.86, 0, 1.77),
    (-9.1, 15, 1.95, 1.92),
    (-12.9, 20, 3.92, 2.19),
    (-14, 23.7, 5.18, 2.04),
    (-11.6, 28.2, 6.87, 1.86),
    (-5.7, 30.2, 8.93, 1.81),
    (-2.65, 35, 10.77, 1.86),
    (1, 38.55, 12, 1.94),
    (3.85, 38.55, 12, 2.22),
    (7, 38.55, 12, 4.65),
    (10.15, 38.55, 12, 2.22),
    (15, 38.55, 12, 1.94),
    (19, 34, 10.52, 1.92),
    (20.6, 28, 8.43, 2.36),
    (22, 23, 6.82, 2),
    (24.5, 16, 4.3, 1.89),
    (24.5, 10, 2.14, 1.92),
    (24.5, 3.6, 0, 1.91),
    (24.5, 2.1, 0, 1.91),
]


def east_bank(x, y, radius):
    # The outcrop flares past its base. Include the overhang and camera clearance.
    for cx, cy, _, _, _, width in sections():
        reach = width + radius * 1.15 + 1.6
        if abs(y - cy) < reach:
            x = max(x, cx + sqrt(reach**2 - (cy - y) ** 2))
    return x


def sections():
    lengths = [dist(a[:2], b[:2]) for a, b in itertools.pairwise(STATIONS)]

    def tangent(i, k):
        a, b = max(0, i - 1), min(len(STATIONS) - 1, i + 1)
        if 0 < i < len(STATIONS) - 1 and k >= 2:
            left, mid, right = STATIONS[a][k], STATIONS[i][k], STATIONS[b][k]
            if (right - mid) * (mid - left) <= 0:
                return 0
        if k == 1 and 8 <= i <= 12:
            return 0
        return (STATIONS[b][k] - STATIONS[a][k]) / sum(lengths[a:b])

    rows = []
    for i, length in enumerate(lengths):
        n = ceil(length / 0.42)
        for j in range(n + (i == len(lengths) - 1)):
            t = j / n
            u = 1 - t

            def cubic(k, t=t, u=u, i=i, length=length):
                return (
                    STATIONS[i][k] * u * u * (1 + 2 * t)
                    + STATIONS[i + 1][k] * t * t * (1 + 2 * u)
                    + length * (t * u * u * tangent(i, k) - u * t * t * tangent(i + 1, k))
                )

            rows.append(tuple(map(cubic, range(4))))
    # Round off the inside parapets. Keep the centre of the balcony flat.
    for _ in range(28):
        rows = [
            rows[0],
            *(
                tuple((a[k] + 2 * b[k] + c[k]) / 4 if k < 3 else b[k] for k in range(4))
                for a, b, c in zip(rows, rows[1:], rows[2:])
            ),
            rows[-1],
        ]
    for i, (x, y, z, w) in enumerate(rows):
        a, b = rows[max(0, i - 1)], rows[min(i + 1, len(rows) - 1)]
        dx, dy = b[0] - a[0], b[1] - a[1]
        d = hypot(dx, dy)
        yield (x, y, max(0.0, z - 0.038 * (1 - min(1, z / 1.5))), dy / d, -dx / d, w)


def at(row, across=0, h=0):
    x, y, z, nx, ny, _w = row
    return x + nx * across, y + ny * across, z + h


def span(rows):
    group("Flight of leaves")
    # Keep the walkable overlap, but end the visible deck at the edge of
    # the last circular course in terrace.patio, beneath its stone bevel.
    centre = (-2, 1)
    rim = 9 * 0.823 + 0.81
    first = next(i for i, row in enumerate(rows) if dist(centre, row[:2]) > rim) - 1

    def paving_point(row, across, height):
        x, y, z = at(row, across, height)
        if row is not rows[first]:
            return x, y, z
        scale = (rim - 0.042) / dist(centre, (x, y))
        return (
            centre[0] + (x - centre[0]) * scale,
            centre[1] + (y - centre[1]) * scale,
            height - 0.012,
        )

    # Lay the paving in shallow bevelled courses, with two narrow mosaic borders.
    for side in (-1, 1):
        for i, (a, b) in enumerate(itertools.pairwise(rows)):
            paving = (0.58, 0.51, 0.4) if (i // 3) % 3 else (0.481, 0.471, 0.388)
            for inner, outer, c in [
                (0, 0.36, paving),
                (0.36, 0.72, paving),
                (0.72, 0.93, slate),
                (0.93, 1.04, pearl),
            ]:
                c = mul(c, rand(0.68, 1.05))
                if i < first:
                    continue
                grid(
                    "stone",
                    [
                        [
                            paving_point(row, side * row[5] * f, h)
                            for f, h in [
                                (inner, -0.028),
                                (inner + 0.009, 0),
                                (outer - 0.012, 0),
                                (outer, -0.028),
                            ]
                        ]
                        for row in (a, b)
                    ],
                    c,
                    False,
                )
            if i <= first:
                continue
            if i % 3 == 0:
                strip = [at(a, side * f * a[5], 0.001) for f in (0, 0.72)]
                tube("stone", strip, 0.009, slate, 4)
            if i % 2 == 0:
                mid = at(a, a[5] * side * 0.83, 0.004)
                leaf_blade(
                    mid,
                    pi / 2 + atan2(a[4], a[3]) + side * 0.45,
                    0.265,
                    0.054,
                    0.005,
                    gold,
                    "gold",
                    0.006,
                )
        grid(
            "stone",
            [
                [
                    at(row, side * row[5] * f, h)
                    for f, h in [
                        (1.04, -0.023),
                        (1.05, -0.16),
                        (0.93, -0.35),
                        (0.67, -0.51),
                        (0, -0.55),
                    ]
                ]
                for row in rows
            ],
            ivory,
            False,
        )

        def opening(a, side=side):
            return side < 0 and a[1] > 38 and abs(a[0] - 7) < 2.78

        segments = [rows[3:-3]]
        if side < 0:
            gap = [i for i, a in enumerate(rows) if opening(a)]
            segments = [rows[3 : min(gap)], rows[max(gap) + 1 : -3]]
        for fraction, h, r, mat, c in [
            (0.72, 0.003, 0.021, "gold", bronze),
            (0.929, 0, 0.022, "gold", gold),
            (1.04, -0.17, 0.029, "gold", gold),
            (0.99, 0.035, 0.092, "stone", pearl),
            (0.99, 0.82, 0.057, "stone", pearl),
            (0.99, 0.87, 0.024, "gold", gold),
        ]:
            for seq in segments:
                tube(mat, [at(a, side * fraction * a[5], h) for a in seq], r, c, 7)
        for i in range(3, len(rows) - 3, 3):
            a = rows[i]
            if opening(a):
                continue
            p = at(a, side * a[5] * 0.99)
            pillar(p, 0.072, 0.83, 7)
            if i % 15 == 3 or i + 6 >= len(rows):
                pin(add(p, (0, 0, 0.86)), 0.048)
                if i % 30 == 3 or i + 6 >= len(rows):
                    seed_lamp(add(p, (0, 0, 0.88)), 0.72)
            if i + 3 >= len(rows) - 3:
                continue
            b = rows[i + 3]
            if opening(b):
                continue
            for a1, b1 in ((a, b), (b, a)):
                curve(
                    "gold",
                    [
                        at(a1, side * a1[5] * 0.99, 0.1),
                        at(a1, side * a1[5] * 0.99, 0.52),
                        at(b1, side * b1[5] * 0.99, 0.81),
                    ],
                    0.017,
                    bronze,
                    4,
                    7,
                )
    for i in range(9, len(rows) - 6, 16):
        a = rows[i]
        p = at(a)
        lathe(
            "stone",
            p,
            [(-20, 0.74), (-4, 0.59), (-2.2, 0.69), (-1.3, 1.09), (-0.38, 1.56)],
            ivory,
            12,
        )
        ring("gold", add(p, (0, 0, -1.47)), 1.02, 0.054, gold)
        for side in (-1, 1):
            for d in (-1, 1):
                b = rows[max(0, min(i + d * 8, len(rows) - 1))]
                curve(
                    "stone",
                    [
                        at(a, 0.52 * side, -3.9),
                        at(a, a[5] * side, -0.54),
                        at(b, b[5] * side * 0.94, -0.26),
                    ],
                    0.153,
                    pearl,
                    7,
                    10,
                )
                curve(
                    "gold",
                    [
                        at(a, 0.76 * side, -3.3),
                        at(a, a[5] * side, -0.68),
                        at(b, b[5] * side * 0.91, -0.35),
                    ],
                    0.044,
                    gold,
                    5,
                    10,
                )


def build(file):
    seed(492)
    rows = list(sections())
    Path(file).with_name("skywalk.rs").write_text(
        "&[\n"
        + "".join(
            f"[{x:.6f},{-y:.6f},{z:.6f},{nx:.6f},{-ny:.6f},{w:.6f}],\n"
            for x, y, z, nx, ny, w in rows
        )
        + "]\n"
    )
    span(rows)
    gardens(rows)
    conservatory()
    water_lily()
    beyond_the_garden()


def rose(p, r):
    lathe("stone", p, [(-0.028, r), (0.002, r), (0.003, 0.01)], jade, 96)
    for f in (1, 0.94, 0.46, 0.39, 0.163):
        ring("gold", add(p, (0, 0, 0.009)), f * r, 0.014, gold, 100)
    for j in range(16):
        a = j * tau / 16
        end = radial(p, r * (0.91 if j % 2 == 0 else 0.69), a, 0.012)
        for k in (-1, 1):
            curve(
                "gold",
                [radial(p, 0.17 * r, a, 0.014), radial(p, 0.53 * r, a + k * 0.32, 0.014), end],
                0.016,
                gold,
                4,
                10,
            )
            leaf_blade(
                radial(p, r * 0.54, a, 0.014),
                a + k * 0.32,
                r * 0.25,
                r * 0.028,
                0,
                pearl,
                "stone",
                0.003,
            )
        orb("window", radial(p, 0.942 * r, a, 0.017), 0.029, light, 6)
    orb("window", add(p, (0, 0, 0.006)), 0.12 * r, light, 16, 1, 0.086)


def gardens(rows):
    group("Wing lamps")
    for i in [3, 20, 36, 49, 60, 74, 90, 144, 157, 174, 187, 209, 217, 225]:
        row = rows[i]
        for k in (-1, 1):
            p = at(row, k * (row[5] + 0.34))
            lathe("stone", p, [(-1.26, 0.15), (-0.28, 0.61), (0.06, 0.68), (0.07, 0.01)], ivory, 14)
            ring("gold", p, 0.671, 0.028, gold, 18)
            garden(add(p, (0, 0, 0.07)), 26, 0.46)
            for j in range(4):
                a = tau * j / 4
                q = radial(p, 0.54, a)
                tube(
                    "leaves",
                    [q, radial(p, 0.79, a, -0.32), radial(p, 0.68, a, -rand(0.76, 2.1))],
                    [0.09, 0.075, 0.014],
                    moss,
                    4,
                )
            if i in (3, 49, 90, 144, 187, 225):
                pillar(p, 0.175, 1.72)
                seed_lamp(add(p, (0, 0, 1.72)), 0.85)
    # Bronze and gold islands gather around the foot of the aqueduct.
    for x, y, z, r in [
        (-9, 26.8, 3, 2.55),
        (-18, 26.5, 5.23, 3.8),
        (-17, 20, 3.45, 1.73),
        (13.5, 27, 5, 2.1),
        (26, 26, 6.4, 2.72),
        (28, 15, 2.66, 1.96),
    ]:
        rock((x, y, -3), r, z + 3, 1, slate)
        for j in range(5):
            q = radial((x, y, z), r * 0.63, tau * j / 5, -0.5)
            crown(q, r * 0.65, choice([copper, leaf, spring]), 0.31)
            garden(q, 20, 0.89)
    for x, y, z in [(-17, 29, 6), (-10, 36, 6), (26, 29, 6), (14, 43, 9), (-1, 43, 9)]:
        for i in range(5):
            center = (x + rand(-2, 2), y + rand(-1, 1), z + rand(0, 2.6))
            rock(add(center, (0, 0, -12)), rand(1.3, 2.2), 12, 1.2, slate)
            crown(center, 1.9, choice([leaf, moss, copper]), 0.43)
    group("Crown crossing")
    rose((7, 38.55, 12.018), 1.83)
    for x in (3, 11):
        # The open spillway turns into falling sheets at the curved sill.
        for k in (-1, 1):
            tube(
                "stone",
                [
                    (x + k * 2.15, 32.96, 10.82),
                    (x + k * 2.42, 34, 11.02),
                    (x + k * 2.42, 38.7, 11.05),
                ],
                0.136,
                pearl,
            )
        patch(
            "water",
            [
                (x - 2.15, 33.04, 10.88),
                (x + 2.15, 33.04, 10.88),
                (x + 2.4, 38.6, 10.88),
                (x - 2.4, 38.6, 10.88),
            ],
            (0.02, 0.23, 0.26),
        )


def conservatory():
    group("Rain garden")
    c = (7, 47.4, 12)
    court(c, 8.05, 9, -0.006)
    p = (7, 48.35, 12)
    lathe(
        "stone",
        p,
        [
            (-0.12, 2.21),
            (0.086, 2.2),
            (0.14, 2),
            (0.32, 2.01),
            (0.405, 2.13),
            (0.44, 1.85),
            (0.02, 1.83),
        ],
        pearl,
        72,
    )
    for r, h in [(2.19, 0.08), (2.035, 0.29), (1.85, 0.44)]:
        ring("gold", add(p, (0, 0, h)), r, 0.035, gold, 80)
    lathe("water", p, [(0.322, 1.88), (0.322, 0.001)], (0.008, 0.22, 0.21), 76)
    # Closed petals around the spring. The tall centre catches the reflected light.
    for j in range(24):
        a = j * tau / 24
        c1 = jade if j % 2 else (0.042, 0.39, 0.38)
        leaf_blade(radial(p, 0.34, a, 0.33), a, 0.79, 0.135, 0.026, c1, "roof", 0.066)
        q = radial(p, 1.44, a, 0.32)
        leaf_blade(q, a + 0.7, 0.21, 0.08, 0.04, leaf, "leaves", 0.063)
        if j % 3 == 0:
            for k in range(7):
                leaf_blade(q, k * tau / 7, 0.13, 0.04, 0.084, (0.93, 0.62, 0.44), "leaves", 0.003)
    for j in range(12):
        a = tau * j / 12
        q = radial(p, 0.73, a, 0.49)
        curve("gold", [add(p, (0, 0, 0.3)), q, radial(p, 0.21, a, 0.912)], 0.041, gold)
    for j in range(12):
        a = (j + 0.5) * tau / 12
        if sin(a) < -0.84:
            continue
        base = radial(c, 7.88, a)
        pillar(base, 0.24, 4.36)
        seed_lamp(radial(base, -0.29, a, 1.96), 0.78)
        for side in (-1, 1):
            for d, material, col, r in [(0, "stone", pearl, 0.112), (-0.23, "gold", gold, 0.029)]:
                curve(
                    material,
                    [
                        add(base, (0, 0, 2.6 + d)),
                        radial(c, 7.93, a + 0.045 * side, 5.4 + d),
                        radial(c, 7.88, a + side * pi / 12, 5.6 + d),
                    ],
                    r,
                    col,
                    7,
                    12,
                )
        for f in (0, 0.21, -0.21):
            if sin(a + f) < -0.79:
                continue
            pt = radial(c, 7.86, a + f)
            garden(pt, 22, 0.55)
        crown(add(base, (0, 0, 5.22)), 1.54, choice([copper, leaf, spring]), 0.35)
        for s in (-1, 1):
            if sin(a + 0.26 * s) < -0.78:
                continue
            d = a + 0.26 * s
            tube(
                "stone",
                [radial(c, 7.86, a + i * (d - a) / 7, 0.84) for i in range(8)],
                0.061,
                pearl,
            )
            pillar(radial(c, 7.86, d), 0.081, 0.84, 7)
    for x, y, r in [(0, 47, 3), (16, 47, 3.5), (1, 55, 2.66), (14, 56, 4.35), (7, 55, 3.5)]:
        rock((x, y, -6), r, 17.7, 1, slate)
        crown((x, y, 11.67), r, leaf, 0.48)


def water_lily():
    group("@petal")

    # The long axis points up in both poses. The joint at the calyx opens each petal.
    def point(t, u):
        w = 0.213 * sin(t * pi) ** 0.73 * (1.37 - 0.5 * t)
        return (
            0.026 * sin(pi * t) + w * u,
            0.37 * t * t - 0.08 * sin(pi * t) + w * u * u * 0.38,
            1.24 * t,
        )

    grid(
        "silk",
        [[point(j / 16, i / 4) for i in range(-4, 5)] for j in range(17)],
        (0.12, 0.75, 0.88),
        False,
        lambda j, i: 0.32 + 0.61 * j / 16 + 0.21 * (1 - abs(i - 4) / 4),
    )
    for k in (-1, 1):
        tube("gold", [point(i / 16, k) for i in range(17)], 0.011, gold, 5)
    tube("rill", [point(i / 16, 0) for i in range(17)], 0.008, (0.3, 0.82, 0.92), 5)
    orb("window", point(1, 0), 0.026, light, 7, 1, 1.52)
    group("@dewdrop")
    lathe(
        "window",
        (0, 0, 0),
        [(-0.21, 0.001), (-0.14, 0.11), (-0.064, 0.14), (0.09, 0.081), (0.28, 0.001)],
        light,
        10,
    )
    for i in range(3):
        a = tau * i / 3
        tube(
            "gold",
            [
                radial((0, 0, -0.27), sin(j / 12 * pi) * 0.176, a + j * 0.11, j * 0.05)
                for j in range(13)
            ],
            0.011,
            gold,
            5,
        )
    group("@mist")
    orb("rill", (0, 0, 0), 0.024, (0.52, 0.88, 0.92), 7, 1, 1.4)


def beyond_the_garden():
    group("Upper valley")
    # Carry the far roofs beyond the reverse view from the high walk.
    for x, y, z, r, h in [
        (-21, 49, 9, 3.8, 11),
        (-11, 54, 10, 4.2, 9),
        (-5, 58, 14, 2.6, 12),
        (2, 67, 13, 4.7, 8),
        (10, 70, 19, 3.2, 12),
        (17, 63, 12, 4, 10),
        (22, 52, 10, 3.4, 8),
        (28, 57, 14, 2.8, 11),
        (34, 48, 13, 3.1, 10),
    ]:
        rock((x, y, -3), r * 1.72, z + 3, 1, slate)
        spire((x, y, z), r, h, 2)
        for k in range(4):
            q = radial((x, y, z), r * 1.15, k * 1.24, -1.34)
            crown(q, r * 0.75, choice([leaf, moss, copper]), 0.31)
    bridge(-11, 54, 12, 14, 1.1, 1.03, 4, 0.51)
    bridge(15, 62, 12, 18, 1.67, 0.88, 4, -0.54)
    for x, y, h in [(-6, 46, 24), (0, 59, 32), (13, 60, 27), (20, 50, 32), (24, 60, 41)]:
        tree(x, y, 5, 1.83, h, choice([leaf, copper, spring]), 0.19)
        for j in range(6):
            q = radial((x, y, 13), 4.6, j * 1.57, rand(-3, 4))
            rock(add(q, (0, 0, -13)), rand(1.5, 3.7), 13, 1.1, slate)
            crown(q, 2.86, choice([leaf, spring, copper]), 0.52)
    # Anchor the tall flanking cupolas in the cliff face above the river.
    for x, y, z in [
        (0.8, 32.36, 10.38),
        (14.86, 33.02, 10.67),
        (-9, 33, 7.22),
        (-13, 31, 7.42),
        (-10, 26, 2.8),
    ]:
        lathe(
            "stone",
            (x, y, z),
            [(-13, 0.76), (-4, 0.59), (-2.2, 0.72), (-0.64, 1.25), (0, 1.32)],
            ivory,
            14,
        )
        ring("gold", (x, y, z - 0.42), 1.27, 0.044, gold)
    for p in [
        (-18.0, 21.5, 3.7),
        (-14.6, 15, 2.88),
        (-13.8, 8.7, 2.48),
        (-16.7, 30, 7),
        (27.5, 21, 5.6),
        (17.2, 26, 4.42),
    ]:
        for i in range(5):
            q = radial(p, rand(1.0, 2.34), rand(0, tau), rand(-1, 0.88))
            rock(add(q, (0, 0, -8)), rand(0.82, 1.6), 8, 1.16, slate)
            crown(q, 1.45, choice([moss, leaf, spring]), 0.36)
