"""Crater lake and the split crown. Metres, Z up, the mountain road faces +X."""

from math import cos, hypot, pi, sin, tau
from random import choice, seed
from random import uniform as rand

import mesh
from grove import crown, leaf_blade, rock
from mesh import add, curve, grid, group, lathe, mul, orb, patch, radial, ring, tube

LAKE = (900, 0, 124, 111, 50.0)
basalt = (0.061, 0.086, 0.084)
mortar = (0.028, 0.045, 0.045)
bronze = (0.52, 0.244, 0.063)
jade = (0.029, 0.365, 0.255)
fire = (1, 0.56, 0.14)
wood = (0.173, 0.078, 0.042)
leaf = (0.025, 0.232, 0.093)


def ramp(a, b, x):
    t = min(1, max(0, (x - a) / (b - a)))
    return t * t * (3 - 2 * t)


def height(x, y, old):
    r = hypot((x - 900) / 118, y / 102)
    shore = r + 0.042 * sin(x * 0.21 + y * 0.17) + 0.019 * cos(y * 0.36)
    h = 49.72 + 0.064 * sin(x * 0.32) * cos(y * 0.44) + 0.12 * sin(y * 0.16) ** 2
    h += ramp(0.72, 0.97, shore) * 1.6 + ramp(0.92, 1.53, r) * 36
    h += ramp(0.86, 1.5, r) * (4 * sin(x * 0.18) + 6 * cos(y * 0.107))
    h = max(h, 49.71 + 16 * ramp(829, 776, x))
    wall = ramp(5, 18, abs(y)) * ramp(799, 775, x)
    h += wall * (13 + 5 * sin(x * 0.68) + 6 * cos(y * 0.22))
    h = max(h, islands(x, y))
    h = max(h, 49.74 + min(15.6, max(0, 30 - max(abs(x - 920), abs(y))) * 0.65))
    return old + (h - old) * ramp(744, 764, x)


def tint(x, y, h):
    m = 0.8 + 0.24 * cos(x * 0.33 + y * 0.65)
    if h < 50.04:
        return mul((0.046, 0.18, 0.142), m)
    if abs(y) < 4 and x < 840:
        return mul((0.194, 0.118, 0.074), m)
    return mul(
        basalt if h > 57 or x > 889 and abs(y) < 30 else (0.062, 0.131, 0.066), m
    )


def bed(x, y, h):
    # The walkable height includes the bridge deck and interpolates stair treads.
    if 838 <= x <= 892 and abs(y - 44) <= 6:
        return min(h, 49.70)
    if 890 <= x <= 914 and abs(y) <= 4:
        return h - 0.31
    return h


def block(x, y, z, w, d, h, c=basalt, mat="basalt"):
    # Bevelled courses, with the mortar side shaded.
    rows = []
    lip = min(0.068, w * 0.082, d * 0.082, h * 0.18)
    for up, inset in [(0, lip), (lip, 0), (h - lip, 0), (h, lip)]:
        a = w * 0.5 - inset
        b = d * 0.5 - inset
        r = min(0.15, min(a, b) * 0.14)
        rows.append(
            [
                (x + i, y + j, z + up)
                for i, j in [
                    (a - r, b),
                    (-a + r, b),
                    (-a, b - r),
                    (-a, -b + r),
                    (-a + r, -b),
                    (a - r, -b),
                    (a, -b + r),
                    (a, b - r),
                ]
            ]
        )
    grid(mat, rows, c, True, lambda j, i: [0.38, 0.67, 0.91, 1.17][j])
    vertices, indices = mesh.meshes[(mesh.part, mat)]
    for face, direction in [(rows[-1], 1), (reversed(rows[0]), -1)]:
        base = len(vertices)
        vertices.extend((p, (0, 0, direction), c) for p in face)
        for k in range(1, 7):
            indices.extend((base, base + k, base + k + 1))


def lamp(x, y, z, s=1):
    lathe(
        "gold",
        (x, y, z),
        [
            (0, 0.36 * s),
            (0.16 * s, 0.25 * s),
            (1 * s, 0.12 * s),
            (1.2 * s, 0.42 * s),
            (1.26 * s, 0.41 * s),
        ],
        bronze,
        8,
    )

    def at(r, a, h):
        return radial((x, y, z), r * s, a, h * s)

    for h, r in [(0.19, 0.254), (0.81, 0.171), (1.2, 0.405), (1.67, 0.24)]:
        ring("gold", at(0, 0, h), r * s, 0.034 * s, bronze, 12)
    for j in range(6):
        a = j * tau / 6
        tube(
            "gold",
            [at(0.4, a, 1.22), at(0.256, a, 1.62), at(0.086, a, 1.91)],
            [0.044 * s, 0.031 * s, 0.014 * s],
            bronze,
            5,
        )
    lathe(
        "window",
        (x, y, z),
        [
            (h * s, r * s)
            for h, r in [(1.26, 0.15), (1.39, 0.219), (1.59, 0.131), (1.83, 0.009)]
        ],
        fire,
        9,
    )
    orb("trim", at(0, 0, 0.68), 0.183 * s, jade, 10, 1, 1.42)


def frond(p, s):
    for j in range(12):
        a = j * 2.4
        length = s * rand(0.62, 1.38)
        leaf_blade(
            p,
            a,
            length,
            0.164 * length,
            rand(0.1, 1) * length,
            mul(leaf, rand(0.42, 1.67)),
            droop=0.27 * s,
        )
    if rand(0, 1) < 0.34:
        for i in range(7):
            leaf_blade(
                add(p, (0, 0, 0.49 * s)),
                i * 2.4,
                s * 0.21,
                s * 0.072,
                s * rand(0.29, 0.64),
                choice([(0.88, 0.126, 0.024), (0.87, 0.41, 0.06)]),
            )


