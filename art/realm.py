"""One triangulated surface for the landscape, collision, silhouettes and patrol sightlines."""

import struct
from math import cos, hypot, sin, tau
from pathlib import Path
from random import choice, seed
from random import uniform as rand

from grove import copper, crown, leaf, moss, rock, spring, tree
from mesh import (
    add,
    curve,
    grid,
    group,
    lathe,
    meshes,
    mul,
    orb,
    patch,
    radial,
    ring,
    tube,
)
from palace import bronze, gold, ivory, light, pillar, slate, spire


def ease(a, b, x):
    t = max(0, min(1, (x - a) / (b - a)))
    return t * t * (3 - 2 * t)


def blend(a, b, t):
    return tuple(x + (y - x) * t for x, y in zip(a, b))


def trail(x):
    return ease(199, 269, x) * (7 * sin((x - 209) / 34) + 5 * sin((x - 215) / 22))


def altitude(x, y):
    # The ridges either side can be climbed. Leave a gentler grade through the pass.
    out = ease(188, 227, x)
    alpine = ease(381, 530, x)
    mass = ease(410, 689, x)
    peak = 0.0
    for a, b, w, h in [
        (484, 78, 50, 45),
        (529, -93, 64, 69),
        (630, 79, 56, 79),
        (705, -89, 62, 72),
        (735, 65, 58, 42),
    ]:
        dx, dy = x - a, y - b
        lip = (
            sin(0.095 * y + 0.051 * x) * 4
            + cos(0.168 * x - 0.069 * y) * 2
            + 2.7 * sin(x * 0.057)
        )
        flank = max(0, 1 - hypot(dx + lip, dy - lip * 0.6) / w)
        peak += h * flank**1.29 + flank * (
            2.5 * sin(0.33 * x + 0.29 * y)
            + 1.2 * sin(0.78 * x - 0.23 * y)
            + 3.6 * cos(0.077 * y + 0.26 * x)
        )
    swale = (
        sin(0.061 * x + 0.038 * y) * 1.78
        + cos(0.053 * y - 0.027 * x) * 2.1
        + sin(0.127 * y + 0.035 * x) * 0.52
    )
    edge = ease(112, 186, abs(y)) * 34 + ease(731, 818, x) * 53
    return out * (
        1.9
        + swale * (0.42 + 0.58 * ease(3, 34, abs(y)))
        + mass * 58
        + alpine * (4.4 * sin(0.044 * x) + 2.4 * sin(0.065 * y))
        + peak
        + edge
    )


