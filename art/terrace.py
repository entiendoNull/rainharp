import sys
from math import cos, pi, sin, tau
from random import choice, seed
from random import uniform as rand

import reach
import skywalk
from grove import (
    bark,
    copper,
    crown,
    garden,
    leaf,
    leaf_blade,
    moss,
    ridge,
    rock,
    spray,
    spring,
    tree,
)
from mesh import (
    add,
    curve,
    grid,
    group,
    lathe,
    mul,
    orb,
    patch,
    radial,
    ring,
    save,
    tube,
)
from palace import (
    bridge,
    bronze,
    gold,
    ivory,
    light,
    pearl,
    pillar,
    pin,
    slate,
    sounding_board,
    spire,
)


def high_city():
    group("High City")
    ridge()
    for i in range(18):
        a = tau * i / 18
        x, y, _ = radial((0, 0, 0), rand(44, 59), a)
        if y > 25 and -21 < x < 22:
            continue
        if x > 28 and abs(y) < 28:
            y = 34 if y > 1 else -34
        rock((x, y + (7 if y > 28 else 0), -8), rand(10, 17), rand(13, 33), 1, slate)
        if i % 2 == 0:
            tree(x, y, 0, rand(1, 3), rand(19, 41), leaf, 0.22)
    for i in range(26):
        a = tau * i / 26
        x, y, z = radial((0, 0, 0), rand(31, 52), a)
        if y > 0 and -14 < x < 20:
            continue
        if x > 22 and abs(y - 1) < 23:
            y = 26 if y > 1 else -26
        r = rand(1.3, 3.8)
        h = rand(3, 14)
        # Leave room for the foot of the crag beyond the east parapet.
        if x > 0 and y > 0:
            x = skywalk.east_bank(x, y, r * 2.7)
        rock((x, y, -8), r * 2.7, h + 8, 1, slate)
        if i % 2:
            spire((x, y, h), r, r * rand(1.41, 2.1), 1)
        else:
            tree(x, y, h - 4, 2, rand(12, 21), choice([spring, copper, leaf]), 0.24)
    group("Aqueduct")
    bridge(-38, 23, 5, 20, 1.2, 1.22, 3, 0.22)
    bridge(27, 25.3, 8, 20, 1, 1.1, 3, -0.54)
    bridge(-26, -13, 4, 50, 3, 1.14, 6, -0.14)
    group("Harp Hall")
    for x, y, z, r, h in [
        (-12, 36, 4, 3.3, 6.6),
        (-16, 37, 6, 2.2, 7),
        (-6.9, 36.8, 5, 1.8, 5.1),
        (26.5, 37, 6, 3.0, 6),
        (29, 32, 6, 2.4, 8),
        (33, -19, 4, 3.6, 9),
        (-7, -17, 4, 4, 11),
    ]:
        rock((x, y, -9), r * 1.65, z + 9, 1, slate)
        spire((x, y, z), r, h, 2)
    for x, y in [(-20, 34), (29, 38)]:
        tree(x, y, -4, 4, 35, choice([spring, copper]), 0.93)
    for i in range(13):
        x = -5 + i * 2
        rock((x, 41, -9), rand(3, 5), 19, 1.05, slate)
    for x in [-1, 7, 15]:
        rock((x, 38, -9), 2.3 if x == 7 else 3.2, 19, 1.2, slate)
    for i in range(75):
        x = rand(-15, 26)
        y = rand(27, 34)
        rock((x, y, -3.7), rand(0.42, 2), rand(1.1, 3.35), 1, slate, 8)
    for x in [3, 11]:
        for j in [-1, 1]:
            for i in range(6):
                rock(
                    (x + j * rand(2.5, 3.2), 35 + rand(-0.4, 0.4), -6),
                    rand(0.65, 1.65),
                    rand(6, 15),
                    1.2,
                )
        lathe("stone", (x, 36, 10.85), [(-0.5, 3.05), (0, 3.14), (0.01, 0.01)], ivory, 24)
    sounding_board()
    spire((7, 58.55, 11.55), 2.43, 4.12, 1, True)
    spire((0.93, 32.47, 10.43), 1.12, 2.66)
    spire((14.86, 33.02, 10.77), 1.12, 2.66)
    for x, y, z, r in [
        (14.2, 20, 2.25, 2.6),
        (-18.7, 14, 1, 3),
        (-17, -9, 4, 3),
        (18, -12, 2, 3.5),
    ]:
        rock((x, y, -8), r * 2.3, z + 8)
        spire((x, y, z), r, 5.4, 1, True)
        tree(x + (4 if y < 0 else -2), y + 2, z - 3, 1.7, 14, copper if x > 0 else spring, 0.6)
    for j in [-1, 1]:
        for i in range(9):
            x = j * rand(13, 23)
            y = reach.bank(x, rand(-20, 28))
            rock((x, y, -7), rand(2, 5), rand(7.5, 8.5))
            crown((x, y, 1), rand(1, 3), moss, 0.75)
    group("Hanging Gardens")
    for j in range(90):
        x = choice([-1, 7, 15]) + rand(-1.25, 1.25)
        y = rand(32, 34)
        z = rand(-1, 9.5)
        r = rand(0.36, 1.43)
        rock((x, y, z - 3), r, 3, 1, slate, 8)
        crown((x, y - 0.55, z), r * 1.25, choice([leaf, moss, spring]), 0.19)
        for k in range(3):
            a = rand(0.8, 3.4)
            tube(
                "leaves",
                [
                    (x, y - r, z),
                    (x + 0.15, y - r - 0.3, z - a * 0.4),
                    (x - 0.1, y - r - 0.48, z - a),
                ],
                [0.08, 0.12, 0.012],
                moss,
                4,
            )
    for x, y, z in [
        (-8, 26, 3),
        (-18, 17, 4),
        (14, 28, 5),
        (17, 19, 4),
        (-10, 36, 8),
        (-16, 32.5, 9),
        (14, 37, 8),
        (-8, 24, 4),
    ]:
        crown((x, y, z), 3.4, choice([copper, spring, leaf]), 2.4)
    group("Water gardens")
    seed(36)
    for j in range(96):
        a = tau * j / 96
        x, y, _ = radial((0, 0, 0), rand(16, 26), a)
        if y > 0 and -10 < x < 16:
            continue
        y = reach.bank(x, y)
        if y > 8 and -18 < x < -7:
            x -= 6
        if y > 8 and 15 < x < 29:
            x = max(31, x + 7)
        r = rand(1.0, 4)
        h = rand(0.3, 4.7)
        rock((x, y, -4), r, h + 4, 1.25, slate, 10)
        crown((x, y, h), r * 0.82, choice([leaf, moss, spring]), 0.44)
    for j in range(30):
        x = rand(-15, 15)
        y = rand(-25, -17)
        if j % 3 == 0:
            tree(x, y, 0, 0.81, rand(6, 11), choice([spring, copper, leaf]), 0.24)
        else:
            rock((x, y, -4), rand(1, 3), rand(6, 9), 1, slate)
    # River meadows beneath each side arcade.
    group("Basin")
    patch(
        "water",
        [(-64, -60, -0.98), (64, -60, -0.98), (64, 74, -0.98), (-64, 74, -0.98)],
        (0.02, 0.21, 0.23),
    )


