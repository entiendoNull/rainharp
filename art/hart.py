"""Cistern ward. Each part is modelled about its pivot with the muzzle towards +Y."""

from math import cos, pi, sin, tau
from random import uniform as rand

from grove import leaf_blade
from mesh import add, curve, grid, group, lathe, mul, orb, radial, ring, tube
from palace import bronze, gold, jade, light

obsidian = (0.033, 0.048, 0.067)
basalt = (0.112, 0.178, 0.207)
silk = (0.76, 0.66, 0.49)
opal = (0.34, 0.52, 0.56)
shine = (0.73, 0.98, 1)


def loft(rows, c, n=18):
    # Oval sections along the spine. Tilt the shoulders and tuck the waist.
    grid(
        "hide",
        [
            [(w * cos(a * tau / n), y, z - h * sin(a * tau / n)) for a in range(n)]
            for y, z, w, h in rows
        ],
        c,
        True,
        lambda j, i: 0.87 + 0.108 * cos(tau * i * 4 / n + j * 0.29) + 0.095 * cos(tau * i / n),
    )


def mane(p, end, r, c):
    mid = add(mul(p, 0.54), mul(end, 0.46))
    mid = add(mid, (0, 0.055, 0))
    tube("hide", [p, mid, end], [r, r * 0.68, 0.003], c, 6, 0.12)
    tube(
        "gold", [add(p, (0, r, 0)), add(mid, (0, 0.72 * r, 0)), end], [0.018, 0.009, 0.002], gold, 5
    )


def body():
    group("@hart")
    loft(
        [
            (-1.06, 0.08, 0.08, 0.16),
            (-0.95, 0.016, 0.32, 0.38),
            (-0.74, 0.01, 0.41, 0.437),
            (-0.47, 0.012, 0.346, 0.41),
            (-0.23, 0.025, 0.317, 0.406),
            (0.12, -0.008, 0.398, 0.487),
            (0.46, 0.018, 0.438, 0.552),
            (0.71, 0.056, 0.392, 0.537),
            (0.88, 0.16, 0.265, 0.334),
            (0.97, 0.24, 0.048, 0.08),
        ],
        basalt,
        26,
    )
    for k in (-1, 1):
        for i in range(5):
            y = 0.38 - i * 0.21
            a = (k * (0.298 + 0.042 * cos(i * 1.52)), y + 0.16, 0.32)
            b = (k * (0.42 + 0.04 * cos(i * 1.52)), y, 0.078)
            d = (k * (0.3 + 0.045 * cos(i * 1.52)), y - 0.13, -0.24)
            tube("hide", [a, b, d], [0.105, 0.074, 0.009], mul(opal, 1 - 0.076 * i), 6)
            tube("gold", [a, add(b, (k * 0.068, -0.04, 0)), d], 0.013, gold, 5)
        for i in range(12):
            y = rand(-0.95, 0.14)
            orb(
                "gold",
                (k * (0.336 - 0.043 * sin(6 * y)), y, rand(0.13, 0.31)),
                rand(0.018, 0.046),
                silk,
                6,
            )
    for i in range(8):
        y = 0.54 - i * 0.174
        mane((0, y, 0.404), (0.04 * sin(i), y - 0.23, 0.57 + 0.14 * cos(i * 0.6)), 0.117, opal)
    mane((0, -0.96, 0.21), (0, -1.34, 0.04), 0.127, silk)
    group("@neck")
    tube(
        "hide",
        [(0, 0, 0), (0, 0.164, 0.25), (0, 0.315, 0.52), (0, 0.394, 0.76)],
        [0.394, 0.32, 0.23, 0.184],
        opal,
        22,
        0.097,
    )
    for k in (-1, 1):
        for i in range(7):
            h = i * 0.109
            mane(
                (k * (0.205 - 0.07 * h), h * 0.52 + 0.145, h + 0.04),
                (k * (0.31 - 0.092 * h), h * 0.51 - 0.171, h - 0.305),
                0.137 - 0.06 * h,
                basalt if i % 2 else silk,
            )
        for i in range(5):
            h = i * 0.136
            mane(
                (k * 0.096, h * 0.47 - 0.123, h + 0.01),
                (k * 0.054, h * 0.48 - 0.49, h + 0.25),
                0.127,
                silk,
            )
        curve(
            "gold",
            [(k * 0.221, 0.39, 0.61), (k * 0.39, 0.27, -0.033), (0, 0.372, -0.22)],
            0.028,
            gold,
        )
    for i in range(6):
        h = i * 0.093
        mane((0, 0.26 + h * 0.54, h - 0.02), (0, 0.44 + h * 0.46, h - 0.34), 0.141, silk)
    orb("gold", (0, 0.454, -0.1), 0.177, gold, 10, 0.5, 1.43)
    orb("vein", (0, 0.513, -0.1), 0.106, shine, 8, 0.72, 1.65)