def cluster(p, r, big):
    for i in range(7 if big else 4):
        a = 2.4 * i
        q = radial(p, r * rand(0.13, 0.74), a, r * rand(-0.16, 0.22))
        k = r * rand(0.39, 0.65)
        col = mul(
            choice([leaf, (0.109, 0.259, 0.053), (0.03, 0.154, 0.07)]), rand(0.71, 1.26)
        )
        rows = []
        for f, z in [
            (0.02, -0.31),
            (0.79, -0.19),
            (1, 0.02),
            (0.68, 0.27),
            (0.02, 0.38),
        ]:
            rows.append(
                [
                    radial(
                        q,
                        k * f * rand(0.78, 1.21),
                        j * tau / 10,
                        k * (z + rand(-0.092, 0.092)),
                    )
                    for j in range(10)
                ]
            )
        grid(
            "canopy", rows, col, True, lambda j, i: (0.34 + j * 0.22) * rand(0.82, 1.2)
        )
        crown(q, k * 1.04, col, 0.34 if big else 0.16)
        for b in range(35 if big else 22):
            a = b * 2.4
            tip = radial(q, k * rand(0.84, 1.09), a, k * rand(-0.16, 0.19))
            for j in range(4):
                # The crown beneath this fringe casts its shadow. Keep only the silhouette here.
                angle = a + j * 1.6
                length = k * rand(0.18, 0.37)
                dz = k * rand(-0.21, 0.16)
                mid = radial(tip, length * 0.48, angle, dz * 0.55 + k * 0.045)
                patch(
                    "fronds",
                    [
                        tip,
                        radial(mid, k * 0.079, angle - pi / 2),
                        radial(tip, length, angle, dz),
                        radial(mid, k * 0.079, angle + pi / 2),
                    ],
                    mul(col, rand(0.57, 1.6)),
                )
        if i % 2 == 0:
            end = radial(q, k * 0.74, a)
            for v in range(3):
                u = radial(end, 0.34 * v, a + 1)
                tube(
                    "bark",
                    [
                        u,
                        add(u, (0.21, -0.19, -k * 0.68)),
                        add(u, (0.06, -0.09, -k * rand(0.91, 2.1))),
                    ],
                    [0.051, 0.038, 0.009],
                    (0.054, 0.102, 0.038),
                    4,
                )


def mangrove(x, y, z, s, big=False):
    p = (x, y, z)

    def at(a, b, c):
        return add(p, mul((a, b, c), s))

    stem = [
        p,
        at(-0.63, 0.32, 3),
        at(0.37, 1.03, 5),
        at(0.78, -0.31, 7),
        at(-0.41, -0.92, 10),
    ]
    limb(stem, [s * t for t in (1.51, 1.22, 1.01, 0.83, 0.36)], wood, 16, 0.21)
    for j in range(10):
        a = j * tau / 10 + 0.25
        w = rand(4.5, 7.3) * s
        if big and abs(sin(a)) < 0.25:
            continue
        # Frame the last flight without sending an arch through its camera.
        if big and cos(a) < -0.8:
            a = pi + (0.66 if a > pi else -0.66)
        q = radial(p, w, a, -(15.9 if big else 1.0))
        path = [
            stem[2],
            radial(p, 1.9 * s, a + 0.32, 2.9 * s),
            radial(p, w * 0.54, a + 0.13, s * (0.42 if big else 2.3)),
            radial(q, -0.22 * w, a, 6 if big else 1.8 * s),
            q,
        ]
        limb(
            path,
            [k * s for k in (0.59, 0.57, 0.45, 0.32, 0.115)],
            mul(wood, rand(0.64, 1.24)),
            10,
            0.22,
        )
        curve(
            "bark",
            [
                path[1],
                radial(path[2], 1.6 * s, a + 1, 1.4 * s),
                radial(q, s * 1.2, a + 1),
            ],
            0.135 * s,
            wood,
        )
    for j in range(10 if big else 6):
        a = j * 2.4
        r = rand(4.5, 8.2) * s
        tip = radial(p, r, a, (11.5 - r / s * 0.39 + rand(-1, 1)) * s)
        path = [
            stem[2 + j % 2],
            radial(stem[3], 2 * s, a + 0.37, 0.03 * s),
            radial(tip, -0.41 * r, a, -0.9 * s),
            tip,
        ]
        limb(path, [s * t for t in (0.59, 0.44, 0.27, 0.11)], wood, 10, 0.17)
        cluster(tip, s * rand(2.9, 4.7), big)
    cluster(stem[-1], 5 * s, big)


def root_cover(blocks, x, y, size):
    # The low root fan catches a mount. Only the trunk blocks sight above it.
    blocks.append((x, -y, 1.5 * size, 12 * size))
    blocks.append((x, -y, min(5.3, 4.55 * size), 1.27 * size))


def temple():
    for i in range(6):
        w = 60 - 8 * i
        z = 49.57 + 2.6 * i
        for side in (-1, 1):
            for u, dz, dh, dye, mat in [
                (0, 0, 2.62, basalt, "stone"),
                (0.43, 2.19, 0.32, (0.136, 0.174, 0.149), "stone"),
                (0.19, 2.04, 0.12, bronze, "gold"),
            ]:
                block(
                    920,
                    side * (w / 4 + 1.99),
                    z + dz,
                    w + 2 * u,
                    w * 0.5 - 3.98 + u,
                    dh,
                    dye,
                    mat,
                )
        block(922, 0, z, w - 4, 8.00, 2.62, basalt)
        for side in (-1, 1):
            for j in range(5, int(w * 0.5), 3):
                block(
                    920 - w * 0.5 - 0.24,
                    side * (j + 0.21),
                    z,
                    0.63,
                    2.81,
                    2.06,
                    mul(basalt, rand(0.66, 1.23)),
                )
            for j in range(5):
                frond(
                    (920 - w / 2 + rand(0.4, 2.8), side * rand(4, w * 0.51), z + 2.53),
                    rand(0.48, 1.27),
                )
    for i in range(60):
        h = 49.74 + (i + 1) * 0.26
        block(890.2 + i * 0.4, 0, h - 0.51, 0.414, 7.96, 0.49, (0.211, 0.154, 0.098))
        for side in (-1, 1):
            block(
                890.2 + i * 0.4, side * 3.38, h - 0.66, 0.41, 0.65, 1.0, bronze, "trim"
            )
            if i % 10 == 0:
                lamp(890.2 + i * 0.4, side * 3.38, h + 0.33, 0.74)
    mangrove(924, 0, 65.3, 4.27, True)
    # The last bell hangs before a sun disk split by the trunk.
    for r, width, colour in [
        (2.5, 0.15, bronze),
        (2.1, 0.075, jade),
        (0.88, 0.18, bronze),
    ]:
        path = [
            (916.1, r * sin(i * tau / 48), 68.3 + r * cos(i * tau / 48))
            for i in range(49)
        ]
        tube("gold", path, width, colour, 9)
    for i in range(16):
        a = tau * i / 16
        b = 1.77 if i % 2 else 2.26
        tube(
            "trim",
            [(916.1, r * sin(a), 68.3 + r * cos(a)) for r in (0.81, 1.22, b)],
            [0.045, 0.21, 0.012],
            bronze,
            6,
        )
    orb("gold", (916.0, 0, 68.3), 0.65, jade, 16)
    for side in (-1, 1):
        block(915, side * 3.22, 65.1, 1.1, 1.1, 0.72)
        lamp(915, side * 3.22, 65.81, 1.3)


roofs = []


def ceiling(x, y, z, w, d, h):
    roofs.append((x, -y, z, w / 2, d / 2, h))
    block(x, y, z, w, d, h)


