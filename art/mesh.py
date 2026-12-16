"""Small mesh vocabulary shared by the Blender scene and Exact. Metres, Z up."""

import struct
from collections import defaultdict
from math import cos, pi, sin, sqrt, tau

meshes = defaultdict(lambda: ([], []))
part = "Terrace"


def group(name):
    global part
    part = name


def add(a, b):
    return (a[0] + b[0], a[1] + b[1], a[2] + b[2])


def sub(a, b):
    return (a[0] - b[0], a[1] - b[1], a[2] - b[2])


def mul(a, s):
    return (a[0] * s, a[1] * s, a[2] * s)


def unit(a):
    d = sqrt(sum(x * x for x in a))
    return mul(a, 1 / d) if d > 1e-8 else (0, 0, 1)


def cross(a, b):
    return (
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    )


def radial(p, r, a, h=0):
    return add(p, (r * cos(a), r * sin(a), h))


def grid(mat, rows, col, loop=True, tint=None):
    vs, ix = meshes[(part, mat)]
    start = len(vs)
    n = len(rows[0])
    for j, row in enumerate(rows):
        for i, p in enumerate(row):
            a = row[(i + 1) % n if loop else min(i + 1, n - 1)]
            b = row[i - 1 if loop else max(i - 1, 0)]
            normal = unit(
                cross(
                    sub(a, b),
                    sub(rows[min(j + 1, len(rows) - 1)][i], rows[max(0, j - 1)][i]),
                )
            )
            vs.append((p, normal, mul(col, tint(j, i)) if tint else col))
            if j and (loop or i < n - 1):
                k = start + j * n + i
                l = start + j * n + (i + 1) % n
                ix.extend((k - n, l - n, k, k, l - n, l))


def patch(mat, pts, c):
    grid(mat, [[pts[0], pts[1]], [pts[3], pts[2]]], c, False)


def lathe(mat, p, profile, c, n=16, stretch=1, angle=0, flute=0):
    rows = []
    for h, r in profile:
        row = []
        for i in range(n):
            t = tau * i / n
            a = r * cos(t) * (1 + flute * (i % 2))
            b = r * sin(t) * stretch * (1 + flute * (i % 2))
            row.append(
                add(
                    p,
                    (
                        a * cos(angle) - b * sin(angle),
                        a * sin(angle) + b * cos(angle),
                        h,
                    ),
                )
            )
        rows.append(row)
    grid(mat, rows, c)


def orb(mat, p, r, c, n=10, s=1, z=1, angle=0):
    lathe(
        mat,
        p,
        [
            (r * z * sin(a), max(0.0001, r * cos(a)))
            for a in [pi * (i / (n // 2) - 0.5) for i in range(n // 2 + 1)]
        ],
        c,
        n,
        s,
        angle,
    )


def tube(mat, path, r, c, n=7, ridge=0):
    rows = []
    up = (0, 0, 1) if abs(unit(sub(path[1], path[0]))[2]) < 0.9 else (0, 1, 0)
    for j, p in enumerate(path):
        axis = unit(sub(path[min(j + 1, len(path) - 1)], path[max(j - 1, 0)]))
        side = unit(cross(up, axis))
        up = unit(cross(axis, side))
        radius = r[j] if isinstance(r, list) else r
        row = []
        for i in range(n):
            t = tau * i / n
            a = radius * (
                1
                + ridge
                * (
                    0.54 * sin(5 * t + j * 0.3)
                    + 0.36 * cos(t * 9 - j * 0.18)
                    + 0.36 * sin(3 * t)
                )
            )
            row.append(add(p, add(mul(side, a * cos(t)), mul(up, a * sin(t)))))
        rows.append(row)
    grid(
        mat,
        rows,
        c,
        True,
        (lambda j, i: 0.86 + 0.12 * cos(5 * tau * i / n + j * 0.3)) if ridge else None,
    )


def curve(mat, points, r, c, n=6, m=10):
    def sample(t):
        a, b, d = points
        return add(add(mul(a, (1 - t) ** 2), mul(b, 2 * t * (1 - t))), mul(d, t * t))

    tube(mat, [sample(i / m) for i in range(m + 1)], r, c, n)


def ring(mat, p, r, w, c, n=36):
    tube(mat, [radial(p, r, tau * i / n) for i in range(n + 1)], w, c, 5)


def save(file):
    with open(file, "wb") as f:
        for (name, mat), (v, ix) in meshes.items():
            f.write(
                struct.pack("<24s16sII", name.encode(), mat.encode(), len(v), len(ix))
            )
            f.writelines(
                struct.pack(
                    "<6f4B",
                    p[0],
                    p[2],
                    -p[1],
                    n[0],
                    n[2],
                    -n[1],
                    *(min(255, max(0, round(x * 255))) for x in c[:3]),
                    round(255 * c[3]) if len(c) == 4 else 255,
                )
                for p, n, c in v
            )
            f.write(struct.pack(f"<{len(ix)}I", *ix))
    print(
        len(meshes),
        "batches,",
        sum(len(t) // 3 for v, t in meshes.values()),
        "triangles",
    )