def face():
    group("@brow")
    loft(
        [
            (-0.218, 0.09, 0.062, 0.1),
            (-0.106, 0.108, 0.218, 0.248),
            (0.1, 0.078, 0.24, 0.248),
            (0.254, 0.018, 0.191, 0.209),
            (0.39, -0.07, 0.145, 0.143),
            (0.55, -0.118, 0.114, 0.098),
            (0.62, -0.146, 0.067, 0.061),
        ],
        silk,
    )
    orb("hide", (0, 0.567, -0.106), 0.108, obsidian, 12, 0.84, 0.64)
    for k in (-1, 1):
        orb("hide", (k * 0.199, 0.186, 0.094), 0.084, obsidian, 12, 1, 0.71)
        orb("vein", (k * 0.251, 0.223, 0.09), 0.041, shine, 9, 1, 0.72)
        tube(
            "gold",
            [(k * 0.117, 0.289, 0.144), (k * 0.227, 0.192, 0.189), (k * 0.26, 0.027, 0.164)],
            [0.013, 0.044, 0.008],
            gold,
        )
        tube(
            "hide",
            [(k * 0.076, 0.546, -0.172), (k * 0.128, 0.401, -0.145), (k * 0.159, 0.328, -0.14)],
            0.011,
            obsidian,
        )
        ear = [(k * 0.11, -0.041, 0.133), (k * 0.36, -0.113, 0.26), (k * 0.578, -0.191, 0.446)]
        tube("hide", ear, [0.061, 0.12, 0.004], opal, 8)
        tube(
            "hide",
            [add(ear[0], (0, 0.01, 0)), add(ear[1], (0, 0.081, 0)), ear[2]],
            [0.018, 0.06, 0.003],
            obsidian,
            7,
        )
        tube(
            "gold",
            [(0, 0.43, 0.075), (k * 0.135, 0.198, 0.238), (k * 0.153, -0.016, 0.299)],
            0.021,
            gold,
        )
        antler(k)
    orb("vein", (0, 0.257, 0.197), 0.061, shine, 7, 1, 1.42)
    tube("gold", [(0, 0.437, 0.055), (0, 0.239, 0.21), (0, 0.11, 0.41)], [0.01, 0.026, 0.004], gold)


def antler(k):
    def p(x, y, z):
        return k * x, y, z + (0.04 * sin(x * 5) if k < 0 else 0)

    beam = [
        p(0.145, -0.057, 0.201),
        p(0.251, -0.11, 0.45),
        p(0.439, -0.176, 0.58),
        p(0.772, -0.274, 0.687),
        p(1.043, -0.27, 0.982),
        p(1.142, -0.19, 1.256),
        p(1.121, 0.022, 1.48),
        p(1.023, 0.151, 1.593),
    ]
    tube("hide", beam, [0.11, 0.104, 0.082, 0.084, 0.064, 0.045, 0.027, 0.003], silk, 12, 0.14)
    tube(
        "gold",
        [add(v, (0, 0.074 - 0.009 * i, 0.031)) for i, v in enumerate(beam)],
        [0.027, 0.023, 0.022, 0.021, 0.015, 0.013, 0.008, 0.001],
        gold,
    )
    for a, b, c, d in [
        (1, (0.25, 0.04, 0.62), (0.21, 0.207, 0.77), (0.158, 0.328, 0.87)),
        (2, (0.5, -0.076, 0.835), (0.432, 0.06, 1.24), (0.305, 0.17, 1.43)),
        (3, (0.72, -0.227, 0.94), (0.8, -0.165, 1.26), (0.757, -0.03, 1.51)),
        (3, (0.98, -0.49, 0.78), (1.21, -0.57, 0.96), (1.32, -0.49, 1.13)),
        (4, (1.27, -0.312, 1.18), (1.42, -0.22, 1.47), (1.49, -0.034, 1.69)),
        (5, (0.945, -0.2, 1.49), (0.932, -0.05, 1.71), (0.978, 0.149, 1.88)),
    ]:
        tube("gold", [beam[a], p(*b), p(*c), p(*d)], [0.066, 0.047, 0.021, 0.001], gold, 9, 0.096)
        orb("window", p(*d), 0.021, light, 6)
        for l in range(3):
            leaf_blade(p(*b), l * 2.39 + k * 1.3, 0.148, 0.037, 0.14, light, "gold", 0.03)
    for i in (2, 3, 5):
        h = 0.19 + 0.095 * i
        drop = add(beam[i], (0, 0, -h))
        tube("gold", [beam[i], drop], 0.006, gold, 4)
        lathe("window", drop, [(-0.07, 0.001), (-0.021, 0.034), (0.064, 0.002)], light, 6)


