"""Draw the Rainharp belt and arrival lettering.

Run with Python, Pillow and numpy on a Mac with the system Baskerville face.
The game reads the 768 by 1024 strip as straight-alpha RGBA.
"""

import argparse
import math
import random
from pathlib import Path

import numpy as np
from PIL import Image, ImageChops, ImageDraw, ImageFilter, ImageFont, ImageOps

S = 3
FONT = "/System/Library/Fonts/Supplemental/Baskerville.ttc"
GOLD = [
    (12, 8, 8),
    (72, 39, 18),
    (145, 90, 43),
    (204, 157, 85),
    (255, 227, 154),
    (255, 253, 220),
]
STEEL = [
    (6, 8, 11),
    (20, 19, 23),
    (49, 45, 42),
    (88, 85, 78),
    (149, 140, 123),
    (212, 202, 178),
]
IVORY = [
    (69, 29, 10),
    (138, 73, 21),
    (205, 132, 43),
    (255, 206, 93),
    (255, 244, 176),
    (255, 255, 255),
]
JADE = [
    (2, 9, 18),
    (4, 37, 45),
    (9, 102, 110),
    (33, 190, 166),
    (162, 255, 212),
    (255, 255, 255),
]


def blank(w, h):
    return Image.new("RGBA", (w * S, h * S))


def mask(im):
    return Image.new("L", im.size)


def values(m):
    return np.asarray(m, dtype=np.float32) / 255


def image(data):
    return Image.fromarray(np.clip(data, 0, 255).astype(np.uint8))


def coords(im):
    y, x = np.indices((im.height, im.width), dtype=np.float32)
    return (x + 0.5) / S, (y + 0.5) / S


def palette(x, stops):
    return np.stack(
        [np.interp(x, np.linspace(0, 1, len(c)), c) for c in zip(*stops)], axis=-1
    ).astype(np.float32)


def colour(im, m, c, opacity=1.0, offset=(0, 0)):
    layer = (
        Image.new("RGBA", im.size, c)
        if isinstance(c, tuple)
        else image(c).convert("RGBA")
    )
    if opacity < 1:
        m = m.point(lambda n: n * opacity)
    layer.putalpha(m)
    im.alpha_composite(layer, tuple(round(n * S) for n in offset))


def lighting(im, m, c, ramps):
    rgb = np.asarray(im, dtype=np.float32).copy()
    for rad, amt in ramps:
        glow = values(blur(m, rad)) * amt
        rgb[:, :, :3] += glow[:, :, None] * np.array(c)
    im.paste(image(rgb))


def blur(m, amount):
    return m.filter(ImageFilter.GaussianBlur(amount * S))


def noise(im, seed, layers):
    rng = np.random.default_rng(seed)
    field = np.zeros((im.height, im.width), np.float32)
    for period, weight in layers:
        x, y = period if isinstance(period, tuple) else (period, period)
        grid = rng.normal(
            size=(max(round(im.height / S / y), 2), max(round(im.width / S / x), 2))
        ).astype(np.float32)
        field += weight * np.asarray(
            Image.fromarray(grid).resize(im.size, Image.Resampling.BICUBIC)
        )
    return field


def emboss(im, m, material=GOLD, bevel=1.2, depth=0.9, light=0.0, seed=5):
    box = m.getbbox()
    if not box:
        return
    l, t, r, b = box
    d = math.ceil((bevel * 2 + 4) * S)
    region = (max(0, l - d), max(0, t - d), min(r + d, im.width), min(b + d, im.height))
    part = im.crop(region)
    m = m.crop(region)
    x, y = coords(m)
    x += region[0] / S
    y += region[1] / S
    if depth:
        colour(part, blur(m, depth * 1.1), (5, 2, 2), 0.92, (0.2, depth * 1.5))
    height = values(blur(m, bevel * 0.62))
    dy, dx = np.gradient(height)
    dx *= S * bevel * 1.7
    dy *= S * bevel * 1.7
    z = 1 / np.sqrt(1 + dx * dx + dy * dy)
    direction = (0.46 + dx * 0.79 + dy * 0.97) * z
    buff = 0.045 * np.sin(x * 0.045 + y * 0.043) + 0.060 * np.sin(x * 0.158 - y * 0.09)
    buff += 0.034 * np.sin(x * 0.33 + y * 0.015)
    buff += noise(m, seed, [((6, 0.5), 0.043), (1.2, 0.032), (0.46, 0.036)])
    lightness = (
        0.244
        + direction * 0.41
        + 0.30 * np.maximum(0, direction - 0.36) ** 2
        + buff
        + light
    )
    lightness += 0.19 * np.sin(x * 0.058 + y * 0.06) ** 10
    colour(part, m, palette(lightness, material))
    im.paste(part, region[:2])


def curve(a, b, c, d):
    return [
        tuple(
            (1 - t) ** 3 * p
            + 3 * t * (1 - t) ** 2 * q
            + 3 * t * t * (1 - t) * r
            + t**3 * s
            for p, q, r, s in zip(a, b, c, d)
        )
        for t in (i / 40 for i in range(41))
    ]


def arc(x, y, r, start, end):
    return [
        (x + math.cos(a) * r, y + math.sin(a) * r)
        for a in np.linspace(math.radians(start), math.radians(end), 72)
    ]


def polygon(m, pts, c=255):
    ImageDraw.Draw(m).polygon([(round(x * S), round(y * S)) for x, y in pts], c)


def stroke(m, pts, width, c=255):
    ImageDraw.Draw(m).line(
        [(round(x * S), round(y * S)) for x, y in pts],
        c,
        max(1, round(width * S)),
        joint="curve",
    )


def oval(m, x, y, rx, ry, c=255):
    ImageDraw.Draw(m).ellipse(
        tuple(round(t * S) for t in (x - rx, y - ry, x + rx, y + ry)), c
    )