def ground(path):
    heights = []
    for x in range(184, 825, 2):
        heights.append([altitude(x, y) for y in range(-192, 193, 2)])
    with path.with_name("ground.bin").open("wb") as file:
        for column in heights:
            file.write(struct.pack("<193f", *column))
    for ix in range(0, 320, 32):
        for iy in range(0, 192, 32):
            group(f"Field {ix} {iy}")
            # Follow the same diagonal used by realm::ground.
            v, tri = meshes[(f"Field {ix} {iy}", "heath")]
            for i in range(ix, ix + 33):
                for j in range(iy, iy + 33):
                    x, y = 184 + i * 2, -192 + j * 2
                    h = heights[i][j]
                    gradient = lambda axis, sign, i=i, j=j: heights[
                        min(320, max(0, i + sign * axis))
                    ][min(192, max(0, j + sign * (1 - axis)))]
                    from mesh import unit

                    n = unit(
                        (
                            gradient(1, -1) - gradient(1, 1),
                            gradient(0, -1) - gradient(0, 1),
                            4,
                        )
                    )
                    verdure = (
                        0.5
                        + 0.24 * sin(0.14 * x + 0.039 * y)
                        + 0.16 * cos(0.23 * y - 0.13 * x)
                        + rand(-0.16, 0.16)
                    )
                    c = blend((0.094, 0.18, 0.063), (0.53, 0.397, 0.109), verdure)
                    c = blend(
                        c,
                        (0.149, 0.175, 0.162),
                        ease(417, 546, x) * (0.76 + 0.22 * sin(0.09 * y)),
                    )
                    c = blend(c, (0.104, 0.112, 0.14), ease(0.855, 0.58, n[2]))
                    if x > 435:
                        ridge = sin(
                            x * 0.137 + sin(y * 0.17) * 0.9 + y * 0.21
                        ) * 0.5 + 0.24 * sin(0.57 * y + 0.34 * x)
                        c = mul(c, 1 + 0.46 * ridge * ease(420, 500, x))
                    snow = ease(
                        44, 72, h + 6 * sin(x * 0.124 + y * 0.115) + rand(-4, 4)
                    ) * ease(0.69, 0.94, n[2])
                    c = blend(c, (0.696, 0.773, 0.855), snow)
                    rut = abs(y - trail(x))
                    sand = 1 - ease(0.95, 3.8, rut + rand(-0.81, 0.81))
                    c = blend(
                        c,
                        (0.321, 0.231, 0.137) if x < 471 else (0.211, 0.172, 0.143),
                        sand * 0.93,
                    )
                    c = blend((0.124, 0.097, 0.077), c, ease(189, 220, x))
                    k = len(v)
                    v.append(((x, y, h - 0.018), n, mul(c, rand(0.87, 1.08))))
                    if i > ix and j > iy:
                        tri.extend((k - 34, k - 1, k - 33, k - 33, k - 1, k))
    return heights


def crag(x, y, h, r, base):
    cold = (0.28, 0.34, 0.412)
    angles = [rand(0.74, 1.22) for _ in range(19)]
    rows = []
    for f in (0, 0.28, 0.48, 0.68, 0.79, 0.88, 0.94, 1):
        row = []
        for i, k in enumerate(angles):
            a = i * tau / len(angles)
            rr = (1.03 - f) ** 0.86 * r * k * rand(0.88, 1.24)
            row.append(
                radial(
                    (x + r * 0.23 * f, y + r * 0.26 * f, base),
                    rr,
                    a,
                    h * (f + rand(-0.063, 0.063) * (1 - f)),
                )
            )
        rows.append(row)
    grid("vista", rows, cold, True, lambda j, i: rand(0.57, 1.05) * (1 + j * 0.051))
    if h > 62:
        for i in range(19):
            a, b = rows[3][i], rows[3][(i + 1) % 19]
            if i % 4 == 0:
                continue

            def tip(p):
                return add(
                    p, ((x - p[0]) * 0.13, (y - p[1]) * 0.13, rand(-0.21, 0.06) * h)
                )

            grid(
                "vista",
                [[tip(a), tip(b)]]
                + [
                    [add(row[j % 19], (0, 0, 0.68)) for j in (i, i + 1)]
                    for row in rows[3:]
                ],
                (0.69, 0.75, 0.85),
                False,
            )


def fir(p, h):
    tube(
        "bark",
        [add(p, (0, 0, -1.7)), add(p, (0, 0, h))],
        [0.038 * h, 0.006 * h],
        (0.092, 0.066, 0.059),
        7,
    )
    for k in range(8):
        f = 0.19 + 0.096 * k
        q = add(p, (0, 0, h * f))
        r = h * (0.212 - 0.021 * k)
        n = 11
        rows = [
            [
                radial(
                    q,
                    r * rand(0.57, 1.22) * scale,
                    tau * i / n + k,
                    h * dz + rand(-0.043, 0.038) * r,
                )
                for i in range(n)
            ]
            for scale, dz in ((0.09, 0.025), (1, 0), (0.38, 0.115), (0.024, 0.187))
        ]
        c = blend((0.021, 0.096, 0.073), (0.093, 0.22, 0.161), k / 9)
        if p[2] > 45 and k % 3 != 0:
            c = blend(c, (0.62, 0.73, 0.756), 0.61)
        grid("fir", rows, c, True, lambda j, i: rand(0.68, 1.1) * (0.59 + 0.22 * j))