def legs():
    for f in (True, False):
        group("@fore" if f else "@hind")
        p = (0, 0, 0)
        knee = (0, -0.074 if f else 0.16, -0.641)
        tube(
            "hide",
            [(0, 0, 0.097), (0, 0.08, -0.14), (0, 0.064, -0.324), knee],
            [0.159, 0.163 if f else 0.226, 0.125 if f else 0.184, 0.076],
            basalt,
            14,
            0.12,
        )
        orb("hide", p, 0.188 if f else 0.22, opal, 14, 1.35, 1.65)
        for k in (-1, 1):
            curve(
                "gold",
                [(k * 0.117, 0.076, 0.25), (k * 0.281, -0.091, -0.05), (k * 0.082, 0.076, -0.46)],
                0.016,
                gold,
            )
        orb("hide", knee, 0.099, obsidian)
        group("@shin" if f else "@hock")
        line = [
            p,
            (0, 0.03 if f else -0.223, -0.253),
            (0, 0.028 if f else -0.19, -0.37),
            (0, 0.045 if f else -0.151, -0.589),
            (0, 0.127 if f else -0.072, -0.705),
        ]
        tube("hide", line, [0.09, 0.076, 0.057, 0.058, 0.081], basalt, 11, 0.12)
        for a, b in [(1, 2), (3, 4)]:
            tube(
                "gold",
                [line[a], add(mul(line[a], 0.71), mul(line[b], 0.29))],
                [0.087, 0.072],
                gold,
                10,
            )
        lathe(
            "hide",
            line[-1],
            [(-0.076, 0.094), (-0.04, 0.097), (0.042, 0.077), (0.073, 0.057)],
            obsidian,
            10,
            1.45,
        )
        for k in (-1, 1):
            tube(
                "gold",
                [
                    (k * 0.054, 0.063, 0),
                    add(line[1], (k * 0.069, 0.013, 0)),
                    add(line[3], (k * 0.041, 0.037, 0)),
                ],
                0.012,
                bronze,
            )