def build(blocks, altitude):
    roofs.clear()
    seed(16376)
    group("Vhar summit")
    temple()
    blocks.append((924, 0, 8.75, 45))
    # Face stones enclose the climb. Leave the stair and the summit landing open.
    for i in range(-28, 29, 2):
        for side in (-1, 1):
            blocks.append((920 + i, side * 29, 1.12, 2.7))
        blocks.append((949, i, 1.12, 2.7))
        if abs(i) >= 4:
            blocks.append((891, i, 1.12, 2.7))
    for x in range(893, 913, 2):
        for side in (-1, 1):
            blocks.append((x, side * 4.32, 1.1, 2.2))
    for x in (888.44, 900.44):
        for side in (-1, 1):
            blocks.append((x, side * 4.85, 0.94, 3.8))
    group("Vhar pass")
    for side in [-1, 1]:
        for j in range(14):
            a = 750 + j * 3
            b = side * rand(7.6, 9)
            h = altitude(a, 0)
            rock((a, b, h - 3), rand(2.6, 4.2), rand(8, 21), 1, basalt)
            frond((a, b * 0.68, altitude(a, b * 0.68)), rand(1.1, 2.16))
            if j % 4 == 3:
                lamp(a, side * 3.4, h)
        for j in range(35):
            x = 791 + rand(0, 43)
            y = side * rand(3.9, 10.0)
            frond((x, y, altitude(x, y) - 0.1), rand(0.7, 2.36))
        for j in range(4):
            x = 818 + 21 * j + rand(-4, 4)
            y = side * rand(17, 29)
            size = rand(0.87, 1.49)
            if side < 0 and j == 2:
                x, y = 848, -21
            if side < 0 and j == 3:
                x, y = 885, -32
            mangrove(x, y, altitude(x, y), size)
            root_cover(blocks, x, y, size)
    for j in range(26):
        a = j * tau / 26
        x, y = 904 + 117 * cos(a), 109 * sin(a)
        if x < 817 and abs(y) < 38:
            continue
        radius = rand(13, 23)
        rock((x, y, 46), radius, rand(27, 65), 1, basalt)
        blocks.append((x, -y, radius * 0.86, 32))
        cluster((x, y, rand(73, 85)), 12, False)
    settlement(blocks, altitude)
    furnishings(blocks, altitude)
    masonry()
    lodges()
    banks(blocks, altitude)
    reliefs()
    group("@bell")
    lathe(
        "gold",
        (0, 0, 0),
        [
            (-0.41, 0.4),
            (-0.36, 0.41),
            (-0.32, 0.34),
            (0.14, 0.28),
            (0.28, 0.19),
            (0.31, 0.03),
        ],
        bronze,
        16,
        flute=0.14,
    )
    orb("bud", (0, 0, -0.43), 0.126, jade, 10)
    for j in range(8):
        orb("bud", radial((0, 0, -0.08), 0.324, j * tau / 8), 0.062, jade, 8, 1, 1.59)
    ring("gold", (0, 0, -0.24), 0.354, 0.029, bronze)


def serpent(x, y):
    # Swept neck with a flared hood, a ribbed throat and a broken diadem.
    p = (x, y, 50)
    for i in range(4):
        block(x, y, 48 + i * 2, 22 - i * 2, 22 - i * 2, 2.1, basalt)
    path = [
        p,
        add(p, (6, 0, 9)),
        add(p, (8, 0, 19)),
        add(p, (6, 0, 30)),
        add(p, (2, 0, 39)),
        add(p, (-2, 0, 44)),
    ]
    stone = (0.114, 0.137, 0.116)
    tube("stone", path, [8, 7.3, 5.6, 5.2, 5.3, 4.7], stone, 22, 0.083)
    for j in range(15):
        u = j / 14
        o = (x + 2.2 - 6 * u * u, y, 67 + j * 1.72)
        curve(
            "trim",
            [add(o, (0.9, -4, 0)), add(o, (-2.6, 0, -1.7)), add(o, (0.9, 4, 0))],
            0.32,
            bronze if j % 4 == 0 else mortar,
        )
    for side in (-1, 1):
        hood = [
            add(p, (a, side * b, c))
            for a, b, c in [
                (8, 2, 16),
                (7, 5, 21),
                (5, 9, 29),
                (4, 11, 38),
                (2, 9, 44),
                (0, 4, 47),
                (-1, 0, 47),
            ]
        ]
        tube("rock", hood, [2, 3, 4.6, 4.7, 4.4, 3.8, 2], stone, 14, 0.12)
        tube("gold", [add(v, (-2, side * 3, 0.5)) for v in hood], 0.52, bronze, 9)
        for j in range(6):
            q = add(p, (2.7 - j * 0.61, side * (3.25 + j * 0.52), 26 + j * 3))
            curve(
                "trim",
                [q, add(q, (-1, side * 4, 3)), add(q, (0.5, side * 6, 2))],
                0.38,
                bronze,
            )
    orb("stone", (x - 4, y, 94), 6.42, stone, 22, 1.14, 0.86)
    orb("stone", (x - 9, y, 93), 5.78, stone, 20, 1.04, 0.59)
    orb("rock", (x - 9, y, 89.6), 5.46, (0.012, 0.013, 0.012), 20, 1, 0.54)
    orb("stone", (x - 8.3, y, 86.8), 5.6, stone, 20, 0.96, 0.32)
    for side in (-1, 1):
        orb("gold", (x - 9.78, y + side * 4.52, 95.02), 1.68, bronze, 12, 0.71, 0.87)
        orb("window", (x - 10.61, y + side * 4.85, 95), 1.12, fire, 12, 0.86, 0.61)
        orb("rock", (x - 14.14, y + side * 1.92, 93.31), 0.69, mortar)
        tube(
            "trim",
            [
                (x - 13, y + side * 3.47, 91.74),
                (x - 13.71, y + side * 3.22, 89.24),
                (x - 13.3, y + side * 3.14, 87.56),
            ],
            [0.82, 0.48, 0.054],
            (0.66, 0.59, 0.35),
            10,
        )
        tube(
            "gold",
            [
                (x - 11, y + side * 3, 96),
                (x - 6, y + side * 6, 99),
                (x + 1, y + side * 7.2, 102.8),
            ],
            [0.57, 1.01, 0.07],
            bronze,
            8,
        )
    for i in range(25):
        a = tau * i / 25
        frond(radial((x, y, 55.8), rand(5, 9), a), rand(1.7, 3.3))


def terrace(x, y):
    return max(abs(x - 904) - 9, abs(y - 44) - 7)


def deck(x):
    return (
        49.72
        + 2.33 * ramp(834, 850, x)
        + 0.36 * sin((x - 850) * pi / 42) * ramp(834, 850, x) * ramp(896, 892, x)
    )


