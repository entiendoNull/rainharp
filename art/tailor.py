"""Refit the approved elf to the Rainharp traveller rig, in Y-up metres."""

import json
import struct
import sys
from pathlib import Path

import numpy as np
from actor import write
from motion import JOINTS
from PIL import Image
from traveller import finery


def refine_face(mesh):
    # A triangle can span the whole iris. Bisect shared edges in UV space
    # before sampling the paint, leaving the shape and the rig intact.
    triangles = mesh["index"].reshape(-1, 3)
    for _ in range(4):
        x, y, z = mesh["positions"].T
        face = (abs(x) < 5.9) & (y > 150) & (y < 161.5) & (z > 6.4)
        eyes = (abs(abs(x) - 3.25) < 2.2) & (abs(y - 158.55) < 1.65)
        active = face[triangles].any(axis=1)
        nearby = triangles[active]
        edges = np.unique(
            np.sort(np.concatenate([nearby[:, [i, (i + 1) % 3]] for i in range(3)]), axis=1), axis=0
        )
        a, b = edges.T
        pixels = np.linalg.norm(mesh["uv"][a] - mesh["uv"][b], axis=1) * 2048
        edges = edges[pixels > np.where(eyes[a] | eyes[b], 0.78, 3.8)]
        if not len(edges):
            break
        mid = {tuple(edge): len(x) + i for i, edge in enumerate(edges)}
        for key in ("positions", "uv", "weights", "normals"):
            values = mesh[key]
            mesh[key] = np.concatenate([values, values[edges].mean(axis=1)])
        split = []
        # Split both neighbours even at the boundary of the selected area.
        touches = np.isin(triangles, edges).any(axis=1)
        for tri in triangles[touches]:
            pieces = [tuple(tri)]
            for a, b in zip(tri, np.roll(tri, -1)):
                m = mid.get((min(a, b), max(a, b)))
                if m is None:
                    continue
                for j, part in enumerate(pieces):
                    if a in part and b in part:
                        c = part[(part.index(b) + 1) % 3]
                        pieces[j] = (a, m, c)
                        pieces.append((m, b, c))
                        break
            split.extend(pieces)
        triangles = np.concatenate([triangles[~touches], split])
    mesh["normals"] /= np.linalg.norm(mesh["normals"], axis=1, keepdims=True).clip(min=1e-8)
    mesh["index"] = triangles.ravel()


def sample_colour(asset, source):
    # The game samples the original base colour before discarding the maps.
    import io

    raw = source.read_bytes()
    stop = 20 + struct.unpack_from("<I", raw, 12)[0]
    gltf = json.loads(raw[20:stop])
    tex = gltf["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"]["index"]
    image = gltf["images"][gltf["textures"][tex]["source"]]
    view = gltf["bufferViews"][image["bufferView"]]
    start = stop + 8 + view.get("byteOffset", 0)
    pic = Image.open(io.BytesIO(raw[start : start + view["byteLength"]]))
    img = np.asarray(pic.convert("RGB"), dtype=np.float32) / 255
    h, w, _ = img.shape
    u, v = (asset["uv"] * [w, h] - 0.5).T
    i, j = np.floor(u).astype(int), np.floor(v).astype(int)
    du, dv = (u - i)[:, None], (v - j)[:, None]
    return (1 - dv) * ((1 - du) * img[j % h, i % w] + du * img[j % h, (i + 1) % w]) + dv * (
        (1 - du) * img[(j + 1) % h, i % w] + du * img[(j + 1) % h, (i + 1) % w]
    )


def ramp(x, lo, hi):
    t = np.clip((x - lo) / (hi - lo), 0, 1)
    return t * t * (3 - 2 * t)