def keeper():
    # Long saffron mantle, a mask of river reeds and a seed lantern.
    group("@keeper")
    lathe(
        "cloth",
        (0, 0, 0),
        [
            (0.019, 0.426),
            (0.27, 0.377),
            (0.82, 0.259),
            (1.17, 0.213),
            (1.31, 0.32),
            (1.41, 0.275),
            (1.49, 0.17),
        ],
        (0.47, 0.139, 0.028),
        36,
        1,
        flute=0.085,
    )
    for k in (-1, 1):
        palm = (0.412, 0.214, 1.12) if k > 0 else (-0.096, 0.34, 1.084)
        cuff = (0.356, 0.173, 1.065) if k > 0 else (-0.205, 0.284, 1.061)
        elbow = (k * 0.327, 0.079, 0.942)
        tube("cloth", [(k * 0.234, 0, 1.308), elbow, cuff], [0.129, 0.134, 0.093], jade, 12, 0.1)
        tube("gold", [cuff, add(mul(cuff, 0.7), mul(elbow, 0.3))], [0.109, 0.12], gold, 12)
        tube("cloth", [cuff, palm], [0.073, 0.052], bronze, 10)
        orb("hide", palm, 0.067, bronze, 9, 0.93, 1.23)
        for j in range(4):
            q = add(palm, (-0.037, 0.04, 0.04 - j * 0.024))
            tube("gold", [q, add(q, (0.082, 0.031, 0.003))], 0.011, gold, 6)
        for i in range(4):
            pos = (k * (0.274 - 0.041 * i), 0.18 + 0.032 * i, 1.412 - 0.022 * i)
            mane(pos, add(pos, (k * 0.057, 0.062, -0.15)), 0.039, silk)
    orb("window", (0, 0.368, 1.215), 0.049, light, 9, 1, 1.4)
    for k in range(18):
        a = k * tau / 18
        curve(
            "gold",
            [
                radial((0, 0, 0.053), 0.444, a),
                radial((0, 0, 0.73), 0.318, a + 0.087),
                radial((0, 0, 1.23), 0.243, a),
            ],
            0.007,
            gold,
            4,
        )
    for z in (0.062, 0.125, 1.17, 1.245):
        ring("gold", (0, 0, z), 0.436 - z * 0.15, 0.012, gold)
    # The hollow reed crown sits behind a narrow, chased bronze mask.
    lathe(
        "cloth",
        (0, 0, 0),
        [
            (1.225, 0.337),
            (1.36, 0.293),
            (1.46, 0.17),
            (1.65, 0.166),
            (1.774, 0.126),
            (1.855, 0.005),
        ],
        jade,
        30,
        1.08,
        flute=0.084,
    )
    for k in (-1, 1):
        lathe(
            "hide",
            (k * 0.106, 0.046, 0),
            [(0, 0.09), (0.062, 0.092), (0.13, 0.062)],
            obsidian,
            10,
            1.61,
        )
        for j in range(6):
            a = pi * 0.46 - j * 0.256
            base = (k * 0.193 * cos(a), -0.051, 1.60 + 0.173 * sin(a))
            tip = (k * (0.273 + 0.028 * cos(j)) * cos(a), -0.083, 1.61 + 0.377 * sin(a))
            tube(
                "gold",
                [base, add(mul(base, 0.61), mul(tip, 0.39)), tip],
                [0.007, 0.038, 0.001],
                gold,
                7,
            )
        curve(
            "gold",
            [(0, 0.148, 1.787), (k * 0.27, 0.157, 1.623), (k * 0.056, 0.282, 1.365)],
            0.017,
            gold,
        )
        for j in range(4):
            curve(
                "gold",
                [
                    (0, 0.31, 1.142 + j * 0.029),
                    (k * 0.262, 0.322, 1.245 + j * 0.029),
                    (k * 0.315, 0.129, 1.354 + j * 0.029),
                ],
                0.006,
                gold,
            )
    lathe(
        "gold",
        (0, 0.188, 0),
        [(1.39, 0.002), (1.48, 0.068), (1.576, 0.121), (1.675, 0.133), (1.752, 0.024)],
        bronze,
        14,
        0.62,
        flute=0.11,
    )
    for k in (-1, 1):
        tube(
            "hide",
            [(k * 0.008, 0.266, 1.555), (k * 0.059, 0.26, 1.577), (k * 0.129, 0.229, 1.636)],
            [0.002, 0.027, 0.001],
            obsidian,
            7,
        )
        orb("window", (k * 0.054, 0.284, 1.571), 0.012, light, 9, 1, 1.3)
        tube(
            "gold",
            [(k * 0.003, 0.272, 1.562), (k * 0.061, 0.272, 1.614), (k * 0.122, 0.241, 1.677)],
            [0.009, 0.017, 0.002],
            gold,
            7,
        )
        curve(
            "gold",
            [(k * 0.109, 0.234, 1.603), (k * 0.071, 0.272, 1.542), (0, 0.212, 1.404)],
            0.009,
            gold,
        )
    tube(
        "gold",
        [(0, 0.226, 1.812), (0, 0.278, 1.611), (0, 0.284, 1.495)],
        [0.002, 0.026, 0.004],
        gold,
        6,
    )
    orb("rill", (0, 0.29, 1.645), 0.018, shine, 8, 1, 1.41)
    tube("gold", [(0.428, 0.21, 0), (0.407, 0.22, 1.78)], 0.021, gold)
    for k in (-1, 1):
        curve(
            "gold",
            [(0.412, 0.22, 1.49), (0.415 + k * 0.204, 0.22, 1.81), (0.412, 0.22, 2.079)],
            0.016,
            gold,
        )
    orb("window", (0.412, 0.22, 1.786), 0.055, light, 9, 1, 2.5)


def build():
    body()
    face()
    legs()
    keeper()
    group("@rain")
    orb("spray", (0, 0, 0), 1, shine, 6, 1, 1.6)
    group("@arc")
    # Two hot threads across the front of the sweep, tapering at the ends.
    for layer in (0, 1):
        path, radii = [], []
        for j in range(81):
            u = j/80
            a = (u - .5) * 3.54
            r = 1 - .075*layer + .012*sin(a*7)
            path.append((r*sin(a), r*cos(a), .1*layer - .16*sin(a) + .022*sin(5*a)))
            radii.append(.001+(.009-.004*layer)*sin(pi*u)**.64)
        tube("vein",path,radii,(1,.85,.39),6)
    group("@note")
    tube("spray", [(0, 0, 0), (0, -0.066, -0.45), (0, -0.021, -1.16)], [0.01, 0.026, 0.018], shine)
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
    group("@shed")
    tube("hide", [(0, 0, -0.17), (0.024, 0, 0), (0, 0, 0.24)], [0.004, 0.095, 0.006], opal, 5)
    tube("gold", [(0, 0, -0.17), (0.091, 0, 0), (0, 0, 0.24)], [0.003, 0.014, 0.002], gold, 5)