def islands(x, y):
    h = 49.55
    h = max(h, 49.68 + 2.37 * ramp(5, 0, terrace(x, y)))
    h = max(
        h,
        49.56
        + (deck(x) - 49.56)
        * ramp(5, 1.81, abs(y - 44))
        * ramp(834, 838, x)
        * ramp(900, 895, x),
    )
    h = max(h, 49.62 + 6.38 * ramp(18, 5, hypot(x - 866, y + 38)))
    h = max(h, 49.55 + 3.46 * ramp(21, 10, hypot(x - 933, y + 56)))
    # Broken crescent of exposed volcanic rock flanking the wet court.
    for side in (-1, 1):
        h = max(h, 49.63 + 1.23 * ramp(11, 5, hypot(x - 873, y - side * 18)))
        h = max(h, 49.54 + 0.81 * ramp(8, 3, hypot(x - 845, y - side * 16)))
    return h


def settlement(blocks, altitude):
    seed(242)

    def solid(x, y, r, h):
        blocks.append((x, -y, r, h))

    def pier(x, y, z, h, r=0.69):
        solid(x, y, r, h)
        block(x, y, z - 1, r * 1.72, r * 1.72, h + 1)
        for dz, m, c in [
            (0, 2.35, basalt),
            (0.5, 2.08, bronze),
            (h - 0.9, 2, bronze),
            (h - 0.45, 2.42, basalt),
        ]:
            block(x, y, z + dz, r * m, r * m, 0.32, c, "trim")
        for j in range(3):
            a = z + h - 0.92 - j * 0.54
            tube(
                "gold",
                [
                    (x - r * 0.884, y - r * 0.61, a),
                    (x - r * 0.884, y, a - 0.38),
                    (x - r * 0.884, y + r * 0.61, a),
                ],
                0.052,
                bronze,
                5,
            )

    def gate(x, y, z, h, w):
        for side in (-1, 1):
            pier(x, y + side * w, z, h)
        ceiling(x, y, z + h, 1.92, w * 2 + 2, 0.65)
        block(x, y, z + h + 0.65, 2.25, w * 2 + 2.6, 0.18, bronze, "trim")
        orb("gold", (x - 1.11, y, z + h + 0.26), 0.74, bronze, 10, 1, 0.87)
        orb("trim", (x - 1.66, y, z + h + 0.26), 0.39, jade, 10)
        for i in range(5):
            frond((x, y + rand(-w, w), z + h + 0.79), rand(0.43, 1.46))

    group("Vhar hood")
    serpent(892, 62)
    solid(892, 62, 8.6, 48)
    for edge in (-1, 1):
        for i in range(-10, 11, 2):
            solid(892 + i, 62 + edge * 10, 1.22, 2.4)
            solid(892 + edge * 10, 62 + i, 1.22, 2.4)
    for x, y, h in [(878, -76, 33), (950, 75, 39), (979, -21, 27)]:
        for j in range(-2, 3):
            solid(x + 8 + j % 2, y + j * 6, 7.65, h)
            block(x + 8 + j % 2, y + j * 6, 45, 15, 6.6, h + 4.8 - abs(j) * 0.39)
            cluster((x + 5, y + j * 6, 50 + h), 5, False)
    group("Vhar court")
    for x, y, z, h, w in [
        (849, 12, 48, 3.8, 3.1),
        (859, -12, 47, 3.4, 2.6),
        (882, -22, 48, 5, 3.7),
        (951, 34, 47, 4, 3),
        (834, -35, 49, 6, 3.3),
        (827, 36, 49, 5, 3.4),
    ]:
        if z + h < 52:
            for j in range(-8, 9):
                u = y + j * w / 8
                tube("trim", [(x, u, 49.33), (x, u, z + h + 0.12)], 0.067, bronze, 6)
                if j % 2 == 0:
                    solid(x, u, 0.93, z + h - 48.8)
        else:
            h = max(h, altitude(x, y) + 4.65 - z)
        gate(x, y, z, h, w)
    for s in (-1, 1):
        for x in (829, 840, 853, 866, 879, 888):
            y = s * (6.9 + rand(-1, 1))
            z = altitude(x, y)
            length = rand(1, 2.7)
            pier(x, y, z - 0.19, length, 0.57)
            lamp(x, y, z - 0.19 + length, 0.81)
            for j in range(7):
                a = j * 2.4
                q = radial((x, y, z - 0.4), rand(0.51, 1.3), a)
                rock(q, 0.62, 0.48, 1, basalt, 7)
                frond(add(q, (0, 0, 0.4)), rand(0.33, 1.14))
        for j in range(10):
            x = 868 + 2 * j
            y = s * 11
            if j % 3 == 0:
                lamp(x, y, 50.14)
            block(x, y, 49.45, 1.93, 2.1, 0.69, basalt)
        # A root arch beside the stair, clear of the charge lane.
        for j in range(3):
            limb(
                [
                    (896, 16 * s, 55),
                    (892, 11 * s, 60 + j),
                    (885, 9 * s, 59 + j),
                    (878, s * (12 + j), 54),
                    (872, s * (15 + j), 49.8),
                ],
                [1.76, 1.56, 1.15, 0.85, 0.39],
                wood,
                12,
                0.24,
            )
    for j in range(24):
        x = 831 + j * 2.48
        for i in range(-2, 3):
            if rand(0, 1) < 0.25:
                continue
            y = i * 1.79
            z = min(49.935, altitude(x, y) + 0.051)
            block(
                x,
                y,
                z - 0.19,
                2.42,
                1.71,
                0.19,
                choice([basalt, (0.122, 0.141, 0.129)]),
            )
    group("Vhar galleries")
    # Split a living root lengthwise into a raised walk to the vaulted bell house.
    for side in (-1, 1):
        path = [(x, 44 + side * 1.35, deck(x) - 0.54) for x in range(836, 899, 2)]
        tube("bark", path, 0.57, wood, 12, 0.15)
        for i in range(15):
            x = 838 + i * 4
            y = 44 + side * 1.71
            z = deck(x)
            tube("bark", [(x, y, 49.12), (x, y, z + 1.09)], 0.116, wood, 7)
            ring("gold", (x, y, z + 0.86), 0.128, 0.045, bronze, 9)
            if i % 4 == 1:
                orb("window", (x, y, z + 1.12), 0.144, fire, 8)
            if i < 14:
                curve(
                    "bark",
                    [
                        (x, y, z + 0.93),
                        (x + 2, y, z + 0.42),
                        (x + 4, y, deck(x + 4) + 0.94),
                    ],
                    0.039,
                    bronze,
                )
    for j in range(120):
        x = 836 + 0.5 * j
        block(
            x,
            44,
            deck(x) - 0.136,
            0.473,
            rand(3.43, 3.7),
            0.153,
            mul(wood, rand(0.71, 1.31)),
            "bark",
        )
    for x in (896, 904, 912):
        gate(x, 44, 52, 6, 4.75)
    for i in range(8):
        x = 897 + 2 * i
        ceiling(x, 44, 58.74, 1.99, 13, 0.46)
        for j in range(5):
            block(x, 40 + j * 2, 51.81, 1.96, 1.96, 0.28, (0.109, 0.121, 0.11))
        if i not in (2, 3):
            pier(x, 49, 51.9, 6.7, 0.76)
    for side in (-1, 1):
        for x in (898, 910):
            lamp(x, 44 + side * 3, 52.07)
    for x in (901, 903):
        for i in range(24):
            y = 49 + rand(-0.1, 0.1)
            tube(
                "leaves",
                [
                    (x + rand(-0.99, 0.99), y, 58.7),
                    (x + rand(-1, 1), y, 56.6),
                    (x + rand(-1, 1), y, rand(52.4, 55.1)),
                ],
                [0.102, 0.115, 0.014],
                leaf,
                6,
            )
    group("Vhar watch")
    for i in range(4):
        a = pi * 0.25 + i * pi * 0.5
        x, y, _ = radial((866, -38, 0), 5, a)
        pier(x, y, 55, 7)
        lamp(866 + (x - 866) * 1.25, -38 + (y + 38) * 1.25, 62.97, 0.68)
    block(866, -38, 55.59, 8.6, 8.6, 0.43)
    ceiling(866, -38, 61.93, 10.8, 10.8, 0.49)
    for i in range(5):
        block(
            866,
            -38,
            62.42 + i * 0.56,
            10 - i * 1.62,
            10 - i * 1.62,
            0.56,
            bronze if i == 3 else basalt,
        )
    # A weapon rack, woven sleeping mats, curing frames and a bronze gong.
    for x, y, z in [(866, -38, 56.05), (904, 44, 52.12), (933, -56, 53.01)]:
        for b in (-1, 1):
            a = (x + 2.6, y + b * 1.36, z)
            tube("bark", [a, add(a, (0, 0, 1.59))], 0.09, wood)
            for k in range(16):
                block(
                    x - 1.5 + k * 0.12,
                    y + b * 2.73,
                    z,
                    0.118,
                    1.1,
                    0.052,
                    bronze if k % 4 == 0 else wood,
                    "cloth",
                )
            orb("cloth", (x - 0.02, y + b * 2.73, z + 0.18), 0.18, jade, 8, 2.8)
        for h in (0.48, 1.36):
            tube(
                "bark",
                [(x + 2.6, y - 1.45, z + h), (x + 2.6, y + 1.45, z + h)],
                0.072,
                wood,
            )
        for i in range(5):
            a = (x + 2.25, y - 1 + i * 0.5, z)
            tube("bark", [a, add(a, (0.32, 0, 1.91))], 0.029, wood)
            lathe(
                "gold",
                add(a, (0.32, 0, 1.85)),
                [(0, 0.04), (0.13, 0.14), (0.52, 0.001)],
                bronze,
                7,
                0.35,
            )
        basket(x - 1.87, y + 2.85, z, 0.51, 0.82)
        for j in range(4):
            ring(
                "gold", (x - 1.87, y + 2.85, z + 0.86 + j * 0.054), 0.29, 0.041, bronze
            )
        for offset in (-1.13, 0, 1.13):
            solid(x + 2.56, y + offset, 0.58, 2.2)
        solid(x - 1.87, y + 2.85, 0.56, 1.0)
    group("Vhar green")
    for x, y in [
        (848, 34),
        (866, 57),
        (886, 32),
        (949, 46),
        (959, 15),
        (962, -19),
        (914, -46),
        (893, -52),
        (837, -51),
        (970, -54),
        (968, 54),
        (916, 76),
        (853, -73),
        (908, -77),
        (937, -72),
    ]:
        z = altitude(x, y)
        size = rand(0.97, 1.54)
        mangrove(x, y, z, size)
        root_cover(blocks, x, y, size)
        for j in range(18):
            a = j * 2.4
            u, v, _ = radial((x, y, z), rand(2, 7), a)
            if abs(v - 44) > 2.6:
                frond((u, v, altitude(u, v) - 0.04), rand(0.74, 2.32))
    for j in range(550):
        a = rand(0, tau)
        x = 901 + cos(a) * rand(86, 109)
        y = sin(a) * rand(72, 94)
        if x < 833 and abs(y) < 12:
            continue
        z = altitude(x, y)
        if j % 3 == 0:
            r, h = rand(1, 4), rand(1, 4)
            rock((x, y, z - 0.45), r, h, 1, basalt, 8)
            solid(x, y, 0.78 * r, h)
        frond((x, y, z - 0.046), rand(1.16, 3.2))
    for j in range(160):
        x = rand(828, 965)
        y = choice([-1, 1]) * rand(5, 63)
        if altitude(x, y) > 49.94:
            continue
        for i in range(5):
            q = radial((x, y, 50.006), rand(0.13, 1.6), i * 2.4)
            orb(
                "leaves",
                q,
                rand(0.18, 0.47),
                mul(leaf, rand(0.68, 1.41)),
                8,
                0.85,
                0.054,
            )
        if j % 3 == 0:
            for i in range(8):
                leaf_blade(q, i * 2.4, 0.17, 0.082, 0.14, (0.98, 0.46, 0.165))


