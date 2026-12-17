"""One triangulated surface for the landscape, collision, silhouettes and patrol sightlines."""

import struct
from math import cos, hypot, sin, tau
from pathlib import Path
from random import choice, seed
from random import uniform as rand

from grove import crown, leaf, leaf_blade, moss, rock, spring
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


def highland(x, y):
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


def width(x):
    return 2.08 + 0.38 * sin(x * 0.13) + 0.22 * sin(x * 0.47) + 0.13 * cos(x * 0.87)


# The eroded bank and bed are real terrain. Only the waterline is flat.
POOLS = [
    (x, y, rx, ry, highland(x, y) - 0.12)
    for x, y, rx, ry in [
        (300, 3, 8.7, 6.3),
        (374, -28, 6.8, 8.3),
        (532, 8, 7.8, 5.9),
        (642, -38, 9, 6.6),
    ]
]


def altitude(x, y):
    height = highland(x, y)
    road = 1 - ease(0.5, width(x) + 1, abs(y - trail(x)))
    height += (
        road
        * ease(192, 217, x)
        * (0.061 * sin(x * 0.49) + 0.047 * cos(x * 0.92) - 0.056)
    )
    for a, b, rx, ry, level in POOLS:
        if abs(x - a) > 2 * rx or abs(y - b) > 2 * ry:
            continue
        r = (
            hypot((x - a) / rx, (y - b) / ry)
            + 0.081 * sin(0.65 * x + 0.19 * y)
            + 0.069 * cos(0.82 * y - 0.62 * x)
        )
        bed = level - 0.235 + 0.43 * ease(0.24, 1.14, r)
        height = bed + (height - bed) * ease(1.05, 1.78, r)
    return height


def ground(path):
    from district import SPRING

    with path.with_name("pools.rs").open("w") as f:
        f.write("&[")
        for a, b, rx, ry, level in [SPRING, *POOLS]:
            f.write(f"[{a:.2f},{-b:.2f},{rx:.2f},{ry:.2f},{level:.6f}],")
        f.write("]")

    heights = []
    for x in range(184, 825, 2):
        heights.append([altitude(x, y) for y in range(-192, 193, 2)])
    with path.with_name("ground.bin").open("wb") as file:
        for column in heights:
            file.write(struct.pack("<193f", *column))
    cover = bytearray(321 * 193 * 2)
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

                    rut = abs(y - trail(x))
                    sand = 1 - ease(0.1, width(x) + 1.62, rut + rand(-0.48, 0.48))
                    # A shared edge must carry the same coating in both tiles.
                    index = (i * 193 + j) * 2
                    if (i == ix and i) or (j == iy and j):
                        snow, sand = (v / 255 for v in cover[index : index + 2])
                    else:
                        cover[index] = round(snow * 255)
                        cover[index + 1] = round(sand * 255)
                    c = blend(c, (0.696, 0.773, 0.855), snow)
                    c = blend(
                        c,
                        (0.321, 0.231, 0.137) if x < 471 else (0.211, 0.172, 0.143),
                        sand * (0.78 + 0.16 * cos(x * 0.83 + y * 0.66)),
                    )
                    c = blend((0.124, 0.097, 0.077), c, ease(189, 220, x))
                    k = len(v)
                    v.append(((x, y, h - 0.018), n, mul(c, rand(0.87, 1.08))))
                    if i > ix and j > iy:
                        tri.extend((k - 34, k - 1, k - 33, k - 33, k - 1, k))
    path.with_name("cover.bin").write_bytes(cover)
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


