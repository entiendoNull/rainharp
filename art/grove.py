from math import cos, pi, sin, sqrt, tau
from random import choice
from random import uniform as rand

from mesh import add, grid, mul, patch, radial, tube

bark = (0.174, 0.09, 0.049)
moss = (0.132, 0.235, 0.054)
spring = (0.47, 0.65, 0.089)
copper = (0.91, 0.37, 0.036)
leaf = (0.063, 0.26, 0.127)


def rock(p, r, h, scale=1, c=(0.185, 0.235, 0.222), n=11):
    rows = []
    radii = [rand(0.74, 1.22) for i in range(n)]
    for z, u in [(0, 1), (0.42, 0.93), (0.84, 0.9), (0.96, 0.75), (1, 0.05)]:
        row = []
        for i, k in enumerate(radii):
            a = tau * i / n
            d = u * k * r * rand(0.88, 1.13)
            row.append(add(p, (d * cos(a), scale * d * sin(a), h * (z + rand(-0.053, 0.053)))))
        rows.append(row)
    grid("rock", rows, c, True, lambda j, i: rand(0.8, 1.04) * (0.56 + j * 0.135))
    grid(
        "moss",
        [[add(v, (0, 0, 0.026)) for v in row] for row in rows[-2:]],
        mul(moss, rand(0.39, 1.5)),
    )


def leaf_blade(p, a, length, w, h, c, mat="leaves", droop=0.05):
    coords = []
    for f, span in [(0, 0.012), (0.38, 1), (0.73, 0.65), (1, 0.012)]:
        base = radial(p, length * f, a, h * f + droop * 4 * f * (1 - f))
        coords.append(
            [radial(base, s * w * span, a - pi / 2, -abs(s * w * span) * 0.41) for s in [-1, 0, 1]]
        )
    grid(mat, coords, c, False, lambda j, i: (0.52 + j * 0.18) * (1 if i else 0.86))


def spray(p, a, r, c):
    for i in range(8):
        k = rand(-1, 1)
        leaf_blade(
            radial(p, r * i * 0.055, a),
            a + k * 1.6,
            r * rand(0.31, 0.9),
            r * 0.10,
            r * rand(-0.62, 0.45),
            mul(c, rand(0.53, 1.5)),
            droop=0.13 * r,
        )


def crown(p, r, c, density=1):
    # Small sprays clustered along the ends of the branch. Keep gaps for the sun.
    for i in range(int(46 * density) + 1):
        a = rand(0, tau)
        u = sqrt(rand(0.01, 1))
        q = radial(p, r * u, a, r * (rand(-0.16, 0.22) + 0.38 * (1 - u)))
        col = mul(c, rand(0.39, 1.3) * (1.12 - 0.33 * u))
        span = min(0.78, r * rand(0.12, 0.29))
        for j in range(13):
            b = a + 2.4 * j
            rad = rand(0.05, 1)
            mid = radial(q, span * rad, b, span * (rand(-0.4, 0.4) - 0.57 * rad))
            size = span * rand(0.22, 0.62)
            w = size * rand(0.29, 0.64)
            end = radial(mid, size, b, rand(-0.83, 0.47) * size)
            patch(
                "leaves",
                [
                    radial(mid, -size * 0.44, b),
                    radial(mid, w, b - 1.54, w * 0.4),
                    end,
                    radial(mid, w, b + 1.54, w * 0.17),
                ],
                mul(col, rand(0.55, 1.17)),
            )