def gate(x, y, scale, blocks):
    # The broken pair in the grass echoes the crown above the river.
    h = altitude(x, y)
    for s in (-1, 1):
        d = 6.9 * scale
        q = (x, y + s * d, h)
        blocks.append((x, -q[1], 1.22 * scale, 13 * scale))
        lathe(
            "stone",
            q,
            [
                (-4, 1.3 * scale),
                (0.5, 1.3 * scale),
                (1.2, 0.89 * scale),
                (11 * scale, 0.52 * scale),
                (13 * scale, 0.02),
            ],
            ivory,
            12,
            flute=0.14,
        )
        for k in (1.2, 8.8, 10.46):
            ring(
                "gold",
                add(q, (0, 0, k * scale)),
                (0.97 - k * 0.031) * scale,
                0.09 * scale,
                gold,
                16,
            )
        for i in range(3):
            a = add(q, (0, 0, scale * (2.5 + i * 2.7)))
            b = add(q, (0, -s * 0.85, scale * (9.6 + i)))
            c = (x, y, h + scale * (10.3 + i * 0.88))
            curve(
                "stone" if i != 1 else "gold",
                [a, b, c],
                0.28 * scale if i != 1 else 0.126,
                ivory if i != 1 else gold,
                7,
                18,
            )
        prev = None
        for k in range(13):
            a = k / 12
            t = add(q, (0, -s * (0.65 + 0.27 * sin(a * 4)), (9.0 - 5.2 * a) * scale))
            b = add(t, (0.91 + 0.76 * sin(a * 6), -s * 1.72, 0.23 * cos(a * 8)))
            if prev is not None:
                patch(
                    "cloth",
                    [prev[0], prev[1], b, t],
                    (0.46, 0.036, 0.027) if k < 12 else gold,
                )
            prev = t, b
    tube("gold", [(x, y, h + 10 * scale), (x, y, h + 8.66 * scale)], 0.088, bronze)
    orb("window", (x, y, h + 8.37 * scale), 0.444 * scale, light, 9, 1, 1.88)


def straw(style):
    return (
        choice(
            [
                (0.245, 0.351, 0.049),
                (0.32, 0.43, 0.115),
                (0.74, 0.52, 0.085),
                (0.48, 0.422, 0.093),
            ]
        )
        if style < 2
        else choice([(0.184, 0.216, 0.139), (0.403, 0.29, 0.109)])
    )


def grass():
    # Blades have their roots at local zero. Exact's wind bends the tips in each clump.
    for style in range(3):
        group("@wheat" + str(style))
        for i in range(174):
            p = (rand(-2.2, 2.2), rand(-2.2, 2.2), -0.079)
            hue = straw(style)
            for j in range(3):
                a = tau * j / 3 + rand(-0.64, 0.64)
                h = rand(0.24, 0.69) * (0.62 if style == 2 else 1)
                w = rand(0.027, 0.071)
                tip = radial(p, h * 0.51, a, h)
                grid(
                    "reed",
                    [
                        [radial(p, w, a + s * 1.57) for s in (-1, 1)],
                        [radial(tip, 0.002, a + s * 1.57) for s in (-1, 1)],
                    ],
                    hue,
                    False,
                    lambda k, i: 0.39 if k == 0 else 1.49,
                )
                if i % 9 == 0 and j == 0:
                    patch(
                        "reed",
                        [
                            add(tip, (-0.034, 0, -0.045)),
                            add(tip, (0.04, 0, -0.028)),
                            add(tip, (0.072, 0, 0.091)),
                            add(tip, (0.039, 0, 0.123)),
                        ],
                        (0.914, 0.762, 0.328) if style == 0 else (0.885, 0.843, 0.723),
                    )

    # Single broad blades carry the colour of the meadow past the flowers.
    # An eight metre tile costs less than a tenth as much per square metre.
    for alpine in (False, True):
        name = "@heath" if alpine else "@meadow"
        group(name)
        vs, ix = meshes[name, "reed"]
        for _ in range(340):
            base = (rand(-4.15, 4.15), rand(-4.15, 4.15), -0.13)
            a = rand(0, tau)
            h = rand(0.41, 0.78) * (0.73 if alpine else 1)
            w = rand(0.127, 0.231)
            c = straw(2 if alpine else 0)
            n = (cos(a) * 0.8, sin(a) * 0.8, 0.6)
            i = len(vs)
            for s in (-1, 1):
                vs.append((radial(base, w, a + s * 1.57), n, mul(c, 0.44)))
            vs.append((radial(base, h * 0.42, a, h), n, mul(c, 1.30)))
            ix.extend((i, i + 1, i + 2))


