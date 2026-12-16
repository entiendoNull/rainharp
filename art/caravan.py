"""Fit the traveller to Rowan's stride and cut the market costumes from the same elf."""

import sys
from math import cos, sin, tau
from pathlib import Path

import numpy as np
from actor import write
from dawn import stowed, takes
from motion import JOINTS, angles, body_clips, solve
from scipy.spatial.transform import Rotation as R


def mounted():
    from seat import pose

    for pace, name in enumerate(("rest", "trot", "fast")):
        roots, frames = [], []
        for phase in np.linspace(0, 1, 61):
            t = phase * tau
            tracks = pose(name, "", phase)
            hip = tracks[1, "translation"]
            q = np.tile([0.0, 0.0, 0.0, 1.0], (len(JOINTS), 1))
            for source in (2, 3, 5, 6, 7, 11, 12, 13):
                q[source - (1 if source < 4 else 2)] = tracks[source, "rotation"]
            chest = R.from_quat(q[1])
            for i, side in enumerate((-1, 1)):
                # Retarget the closed hand on each rein to this coat's shorter shoulders.
                wrist = 6 + 6 * i
                hand = R.from_euler("xyz", [-67, -side * 20, side * 6], degrees=True)
                anchor = tracks[29 + 10 * i, "translation"]
                shoulder = hip + [0, 0.202, 0] + chest.apply([side * 0.195, 0.293, 0])
                a, b = np.diff([JOINTS[k][2] for k in range(wrist, wrist + 3)], axis=0)
                reach = anchor - shoulder - hand.apply([-side * 0.013, -0.066, 0.007])
                upper, lower, _ = solve(a, b, reach, [side * 0.27, -0.32, -1])
                for j, r in enumerate(
                    [chest.inv() * upper, upper.inv() * lower, lower.inv() * hand]
                ):
                    q[wrist + j] = r.as_quat()
                for j, bend in enumerate((5 + 6 * pace, 22, 17, -8)):
                    q[15 + 4 * i + j] = angles(
                        2 * sin(t - j), bend + (1 + pace) * sin(t - j * 0.79), side * 2
                    ).as_quat()
            for j in range(3):
                q[23 + j] = angles(0, 1 + pace * 3 + 2 * cos(t - j), 3 * sin(t)).as_quat()
            roots.append(hip)
            frames.append(q)
        roots, frames = np.array(roots), np.array(frames)
        yield "seat-" + name, roots, frames, stowed(roots, frames, "hero-run")


def reduce_part(part, cell):
    p, n, c, w, tri = part
    # Weld within one material and one joint only. Keep the two sides of the mantle.
    group = np.column_stack((np.round(p / cell), w.argmax(1)))
    _, ix = np.unique(group, axis=0, return_inverse=True)
    ix = ix.ravel()
    tri = ix[tri.reshape(-1, 3)]
    a, b, d = tri.T
    tri = tri[(a != b) & (a != d) & (d != b)]
    tri = tri[np.unique(np.sort(tri, axis=1), axis=0, return_index=True)[1]]
    count = np.bincount(ix)

    def average(data):
        out = np.zeros((len(count), data.shape[1]))
        np.add.at(out, ix, data)
        return out / count[:, None]

    n = average(n)
    n /= np.maximum(1e-8, np.linalg.norm(n, axis=1, keepdims=True))
    return average(p), n, average(c), average(w), tri


def citizens(parts):
    small = {
        k: reduce_part(v, 0.029 if k == "Traveller" else 0.042)
        for k, v in parts.items()
        if k not in ("Dawn", "Gold")
    }
    clips = [(n, r, q) for n, r, q in body_clips() if n in ("hero-gait", "rest")]
    for i, (fabric, hair, sash) in enumerate(
        (
            ((0.064, 0.23, 0.155), (0.053, 0.023, 0.011), (0.75, 0.35, 0.08)),
            ((0.52, 0.245, 0.064), (0.26, 0.061, 0.022), (0.08, 0.14, 0.29)),
            ((0.105, 0.09, 0.241), (0.71, 0.64, 0.48), (0.26, 0.114, 0.24)),
            ((0.53, 0.39, 0.255), (0.039, 0.03, 0.021), (0.022, 0.18, 0.195)),
        )
    ):
        outfit = {}
        for mat, (pos, n, col, w, tri) in small.items():
            c, p = col.copy(), pos.copy()
            y = p[:, 1].copy()
            if mat == "Traveller":
                cloth = (y > 0.57) & (y < 1.38) & (w[:, 8] + w[:, 14] < 0.4)
                c[cloth] = np.array(fabric) * (0.32 + 3 * c[cloth].mean(1, keepdims=True))
                if i % 2:
                    skirt = (y > 0.56) & (y < 0.93) & (abs(p[:, 0]) < 0.24)
                    p[skirt, 1] -= 0.16 * np.clip((0.93 - y[skirt]) / 0.36, 0, 1)
                c[y > 1.39] *= [1, 0.77, 1.06, 0.65][i]
            elif mat == "Hair":
                c = np.array(hair) * (0.3 + 1.4 * c.mean(1, keepdims=True))
                if i % 2:
                    tri = tri[(y[tri] > 1.405).all(1)]
            elif mat == "Wool":
                c = np.array(sash) * (0.5 + 2 * c.mean(1, keepdims=True))
                if i in (0, 3):
                    tri = tri[(y[tri] > 1.18).all(1)]
                else:
                    p[:, 1] += 0.2 * np.maximum(1.2 - y, 0)
            outfit[mat] = p, n, c, w, tri
        write(
            outfit,
            f"assets/folk{i}.glb",
            [(f"{i}-{n}", r, q, None) for n, r, q in clips],
        )


if __name__ == "__main__":
    from itertools import chain
    from shutil import copyfile

    from dawn import blade
    from tailor import fit
    from traveller import finery

    source, elf, rime = map(Path, sys.argv[1:])
    sys.path.append(str(rime / "art"))
    parts = {
        "Traveller": fit(dict(np.load(elf)), source / "elf-rigged.glb"),
        **finery(),
    }
    citizens(parts)
    parts["Dawn"] = blade(source / "fantasy-sword.glb", source / "fantasy-sword.npz", len(JOINTS))
    write(parts, "assets/traveller.glb", chain(takes(), mounted()))
    copyfile(rime / "assets/rowan.glb", "assets/rowan.glb")
