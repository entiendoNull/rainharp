from math import cos, pi, sin, tau
from random import uniform as rand

from mesh import add, curve, grid, lathe, mul, orb, radial, ring, tube

ivory = (0.78, 0.65, 0.45)
pearl = (0.91, 0.83, 0.65)
jade = (0.04, 0.21, 0.21)
gold = (0.94, 0.52, 0.153)
bronze = (0.37, 0.17, 0.047)
slate = (0.13, 0.22, 0.21)
light = (1, 0.76, 0.32)


def pin(p, r):
    lathe(
        "gold",
        p,
        [(0, r), (0.8 * r, r * 0.5), (1.6 * r, 0.74 * r), (2 * r, 0.45 * r), (5 * r, 0.008)],
        gold,
        8,
    )


def pillar(p, r, h, n=10):
    lathe(
        "stone",
        p,
        [
            (0, r * 1.8),
            (0.05 * h, r * 1.8),
            (0.09 * h, r * 1.33),
            (0.18 * h, r),
            (0.6 * h, 0.73 * r),
            (0.83 * h, r),
            (0.97 * h, r * 1.95),
            (h, r * 2.1),
        ],
        ivory,
        n,
        flute=0.14,
    )
    for k in [0.1, 0.84]:
        lathe("gold", p, [(k * h, 1.42 * r), (k * h + 0.25 * r, 1.42 * r)], gold, n)


def bridge(x, y, z, length, drop, width, bays, ang=0):
    def pt(t, b, h):
        return (
            x + t * cos(ang) - b * sin(ang),
            y + t * sin(ang) + b * cos(ang),
            z + h + drop * sin(pi * t / length),
        )

    n = bays * 6
    grid(
        "stone",
        [
            [
                pt(i * length / n, b, h)
                for b, h in [(-width, 0), (-width, -0.5), (width, -0.5), (width, 0)]
            ]
            for i in range(n + 1)
        ],
        ivory,
    )
    for side in (-width, width):
        for j in [0, 0.82]:
            tube(
                "gold" if j else "stone",
                [pt(i * length / n, side, j) for i in range(n + 1)],
                0.057 if j else 0.13,
                pearl,
                6,
            )
        for i in range(n + 1):
            t = length * i / n
            tube("stone", [pt(t, side, 0), pt(t, side, 0.82)], 0.046, ivory, 5)
        for i in range(bays):
            t = length * i / bays
            a = length / bays
            for sign in [-1, 1]:
                start = t + (a if sign < 0 else 0)
                curve(
                    "stone",
                    [
                        pt(start, side, -a * 0.59),
                        pt(start + sign * 0.16 * a, side, -0.26),
                        pt(t + 0.5 * a, side, -0.34),
                    ],
                    0.18,
                    pearl,
                    6,
                )
                curve(
                    "gold",
                    [
                        pt(start, side, -a * 0.5),
                        pt(start + sign * 0.26 * a, side, -1.05),
                        pt(start + sign * 0.38 * a, side, -0.26),
                    ],
                    0.047,
                    gold,
                    5,
                )
    for i in range(bays + 1):
        p = pt(length * i / bays, 0, 0)
        lathe("stone", p, [(-20, 0.82), (-4, 0.52), (-1, 0.68), (-0.2, 1.38)], ivory, 10, 1.25, ang)