def fit(elf, source, *, gloves=True):
    refine_face(elf)
    p = elf["positions"] * 0.01
    x, y, z = p.T.copy()
    u = np.abs(x)
    w = np.zeros((len(p), len(JOINTS)))
    names = {
        "Hips": 0,
        "Spine": 1,
        "Spine01": 1,
        "Spine02": 1,
        "neck": 2,
        "Head": 2,
        "head_end": 2,
        "headfront": 2,
    }
    for prefix, start in [("Left", 9), ("Right", 3)]:
        names.update(
            {
                prefix + name: n
                for name, n in zip(
                    ["UpLeg", "Leg", "Foot", "ToeBase", "Shoulder", "Arm", "ForeArm", "Hand"],
                    [start, start + 1, start + 2, start + 2, 1, start + 3, start + 4, start + 5],
                )
            }
        )
    for i, name in enumerate(elf["names"]):
        w[:, names[name]] += elf["weights"][:, i]
    arm = w[:, [6, 7, 8, 12, 13, 14]].sum(1).clip(0, 1)
    # Pull the old bag into the harness, inside the mantle. Tuck the
    # over-shoulder plait beneath the new collar and braid it down the back.
    bag = (y > 1.045) & (z < -0.054) & (abs(x - (0.04 + 0.314 * (y - 1.11))) < 0.081)
    bag &= (y < 1.38) | (x > 0.083)
    X, Y, Z = p.T
    Y[bag] = np.minimum(y[bag], 1.348 + 0.16 * (y[bag] - 1.348))
    X[bag] -= np.maximum(y[bag] - 1.348, 0) * 0.43
    Z[bag] = np.maximum(z[bag], -0.091)
    w[bag] = 0
    w[bag, 1] = 1
    braid = (x < -0.045) & (x > -0.166) & (y > 1.085) & (y < 1.486) & (z > -0.043)
    Z[braid] = np.minimum(
        z[braid],
        np.interp(y[braid], [1.08, 1.22, 1.34, 1.42, 1.48], [0.108, 0.111, 0.065, 0.037, 0.023]),
    )
    # Square the chest, lengthen the waist and carry the shoulder width
    # past the sleeve seams. The forearm falls next to the hip in bind space.
    trunk = (1 - arm) * ramp(y, 0.70, 1.0) * ramp(y, 1.478, 1.40)
    torso = np.interp(y, [0.78, 0.965, 1.10, 1.235, 1.36, 1.46], [1, 1.07, 1.24, 1.29, 1.21, 1.12])
    X *= 1 + trunk * (torso - 1)
    Z += trunk * (np.minimum(Z, 0.085) - Z) * ramp(y, 1.08, 1.19) * ramp(y, 1.38, 1.30) * 0.76
    Z += trunk * 0.014
    Z += trunk * 0.008 * ramp(y, 1.37, 1.28) * ramp(y, 1.04, 1.17)
    ay = np.interp(y, [0.79, 0.925, 1.115, 1.344, 1.38], [0.707, 0.846, 1.068, 1.345, 1.38])
    centre = np.interp(y, [0.79, 0.925, 1.115, 1.27, 1.35], [0.38, 0.35, 0.258, 0.206, 0.167])
    X += arm * (
        np.sign(x)
        * (np.interp(y, [0.79, 1.115, 1.35], [0.219, 0.213, 0.195]) + (u - centre) * 1.12)
        - x
    )
    Y += arm * (ay - y)
    Z += arm * np.interp(y, [0.79, 0.925, 1.115, 1.35], [-0.021, 0.011, 0.036, 0.027])
    # End the sleeve under the fitted glove cuff.
    hand = (w[:, 8] + w[:, 14] > 0.3) & (Y < 0.845)
    if gloves:
        Y[hand] = 0.845 + (Y[hand] - 0.845) * 0.08
    # Transfer the lower coat to the moving pelvis. Keep the two front
    # panels free to follow the thigh as each leg passes.
    for j in (3, 9):
        fixed = w[:, j] * ramp(y, 0.73, 0.975)
        w[:, 0] += fixed
        w[:, j] -= fixed
    Z += 0.004 * ramp(y, 0.74, 0.51)
    X += np.sign(x) * 0.009 * ramp(y, 0.5, 0.75) * ramp(y, 0.91, 0.72) * (1 - arm)

    # Broaden the mandibular angle and neck, project the chin, flatten
    # the lip arc, set the eyes deeper and give the brow a lower shelf.
    def g(h, d):
        return np.exp(-(((y - h) / d) ** 2))

    head = ramp(y, 1.419, 1.514) * ramp(u, 0.116, 0.061)
    face = head * ramp(z, 0.002, 0.075)
    chin = g(1.495, 0.021)
    jaw = g(1.512, 0.036)
    brow = g(1.599, 0.011)
    eyes = g(1.584, 0.010)
    nose = np.exp(-((x / 0.018) ** 2)) * g(1.55, 0.032)
    X *= 1 + head * (0.027 + 0.106 * jaw + 0.082 * chin + 0.10 * nose)
    neck = ramp(y, 1.35, 1.436) * ramp(y, 1.528, 1.489) * ramp(u, 0.085, 0.05)
    X *= 1 + 0.14 * neck
    Z += neck * 0.005
    Y -= head * (0.006 * chin + 0.001 * jaw)
    Y -= face * (0.0028 * brow + 0.00045 * eyes)
    Z += face * (
        0.0068 * chin + 0.0027 * brow - 0.0014 * eyes + 0.0026 * nose - 0.002 * g(1.52, 0.006)
    )
    Z -= head * 0.002
    X -= np.sign(x) * ramp(u, 0.086, 0.173) * ramp(y, 1.5, 1.55) * 0.018
    fold = (x < -0.05) & (z < 0.035) & (y > 1.384) & (y < 1.53)
    X[fold] += ramp(-x[fold], 0.045, 0.09) * ramp(y[fold], 1.53, 1.48) * 0.025
    # Colour is sampled in the source UV islands before the lighting pass.
    rgb = sample_colour(elf, source)
    r, gc, b = rgb.T
    l = rgb.mean(1)
    col = rgb**1.8

    def dye(mask, colour):
        a = mask[:, None]
        col[:] = col * (1 - a) + colour * a

    olive = (gc > b * 1.14) & (r < 1.27 * gc)
    teal = np.array([0.25, 0.78, 1.06])
    dye(olive & (y < 1.44), teal * (l[:, None] ** 1.42))
    dye((y < 0.715) & (y > 0.31), np.array([0.28, 0.45, 0.69]) * l[:, None] ** 1.64)
    dye(
        (l > 0.48) & (y < 1.38) & (y > 0.712) & (r < gc * 1.21),
        np.array([0.084, 0.238, 0.324]) * l[:, None] ** 1.7,
    )
    dye(
        (y > 0.90) & (y < 1.203) & (arm > 0.68) & (l > 0.48),
        np.array([0.098, 0.214, 0.304]) * l[:, None] ** 1.4,
    )
    skin = (y > 1.42) & (l > 0.48) & (u < 0.164)
    dye(skin, rgb**2.25 * [0.91, 0.88, 0.84])
    hair = (
        (y > 1.417)
        & ((y > 1.65) | (z < -0.025) | ((u > 0.06) & (l < 0.46)) | ((y > 1.61) & (l < 0.54)))
        & (~bag)
    )
    dye(hair, np.array([1.13, 0.81, 0.39]) * (0.13 + 1.95 * l[:, None]) ** 1.95)
    dye((y > 1.536) & (u > 0.103) & (y < 1.646), rgb**2.12 * [0.94, 0.845, 0.79])
    dye(
        (x < -0.045) & (u < 0.157) & (z > 0.068) & (y > 1.09) & (y < 1.319),
        np.array([0.16, 0.54, 0.79]) * (0.21 + l[:, None]) ** 1.55,
    )
    lips = face * g(1.521, 0.008) * ramp(u, 0.028, 0.018)
    dye(lips * 0.66, (0.22 + 0.78 * l[:, None]) * [0.69, 0.414, 0.33])
    stubble = face * ramp(y, 1.55, 1.50) * (1 - lips)
    dye(stubble * 0.38, (l[:, None] ** 2) * [0.53, 0.39, 0.33])
    dye(
        face * brow * ramp(u, 0.01, 0.025) * ramp(u, 0.06, 0.044) * 0.33,
        l[:, None] ** 2 * [0.54, 0.35, 0.23],
    )
    # Preserve the small catchlights and limbal ring in silhouette-sized eyes.
    dx = u - np.where(x > 0, 0.03175, 0.03325)
    dy = y - 1.5841
    aperture = ramp((dx / 0.014) ** 2 + (dy / 0.00435) ** 2, 1.3, 0.77) * ramp(z, 0.066, 0.079)
    distance = np.hypot(dx, dy)
    dye(aperture * 0.88, np.array([0.88, 0.86, 0.75]) * (0.46 + 0.32 * l[:, None]))
    dye(aperture * ramp(distance, 0.006, 0.0054), np.array([0.025, 0.063, 0.073]))
    dye(
        aperture * ramp(distance, 0.0053, 0.0045),
        np.array([0.061, 0.274, 0.251]) * (0.89 - 0.44 * np.tanh(dy[:, None] * 550)),
    )
    dye(aperture * ramp(distance, 0.00285, 0.0021), np.array([0.01, 0.021, 0.027]))
    dye(
        aperture * ramp(np.hypot(dx - 0.0017 * np.sign(x), dy - 0.0014), 0.00158, 0.00068),
        np.ones(3),
    )
    lid = ramp(abs(dx), 0.018, 0.011) * ramp(z, 0.066, 0.079) * ramp(abs(dy), 0.014, 0.0055)
    seam = dy + 0.0018 - 0.0009 * (dx / 0.014) ** 2
    for j, weight in [(-2, seam / 0.007), (-1, -seam / 0.003)]:
        w[:, j] = w[:, 2] * lid * np.clip(weight, 0, 1)
        w[:, 2] -= w[:, j]
    if gloves:
        dye((w[:, 8] + w[:, 14]) * 0.96, [0.087, 0.042, 0.028])
    else:
        dye((w[:, 8] + w[:, 14]) * 0.92, [0.43, 0.21, 0.112])
    # Rebuild the normals of sculpted areas, welding UV splits for lighting.
    ix = elf["index"].reshape(-1, 3)
    _, remap = np.unique(elf["positions"], axis=0, return_inverse=True)
    remap = remap.ravel()
    a, b, c = p[ix].transpose(1, 0, 2)
    normals = np.zeros_like(p)
    np.add.at(normals, remap[ix].ravel(), np.repeat(np.cross(b - a, c - a), 3, axis=0))
    n = normals[remap]
    length = np.linalg.norm(n, axis=1)
    good = length > 1e-10
    n[good] /= length[good, None]
    n[~good] = elf["normals"][~good]
    smooth = face * ramp(y, 1.636, 1.6) * ramp(y, 1.475, 1.51)
    for _ in range(3):
        adjacent = np.zeros_like(n)
        np.add.at(adjacent, remap[ix].ravel(), np.repeat(n[ix].mean(1), 3, axis=0))
        avg = adjacent[remap]
        avg /= np.maximum(np.linalg.norm(avg, axis=1, keepdims=True), 1.0e-7)
        n += (avg - n) * (0.68 * smooth[:, None])
        n /= np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1.0e-7)
    return p, n, col, w, ix[~hand[ix].all(1)] if gloves else ix


if __name__ == "__main__":
    elf = dict(np.load(sys.argv[2]))
    parts = {"Traveller": fit(elf, Path(sys.argv[1]))}
    parts.update(finery())
    from dawn import blade

    parts["Dawn"] = blade(Path(sys.argv[3]), Path(sys.argv[4]), len(JOINTS))
    write(parts, "assets/traveller.glb")