def ring(m, x, y, r, w):
    oval(m, x, y, r, r)
    oval(m, x, y, r - w, r - w, 0)


def diamond(m, x, y, w, h, c=255):
    polygon(m, [(x, y - h), (x + w, y), (x, y + h), (x - w, y)], c)


def star(m, x, y, w, h):
    polygon(
        m,
        [
            (x, y - h),
            (x + w * 0.15, y - h * 0.15),
            (x + w, y),
            (x + w * 0.15, y + h * 0.15),
            (x, y + h),
            (x - w * 0.15, y + h * 0.15),
            (x - w, y),
            (x - w * 0.15, y - h * 0.15),
        ],
    )


def glint(im, x, y, r=6, shade=(255, 239, 189)):
    m = mask(im)
    star(m, x, y, r, r * 0.79)
    oval(m, x, y, r * 0.2, r * 0.18)
    colour(im, blur(m, r * 0.28), shade, 0.68)
    colour(im, m, (255, 255, 241))


def jewel(im, x, y, rx, ry, material=JADE):
    m = mask(im)
    diamond(m, x, y, rx + 2.6, ry + 3.1)
    emboss(im, m, GOLD, 1.9, 1.0, 0.07)
    m = mask(im)
    diamond(m, x, y, rx + 1, ry + 1)
    colour(im, m, (23, 12, 10))
    for (a, b), i in zip([(-1, 1), (-1, -1), (1, -1), (1, 1)], [3, 4, 1, 2]):
        m = mask(im)
        polygon(m, [(x, y + b * ry), (x + a * rx, y), (x, y)], 255)
        colour(im, m, material[i])
    m = mask(im)
    diamond(m, x, y, rx * 0.53, ry * 0.55)
    colour(im, m, material[2])
    glint(im, x - rx * 0.45, y - ry * 0.37, 2.1)


def globe(blue):
    im = blank(128, 128)
    x, y = coords(im)
    u, v = (x - 64) / 63, (y - 64) / 63
    r = np.hypot(u, v)
    z = np.sqrt(np.clip(1 - r * r, 0, 1))
    a = np.arctan2(v, u)
    cloud = noise(
        im, 32 + blue, [(17, 0.48), (7, 0.28), (3, 0.16), (1, 0.07), (0.5, 0.025)]
    )
    swirl = np.sin(5 * a + 11 * r - 2 * cloud) * r
    eddy = np.sin(3 * swirl + 13 * r - 7.4 * cloud - 3 * u)
    light = 0.35 + 0.26 * v + 0.12 * cloud + 0.12 * swirl + 0.05 * eddy + 0.2 * (1 - z)
    light += 0.15 * np.exp(-(((r - 0.886) * 29) ** 2))
    light += 0.27 * np.exp(-((v - 0.78) ** 2 + u**2) * 9)
    light += 0.14 * np.exp(
        -(((v + 0.55 + u * 0.44 + 0.21 * swirl + 0.09 * eddy) * 6) ** 2)
    )
    light += 0.17 * np.exp(-(((r + 0.11 * cloud - 0.738) * 20) ** 2))
    stops = (
        [
            (2, 4, 21),
            (11, 19, 86),
            (5, 62, 170),
            (1, 124, 224),
            (14, 207, 255),
            (145, 252, 255),
            (244, 255, 255),
        ]
        if blue
        else [
            (18, 1, 8),
            (74, 3, 18),
            (153, 5, 21),
            (220, 17, 29),
            (255, 51, 43),
            (255, 111, 55),
            (255, 208, 122),
        ]
    )
    colour(im, image((r < 0.996) * 255), palette(light, stops))
    rng = random.Random(904 + blue)
    bubbles = mask(im)
    for _ in range(74):
        x1, y1 = rng.uniform(-54, 54), rng.uniform(-53, 51)
        if math.hypot(x1, y1) > 53:
            continue
        radius = rng.uniform(0.25, 1.2)
        oval(bubbles, x1 + 64, y1 + 67, radius, radius, rng.randrange(90, 255))
        if radius > 1.0:
            oval(bubbles, x1 + 64.1, y1 + 67.5, radius * 0.7, radius * 0.6, 0)
    lighting(
        im,
        bubbles,
        (180, 254, 255) if blue else (255, 160, 91),
        [(1.4, 0.85), (0, 0.74)],
    )
    return im


def gloss():
    im = blank(128, 128)
    x, y = coords(im)
    u, v = (x - 64) / 64, (y - 64) / 64
    r = np.hypot(u, v)
    a = np.arctan2(v, u)
    shade = (r < 1) * (
        0.65 * np.exp(-(((r - 0.985) * 23) ** 2))
        + 0.25 * np.exp(-(((v + 0.61) / 0.36) ** 2))
    )
    colour(im, image(255 * shade), (3, 6, 12))
    fresnel = (0.5 + 0.25 * np.sin(a * 4.4)) * np.exp(-(((r - 0.956) * 58) ** 2))
    reflection = np.exp(-(((r - 0.810) * 8) ** 2) - ((a + 2.15) * 2.65) ** 2)
    colour(im, image((fresnel + reflection * 0.77) * 255), (249, 248, 255))
    crown = mask(im)
    polygon(
        crown,
        curve((15, 47), (20, 19), (59, 0), (93, 17))
        + curve((93, 17), (80, 16), (62, 23), (45, 39))
        + curve((45, 39), (28, 51), (19, 56), (15, 47)),
    )
    alpha = (np.maximum(0, 0.84 - y / 62) ** 1.5) * 0.81
    colour(im, image(values(blur(crown, 0.75)) * alpha * 255), (247, 248, 255))
    sheen = mask(im)
    stroke(sheen, arc(64, 64, 52, 209, 246), 2.6)
    stroke(sheen, arc(64, 64, 55, 254, 282), 1.2, 146)
    stroke(sheen, arc(64, 64, 57, 351, 398), 1.5, 124)
    stroke(sheen, arc(64, 64, 56, 64, 112), 1.0, 138)
    oval(sheen, 21, 50, 2.8, 3.8, 183)
    colour(im, blur(sheen, 0.53), (252, 251, 255), 0.86)
    glint(im, 29, 25, 9, (209, 229, 255))
    return im


