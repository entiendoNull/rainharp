"""Meshes for the spells and enemy attack warnings."""

from math import cos, pi, sin, tau

from mesh import group, meshes, orb, tube
from palace import light

shine = (0.73, 0.98, 1)


def charge():
    # The two veils share the tapered profile of exact-rpg-demo's spell_charge.
    vertices, indices = meshes[("@coil", "radiance")]
    for row in range(97):
        t = row / 96
        a = tau * (1.44 * t + 0.17 * sin(t * pi))
        edge = sin(t * pi)
        r = 1.17 - 0.85 * t**2 + 0.12 * sin(t * tau * 2)
        h = 0.12 + 0.67 * t + 1.27 * t**2
        n = cos(a), -sin(a), 0
        for col in range(13):
            v = col / 6 - 1
            arc = v * edge * 0.32
            radius = r + arc * 0.42
            point = radius * n[0], radius * n[1], h + arc
            core = (1 - v * v) ** 2
            alpha = (core * 0.24 + core**9 * 0.76) * edge
            k = len(vertices)
            vertices.append((point, n, (0.91, 0.96, 1, alpha)))
            if row < 96 and col < 12:
                indices.extend((k, k + 13, k + 1, k + 1, k + 13, k + 14))
    # Taper the sparks in the direction of their orbit.
    vertices, indices = meshes[("@glint", "radiance")]
    for j in range(7):
        a = tau * j / 6
        for i, (z, r, strength) in enumerate([(-1, 0, 0), (0.35, 1, 0.98), (1, 0, 0)]):
            k = len(vertices)
            normal = (cos(a), sin(a), 0)
            vertices.append(((r * cos(a), r * sin(a), z), normal, (1, 1, 1, strength)))
            if i == 1 and j < 6:
                indices.extend((k - 1, k, k + 3, k, k + 1, k + 3))


def build():
    charge()
    group("@rain")
    orb("spray", (0, 0, 0), 1, shine, 6, 1, 1.6)
    group("@bud")
    orb("bud", (0, 0, 0), 1, shine, 6, 1, 1.8)
    group("@arc")
    # Two hot threads across the front of the sweep, tapering at the ends.
    for layer in (0, 1):
        path, radii = [], []
        for j in range(81):
            u = j / 80
            a = (u - 0.5) * 3.54
            r = 1 - 0.075 * layer + 0.012 * sin(a * 7)
            path.append(
                (
                    r * sin(a),
                    r * cos(a),
                    0.1 * layer - 0.16 * sin(a) + 0.022 * sin(5 * a),
                )
            )
            radii.append(0.001 + (0.009 - 0.004 * layer) * sin(pi * u) ** 0.64)
        tube("vein", path, radii, (1, 0.85, 0.39), 6)
    group("@note")
    tube(
        "spray",
        [(0, 0, 0), (0, -0.066, -0.45), (0, -0.021, -1.16)],
        [0.01, 0.026, 0.018],
        shine,
    )
    orb("window", (0, 0, 0), 0.068, light, 9)
    # Taper the threads to hairlines where the water touches the hand.
    group("@thread")
    for j in range(4):
        path = []
        radii = []
        for i in range(73):
            u = i / 72
            a = tau * (u * 1.17 + j * 0.25)
            r = (0.102 + 0.13 * (j % 2)) * (sin(pi * u) ** 0.76)
            path.append((r * cos(a), u, r * sin(a)))
            radii.append(0.001 + (0.009 + 0.014 * (j % 2)) * sin(pi * u))
        tube("spray" if j % 2 else "rill", path, radii, shine, 6)
    group("@eddy")
    for j in range(3):
        path = []
        for i in range(61):
            u = i / 60
            a = tau * (1.12 * u + j / 3)
            r = 0.66 + 0.63 * sin(u * pi) + 0.088 * cos(a * 3)
            path.append((r * cos(a), r * sin(a), 0.12 + u * 2.85 + 0.149 * sin(3 * a)))
        tube(
            "spray" if j == 0 else "rill",
            path,
            [0.002 + 0.016 * sin(i * pi / 60) ** 2 for i in range(61)],
            shine,
            6,
        )
