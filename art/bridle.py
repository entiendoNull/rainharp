"""Rowan's bridle in the poll's bind pose. Measurements are in millimetres."""

import numpy as np


def bridle():
    leather = np.array([0.104, 0.035, 0.018])
    brass = np.array([0.79, 0.42, 0.109])
    points, normals, colours, triangles = [], [], [], []

    def unit(v):
        return v / np.linalg.norm(v, axis=-1, keepdims=True)

    def sweep(path, axis, width, thickness, colour, closed=False, band=False):
        # Flatten the leather across the face. Keep the rings round.
        p = np.array(path, float)
        tangent = np.roll(p, -1, axis=0) - np.roll(p, 1, axis=0)
        if not closed:
            tangent[0], tangent[-1] = p[1] - p[0], p[-1] - p[-2]
        if band:
            axis = np.cross(axis, tangent)
        across = unit(np.cross(tangent, axis))
        out = unit(np.cross(across, tangent))
        start = len(points)
        for i, centre in enumerate(p):
            for j in range(8):
                a = j * np.pi / 4
                x, y = np.cos(a) * out[i], np.sin(a) * across[i]
                points.append(centre + thickness * x + width * y)
                normals.append(unit(x / thickness + y / width))
                edge = width > thickness and j in (1, 7)
                colours.append(colour * (1.65 if edge else 1))
                if i or closed:
                    k = start + i * 8
                    prev = start + ((i - 1) % len(p)) * 8
                    h = (j + 1) % 8
                    triangles.extend(
                        [(prev + j, k + h, k + j), (prev + j, prev + h, k + h)]
                    )

    # Crown behind the ears, brow above the eyes, noseband above the nostrils.
    for path, axis, width, loop in [
        (
            [
                (103, 1816, 1132),
                (95, 1851, 1111),
                (82, 1874, 1101),
                (56, 1895, 1089),
                (27, 1913, 1085),
                (0, 1926, 1083),
            ],
            (0, 0, -1),
            13,
            False,
        ),
        (
            [
                (103, 1816, 1132),
                (113, 1820, 1164),
                (114, 1824, 1202),
                (96, 1826, 1231),
                (73, 1829, 1254),
                (48, 1830, 1270),
                (23, 1831, 1287),
                (0, 1831, 1292),
            ],
            (0, 1, 0),
            15,
            False,
        ),
        (
            [
                (0, 1497, 1207),
                (36, 1504, 1214),
                (60, 1520, 1230),
                (72, 1548, 1259),
                (75, 1572, 1284),
                (70, 1596, 1309),
                (61, 1625, 1340),
                (44, 1650, 1367),
                (24, 1661, 1378),
                (0, 1664, 1381),
            ],
            (0, 1, -1),
            17,
            True,
        ),
    ]:
        # A continuous loop for the noseband, open at both temples otherwise.
        other = [(-x, y, z) for x, y, z in reversed(path[int(loop) : -1])]
        sweep(path + other, axis, width, 6, leather, loop, band=True)

    for side in (-1, 1):
        axis = (side, 0, 0)

        def strap(path, width, side=side, axis=axis):
            sweep([(side * x, y, z) for x, y, z in path], axis, width, 6, leather)

        def ring(x, y, z, radius, wire, side=side, axis=axis):
            a = np.arange(24) * np.pi / 12
            path = np.column_stack(
                (np.full(24, side * x), y + radius * np.sin(a), z + radius * np.cos(a))
            )
            sweep(path, axis, wire, wire, brass, True)

        # Cheekpiece, throatlatch and folded return at the bit.
        strap(
            [
                (102, 1827, 1126),
                (119, 1790, 1147),
                (117, 1741, 1175),
                (116, 1690, 1204),
                (110, 1643, 1230),
                (90, 1594, 1258),
                (83, 1563, 1275),
                (79, 1524, 1295),
            ],
            12,
        )
        strap(
            [
                (102, 1816, 1132),
                (109, 1749, 1101),
                (112, 1684, 1071),
                (104, 1631, 1050),
                (81, 1592, 1035),
                (50, 1574, 1035),
                (0, 1565, 1040),
            ],
            10,
        )
        strap(
            [(79, 1534, 1290), (79, 1524, 1295), (86, 1527, 1300), (91, 1556, 1280)], 10
        )
        ring(79, 1497, 1312, 33, 5)
        ring(111, 1816, 1132, 18, 5)
        ring(113, 1816, 1132, 7, 6)
        ring(122, 1712, 1191, 11, 3)
        ring(96, 1547, 1287, 3, 3)

    return (
        np.array(points) / 1000,
        np.array(normals),
        np.array(colours),
        np.ravel(triangles),
    )