def furnishings(blocks, altitude):
    seed(8049)
    group("Vhar belfries")
    for x, y, top in [(904, 44, 58), (866, -38, 61.93), (913, 0, 69.97)]:
        base = altitude(x, y)
        tube("gold", [(x, y, base + 4.04), (x, y, top + 0.08)], 0.043, bronze, 8)
        for i in range(4):
            ring("trim", (x, y, base + 4.1 + i * 0.141), 0.096, 0.026, bronze, 9)
        block(x, y, top - 0.24, 0.6, 0.6, 0.26, bronze, "trim")
        if x == 913:
            for side in (-1, 1):
                block(x, side * 3.1, base - 0.65, 0.51, 0.51, top - base + 0.68)
                blocks.append((x, side * 3.1, 0.39, 5.5))
                for u in (0.25, 0.48, 4.35, 4.8):
                    block(x, side * 3.1, base + u, 0.62, 0.62, 0.12, bronze, "gold")
            ceiling(x, y, top, 0.72, 7.37, 0.39)
            block(x, y, top + 0.39, 0.93, 7.85, 0.12, bronze, "trim")
    for side in [-1, 1]:
        for i in range(10):
            group(f"Vhar bank {side} {i}")
            x = 824 + i * 6.79
            y = side * rand(5.5, 9.3)
            for k in range(18):
                p = radial((x, y, 49.72), rand(0.12, 2.1), 2.4 * k)
                for j in range(6):
                    a = j * 2.4 + k
                    leaf_blade(
                        p,
                        a,
                        rand(0.19, 0.62),
                        rand(0.023, 0.055),
                        rand(0.37, 1.31),
                        mul((0.13, 0.34, 0.085), rand(0.71, 1.29)),
                        "rush",
                        0.16,
                    )