def patio():
    seed(62)
    group("Causeway")
    center = (-2, 1, 0)
    lathe(
        "stone",
        center,
        [(-8, 6), (-2.2, 6.6), (-0.78, 8.17), (-0.25, 8.15), (-0.08, 8.31), (-0.08, 0.001)],
        slate,
        96,
    )
    for i in range(10):
        r = i * 0.823
        count = round(tau * (r + 0.4) / 1.3)
        for k in range(count):
            a = tau * (k + 0.5 * (i % 2)) / count
            rows = []
            for radius, h in [
                (r + 0.012, -0.11),
                (r + 0.012, -0.02),
                (r + 0.028, 0),
                (r + 0.795, 0),
                (r + 0.81, -0.017),
                (r + 0.81, -0.11),
            ]:
                rows.append(
                    [
                        radial(
                            center, radius, a + tau * (1 - j / 5) / count + 0.002 * (j / 2.5 - 1), h
                        )
                        for j in range(6)
                    ]
                )
            grid(
                "stone",
                rows,
                mul((0.57, 0.51, 0.384) if i not in (4, 9) else slate, rand(0.78, 1.13)),
                False,
            )
    for i in [3.39, 3.94, 7.53, 8.1]:
        ring("gold", center, i, 0.023, gold, 160)
    for i in range(60):
        a = tau * i / 60
        p = radial(center, 7.78, a, 0.018)
        for k in [-1, 1]:
            curve(
                "gold",
                [radial(p, -0.39, a + pi / 2), radial(p, 0.38 * k, a), radial(p, 0.39, a + pi / 2)],
                0.017,
                gold,
                4,
                6,
            )
    for j in range(16):
        a = tau * j / 16
        for sign in (-1, 1):
            curve(
                "gold",
                [center, radial(center, 2, a + 0.23 * sign, 0.011), radial(center, 3.2, a, 0.012)],
                0.018,
                gold,
                4,
                8,
            )
    for j in range(36):
        a = tau * j / 36
        p = radial(center, 8.09, a, 0)
        if j == 5:
            pillar(p, 0.142, 0.7)
            pin(add(p, (0, 0, 0.7)), 0.093)
        if 2 <= j < 5 or 13 <= j < 34:
            pillar(p, 0.115, 0.61)
            pin(add(p, (0, 0, 0.62)), 0.065)
            tube(
                "stone",
                [radial(center, 8.09, a + i * tau / 180, 0.62) for i in range(6)],
                0.077,
                pearl,
                7,
            )
            for s in [-1, 1]:
                curve(
                    "gold",
                    [
                        p,
                        radial(p, 0.3, a + pi / 2, -0.12),
                        radial(center, 8.09, a + tau / 72, 0.62 if s > 0 else 0.19),
                    ],
                    0.026,
                    bronze,
                    4,
                    6,
                )
        if j % 3 == 0:
            garden((-7.56, 6.42, 0) if j == 12 else p if j else (5.66, -1.65, 0), 13, 0.44)
    # A shallow channel cut in the blue band of the paving.
    for s in (3.45, 3.86):
        ring("gold", center, s, 0.012, bronze, 160)
    group("Sanctuary")
    tree(-7.2, 1, -1.4, 2.26, 17, copper, 0.75)
    tree(8, -5, -1.8, 1.85, 17, leaf, 0.78)
    tube(
        "bark",
        [(-7, -0.8, -1), (-6, 0, 3), (-3, 1, 5.8), (0.2, 2, 6.4), (4, 2, 7.8), (9, 2, 13)],
        [2.4, 2, 1.32, 0.93, 0.68, 0.1],
        bark,
        24,
        0.29,
    )
    for i in range(22):
        x = rand(-6, 5)
        p = (x, rand(0.4, 2.7), 6.2 + x * 0.24)
        crown(p, rand(0.65, 1.85), choice([spring, moss, copper]), 0.35)
        if i % 2:
            q = add(p, (0.3, 0.01, -rand(0.7, 2.36)))
            curve("bark", [p, add(p, (0.14, 0.36, -1)), q], 0.018, leaf, 4)
            for j in range(5):
                spray(add(q, (0, 0, j * 0.32)), j, 0.24, moss)
    for p in [
        (-4, 1, 0.01),
        (-5.3, 3.36, 0.02),
        (3.75, 4, 0),
        (4, -2, 0),
        (-2.9, -4, 0),
        (-2, 8.3, 0),
    ]:
        garden(p, 56, 1.17)
        for _ in range(6):
            rock(
                radial(p, rand(0.1, 1), rand(0, tau), -0.12), rand(0.2, 0.6), rand(0.24, 0.58), 1.21
            )
    group("Kiln")
    p = (-2.55, 3.35, 0)
    lathe(
        "stone",
        p,
        [(0, 0.67), (0.14, 0.66), (0.25, 0.5), (0.69, 0.31), (0.79, 0.48)],
        pearl,
        18,
        flute=0.14,
    )
    lathe(
        "gold",
        p,
        [
            (0.71, 0.31),
            (0.83, 0.56),
            (1.04, 0.73),
            (1.12, 0.73),
            (1.12, 0.63),
            (0.94, 0.49),
            (0.93, 0.01),
        ],
        bronze,
        32,
    )
    for h, r in [(0.22, 0.55), (0.8, 0.52), (1.08, 0.73)]:
        ring("gold", add(p, (0, 0, h)), r, 0.035, gold)
    for i in range(12):
        a = tau * i / 12
        curve(
            "gold",
            [radial(p, 0.34, a, 0.33), radial(p, 0.64, a, 0.65), radial(p, 0.7, a, 1.28)],
            0.032,
            gold,
        )
    group("Rain harp")
    p = (4.37, 3.38, 0)
    lathe(
        "stone",
        p,
        [(0, 0.98), (0.18, 0.95), (0.36, 0.63), (0.46, 0.79), (0.48, 0.01)],
        ivory,
        22,
        0.58,
    )
    for h, r in [(0.11, 0.96), (0.29, 0.76), (0.452, 0.785)]:
        tube(
            "gold",
            [
                (p[0] + r * cos(a * 0.06283), p[1] + r * 0.58 * sin(a * 0.06283), h)
                for a in range(101)
            ],
            0.021,
            gold,
            6,
        )
    for side in [-1, 1]:
        curve(
            "gold",
            [
                (p[0] + side * 0.44, p[1], 0.38),
                (p[0] + side * 1.7, p[1], 1.61),
                add(p, (0, 0, 3.48)),
            ],
            0.071,
            gold,
            10,
            26,
        )
        curve(
            "gold",
            [(p[0] + side * 0.51, p[1], 0.42), (p[0] + side * 1.99, p[1], 2), add(p, (0, 0, 2.94))],
            0.042,
            bronze,
            7,
            22,
        )
        for i in range(4):
            q = (p[0] + side * 0.5, p[1] - 0.038, 0.42)
            curve(
                "gold",
                [
                    q,
                    (p[0] + side * (0.4 + i * 0.39), p[1] - 0.05, 1.1),
                    (p[0] + side * (0.93 + i * 0.047), p[1] - 0.05, 1.61 + 0.174 * i),
                ],
                0.019,
                gold,
            )
        curve(
            "gold",
            [
                (p[0] + side * 0.63, p[1], 0.46),
                (p[0] + side * 1.65, p[1], 1.66),
                add(p, (0, 0, 3.26)),
            ],
            0.02,
            bronze,
        )
    pin(add(p, (0, 0, 3.35)), 0.097)
    for j in range(-2, 3):
        q = add(p, (j * 0.317, 0, 1.65 - 0.22 * abs(j)))
        tube("gold", [q, (q[0], q[1], 3.24 - 0.38 * abs(j))], 0.012, bronze)
        lathe(
            "gold",
            q,
            [(-0.61, 0.003), (-0.35, 0.116), (-0.21, 0.13), (0.03, 0.012)],
            gold,
            10,
            0.34,
            flute=0.14,
        )
        orb("window" if j else "gold", q, 0.052, light if j else bronze, 8)
        curve(
            "gold",
            [add(q, (0, -0.013, 0)), add(q, (0, -0.089, -0.33)), add(q, (0, -0.012, -0.59))],
            0.009,
            bronze,
        )
        if j:
            tube(
                "rill",
                [
                    (q[0], q[1] - 0.051, q[2] + 0.013),
                    (q[0], q[1] - 0.107, q[2] - 0.26),
                    (q[0], q[1] - 0.091, 0.46),
                ],
                [0.007, 0.019, 0.008],
                (0.54, 0.87, 0.94),
                6,
            )
    group("Kiln sparks")
    orb("spark", (0, 0, 0), 0.011, (1, 0.49, 0.038), 6, 1, 1.8)
    group("Seed")
    leaf_blade((0, 0, 0), 0, 0.072, 0.022, 0.018, (0.99, 0.53, 0.077), droop=0.01)


if __name__ == "__main__":
    seed(62)
    high_city()
    patio()
    reach.build()
    skywalk.build(sys.argv[1])
    import realm
    realm.build(sys.argv[1])
    save(sys.argv[1])