def wild_oak(variant):
    # A bent trunk forks in the lower third. Dense leaves at the ends,
    # open windows between the limbs and hanging sprays around the edge.
    group(f"@oak{variant}")
    bark = (0.139, 0.083, 0.047)
    hue = [(0.115, 0.258, 0.074), (0.45, 0.207, 0.04), (0.188, 0.301, 0.069)][variant]
    stem = [
        (0, 0, -1.7),
        (0, 0, 0.32),
        (0.13, -0.25, 2.1),
        (0.71, -0.34, 4.2),
        (0.42, 0.23, 6.6),
        (-0.21, 0.39, 9.3),
    ]
    tube("bark", stem, [1.22, 0.93, 0.67, 0.54, 0.34, 0.06], bark, 14, 0.32)
    for i in range(7):
        a = tau * i / 7
        tube(
            "bark",
            [
                radial((0, 0, -0.31), 2.42, a),
                radial((0, 0, 0.24), 1.11, a + 0.12),
                stem[2],
            ],
            [0.17, 0.43, 0.27],
            bark,
            6,
            0.22,
        )
    for i in range(12):
        a = i * 2.4 + rand(-0.31, 0.31)
        root = stem[2 + i // 4]
        span = rand(3.2, 5.6) - 0.138 * i
        elbow = radial(root, span * 0.52, a, rand(1.11, 2.67))
        tip = radial(elbow, span * 0.54, a + 0.34, rand(1.18, 2.69))
        tube(
            "bark",
            [root, elbow, radial(elbow, span * 0.23, a + 0.47, 1.04), tip],
            [0.28, 0.19, 0.114, 0.021],
            bark,
            7,
            0.14,
        )
        fork = radial(elbow, span * 0.56, a - 0.66, rand(1.4, 2.31))
        tube(
            "bark",
            [elbow, radial(elbow, 0.72, a - 0.54, 0.55), fork],
            [0.139, 0.093, 0.017],
            bark,
            5,
        )
        for q in (tip, fork):
            r = rand(1.34, 2.44)
            col = mul(hue, rand(0.71, 1.16) * (0.78 + 0.026 * i))
            group(f"@oak{variant}")
            for j in range(3):
                hub = radial(q, 0.55 * r, 2.39 * j + a, rand(-0.36, 0.63))
                rows = []
                for u, v in [
                    (0.05, -0.27),
                    (0.76, -0.19),
                    (1, 0.045),
                    (0.72, 0.296),
                    (0.08, 0.51),
                ]:
                    rows.append(
                        [
                            radial(
                                hub,
                                r * u * rand(0.68, 1.03),
                                k * tau / 8,
                                r * (v + rand(-0.126, 0.138)),
                            )
                            for k in range(8)
                        ]
                    )
                grid(
                    "canopy",
                    rows,
                    col,
                    True,
                    lambda j, k: (0.37 + 0.224 * j) * rand(0.65, 1.32),
                )
            # Keep every fork, shaded lobe and outer spray on the skyline.
            # Only the small leaves inside a crown depend on distance.
            group(f"@sprigs{variant}")
            crown(q, r * 1.41, mul(col, 1.62), 0.44)
            group(f"@oak{variant}")
            for k in range(16):
                b = rand(0, tau)
                p = radial(q, r * rand(0.9, 1.46), b, r * rand(-0.31, 0.36))
                for j in range(6):
                    d = b + 2.4 * j
                    u = radial(p, rand(0.05, 0.46), d, rand(-0.23, 0.12))
                    patch(
                        "leaves",
                        [
                            u,
                            radial(u, 0.29, d - 0.85, 0.06),
                            radial(u, 0.56, d, -0.19),
                            radial(u, 0.26, d + 0.82, 0.02),
                        ],
                        mul(col, rand(0.68, 1.83)),
                    )


def silver_fir(variant):
    group(f"@pine{variant}")
    col = [(0.025, 0.109, 0.07), (0.062, 0.166, 0.14), (0.123, 0.234, 0.179)][variant]
    bark = (0.094, 0.067, 0.057)

    def spine(f):
        return (0.36 * f * f, 0.24 * sin(f * 3.1), f * 11)

    tube(
        "bark",
        [spine(t) for t in [-0.2, 0.03, 0.35, 0.64, 1]],
        [0.58, 0.44, 0.28, 0.17, 0.018],
        bark,
        9,
        0.16,
    )
    group(f"@far-pine{variant}")
    tube("bark", [spine(-0.21), spine(0.96)], [0.48, 0.06], bark, 5)
    for tier in range(12):
        v = 0.15 + tier * 0.069
        for branch in range(8):
            a = branch * tau / 8 + tier * 2.37 + rand(-0.27, 0.27)
            base = spine(v + rand(-0.033, 0.033))
            r = (0.43 + 2.79 * (1 - v)) * rand(0.72, 1.29)
            end = radial(base, r, a, -0.17 * r + 0.17)
            group(f"@far-pine{variant}")
            centre = radial(base, r * 0.54, a, -r * 0.12)
            tip = radial(base, 0, a, 0.94)
            rows = [
                [
                    radial(centre, k * 0.34 * r, a + 1.57, -abs(k) * r * 0.23)
                    for k in (-1, 0, 1)
                ],
                [radial(tip, k * 0.19, a + 1.57) for k in (-1, 0, 1)],
            ]
            grid("needles", rows, mul(col, 0.85 + v * 0.45), False)
            patch(
                "needles", [base, rows[0][0], end, rows[0][2]], mul(col, 0.72 + v * 0.4)
            )
            group(f"@pine{variant}")
            if tier < 6:
                tube(
                    "bark",
                    [base, radial(base, r * 0.53, a, -r * 0.2), end],
                    [0.073, 0.04, 0.008],
                    bark,
                    4,
                )
            c = mul(col, rand(0.71, 1.22) * (0.75 + 0.46 * v))
            for i in range(4):
                t = i * 0.18
                p = radial(base, r * t, a, 0.17 - r * 0.24 * t)
                d = a + (-1 if i % 2 else 1) * (0.6 if i < 3 else 0.07)
                length = r * (0.66 - 0.083 * i)
                rows = []
                for f, b, h in [
                    (0, 0.08, 0),
                    (0.35, 0.38, 0.04),
                    (0.78, 0.182, -0.104),
                    (1, 0.014, 0.06),
                ]:
                    centre = radial(p, length * f, d, length * h)
                    rows.append(
                        [
                            radial(
                                centre,
                                k * b * length,
                                d + 1.57,
                                -abs(k) * b * length * 0.85,
                            )
                            for k in (-1, 0, 1)
                        ]
                    )
                grid(
                    "needles",
                    rows,
                    c,
                    False,
                    lambda j, k: rand(0.8, 1.27) * (0.76 + j * 0.16),
                )
                for j in range(3):
                    start = radial(p, length * (0.2 + 0.22 * j), d, -0.054 * length)
                    b = d + (-1 if j % 2 else 1) * 0.86
                    patch(
                        "needles",
                        [
                            start,
                            radial(start, length * 0.3, b - 0.62, -0.09),
                            radial(start, length * 0.58, b, -0.32),
                            radial(start, length * 0.23, b + 0.63, -0.17),
                        ],
                        mul(c, rand(0.54, 1.34)),
                    )
    for i in range(14):
        a = tau * i / 14
        tip = spine(1.03)
        patch(
            "needles",
            [
                spine(0.82),
                radial(tip, 0.46, a - 0.58, -1.38),
                radial(tip, 0.57, a, -1.54),
                tip,
            ],
            col,
        )


def margins():
    # Wind-bent clumps follow the path independently of the rectangular field tiles.
    for style in range(2):
        group(f"@verge{style}")
        for i in range(62):
            x = rand(-0.94, 0.94)
            y = rand(-0.94, 0.94)
            p = (x, y, -0.066)
            a = i * 2.4
            height = rand(0.18, 0.51) * max(0.31, 1 - 0.48 * abs(x * y))
            for j in range(3):
                b = a + 2.39 * j
                tip = radial(p, height * rand(0.24, 0.91), b, height * rand(0.68, 1.17))
                patch(
                    "reed",
                    [
                        radial(p, 0.044, b - 1.57),
                        radial(p, 0.044, b + 1.57),
                        tip,
                        radial(tip, 0.031, b + 0.64, -0.08),
                    ],
                    straw(style * 2),
                )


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
        # Hang the full width from a bronze rail in front of the stone ribs.
        bar = add(q, (0.34 * scale, 0, 9.0 * scale))
        end = add(bar, (0, -s * 2.94 * scale, 0))
        tube("gold", [bar, end], 0.056 * scale, bronze, 8)
        orb("gold", end, 0.108 * scale, gold, 8)
        group(f"Grove banner {x} {s}")
        rows = []
        for j in range(41):
            t = j / 40
            row = []
            for i in range(25):
                u = i / 24
                # A shallow gather at the staff opens into longer folds below.
                fold = 0.079 * sin(14 * u + 2.9 * t) + 0.036 * sin(28 * u - 5 * t)
                billow = 0.39 * sin(4.8 * t + u) + 0.68 * t + fold
                down = 5.13 * t + t**4 * (0.25 * sin(u * tau / 2) + 0.04 * cos(13 * u))
                row.append(
                    add(
                        bar,
                        mul(
                            (ease(0, 0.16, t) * billow, -s * (0.91 + 1.91 * u), -down),
                            scale,
                        ),
                    )
                )
            rows.append(row)
        # Share the seam positions so the gold hem follows the folds.
        grid(
            "banner",
            rows[:37],
            (0.48, 0.023, 0.031),
            False,
            lambda j, i: 0.86 + 0.12 * sin(i * 0.59 + j * 0.074),
        )
        grid("banner", rows[36:38], gold, False)
        grid("banner", rows[37:40], (0.27, 0.012, 0.025), False)
        grid("banner", rows[39:], gold, False)
        group("Gates of the wind")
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
        vs, ix = meshes["@wheat" + str(style), "reed"]
        for i in range(174):
            p = (rand(-2.47, 2.47), rand(-2.47, 2.47), -0.079)
            edge = 1 - 0.67 * ease(1.48, 2.52, max(abs(p[0]), abs(p[1])))
            hue = straw(style)
            for j in range(3):
                a = tau * j / 3 + rand(-0.64, 0.64)
                h = edge * rand(0.24, 0.69) * (0.62 if style == 2 else 1)
                w = rand(0.027, 0.071)
                tip = radial(p, h * 0.51, a, h)
                normal = (0.89 * cos(a), 0.89 * sin(a), 0.456)
                index = len(vs)
                for side in (-1, 1):
                    vs.append((radial(p, w, a + side * 1.57), normal, mul(hue, 0.39)))
                vs.append((tip, normal, mul(hue, 1.49)))
                ix.extend((index, index + 1, index + 2))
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


def spillway(path, x):
    # The west sill empties into the deep side of the ford, clear of the trail.
    basin, centre, _, _, level = POOLS[0]
    y = centre + 2.15
    lip = x - 3.64
    top = 28.56
    width = 1.18
    path.with_name("spillway.wgsl").write_text(
        f"const rh_lip = vec3f({lip:.3f}, {top:.3f}, {-y:.3f});\n"
        f"const rh_impact = vec3f({basin:.3f}, {level:.6f}, {-y:.3f});\n"
        f"const rh_sill = {width:.3f};\n"
    )

    # A cantilevered trough with a rolled rim and a pair of curved corbels.
    rows = []
    for dx, w, depth in [(0, width, .22), (.16, width, .38), (.9, 1.37, .7), (2.1, 1.46, 1.)]:
        rows.append([(lip + dx, y + z, top + h) for z, h in [
            (-w - .13, -depth), (w + .13, -depth), (w + .21, -.12),
            (w + .20, .35), (w, .35), (w, -.06), (-w, -.06),
            (-w, .35), (-w - .20, .35), (-w - .21, -.12)
        ]])
    grid("stone", rows, ivory)
    sill = rows[0]
    for face in [(0, 9, 2, 1), (2, 5, 4, 3), (9, 8, 7, 6), (9, 6, 5, 2)]:
        patch("stone", [sill[i] for i in face], ivory)
    tube("trim", [*sill, sill[0]], .06, gold, 8)
    for side in (-1, 1):
        p = (lip, y + side * (width + .1), top)
        tube("trim", [row[3 if side > 0 else 8] for row in rows], .07, gold, 8)
        rib = [(.15, 0, -.2), (1.28, 0, -.53), (1.54, 0, -2.37)]
        curve("stone", [add(p, d) for d in rib], .18, ivory, 8, 12)
        orb("trim", add(p, (0, 0, .35)), .15, gold, 10, z=1.6)
    return y, width + .24


def aqueduct(blocks, path):
    group("Field of strings")
    x = 305.8
    outlet, half = spillway(path, x)
    for j in range(-4, 4):
        y = 3 + j * 42 + 21
        p = (x, y, 0)
        lathe("stone", p, [(-4, 3.27), (3, 3.27), (4.2, 2.71), (6, 2.52),
                           (14, 2.32), (14.62, 2.79), (22, 2), (28, 1.94)],
              ivory, 20, flute=.09)
        blocks.append((x, -y, 3.37, 29))
        for h, r in [(4.1, 2.85), (13.7, 2.7), (14.65, 2.95), (28, 3.01)]:
            lathe("trim", p, [(h-.3, r-.16), (h, r), (h+.24, r-.14)], gold, 20)
        if abs(y-3) < 70:
            spire((x, y, 28.95), 2.39, 7.6 if abs(y-3)<26 else 4.5, open_top=True)
        for side in (-1, 1):
            t = (x+side*2.35, y, 14)
            lathe("stone",t,[(-11, .96), (0,.74),(.74,.97),(6,.38),(8,.01)],ivory,10)
            orb("window",add(t,(side*.55,0,1.51)),.42,light,8,z=2.2)

    for j in range(-3,4):
        y = 3+42*j
        p = (x,y,0)
        # A continuous barrel vault with an ivory and gold rib at each springing.
        arch = [(21*cos(i*tau/72), 12.6+13.3*sin(i*tau/72)) for i in range(37)]
        grid("stone", [[add(p,(dx,span,h+offset)) for dx,offset in
                       [(-2.16,28-h),(-2.16,0),(2.16,0),(2.16,28-h)]]
                       for span,h in arch],ivory)
        for sign in (-1,1):
            for dz, r, mat, shade in [(0,.46,"stone",ivory),(.51,.16,"trim",gold),
                                       (-.36,.14,"trim",bronze)]:
                tube(mat, [add(p,(sign*2.18,b,h+dz)) for b,h in arch],r,shade,7)
            for h,r,shade in [(27.3,.28,slate),(28.1,.42,ivory),(28.72,.16,gold)]:
                edges = [(-21, 21)]
                if j == 0 and sign == -1 and h > 28:
                    edges = [(-21, outlet - y - half), (outlet - y + half, 21)]
                for edge in edges:
                    tube("stone", [add(p, (sign*2.16, k, h)) for k in edge], r, shade, 7)
            for side in (-1,1):
                for i in range(4):
                    b=side*(11.2+2.28*i)
                    h=13.7+13.3*max(0,1-(b/21)**2)**.5
                    lathe("trim",add(p,(sign*2.16,b,0)),[(h,.08),((h+27)/2,.32),(27.3,.05)],gold,6)
            orb("trim",add(p,(sign*2.25,0,26.9)),.79,gold,8,z=1.6)
            orb("window",add(p,(sign*2.67,0,26.9)),.53,light,8,z=1.52)
    for s in (-1,1):
        curve("trim",[(x,3+21*s,35),(x,3+7*s,29),(x,3,33)],
              .24,gold,8,18)


def herons():
    white, grey = (0.94, 0.96, 0.91), (0.50, 0.66, 0.72)
    ink, ochre = (0.051, 0.096, 0.14), (0.97, 0.54, 0.095)
    group("@heron")
    orb("plume", (0, 0, 0), .144, white, 14, 2.26, 1, 1.571)
    tube("plume", [(-.48,0,.025), (-.22,0,.031), (.14,0,.05)],
         [.023,.114,.101], grey, 9)
    tube("plume", [(.18,0,0),(.30,0,.098),(.30,0,.16),(.23,0,.26),
                   (.225,0,.32),(.26,0,.375),(.36,0,.385)],
         [.134,.072,.062,.047,.046,.048,.048], white, 10)
    orb("plume", (.37,0,.385), .072, white, 12, 1.57, 1., 1.57)
    tube("plume", [(.418,0,.385),(.696,0,.37)], [.035,.001], ochre, 7)
    for s in (-1, 1):
        tube("plume", [(.40,s*.058,.409),(.302,s*.053,.419),(.10,s*.018,.366)],
             [.016,.021,.001], ink, 5)
        orb("plume", (.397,s*.063,.41), .012, ochre, 7)
    group("@shanks")
    for s in (-1,1):
        tube("plume", [(0,s*.044,0),(-.072,s*.052,-.212),(.014,s*.06,-.55),
                       (.127,s*.062,-.558)], [.021,.012,.009,.002], ink, 5)
    for s, tag in [(-1,"L"),(1,"R")]:
        group("@wing"+tag)
        grid("plume", [[(x,-s*z,y) for x,y in row] for z,row in [
            (0., [(.11,0),(.04,.053),(-.32,.004)]),
            (.23,[(.156,.022),(.056,.067),(-.349,-.036)]),
            (.492,[(.133,0),(.041,.032),(-.263,-.05)])]],white,False)
        for j in range(8):
            z=.03+.054*j
            tube("plume",[(.053,-s*z,.038),(-.295,-s*(z+.07),-.01),
                          (-.39+.10*z,-s*(z+.095),-.043)],
                 [.024,.036,.004],white if j%2 else (.79,.87,.90),6)
        group("@pinion"+tag)
        for j in range(10):
            a=j/9
            reach=.58-.42*a**1.6
            tube("plume",[(.112-.34*a,0,.01),(.043-.30*a,-s*reach*.52,.012),
                          (-.003-.37*a,-s*reach*.86,-.015),
                          (-.04-.37*a,-s*reach,-.04-.035*a)],
                 [.053,.056,.037,.005],white if j<6 else grey,6)


def build(file):
    seed(95732)
    path = Path(file)
    ground(path)
    blocks = []
    trees = []

    def plant(x, y, h, pine=False):
        if any(hypot((x - a) / rx, (y - b) / ry) < 1.07 for a, b, rx, ry, _ in POOLS):
            return
        scale = h / 11
        variant = 2 if altitude(x, y) > 43 else choice([0, 0, 1, 2])
        trees.append(
            (
                f"@pine{variant}" if pine else f"@oak{variant}",
                x,
                -y,
                scale,
                rand(0, tau),
            )
        )
        blocks.append((x, -y, (0.46 if pine else 0.81) * scale, 0.86 * h))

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
            if j < 10 and x < 422:
                plant(x, y, rand(8, 15))
            elif j < 23 and x > 403:
                plant(x, y, rand(6, 15), True)
            else:
                r = rand(0.77, 3.66)
                h = r * rand(0.68, 1.74)
                # A tilted seam with broken edges instead of a flat cap.
                shade = mul(slate, 0.91 + 0.22 * sin(x * 0.52))
                for j in range(3):
                    a = x * 1.76 + 2.39 * j
                    base = radial(p, r * 0.35, a, -0.57 * r)
                    k = 1 - 0.17 * j
                    rows = []
                    for f, w in [
                        (0, 1.12),
                        (0.45, 1.0),
                        (0.78, 0.87),
                        (1.0, 0.51),
                        (1.04, 0.01),
                    ]:
                        centre = radial(base, f * 0.31 * r, a, k * f * (h + 0.51 * r))
                        row = [
                            radial(
                                centre,
                                r * w * (0.72 + 0.11 * sin(i * 7.42 + x)),
                                i * tau / 8,
                                0.18 * r * sin(i * 3.85 + y),
                            )
                            for i in range(8)
                        ]
                        rows.append(row)
                    grid(
                        "rock",
                        rows,
                        shade,
                        True,
                        lambda j, i: 0.57 + 0.127 * j + 0.14 * cos(i * 4.8),
                    )
                    if x < 425 and j == 0:
                        grid(
                            "moss",
                            [[add(v, (0, 0, 0.045)) for v in row] for row in rows[-2:]],
                            moss,
                        )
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
                    plant(a, b, rand(4.0, 12.0), True)
    # Pale flowers in the lee of each standing stone, and small beacons
    # to pick out the road through the snow.
    for j in range(24):
        x = 212 + j * 21
        y = trail(x) + (-1 if j % 2 else 1) * 5.5
        if abs(y) < 3.8 or abs(x - 644) < 9 or abs(x - 300) < 13:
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
    seed(722)
    for x, y in [
        (217, 11),
        (224, 15),
        (239, -13),
        (270, 21),
        (282, -15),
        (297, 11),
        (303, 13),
        (311, 16),
        (316, -19),
        (352, 14),
        (367, -38),
        (381, -26),
        (409, -14),
        (426, 13),
        (461, -12),
        (519, 17),
        (542, -10),
        (607, 13),
    ]:
        plant(x, y, rand(9, 15), x > 407)
    # Shore grasses, fractured slate and low rushes mark the high-water line.
    group("Grove pools")
    for x, y, rx, ry, level in POOLS:
        for i in range(66):
            a = rand(0, tau)
            f = rand(0.76, 1.34)
            u, v = x + rx * cos(a) * f, y + ry * sin(a) * f
            p = (u, v, altitude(u, v) - 0.04)
            if abs(v) < 1.85 or abs(v - trail(u)) < 1.6:
                continue
            if i % 4 == 0:
                r = rand(0.16, 0.76)
                rock(
                    add(p, (0, 0, -0.21 * r)),
                    r,
                    r * rand(0.52, 1.13),
                    rand(0.59, 1.29),
                    choice([slate, (0.19, 0.15, 0.113)]),
                    7,
                )
            else:
                for j in range(8):
                    leaf_blade(
                        p,
                        j * 2.39,
                        rand(0.19, 0.62),
                        0.068,
                        rand(0.26, 0.86),
                        choice([moss, leaf, (0.37, 0.34, 0.079)]),
                        mat="fir",
                        droop=0.13,
                    )
    for i in range(1230):
        x = rand(203, 749)
        y = trail(x) + choice([-1, 1]) * rand(0.38, 1.82) * width(x)
        group(f"Grove roadside {int(x // 62)}")
        p = (x, y, altitude(x, y) - 0.032)
        r = rand(0.04, 0.27)
        shade = mul(
            choice([slate, (0.28, 0.19, 0.107), (0.24, 0.263, 0.189)]), rand(0.62, 1.22)
        )
        orb("rock", p, r, shade, 5, 0.72, rand(0.28, 0.65), rand(0, tau))
        if abs(y - trail(x)) > width(x) and i % 3 == 0:
            for j in range(7):
                leaf_blade(
                    p,
                    j * 2.39,
                    rand(0.16, 0.53),
                    0.074,
                    rand(0.11, 0.42),
                    choice([moss, leaf, (0.42, 0.34, 0.096)]),
                    mat="fir",
                )
    with path.with_name("trees.rs").open("w") as f:
        f.write("&[")
        for name, x, z, scale, angle in trees:
            extra = f"@sprigs{name[-1]}" if name.startswith("@oak") else f"@far-{name[1:]}"
            f.write(
                f'("{name}","{extra}",[{x:.4f},{z:.4f},{scale:.5f},{angle:.5f}]),\n'
            )
        f.write("]")
    for j in range(3):
        wild_oak(j)
        silver_fir(j)
    margins()
    group("@spray")
    orb("droplet", (0, 0, 0), 1, (0.62, 0.83, 0.93), 6)
    aqueduct(blocks, path)
    herons()
    grass()
    # Individual groups pivot around a buried crown at close range.
    group("@tuft")
    for j in range(11):
        a = j * 2.4
        reach = rand(0.12, 0.29)
        root = radial((0, 0, -0.035), 0.045, a)
        tip = radial(root, reach, a, rand(0.36, 0.66))
        waist = add(mul(add(root, tip), 0.5), (0, 0, 0.062))
        dye = straw(0)
        grid("reed", [[radial(p, w, a + side * 1.57) for side in (-1, 1)]
                      for p, w in [(root, 0.032), (waist, 0.024), (tip, 0.002)]],
             dye, False)
        if j % 4 == 1:
            tube("reed", [tip, radial(tip, .046, a, .094)], .016, (.91,.69,.24), 4)
    with path.with_name("rocks.rs").open("w") as f:
        f.write("&[\n")
        for x, z, r, h in blocks:
            f.write(f"[{x:.5f},{z:.5f},{r:.5f},{h:.5f}],\n")
        f.write("]\n")