def limb(path, radii, dye, sides, ridges):
    # Interpolate centreline and thickness together. Repeat the end knots.
    knots = [(*p, r) for p, r in zip(path, radii)]
    samples = []
    for j in range(len(path) - 1):
        a, b, c, d = (
            knots[max(0, j - 1)],
            knots[j],
            knots[j + 1],
            knots[min(j + 2, len(knots) - 1)],
        )
        for t in (0, 1 / 3, 2 / 3):
            samples.append(
                tuple(
                    y
                    + 0.5
                    * t
                    * (
                        (z - x)
                        + t * ((2 * x - 5 * y + 4 * z - w) + t * (3 * (y - z) + w - x))
                    )
                    for x, y, z, w in zip(a, b, c, d)
                )
            )
    samples.append(knots[-1])
    tube(
        "bark",
        [p[:3] for p in samples],
        [p[3] for p in samples],
        dye,
        sides,
        ridges * 0.72,
    )


def basket(x, y, z, r, h):
    p = x, y, z
    lathe(
        "bark",
        p,
        [
            (0, r * 0.68),
            (0.15 * h, r * 0.87),
            (0.8 * h, r),
            (0.97 * h, r * 0.9),
            (h, 0.78 * r),
            (0.31 * h, r * 0.62),
        ],
        wood,
        16,
    )
    for i in range(13):
        ring(
            "bark",
            add(p, (0, 0, h * (0.18 + i * 0.06))),
            r * (0.885 + 0.12 * sin(i * pi / 12)),
            0.034,
            (0.32, 0.154, 0.059) if i % 4 else jade,
            16,
        )
    for i in range(12):
        a = tau * i / 12
        tube(
            "bark",
            [
                radial(p, r * f, a, z * h)
                for f, z in [(0.72, 0.04), (0.96, 0.32), (1.05, 0.72), (0.92, 0.97)]
            ],
            0.026,
            wood,
            5,
        )


def creeper(p, length, spread=0.25):
    a = rand(0, tau)
    path = [
        add(p, (-0.13 * sin(pi * t), spread * sin(5 * t + a), -length * t))
        for t in (0, 0.18, 0.44, 0.74, 1)
    ]
    tube("bark", path, [0.032, 0.034, 0.028, 0.022, 0.006], (0.065, 0.106, 0.039), 5)
    for i in range(int(length * 6)):
        t = i / (length * 6)
        start = add(p, (-0.13 * sin(pi * t), spread * sin(5 * t + a), -length * t))
        leaf_blade(
            start,
            pi + (-1) ** i * 1.14,
            rand(0.13, 0.33),
            rand(0.047, 0.094),
            -0.17,
            mul(leaf, rand(0.57, 1.56)),
            "fronds",
            0.07,
        )


def scale(p, size):
    # The same hollow bronze scute appears on breastplates and lintels.
    def at(y, z, x=0):
        return add(p, mul((x, y, z), size))

    tube(
        "gold",
        [
            at(u, v)
            for u, v in [
                (0, 0.52),
                (-0.49, 0.12),
                (-0.34, -0.22),
                (0, -0.58),
                (0.34, -0.22),
                (0.49, 0.12),
                (0, 0.52),
            ]
        ],
        0.043 * size,
        bronze,
        6,
    )
    patch("trim", [at(-0.32, 0.08), at(0, 0.35), at(0.32, 0.08), at(0, -0.37)], jade)
    orb("gold", at(0, 0.04, -0.048), 0.086 * size, bronze, 7)