def build(file):
    seed(95732)
    path = Path(file)
    ground(path)
    blocks = []
    group("Veyrath skyline")
    for side in (-1, 1):
        for i in range(24):
            x = 160 + 31 * i
            crag(
                x,
                side * rand(197, 260),
                rand(68, 163) if x > 400 else rand(24, 62),
                rand(49, 83),
                -15,
            )
    for i in range(13):
        crag(rand(839, 927), -280 + i * 48, rand(144, 253), rand(71, 133), 5)
    for i in range(9):
        x0 = 203 + i * 61
        group("Grove " + str(i))
        for j in range(34):
            x = x0 + rand(0, 60)
            y = choice((-1, 1)) * rand(11, 159)
            if (
                min(
                    hypot(x - u, y - v)
                    for u, v in [(303, 54), (450, 0), (645, 1), (699, 0)]
                )
                < 17
            ):
                continue
            p = (x, y, altitude(x, y))
            if j < 9 and x < 422:
                r = rand(0.63, 1.17)
                tree(
                    x,
                    y,
                    p[2] - 1.8,
                    r,
                    rand(8, 15),
                    choice([spring, copper, leaf]),
                    0.081,
                )
                blocks.append((x, -y, r * 1.45, 12))
            elif j < 23 and x > 403:
                fir(p, rand(5, 15))
                blocks.append((x, -y, 0.67, 9))
            else:
                r = rand(0.77, 3.66)
                h = r * rand(0.68, 1.74)
                rock(add(p, (0, 0, -r * 0.55)), r, h + r * 0.55, 1, slate, 8)
                blocks.append((x, -y, 0.91 * r, h))
                if x < 418:
                    crown(
                        add(p, (0, 0, h * 0.72)), r, choice([leaf, moss, spring]), 0.27
                    )
    group("Gates of the wind")
    for x, y, s in [(201, 0, 1), (305, 54, 1.18), (450, 0, 1.42), (644, 1, 1)]:
        gate(x, y, s, blocks)
    for x, y, r in [(322, 58, 5.5), (363, -77, 4.6), (516, 53, 4.4), (709, 14, 6.6)]:
        h = altitude(x, y)
        lathe(
            "stone",
            (x, y, h),
            [(-8, 1.22 * r), (1.1, 1.15 * r), (2, 0.96 * r)],
            slate,
            22,
        )
        spire((x, y, h + 1.93), r, 4.9 * r, 2, True)
        blocks.append((x, -y, 1.18 * r, 6 * r))
    group("Star vault")
    for j in range(14):
        a = tau * (j + 0.5) / 14
        x, y = 699 + 16 * cos(a), 16 * sin(a)
        h = altitude(x, y)
        pillar((x, y, h - 2), 0.59, 10 + 3.1 * sin(3 * a))
        blocks.append((x, -y, 0.81, 12))
        orb("window", (x, y, h + 8 + 3.1 * sin(3 * a)), 0.257, light, 8, 1, 1.83)
    for x, z, r, h in [(257, -8, 2.3, 4.3), (485, 7, 3.1, 5.6), (586, -9, 3.3, 6.9)]:
        rock((x, -z, altitude(x, -z) - 1.4), r, h + 1.4, 1, slate)
        blocks.append((x, z, r, h))
    seed(804)
    for k in range(10):
        group(f"Grove ledge {k}")
        for _ in range(28):
            x = rand(453, 746)
            y = choice([-1, 1]) * rand(13, 130)
            if hypot(x - 699, y) < 22 or abs(x - 710) < 8:
                continue
            base = altitude(x, y)
            if base < 10:
                continue
            r = rand(1.3, 4.7)
            h = r * rand(1.5, 3.8)
            shade = choice(
                [(0.124, 0.139, 0.184), (0.199, 0.178, 0.136), (0.138, 0.141, 0.161)]
            )
            for j in range(3):
                xx = x + rand(-0.48, 0.48) * r
                yy = y + rand(-0.48, 0.48) * r
                hh = h * (1 - j * 0.19)
                rows = []
                drift = rand(-0.21, 0.21)
                for f, w in [
                    (-0.51, 0.91),
                    (0.26, 0.86),
                    (0.74, 0.59),
                    (1.0, 0.33),
                    (1.01, 0.018),
                ]:
                    rows.append(
                        [
                            radial(
                                (xx + f * drift * hh, yy + 0.23 * f * hh, base),
                                r * rand(0.39, 0.91) * w,
                                tau * i / 7,
                                f * hh + 0.18 * r * sin(i * 3.1),
                            )
                            for i in range(7)
                        ]
                    )
                grid("rock", rows, shade, True, lambda j, i: rand(0.58, 1.22))
                if base > 36:
                    grid(
                        "stone",
                        [[add(v, (0, 0, 0.115)) for v in row] for row in rows[-2:]],
                        (0.714, 0.79, 0.85),
                    )
            blocks.append((x, -y, r * 0.93, h))
            if k % 2 == 0:
                for j in range(3):
                    a, b = x + rand(-6, 6), y + rand(-3, 3)
                    if abs(b) < 12:
                        continue
                    fir((a, b, altitude(a, b)), rand(4.0, 12.0))
                    blocks.append((a, -b, 0.5, 9))
    # Pale flowers in the lee of each standing stone, and small beacons
    # to pick out the road through the snow.
    for j in range(24):
        x = 212 + j * 21
        y = trail(x) + (-1 if j % 2 else 1) * 5.5
        if abs(y) < 3.8 or abs(x - 644) < 9:
            continue
        group("Gates of the wind")
        p = (x, y, altitude(x, y))
        if x > 432:
            lathe(
                "stone",
                p,
                [
                    (-1, 0.52),
                    (0.11, 0.42),
                    (0.18, 0.37),
                    (1.36, 0.18),
                    (1.49, 0.26),
                    (1.64, 0.06),
                ],
                slate,
                8,
            )
            orb("window", add(p, (0, 0, 1.62)), 0.133, light, 8, 1, 1.74)
            ring("gold", add(p, (0, 0, 1.45)), 0.253, 0.034, gold, 12)
        else:
            for i in range(36):
                xx, yy = x + rand(-3, 3), y + rand(-1, 1)
                p = (xx, yy, altitude(xx, yy))
                a = add(p, (0.09, 0, rand(0.29, 0.64)))
                tube("fir", [p, a], 0.016, moss, 3)
                orb(
                    "cloth",
                    a,
                    0.078,
                    choice(
                        [(0.72, 0.19, 0.068), (0.76, 0.68, 0.44), (0.38, 0.17, 0.55)]
                    ),
                    5,
                )
    grass()
    with path.with_name("rocks.rs").open("w") as f:
        f.write("&[\n")
        for x, z, r, h in blocks:
            f.write(f"[{x:.5f},{z:.5f},{r:.5f},{h:.5f}],\n")
        f.write("]\n")