def current():
    im = blank(120, 120)
    x, y = coords(im)
    u, v = (x - 60) / 60, (y - 60) / 60
    r = np.hypot(u, v)
    cloud = noise(im, 145, [(18, 0.62), (6, 0.26), (2, 0.08)])
    curl = np.sin(2 * np.arctan2(v, u) + 6 * r + 0.76 * cloud)
    flow = r + 0.17 * curl + 0.085 * cloud
    mist = np.exp(-((flow - 0.52) * 5) ** 2)
    thread = np.exp(-((flow - 0.59) * 22) ** 2)
    edge = np.clip((0.88 - r) * 6, 0, 1)
    colour(im, image((155 * mist + 100 * thread) * edge), (255, 255, 255))
    return im


def pearl():
    im = blank(24, 24)
    m = mask(im)
    oval(m, 12, 12, 4, 4)
    colour(im, blur(m, 2.7), (255, 255, 255), 0.8)
    m = mask(im)
    stroke(m, arc(12, 12, 4, 175, 355), 1.5)
    oval(m, 10.1, 10, 1.7, 1.6)
    colour(im, m, (255, 255, 255))
    return im


def slot(i):
    im = blank(88, 88)
    x, y = coords(im)
    u, v = x - 44, y - 44
    r = np.hypot(u, v)
    a = np.arctan2(v, u)
    rng = random.Random(i * 145 + 2)
    colours = [
        [(3, 6, 16), (15, 12, 65), (32, 64, 160), (37, 158, 239), (174, 245, 255)],
        [(2, 8, 19), (5, 47, 63), (4, 137, 150), (24, 238, 216), (218, 255, 255)],
        [(15, 2, 7), (99, 11, 7), (212, 49, 9), (255, 145, 20), (255, 245, 117)],
        [(1, 12, 12), (3, 50, 24), (26, 137, 47), (140, 232, 58), (248, 255, 165)],
        [(4, 5, 9), (11, 12, 16), (23, 24, 27), (44, 46, 49), (64, 70, 73)],
    ][i]
    cloud = noise(im, 117 + i, [(11, 0.61), (5, 0.33), (2, 0.22), (0.7, 0.11)])
    rays = np.sin(3.2 * cloud + 8 * a - r * 0.2)
    light = np.clip(1.0 - r / 46.0, 0, 1) * 0.52 + cloud * 0.162 + rays * 0.051 + 0.133
    if i == 4:
        light = 0.16 + 0.18 * y / 88 + 0.07 * cloud
    cut = mask(im)
    outline = [
        (9, 1),
        (79, 1),
        (87, 9),
        (87, 79),
        (79, 87),
        (9, 87),
        (1, 79),
        (1, 9),
        (9, 1),
    ]
    polygon(cut, outline)
    colour(im, cut, palette(light, colours))
    if i != 4:
        sparks = mask(im)
        for _ in range(110):
            xx, yy = rng.uniform(9, 79), rng.uniform(9, 79)
            rr = rng.uniform(0.25, 0.78)
            oval(sparks, xx, yy, rr, rr, rng.randrange(50, 238))
        lighting(im, sparks, colours[-1], [(1.3, 1.4), (0, 0.93)])
    if i == 0:
        bolts = mask(im)

        def branch(x1, y1, x2, y2, w, split):
            steps = 13
            p = [(x1, y1)]
            for j in range(1, steps):
                f = j / steps
                p.append(
                    (
                        x1 + (x2 - x1) * f + rng.uniform(-2.9, 2.9),
                        y1 + (y2 - y1) * f + rng.uniform(-2.4, 2.4),
                    )
                )
            p.append((x2, y2))
            stroke(bolts, p, w, 245)
            if split:
                for k in (3, 7):
                    tx, ty = p[k]
                    branch(
                        tx,
                        ty,
                        tx + rng.uniform(-26, 22),
                        ty + rng.uniform(6, 23),
                        0.57,
                        False,
                    )

        for end in [(11, 34), (74, 70), (16, 69), (68, 15), (72, 45)]:
            branch(44, 40, *end, 1.04, True)
        lighting(im, bolts, (51, 153, 252), [(3.6, 1.6), (1.0, 1.7)])
        colour(im, bolts, (178, 239, 255), 0.78)
        bolt = mask(im)
        polygon(
            bolt,
            [
                (59, 8),
                (32, 34),
                (37, 35),
                (22, 49),
                (44, 45),
                (27, 80),
                (63, 39),
                (57, 39),
                (64, 32),
                (43, 38),
            ],
        )
        lighting(im, bolt, (49, 155, 255), [(8.0, 1.25), (2.35, 1.3)])
        colour(im, bolt, (235, 255, 255))
        stroke(bolt, [(60, 9), (41, 38), (53, 38), (30, 73)], 2.0)
        colour(im, bolt, (254, 255, 255), 0.62)
        glint(im, 48, 41, 12, (102, 199, 251))
        glint(im, 30, 39, 4.4)
    if i == 1:
        aura = mask(im)
        for k in range(4):
            stroke(aura, arc(44, 44, 28 + k * 4, 145 + 3 * k, 299 + k * 13), 1.2)
            stroke(aura, arc(44, 44, 28 + k * 4, 306 + 4 * k, 397 + k * 7), 0.64)
        lighting(im, aura, (86, 255, 218), [(2.8, 0.47), (0.85, 0.87)])

        def border(k):
            return [
                (44 + k * x0, 43 + k * y0)
                for x0, y0 in [
                    (0, -33),
                    (13, -25),
                    (26, -21),
                    (25, -6),
                    (23, 5),
                    (18, 15),
                    (11, 23),
                    (0, 32),
                    (-11, 23),
                    (-18, 15),
                    (-23, 5),
                    (-25, -6),
                    (-26, -21),
                    (0, -33),
                ]
            ]

        rim = mask(im)
        polygon(rim, border(1))
        polygon(rim, border(0.84), 0)
        lighting(im, rim, (64, 250, 231), [(4.6, 0.97), (1.0, 0.72)])
        surface = mask(im)
        polygon(surface, border(0.91))
        shade = (
            0.26
            + 0.25 * (u < 0)
            + 0.20 * np.cos((y + 0.34 * x) * 0.15)
            + 0.15 * r / 32
            + 0.055 * cloud
        )
        colour(im, surface, palette(shade, colours))
        emboss(
            im,
            rim,
            [
                (2, 48, 60),
                (4, 102, 108),
                (68, 184, 184),
                (115, 230, 226),
                (241, 255, 245),
                (255, 255, 255),
            ],
            2,
            0,
            0.16,
        )
        engraving = mask(im)
        stroke(engraving, border(0.76), 1.32)
        star(engraving, 44, 40, 17, 25)
        stroke(engraving, [(44, 13), (44, 72)], 1.8)
        lighting(im, engraving, (69, 255, 226), [(2.0, 0.84)])
        colour(im, engraving, (217, 255, 239))
        jewel(im, 44, 39, 5, 9)
        glint(im, 21, 23, 11)
        glint(im, 60, 54, 6)
    if i == 2:
        t = a - 0.015 * r
        rays = np.cos(13 * t + 1.6 * np.sin(t * 5)) ** 8 + np.cos(t * 23) ** 14 * 0.52
        lightness = (
            (0.44 + 0.56 * np.sin(a * 7) ** 2)
            * np.maximum(1.0 - (r - 12) / 32, 0.0)
            * rays
        )
        flame = np.maximum(
            0.0,
            1.0 - np.abs((r - 21 + cloud * 3 + np.sin(5 * a + 0.1 * r) * 3) * 0.125),
        )
        ignite = image(np.clip(lightness * 1.1 + flame, 0, 1) * values(cut) * 255)
        lighting(im, ignite, (255, 97, 5), [(3.8, 0.94), (0.5, 0.76)])
        lines = mask(im)
        for k in range(12):
            phi = k * math.pi / 6
            pts = []
            for rad in np.linspace(13, 36, 32):
                p = phi + 0.43 * math.sin((rad - 11) * 0.082) + rng.uniform(-0.02, 0.02)
                pts.append((44 + math.cos(p) * rad, 43 + math.sin(p) * rad))
            stroke(lines, pts, 1.28, rng.randrange(105, 250))
        lighting(im, lines, (255, 182, 32), [(1.9, 0.8), (0.2, 1.1)])
        orb = mask(im)
        oval(orb, 44, 43, 17, 17)
        colour(im, orb, palette(0.96 + 0.1 * cloud - 0.05 * r / 10, colours))
        ring1 = mask(im)
        ring(ring1, 44, 43, 18.3, 2.0)
        colour(im, ring1, (255, 247, 168))
        lighting(im, orb, (255, 132, 22), [(7, 0.68)])
        glint(im, 44, 43, 35, (255, 179, 73))
        glint(im, 28, 37, 8)
    if i == 3:
        leaf = mask(im)
        point = (68, 12)
        root = (28, 62)
        polygon(
            leaf,
            curve(root, (17, 14), (51, 31), point)
            + curve(point, (65, 47), (62, 70), root),
        )
        lighting(im, leaf, (42, 190, 20), [(5.0, 1.03)])
        colour(
            im,
            leaf,
            palette(
                0.52
                + 0.20 * np.sin((x + y) * 0.12)
                + 0.19 * cloud
                + 0.21 * (u + v < -1),
                colours,
            ),
        )
        vein = mask(im)
        stroke(vein, curve((15, 74), (37, 64), (44, 36), (67, 15)), 3.1)
        for k in range(4):
            q = 34 + k * 6
            s = 57 - 1.22 * k * 6
            stroke(
                vein,
                curve((q, s), (q + 7, s + 1), (q + 16, s - 2), (q + 20 - k * 4, s - 6)),
                1.54,
            )
            stroke(
                vein,
                curve((q, s), (q - 4, s - 2), (q - 5, s - 10), (q - 3, s - 18 + k * 2)),
                1.26,
            )
        stroke(vein, curve(root, (17, 14), (51, 31), point), 2.12)
        stroke(vein, curve(point, (65, 47), (62, 70), root), 1.37)
        lighting(im, vein, (121, 240, 54), [(3.0, 0.81)])
        colour(im, vein, (223, 255, 152))
        curl = mask(im)
        stroke(curl, curve((11, 50), (5, 72), (81, 79), (73, 37)), 1.48)
        stroke(curl, curve((14, 49), (10, 22), (35, 15), (46, 13)), 1.24)
        lighting(im, curl, (84, 250, 116), [(3.0, 1.68)])
        colour(im, curl, (224, 255, 95), 0.89)
        glint(im, 32, 55, 9)
        glint(im, 55, 22, 6)
        glint(im, 66, 59, 5)
    if i == 4:
        empty = mask(im)
        diamond(empty, 44, 44, 14, 18)
        diamond(empty, 44, 44, 12, 15, 0)
        star(empty, 44, 44, 7, 9)
        emboss(im, empty, STEEL, 1.48, 0.67, -0.11)
    shadow = mask(im)
    stroke(shadow, outline, 15)
    colour(im, ImageChops.multiply(blur(shadow, 2.5), cut), (5, 4, 8), 0.64)

    def inset(p):
        return [
            (p + (x - 1) * (86 - 2 * p) / 86 + 1, p + (y - 1) * (86 - 2 * p) / 86 + 1)
            for x, y in outline
        ]

    m = mask(im)
    stroke(m, inset(2), 5)
    emboss(im, m, STEEL, 2.0, 0.65, -0.04)
    m = mask(im)
    stroke(m, inset(4), 1.4)
    stroke(m, inset(1), 1.2)
    for k in range(4):

        def mapping(a, b, k=k):
            return (88 - a if k % 2 else a, 88 - b if k // 2 else b)

        polygon(
            m,
            [
                mapping(a, b)
                for a, b in [(4, 19), (4, 8), (9, 4), (24, 4), (12, 7), (8, 11)]
            ],
        )
    emboss(im, m, GOLD, 1.0, 0.52, 0.04)
    return im


def selection():
    im = blank(104, 128)
    m = mask(im)
    edge = [
        (18, 21),
        (86, 21),
        (95, 30),
        (95, 98),
        (86, 107),
        (18, 107),
        (9, 98),
        (9, 30),
        (18, 21),
    ]
    stroke(m, edge, 3.8)
    for flip in [-1, 1]:
        for end in [-1, 1]:
            x, y = 52 + flip * 43, 64 + end * 43
            polygon(
                m,
                [
                    (x, y - 24 * end),
                    (x - 2 * flip, y - 10 * end),
                    (x - 10 * flip, y - 2 * end),
                    (x - 24 * flip, y),
                    (x - 9 * flip, y + 2 * end),
                    (x + 2 * flip, y - 9 * end),
                ],
            )
        stroke(
            m,
            curve(
                (52, 9), (52 + flip * 8, 22), (52 + flip * 17, 15), (52 + flip * 36, 21)
            ),
            2.25,
        )
    colour(im, blur(m, 4), (255, 132, 0), 0.96)
    colour(im, blur(m, 1.85), (255, 210, 47))
    emboss(im, m, IVORY, 2.0, 0, 0.18)
    jewel(im, 52, 16, 6.1, 10.4, IVORY)
    for x, y, r in [(53, 15, 12), (11, 31, 9), (93, 97, 9), (69, 107, 6)]:
        glint(im, x, y, r)
    return im


def bezel():
    im = blank(231, 208)
    m = mask(im)
    oval(m, 130, 110, 75, 75)
    colour(im, m, palette(0.24 + noise(im, 53, [(4, 0.053), (0.8, 0.05)]), STEEL))
    m = mask(im)
    ring(m, 130, 110, 76, 15)
    emboss(im, m, STEEL, 4.0, 1.4)
    m = mask(im)
    ring(m, 130, 110, 76, 2.4)
    ring(m, 130, 110, 67, 3.8)
    emboss(im, m, GOLD, 1.8, 1.1, 0.035)
    m = mask(im)
    ring(m, 130, 110, 69.3, 1.24)
    ring(m, 130, 110, 73.8, 1.0)
    for angle in range(0, 360, 6):
        t = math.radians(angle)
        xx, yy = 130 + 71.5 * math.cos(t), 110 + 71.5 * math.sin(t)
        oval(m, xx, yy, 1.4, 1.4)
    emboss(im, m, GOLD, 1.0, 0.51, 0.05)
    # Wing vanes taper to an edge at the upper left.
    fins = mask(im)
    ridges = mask(im)
    for k in range(8):
        top = (14 + 4.0 * k, 25 + 14.2 * k)
        start = (78 + 3 * k, 104 + 9.1 * k)
        outside = curve(
            start, (42 + k * 5, 103 + k * 9), (23 + 4 * k, 76 + 13 * k), top
        )
        inside = curve(top, (20 + 4 * k, 51 + 13 * k), (71 + 4 * k, 65 + 13 * k), start)
        polygon(fins, outside + inside)
        middle = [
            ((p[0] + q[0]) * 0.5, (p[1] + q[1]) * 0.5)
            for p, q in zip(outside, inside[::-1])
        ]
        stroke(ridges, middle, 2.05)
    emboss(im, fins, STEEL, 3.0, 1.0, 0.045)
    emboss(im, ridges, GOLD, 1.1, 0.7, 0.04)
    frond = mask(im)
    centre = mask(im)
    for k in range(6):
        t = math.radians(-60 - k * 21)
        p0 = (130 + 71 * math.cos(t), 110 + 71 * math.sin(t))
        q0 = (130 + 85 * math.cos(t - 0.53), 110 + 85 * math.sin(t - 0.53))

        def leaf(s, t=t):
            return (130 + s * math.cos(t), 110 + s * math.sin(t))

        edge = curve(p0, leaf(80, t - 0.05), leaf(79, t - 0.37), q0)
        lower = curve(q0, leaf(67, t - 0.29), leaf(68, t - 0.17), p0)
        polygon(frond, edge + lower)
        stroke(
            centre,
            [
                ((p[0] + q[0]) * 0.5, (p[1] + q[1]) * 0.5)
                for p, q in zip(edge, lower[::-1])
            ],
            1.44,
        )
    emboss(im, frond, GOLD, 2.5, 1.5, -0.036)
    emboss(im, centre, IVORY, 1.0, 0.66, -0.05)
    scroll = mask(im)
    for path in [
        [(130, 23), (113, 51), (82, 20), (71, 11)],
        [(130, 23), (145, 48), (164, 31), (182, 20)],
        [(130, 182), (112, 174), (101, 201), (73, 186)],
        [(130, 182), (130, 199), (153, 180), (168, 179)],
        [(76, 170), (59, 165), (54, 145), (39, 138)],
        [(72, 59), (58, 67), (40, 47), (56, 36)],
        [(56, 36), (66, 28), (73, 40), (62, 44)],
        [(47, 88), (32, 76), (27, 96), (42, 105)],
        [(58, 113), (35, 90), (63, 79), (57, 64)],
        [(50, 128), (65, 119), (49, 106), (38, 122)],
        [(45, 133), (58, 168), (80, 133), (80, 166)],
        [(98, 176), (95, 186), (110, 189), (110, 181)],
    ]:
        stroke(scroll, curve(*path), 3.12)
    emboss(im, scroll, GOLD, 1.7, 1.0, 0.052)
    fine = mask(im)
    for k in range(3):
        stroke(fine, curve((131, 33), (106, 60 - k * 7), (88, 31), (73, 11)), 1.02)
        stroke(fine, curve((130, 40), (147, 57 - k * 6), (170, 34), (181, 21)), 1.02)
    for side in (-1, 1):
        for k in range(3):
            xx = 130 + side * (4 + 4 * k)
            stroke(fine, [(xx, 33 + 2 * k), (xx, 45)], 1.35)
    stroke(fine, [(117, 38), (130, 9), (143, 38)], 2.3)
    stroke(fine, [(121, 185), (130, 198), (139, 185)], 1.96)
    emboss(im, fine, GOLD, 0.95, 0.54, 0.07)
    jewel(im, 130, 31, 6.6, 12.5)
    jewel(im, 130, 185, 5.7, 8)
    jewel(im, 49, 109, 6.2, 15.0)
    for xx, yy in ((70, 71), (161, 47), (91, 166)):
        glint(im, xx, yy, 4.2)
    return im


ORDER = (1, 3, 0, 2)


def roles(im):
    for x, name, shade, ink in [
        (475, "ATTACK", (42, 15, 12), (255, 209, 127)),
        (293, "DEFENCE", (7, 27, 34), (175, 247, 236)),
    ]:
        edge = mask(im)
        plate = mask(im)
        pts = [
            (x + u, v)
            for u, v in [
                (-88, 55),
                (-78, 25),
                (-59, 18),
                (59, 18),
                (78, 25),
                (88, 55),
                (-88, 55),
            ]
        ]
        polygon(plate, pts)
        colour(im, plate, shade)
        stroke(edge, pts, 3.8)
        emboss(im, edge, GOLD, 1.3, 1.2)
        glyph = mask(im)
        font = ImageFont.truetype(FONT, 21 * S, index=1)
        ImageDraw.Draw(glyph).text(
            ((x + 13) * S, 36 * S), name, font=font, anchor="mm", fill=255
        )

        def icon(points, x=x):
            return [(x - 56 + a, 37 + b) for a, b in points]

        if name == "DEFENCE":
            polygon(
                glyph, icon([(-9, -7), (0, -10), (9, -7), (7, 4), (0, 11), (-7, 4)])
            )
            polygon(
                glyph, icon([(-6, -5), (0, -7), (6, -5), (4, 3), (0, 7), (-4, 3)]), 0
            )
        else:
            for d in (-1, 1):
                stroke(glyph, icon([(-9 * d, 10), (8 * d, -8)]), 3.3)
                stroke(glyph, icon([(-10 * d, 0), (-d, 9)]), 2.6)
                polygon(glyph, icon([(10 * d, -11), (4 * d, -8), (8 * d, -4)]))
        colour(im, blur(glyph, 2.1), ink, 0.28)
        colour(im, glyph, ink)


def railing():
    im = blank(768, 208)
    _, y = coords(im)
    plate = mask(im)
    path = [
        (129, 72),
        (184, 53),
        (213, 58),
        (357, 58),
        (384, 49),
        (411, 58),
        (555, 58),
        (584, 53),
        (639, 72),
        (642, 157),
        (562, 173),
        (407, 173),
        (384, 182),
        (361, 173),
        (206, 173),
        (126, 157),
        (129, 72),
    ]
    polygon(plate, path)
    surface = noise(im, 42, [(13, 0.036), (3, 0.044), (0.54, 0.054)])
    colour(im, plate, palette(0.176 + surface + np.cos(y * 0.11) * 0.049, STEEL))
    thick = mask(im)
    stroke(thick, path, 8)
    emboss(im, thick, STEEL, 2.0, 1.2, 0.03)
    m = mask(im)
    stroke(m, path, 2.1)
    stroke(m, [(165, 62), (603, 62)], 2.4)
    stroke(m, [(167, 161), (601, 161)], 2.65)
    stroke(m, [(189, 167), (579, 167)], 1.28)
    for k in range(4):
        xx = 246 + 92 * k
        for sign in (-1, 1):
            stroke(
                m,
                curve(
                    (xx + sign * 9, 162),
                    (xx + sign * 14, 154),
                    (xx + sign * 24, 183),
                    (xx + sign * 43, 168),
                ),
                1.1,
            )
        for t in range(-4, 5):
            oval(m, xx + t * 8, 57, 1.55, 1.55)
    emboss(im, m, GOLD, 1.3, 1.0, 0.03)
    gem = mask(im)
    for xx in (200, 292, 384, 476, 568):
        stroke(gem, [(xx, 64), (xx, 151)], 2.51)
        diamond(gem, xx, 63, 5.4, 8)
        diamond(gem, xx, 158, 5.1, 8)
    emboss(im, gem, GOLD, 1.3, 0.91)
    for xx in (200, 292, 476, 568):
        jewel(im, xx, 61, 2.45, 3.9)
    for k in range(4):
        xx = 246 + 92 * k
        m = mask(im)
        pts = [
            (xx - 25, 158),
            (xx + 25, 158),
            (xx + 16, 174),
            (xx, 193),
            (xx - 16, 174),
            (xx - 25, 158),
        ]
        polygon(m, pts)
        colour(im, m, (8, 8, 11))
        m = mask(im)
        stroke(m, pts, 3.9)
        emboss(im, m, GOLD, 1.72, 0.6)
        digit = mask(im)
        f = ImageFont.truetype(FONT, round(30 * S), index=1)
        ImageDraw.Draw(digit).text(
            (xx * S, 170 * S), str(k + 1), font=f, anchor="mm", fill=255
        )
        colour(im, blur(digit, 2.0), (255, 169, 74), 0.63)
        colour(im, digit, (255, 243, 202))
    top = mask(im)
    wire = mask(im)
    for side in (-1, 1):

        def p(a, b, side=side):
            return (384 + a * side, b)

        stroke(top, curve(p(0, 34), p(20, 66), p(40, 34), p(74, 49)), 3.1)
        stroke(top, curve(p(0, 38), p(27, 65), p(29, 48), p(49, 56)), 3.12)
        for k in range(3):
            stroke(
                wire, curve(p(k * 3, 40), p(15, 26 + 7 * k), p(32, 59), p(50, 27)), 1.63
            )
        stroke(wire, curve(p(0, 184), p(24, 166), p(42, 201), p(72, 174)), 1.84)
        stroke(wire, curve(p(0, 189), p(23, 172), p(41, 196), p(66, 180)), 1.28)
    emboss(im, top, GOLD, 1.55, 0.76, 0.045)
    emboss(im, wire, GOLD, 0.81, 0.56, 0.05)
    roles(im)
    jewel(im, 384, 45, 7, 12)
    jewel(im, 384, 182, 5.2, 9)
    left = bezel()
    im.alpha_composite(left, (0, 0))
    im.alpha_composite(ImageOps.mirror(left), ((768 - 231) * S, 0))
    screen = blank(768, 208)
    alpha = im.getchannel("A")
    colour(screen, blur(alpha, 5.1), (8, 5, 7), 0.76, (0, 4))
    colour(screen, blur(alpha, 1.4), (4, 1, 1), 0.98, (0, 2.2))
    screen.alpha_composite(im)
    return screen


def ornament():
    im = blank(768, 56)
    edge = mask(im)
    x, _ = coords(im)
    for s in (-1, 1):

        def p(a, b, s=s):
            return (384 + a * s, b)

        stroke(edge, [p(15, 27), p(315, 27)], 1.68)
        for f in (-1, 1):
            stroke(
                edge, curve(p(15, 27), p(32, 27 + f * 20), p(50, 27), p(129, 27)), 1.53
            )
        diamond(edge, *p(74, 27), 5.2, 4.3)
        diamond(edge, *p(127, 27), 3.5, 3.5)
        diamond(edge, *p(172, 27), 2.5, 2.5)
        diamond(edge, *p(31, 27), 7.8, 3.3)
        stroke(edge, [p(6, 21), p(15, 27), p(6, 33)], 1.54)
    star(edge, 384, 27, 9, 20)
    fade = 1 - np.clip((np.abs(x - 384) - 110) / 213, 0, 1)
    edge = image(values(edge) * 255 * fade)
    colour(im, blur(edge, 3.0), (14, 7, 3), 0.87, (0, 2))
    colour(im, blur(edge, 1.2), (24, 10, 5), 0.89, (0, 1))
    colour(im, edge, (255, 219, 140))
    glint(im, 384, 27, 9)
    return im


def title(name, rule):
    im = blank(768, 120)
    x, y = coords(im)
    m = mask(im)
    letters = []
    font_sizes = (68, 53) if len(name) > 15 else (77, 60)
    for c in name:
        f = ImageFont.truetype(FONT, font_sizes[int(not c.isupper())] * S, index=0)
        letters.append((c.upper(), f, f.getlength(c.upper()) + 4.2 * S))
    pos = (im.width - sum(a for _, _, a in letters) + 4.2 * S) / 2
    for c, f, a in letters:
        ImageDraw.Draw(m).text(
            (round(pos), 71 * S), c, font=f, anchor="ls", fill=255, stroke_width=1
        )
        pos += a
    assert 8 * S < m.getbbox()[0] and m.getbbox()[2] < 760 * S
    halo = m.filter(ImageFilter.MaxFilter(1 + S * 4))
    colour(im, blur(halo, 5.0), (17, 11, 9), 0.91, (0, 3))
    colour(im, blur(halo, 1.76), (11, 6, 5), 0.88, (0, 2))
    colour(im, m.filter(ImageFilter.MaxFilter(7)), (45, 23, 10))
    sheen = 0.08 * np.sin(x * 0.058 + y * 0.13) + 0.05 * np.sin(x * 0.16 - y * 0.04)
    col = palette(
        np.clip((y - 16) / 55, 0, 1) + sheen,
        [
            (255, 255, 214),
            (255, 241, 185),
            (255, 227, 149),
            (227, 170, 84),
            (255, 227, 147),
        ],
    )
    colour(im, m, col)
    line = mask(im)
    line = ImageChops.subtract(m, ImageChops.offset(m, 1, 3))
    colour(im, line, (255, 252, 226), 0.98)
    im.alpha_composite(rule, (0, 68 * S))
    return im


def enemy_frame():
    im = blank(512, 132)
    field = mask(im)
    polygon(
        field, [(40, 0), (472, 0), (417, 49), (406, 79), (256, 91), (106, 79), (95, 49)]
    )
    colour(im, blur(field, 9.5), (10, 7, 13), 0.94)
    iron = mask(im)
    for sign in (-1, 1):

        def p(a, b, sign=sign):
            return 256 + sign * a, b

        for t in (68, 80):
            stroke(iron, [p(0, t), p(153, t)], 3.2)
        stroke(iron, curve(p(115, 81), p(176, 77), p(148, 39), p(193, 7)), 4.1)
        stroke(iron, curve(p(144, 70), p(147, 24), p(198, 40), p(214, 17)), 2.8)
        stroke(iron, curve(p(90, 80), p(156, 91), p(163, 77), p(179, 50)), 2.6)
        stroke(iron, curve(p(0, 89), p(95, 87), p(128, 101), p(141, 32)), 1.9)
        diamond(iron, *p(155, 74), 10, 14)
        diamond(iron, *p(118, 87), 6, 4)
        diamond(iron, *p(129, 20), 4, 7)
    diamond(iron, 256, 90, 8, 7)
    emboss(im, iron, GOLD, 1.32)
    for x in (101, 411):
        jewel(im, x, 74, 6, 8)
    return im


def experience():
    im = blank(384, 116)
    field = mask(im)
    arch = curve((52, 65), (105, 12), (228, 15), (310, 63))
    polygon(field, arch + [(352, 76), (305, 88), (61, 88), (29, 66)])
    colour(im, blur(field, 7), (4, 3, 5), 0.84, (0, 4))
    _, y = coords(im)
    grain = noise(im, 17, [(1.2, 0.024), (7, 0.045)])
    enamel = palette(
        np.clip(0.65 - y * 0.007 + grain, 0, 1),
        [(7, 6, 12), (14, 26, 33), (17, 61, 62)],
    )
    colour(im, field, enamel)
    metal = mask(im)
    stroke(metal, arch, 3.6)
    stroke(metal, curve((85, 52), (122, 18), (235, 17), (275, 52)), 1.7)
    for h in (65, 87):
        stroke(metal, [(54, h), (307, h)], 4.4)
    for side in (-1, 1):

        def p(a, b, side=side):
            return 180 + side * a, b

        stroke(metal, curve(p(74, 87), p(167, 95), p(153, 49), p(175, 39)), 4.8)
        stroke(metal, curve(p(85, 65), p(145, 71), p(128, 24), p(177, 24)), 3.6)
        stroke(metal, curve(p(110, 63), p(143, 59), p(143, 78), p(174, 67)), 2.8)
        stroke(metal, curve(p(94, 88), p(148, 88), p(134, 108), p(171, 82)), 2.6)
        stroke(metal, curve(p(64, 46), p(108, 24), p(139, 86), p(101, 57)), 2.1)
        diamond(metal, *p(74, 47), 10, 4)
        diamond(metal, *p(141, 76), 16, 11)
    emboss(im, metal, GOLD, 1.5, 1.1)
    jewel(im, 39, 68, 13, 23)
    jewel(im, 321, 76, 8, 11)
    jewel(im, 180, 24, 5, 8)
    glint(im, 34, 60, 9)
    glint(im, 228, 30, 4)
    return im


def experience_fill():
    im = blank(240, 16)
    x, y = coords(im)
    light = 0.61 + 0.16 * np.cos((y - 5) * 0.34) + 0.11 * np.sin(x * 0.056)
    light += noise(im, 49, [(3, 0.036), (0.6, 0.06)])
    im.paste(image(palette(light, IVORY)))
    return im


def render():
    strip = Image.new("RGBA", (768, 1024))

    def add(im, x, y):
        strip.paste(
            im.resize((im.width // S, im.height // S), Image.Resampling.LANCZOS), (x, y)
        )

    add(railing(), 0, 0)
    add(enemy_frame(), 0, 888)
    add(globe(False), 0, 208)
    add(globe(True), 128, 208)
    add(gloss(), 256, 208)
    m = blank(128, 8)
    edge = mask(m)
    stroke(edge, curve((0, 3), (18, 7), (88, -1), (127, 4)), 1.42)
    colour(m, blur(edge, 1.22), (255, 230, 202), 0.91)
    colour(m, edge, (255, 246, 210))
    add(m, 384, 208)
    add(experience(), 384, 218)
    add(experience_fill(), 520, 980)
    for i in range(5):
        add(slot(i), i * 88, 336)
    add(selection(), 448, 336)
    add(current(), 560, 336)
    add(pearl(), 688, 336)
    line = ornament()
    add(line, 0, 824)
    for i, name in enumerate(["Aelthirion", "Plains of Havoc", "Veyrath Mountains"]):
        add(title(name, line), 0, 464 + i * 120)
    return strip


def proof(strip):
    im = Image.new("RGBA", (768, 576), (50, 59, 63))
    for k in range(3):
        y = 464 + k * 120
        im.alpha_composite(strip.crop((0, y, 768, y + 120)), (0, 9 + k * 112))
    bar = strip.crop((0, 0, 768, 208))
    for i, h in enumerate([128, 78]):
        x = 66 + 508 * i
        bar.alpha_composite(
            strip.crop((128 * i, 336 - h, 128 * i + 128, 336)), (x, 174 - h)
        )
        if h < 128:
            w = round(math.sqrt(64**2 - (64 - h) ** 2))
            bar.alpha_composite(
                strip.crop((384, 208, 512, 216)).resize((w * 2, 8)),
                (x + 64 - w, 170 - h),
            )
        bar.alpha_composite(strip.crop((256, 208, 384, 336)), (x, 46))
    for k in range(4):
        bar.alpha_composite(
            strip.crop((88 * ORDER[k], 336, 88 * ORDER[k] + 88, 424)),
            (202 + 92 * k, 66),
        )
    bar.alpha_composite(strip.crop((448, 336, 552, 464)), (194, 46))
    im.alpha_composite(bar, (0, 354))
    return im.convert("RGB")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "output", nargs="?", type=Path, default=Path(__file__).with_suffix(".rgba")
    )
    parser.add_argument(
        "--proof",
        type=Path,
        help="Also write a preview of the assembled belt and the three titles.",
    )
    args = parser.parse_args()
    belt = render()
    args.output.write_bytes(belt.tobytes())
    if args.proof:
        proof(belt).save(args.proof)