def spire(p, r, h, levels=1, open_top=False):
    n = 10 if r > 2 else 8
    phase = pi / n
    lathe(
        "stone",
        p,
        [
            (-1.3 * r, 0.84 * r),
            (-0.32 * r, 0.96 * r),
            (-0.18 * r, 1.21 * r),
            (0, 1.22 * r),
            (0.05 * r, 0.01),
        ],
        ivory,
        n * 2,
    )
    for level in range(levels):
        base = h * level / levels
        height = h / levels
        q = add(p, (0, 0, base))
        if not (open_top and level == levels - 1):
            lathe(
                "stone",
                q,
                [
                    (0, r * 0.91),
                    (0.24 * height, r * 0.91),
                    (0.28 * height, 0.78 * r),
                    (0.91 * height, 0.78 * r),
                    (height, r),
                ],
                ivory,
                n * 2,
            )
        for j in range(n):
            a = tau * j / n
            u = r * 0.98

            def pos(b, k, scale=1, q=q, u=u, a=a, height=height):
                return radial(q, u * scale, a + b * phase, height * k)

            pillar(pos(0, 0), r * 0.082, height, 8)
            for s in [-1, 1]:
                curve(
                    "stone",
                    [pos(0, 0.52), pos(s * 0.1, 0.73), pos(s, 0.92)],
                    0.071 * r,
                    pearl,
                    6,
                    6,
                )
                curve(
                    "gold",
                    [pos(0, 0.39, 1.08), pos(s * 0.14, 0.76, 1.08), pos(s, 0.91, 1.025)],
                    0.021 * r,
                    gold,
                    4,
                    6,
                )
            if not (open_top and level == levels - 1):
                for b in [0.76, 1.24]:
                    rows = []
                    for f, w in [(0.21, 0.17), (0.61, 0.17), (0.74, 0.13), (0.802, 0.006)]:
                        rows.append([pos(b - w, f, 0.824), pos(b + w, f, 0.824)])
                    grid(
                        "window" if rand(0, 1) > 0.38 else "roof",
                        rows,
                        light if j % 3 else (0.6, 0.47, 0.22),
                        False,
                    )
        if level < levels - 1:
            lathe(
                "stone",
                q,
                [(height - 0.45 * r, 0.94 * r), (height - 0.16 * r, 1.27 * r), (height, 1.26 * r)],
                pearl,
                2 * n,
            )
            ring("gold", add(q, (0, 0, height)), 1.24 * r, r * 0.042, gold)
    top = add(p, (0, 0, h))
    lathe("stone", top, [(-r * 0.21, 0.98 * r), (-r * 0.07, r * 1.28), (0, 1.33 * r)], ivory, 2 * n)
    for j in range(n):

        def petal(i, k, j=j):
            t, s, l = [
                (0, 1.51, 0.21),
                (0.13, 1.18, 0.06),
                (0.47, 0.67, 0),
                (1.18, 0.31, 0),
                (2.14, 0.085, 0),
                (2.64, 0.009, 0),
            ][k]
            a = tau * (j + i / 4) / n
            return radial(
                top, r * s * (1 - 0.047 * sin(i * pi / 4)), a, r * (t + l * (1 - sin(i * pi / 4)))
            )

        grid(
            "roof", [[petal(i, k) for i in range(5)] for k in range(6)], mul(jade, rand(0.65, 1.2))
        )
        tube("gold", [petal(0, k) for k in range(6)], r * 0.027, gold, 5)
        tube("gold", [petal(i, 0) for i in range(5)], r * 0.036, gold, 5)
    pin(add(top, (0, 0, 2.4 * r)), r * 0.158)


def sounding_board():
    # The upper hall repeats the shape of the instrument on the terrace.
    for sign in (-1, 1):
        for j in range(3):
            p = (7 + sign * (0.86 + j * 0.41), 35.02 - 0.52 * j, 11.47)
            q = (7 + sign * (7.16 + j * 0.16), 35.02 - 0.52 * j, 12.1 - j * 0.25)
            end = (7 + sign * (1.9 + j * 0.63), 35.02 - 0.52 * j, 16.9 - j * 0.42)
            pin(end, 0.096)
            curve(
                "gold",
                [
                    end,
                    (7 + sign * 1.56, 35.02 - 0.52 * j, 16.91 - j * 0.32),
                    (7 + sign * 0.16, 35.02 - 0.52 * j, 18.71),
                ],
                0.057,
                gold,
                6,
                14,
            )
            curve("stone", [p, (q[0], q[1], 11.95), end], 0.15, ivory, 8, 18)
            curve("gold", [q, (q[0] - sign * 0.8, q[1], 14.58), end], 0.068, gold, 6, 14)
            curve("stone", [q, (q[0] - sign * 1.6, q[1], 14.94), end], 0.127, pearl, 6, 14)
        for k in range(7):
            p = (7 + sign * (2.88 + k * 0.58), 35.37, 11.74)
            tube("gold", [p, add(p, (0, 0, 3.54 - 0.37 * k))], 0.041, gold, 6)
    for j in range(3):
        q = (7, 35.02 - 0.52 * j, 18.71)
        orb("gold", q, 0.172, gold, 10, 1, 1.31)
        pin(q, 0.126)
    tube("gold", [(7, 33.46, 17.92), (7, 33.46, 18.64), (7, 35.04, 18.7)], 0.051, gold)
    for x in (0.8, 7, 13.2):
        for side in (-1, 1):
            curve(
                "stone",
                [(x, 34, 0.1), (x + side * 0.65, 34, 10.14), (x + side * 2.39, 34, 10.43)],
                0.184,
                ivory,
                8,
                20,
            )
        ring("gold", (x, 35, 10.79), 1.2, 0.094, gold)
    for k in range(3):
        curve(
            "gold",
            [
                (7 - 1.6, 33.46, 13 + k * 0.66),
                (7, 33.46, 12.18 + k * 0.66),
                (7 + 1.6, 33.46, 13 + k * 0.66),
            ],
            0.05,
            gold,
        )
    tube("gold", [(7, 33.46, 13.89), (7, 33.46, 17.92)], 0.036, gold)
    for sign in (-1, 1):
        curve(
            "gold",
            [(7, 33.46, 13.47), (7 + sign * 1.36, 33.46, 14.47), (7, 33.46, 16.12)],
            0.085,
            gold,
            7,
            18,
        )
    orb("window", (7, 33.46, 14.4), 0.256, light, 14, 1, 1.93)