def tree(x, y, z, r, h, c=spring, detail=1):
    top = (x + rand(-0.5, 0.5) * r, y, z + h)
    path = [
        (x, y, z),
        (x, y, z + 0.13 * h),
        (x - 0.56 * r, y + 0.4 * r, z + h * 0.38),
        (x + 0.23 * r, y, z + h * 0.63),
        top,
    ]
    tube("bark", path, [r * 1.5, r, r * 0.79, r * 0.55, r * 0.18], bark, 24, 0.32)
    for i in range(8):
        a = tau * i / 8 + rand(-0.2, 0.2)
        b = rand(0.05, 0.4) * h
        end = radial(path[0], r * rand(2, 3.8), a)
        if r > 2 and abs(x) < 10:
            b = min(3.2, b)
            root = [
                end,
                radial(path[0], r * 1.83, a, b * 0.156),
                radial(path[0], r * 1.31, a + 0.09, b * 0.44),
                radial(path[0], r * 0.93, a + 0.16, b * 0.81),
                radial(path[0], r * 0.72, a + 0.24, b),
            ]
            tube("bark", root, [0.05, r * 0.23, r * 0.43, r * 0.39, r * 0.32], bark, 28, 0.32)
        else:
            tube(
                "bark",
                [
                    end,
                    radial(path[0], r * 1.4, a, b * 0.27),
                    radial(path[0], r * 0.72, a + 0.24, b),
                    path[2],
                ],
                [0.05, r * 0.45, r * 0.34, 0.02],
                bark,
                9,
                0.21,
            )
    for i in range(8):
        a = i * 2.4
        reach = rand(0.18, 0.47) * h
        start = path[2 if i % 2 else 3]
        mid = radial(start, reach * 0.41, a, h * 0.18)
        end = radial(mid, reach * 0.62, a + 0.32, h * rand(0.05, 0.25))
        tube(
            "bark",
            [start, mid, radial(mid, reach * 0.32, a + 0.23, 1.3), end],
            [r * 0.43, r * 0.31, r * 0.21, 0.02],
            bark,
            10,
            0.18,
        )
        crown(end, h * rand(0.14, 0.28), mul(c, rand(0.71, 1.3)), detail)
        for side in (-1, 1):
            q = radial(mid, reach * 0.47, a + side * 0.82, reach * 0.33)
            tube(
                "bark",
                [mid, radial(mid, reach * 0.32, a + side * 0.64, 0.7), q],
                [r * 0.24, r * 0.1, 0.01],
                bark,
                6,
            )
            crown(q, reach * 0.39, c, detail * 0.4)
    crown(top, 0.34 * h, c, detail * 1.9)


def garden(p, count, radius):
    for _ in range(count):
        q = radial(p, rand(0, radius), rand(0, tau))
        a = rand(0, tau)
        h = rand(0.16, 0.68)
        col = choice([leaf, moss, spring])
        for i in range(6):
            leaf_blade(
                q,
                a + i * 2.4,
                h * rand(0.32, 0.83),
                0.06,
                h * rand(0.15, 1),
                mul(col, rand(0.5, 1.08)),
                droop=0.065,
            )
        if rand(0, 1) < 0.25:
            tip = radial(q, h * 0.26, a, h)
            tube("leaves", [q, tip], 0.006, moss, 3)
            petal = choice([(0.73, 0.16, 0.29), (0.98, 0.48, 0.045), (1, 0.91, 0.67)])
            for j in range(5):
                leaf_blade(tip, tau * j / 5, 0.062, 0.025, 0.052, petal, droop=-0.011)


def ridge():
    for layer in range(3):
        n = 144
        base = [rand(-5, 5) for i in range(n)]
        rows = []
        for j in range(10):
            ring = []
            for i in range(n):
                a = -tau * i / n
                h = (
                    17
                    + layer * 11
                    + 11 * sin(7 * a + 0.5 + layer * 4)
                    + 7 * sin(13 * a + layer * 0.4)
                    + base[i]
                    - 4 * max(0, sin(a)) ** 4
                )
                ring.append(
                    radial(
                        (0, 0, 0),
                        58 + layer * 34 + j * 2 + rand(-3, 3) + 48 * max(0, cos(a)) ** 16,
                        a,
                        -9 + (h + 9) * j / 9 + rand(-1.6, 1.6),
                    )
                )
            rows.append(ring)
        grid(
            "vista",
            [row[10:-9] for row in rows],
            (0.1, 0.19, 0.218),
            False,
            lambda j, i: rand(0.52, 1.3) * (1 + max(j - 7, 0) * 0.62),
        )