def masonry():
    group("Vhar stair carving")
    seed(580)
    for i in range(6):
        w = 30 - 4 * i
        x = 920 - w
        z = 49.57 + 2.6 * i
        for side in (-1, 1):
            # A recessed stepped fret over lichen-stained ashlar.
            for j in range(5, w, 3):
                y = side * (j + 0.21)
                col = mul((0.121, 0.158, 0.131), rand(0.61, 1.14))
                if j != 5:
                    for k in range(3):
                        h = z + 0.07 + 0.633 * k
                        block(
                            x - 0.57,
                            y,
                            h,
                            0.17,
                            2.69,
                            0.583,
                            mul(col, rand(0.59, 1.21)),
                        )
                    coords = [
                        (-1.26, 0.42),
                        (-0.7, 0.42),
                        (-0.7, 0.87),
                        (-0.28, 0.87),
                        (-0.28, 1.39),
                        (-0.89, 1.39),
                        (-0.89, 1.73),
                        (0.89, 1.73),
                        (0.89, 1.39),
                        (0.28, 1.39),
                        (0.28, 0.87),
                        (0.7, 0.87),
                        (0.7, 0.42),
                        (1.26, 0.42),
                    ]
                    tube(
                        "trim",
                        [(x - 0.676, y + u, z + v) for u, v in coords],
                        0.076,
                        bronze if j % 2 == 0 else mortar,
                        5,
                    )
                    scale((x - 0.721, y, z + 0.66), 0.51)
                else:
                    block(x - 0.61, y, z + 0.03, 0.21, 2.56, 2, mortar)
                    scale((x - 0.78, y, z + 1.12), 1.52)
                block(x - 0.48, y, z + 2.08, 0.59, 2.87, 0.21, col)
                block(x - 0.48, y, z + 2.3, 0.77, 2.94, 0.118, bronze, "trim")
                block(x - 0.41, y, z + 2.43, 0.93, 2.98, 0.169, basalt)
                if j > 5 and rand(0, 1) < 0.69:
                    for k in range(3):
                        creeper(
                            (x - 0.865, y + rand(-0.86, 0.86), z + 2.54),
                            rand(0.69, 2.6),
                        )
            for j in range(-w + 1, w, 2):
                block(
                    920 + j,
                    side * w,
                    z + 0.1,
                    1.946,
                    0.43,
                    1.94,
                    mul(basalt, rand(0.74, 1.37)),
                )
                if j % 6 == 1:
                    block(920 + j, side * (w + 0.21), z + 0.25, 1.4, 0.21, 1.56, mortar)
                    for k in range(3):
                        tube(
                            "gold",
                            [
                                (
                                    920 + j + u,
                                    side * (w + 0.31),
                                    z + 1.57 - 0.4 * k - 0.31 * (1 - abs(u) * 2),
                                )
                                for u in (-0.5, 0, 0.5)
                            ],
                            0.059,
                            bronze,
                            5,
                        )
    # Pairs of sculpted guardian heads flank the first landing.
    for side in (-1, 1):
        for x, y, z, s in [
            (888.44, side * 4.85, 50.35, 1.4),
            (900.44, side * 4.85, 58.15, 1),
        ]:
            block(x, y, z - 0.98, 1.58, 1.66, 1.06)
            block(x, y, z + 0.08, 1.74, 1.82, 0.16, bronze, "trim")
            p = x, y, z + 0.22

            def head(u, v, h, p=p, s=s):
                return add(p, mul((u, v, h), s))

            tube(
                "basalt",
                [
                    head(u, 0, h)
                    for u, h in [
                        (0, -0.1),
                        (0.12, 0.49),
                        (0.19, 1.06),
                        (-0.06, 1.56),
                        (-0.59, 1.66),
                    ]
                ],
                [q * s for q in [0.51, 0.38, 0.43, 0.48, 0.43]],
                (0.125, 0.151, 0.117),
                13,
                0.08,
            )
            orb("basalt", head(-0.57, 0, 1.57), s * 0.54, basalt, 12, 0.87, 0.69)
            for sign in (-1, 1):
                tube(
                    "trim",
                    [
                        head(0.04, sign * v, h)
                        for v, h in [
                            (0.21, 0.32),
                            (0.59, 0.87),
                            (0.69, 1.56),
                            (0.21, 1.89),
                        ]
                    ],
                    [r * s for r in (0.11, 0.26, 0.23, 0.09)],
                    bronze,
                    9,
                )
                orb("trim", head(-0.72, 0.39 * sign, 1.73), 0.117 * s, jade, 10)
                orb("window", head(-0.77, 0.418 * sign, 1.755), 0.061 * s, fire, 7)
                tube(
                    "gold",
                    [head(-0.93, 0.19 * sign, 1.48), head(-0.96, 0.19 * sign, 1.11)],
                    [0.083 * s, 0.008],
                    bronze,
                    7,
                )
            for j in range(4):
                curve(
                    "trim",
                    [
                        head(-0.23, -0.33, 0.41 + 0.21 * j),
                        head(-0.46, 0, 0.25 + 0.21 * j),
                        head(-0.23, 0.33, 0.41 + 0.21 * j),
                    ],
                    0.042 * s,
                    bronze,
                    5,
                    5,
                )
    for i in range(60):
        x = 890 + i * 0.4
        z = 49.74 + (i + 1) * 0.26
        for side in (-1, 1):
            block(x + 0.19, side * 2.83, z - 0.028, 0.38, 0.102, 0.016, bronze, "trim")
            if i % 5 == 0:
                block(x + 0.2, side * 1.88, z - 0.03, 0.36, 1.73, 0.021, mortar)
                for j in range(5):
                    block(
                        x + 0.2,
                        side * (1.17 + 0.33 * j),
                        z - 0.009,
                        0.24,
                        0.21,
                        0.014,
                        jade if j == 2 else bronze,
                        "trim",
                    )


def hanging(x, y, z, height):
    # Woven pennant, bronze selvage and split fringe.
    def at(u, t):
        return (
            x + 0.091 * sin(u * 8.6 + t * 3.1) + 0.065 * t,
            y + u,
            z - height * t - 0.44 * abs(t) ** 6 * (1 - abs(u) * 1.44),
        )

    tube("gold", [(x, y - 0.86, z), (x, y + 0.86, z)], 0.057, bronze)
    for i in range(-5, 5):
        a, b = i * 0.135, (i + 1) * 0.135
        for j in range(13):
            t = j / 13
            trim = j in (1, 11) or i in (-5, 4) or abs(i + 0.5) + abs(j - 6) == 3.5
            patch(
                "cloth",
                [at(a, t), at(b, t), at(b, t + 1 / 13), at(a, t + 1 / 13)],
                (0.69, 0.351, 0.089)
                if trim
                else (0.015, 0.174, 0.149)
                if (i + j) % 3
                else (0.012, 0.123, 0.093),
            )
        p = at((a + b) * 0.5, 1)
        tube("gold", [p, add(p, (0.012, 0, -0.17))], 0.019, bronze, 4)


def lodges():
    seed(627)
    group("Vhar hall fittings")
    for x, y, z, ceiling_z in [(866, -38, 56.02, 61.93), (904, 44, 52.09, 58.74)]:
        watch = x == 866
        span = 3.536 if watch else 4.75
        for side in (-1, 1):
            # Two longitudinal beams support the roof, with diagonal knee braces.
            v = y + span * side
            block(
                x, v, ceiling_z - 0.47, 9.3 if watch else 17.4, 0.51, 0.51, wood, "bark"
            )
            for dx in [-span, span] if watch else [-8, 0, 8]:
                u = x + dx
                for direction in [-1, 1]:
                    tube(
                        "bark",
                        [
                            (u, v, ceiling_z - 1.81),
                            (u + direction * 1.58, v, ceiling_z - 0.29),
                        ],
                        0.146,
                        wood,
                        8,
                    )
                for k in range(4):
                    block(
                        u,
                        v,
                        z + 0.26 + k * 0.159,
                        1.376,
                        1.376,
                        0.098,
                        bronze if k % 2 else jade,
                        "trim",
                    )
                for k in range(3):
                    block(u, v, z + 3.03 + k * 0.159, 1.32, 1.32, 0.081, bronze, "trim")
                scale((u - 0.641, v, z + 1.94), 1.04)
                hanging(
                    u - 0.47, v + side * 0.96, ceiling_z - 0.36, 2.77 if watch else 3.32
                )
                for j in range(4):
                    creeper(
                        (u - 0.64, v + side * (1.59 + 0.13 * j), ceiling_z - 0.04),
                        rand(0.71, 2.71),
                    )
            for u in (-2.67, 2.67):
                basket(x + u, y + side * 2.83, z, 0.39, 0.61)
                if u > 0:
                    for j in range(6):
                        p = radial((x + u, y + side * 2.83, z + 0.46), 0.23, 2.4 * j)
                        tube(
                            "bark",
                            [p, radial(p, 0.16, j, rand(0.37, 0.84))],
                            0.029,
                            wood,
                            5,
                        )
            if watch:
                lamp(x, y + side * 3.36, z, 0.96)
        for k in range(-3 if watch else -6, 4 if watch else 7):
            block(
                x + k * 1.32,
                y,
                ceiling_z - 0.196,
                0.234,
                span * 2 + 0.69,
                0.21,
                wood,
                "bark",
            )
        for r in [1.32, 1.49, 1.86]:
            ring("trim", (x, y, z + 0.012), r, 0.019, bronze, 36)
        for j in range(16):
            p = x, y, z + 0.026
            a = tau * j / 16
            patch(
                "trim",
                [
                    radial(p, r, a + b)
                    for r, b in [(1.48, 0), (1.65, -0.159), (1.84, 0), (1.65, 0.159)]
                ],
                jade,
            )
    group("Vhar landing")
    for side in (-1, 1):
        for i in range(15):
            x = 838 + i * 4
            y = 44 + side * 1.71
            z = deck(x)
            for k in range(4):
                ring(
                    "bark",
                    (x, y, z + 0.63 + 0.049 * k),
                    0.126,
                    0.027,
                    (0.47, 0.279, 0.127),
                    9,
                )
            lathe(
                "trim",
                (x, y, z + 1.06),
                [(0, 0.16), (0.077, 0.16), (0.16, 0.038)],
                bronze,
                9,
            )
            if i >= 14:
                continue
            curve(
                "bark",
                [
                    (x, y, z + 0.48),
                    (x + 2, y, deck(x + 2) + 0.18),
                    (x + 4, y, deck(x + 4) + 0.48),
                ],
                0.027,
                wood,
            )
            for j in range(8):
                t = j * 0.5
                orb(
                    "gold",
                    (x + t, 44 + side * 1.41, deck(x + t) + 0.021),
                    0.047,
                    bronze,
                    6,
                    1,
                    0.42,
                )
            if i % 2 == 0:
                for j in range(3):
                    creeper((x - 0.51, y + side * 0.1 * j, z), rand(0.5, 2.1))


def banks(blocks, altitude):
    group("Vhar tide garden")
    seed(663)
    for side in (-1, 1):
        for x in (790, 797, 807, 819, 831, 841, 854, 867, 881, 888):
            y = side * rand(6.6, 9.7)
            for j in range(19):
                a, b, _ = radial((x, y, 0), rand(0.2, 3.8), j * 2.4)
                p = (a, b, altitude(a, b) - 0.14)
                r = rand(0.18, 0.79)
                rock(p, r, rand(0.21, 0.76), 1, mul(basalt, rand(0.74, 1.44)), 7)
                if j % 3 == 0:
                    frond(add(p, (0, 0, 0.24)), rand(0.41, 1.21))
                else:
                    for k in range(6):
                        leaf_blade(
                            add(p, (0, 0, 0.23)),
                            k * 2.4,
                            rand(0.14, 0.66),
                            rand(0.04, 0.12),
                            rand(0.15, 0.55),
                            choice([(0.22, 0.42, 0.071), leaf, (0.045, 0.35, 0.23)]),
                            "fronds",
                            0.14,
                        )
        # Ferns take root along the arch, with hanging tendrils over open water.
        for j in range(15):
            t = j / 14
            p = 892 - 7 * t, side * (11 - 2 * t), 63.18 - t
            creeper(p, rand(1.7, 5.25))
            frond(add(p, (0, 0, 0.12)), rand(0.59, 1.66))
    group("Vhar cliffs")
    for x, y, h in [(878, -76, 33), (950, 75, 39), (979, -21, 27)]:
        for j in range(-8, 9):
            b = y + j * 2.0
            top = h + 49 - abs(j) * 0.52 + rand(-2, 3)
            r = rand(1.7, 3.3)
            if abs(j) > 3:
                blocks.append((x - 0.2, -b, r, h))
                rock((x - 0.2, b, 47), r, top - 47, 1, basalt, 7)
                for k in range(4):
                    creeper((x - 0.84, b + k * 0.51, top - 1), rand(1.4, 8.5))
            for k in range(3):
                frond(
                    (x + rand(1, 3), b + k * 0.27, h + 49.36 - abs(j) * 0.13),
                    rand(1.23, 3.1),
                )


def reliefs():
    seed(902)
    group("Vhar scales")
    # Break the square silhouette at the falls with uneven basalt organ pipes.
    for x, y, h in [(878, -76, 33), (950, 75, 39), (979, -21, 27)]:
        for side in (-1, 1):
            for i in range(13):
                a = x + rand(1.7, 14)
                b = y + side * rand(12.4, 16)
                radius = rand(1.92, 4.3)
                top = 49 + h + rand(-4.2, 2.22)
                lathe(
                    "basalt",
                    (a, b, 46),
                    [
                        (0, radius),
                        (top - 48, radius * 0.92),
                        (top - 46, radius * 0.75),
                        (top - 45.93, 0.01),
                    ],
                    mul(basalt, rand(0.65, 1.42)),
                    7,
                )
                frond((a, b, top - 0.05), rand(1.73, 3.8))
    # Stone and bronze scales follow the serpent's stepped foundation.
    for i in range(3):
        w = 11 - i
        z = 48 + 2 * i
        for side in (-1, 1):
            for j in range(-w + 1, w, 2):
                block(
                    892 + j,
                    62 + side * w,
                    z + 0.12,
                    1.91,
                    0.37,
                    1.66,
                    mul(basalt, rand(0.72, 1.53)),
                )
                block(
                    892 + side * w,
                    62 + j,
                    z + 0.12,
                    0.37,
                    1.91,
                    1.66,
                    mul(basalt, rand(0.72, 1.53)),
                )
                if i > 0:
                    scale((892 - w - 0.22, 62 + j, z + 1), 1.03)
                    if j % 3 == 0:
                        creeper((892 - w - 0.18, 62 + j, z + 1.79), rand(0.71, 2.05))
        block(892, 62, z + 1.79, 2 * w + 0.42, 2 * w + 0.42, 0.15, bronze, "trim")
    for side in (-1, 1):
        for j in range(3):
            curve(
                "trim",
                [
                    (879.9, 62 + side * 3.6, 95.54 - j * 0.72),
                    (882.9, 62 + side * 6.66, 97.96 - j * 0.8),
                    (888, 62 + side * 6.03, 97.8 - j * 0.8),
                ],
                0.24,
                bronze if j == 0 else mortar,
            )
    # Twisted secondary stems grow around the disk and on to the old trunk.
    group("Vhar heartwood")
    for side in (-1, 1):
        for j in range(5):
            p = 916.4, side * (2.5 + 0.33 * j), 65.01
            path = [
                p,
                add(p, (0.12, side * 0.44, 2.19)),
                (917.74, side * (2.2 + j * 0.37), 70.31),
                (917.71, side * (1.9 + j * 0.45), 73.16),
                (920.72, side * 1.3, 76.4),
                (923, 1.92, 79.8),
            ]
            limb(
                path,
                [0.53, 0.39, 0.45, 0.39, 0.32, 0.14],
                mul(wood, rand(0.52, 1.64)),
                8,
                0.16,
            )
            creeper((917.03, side * (1.66 + j * 0.34), 71.19), rand(1.52, 4.5))
            frond(add(p, (0, 0, 0.37)), rand(0.84, 1.16))
