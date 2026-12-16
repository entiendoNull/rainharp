"""Fit the traveller to Rowan's stride and cut the market costumes from the same elf."""

import sys
from math import cos, sin, tau
from pathlib import Path

import numpy as np
from actor import write
from dawn import GRIP, TIP, palm, stowed, takes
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
                # Set each panel's slope relative to gravity. The upper folds
                # hang against the back, the last two clear the cantle and rump.
                parent = chest
                lift = hip[1] - 0.85
                for j, slope in enumerate((3, 6, 28, 36)):
                    # The blade pins the yoke. Let the travelling wave grow only
                    # below the waist, delayed on the downwind panel.
                    loose = (0.025, 0.07, 0.38, 1)[j]
                    wind = t - j * 0.79 + side * 0.13
                    wave = (
                        loose
                        * (1.15 + 1.93 * pace)
                        * (sin(wind) + 0.29 * sin(2 * wind + 0.6))
                    )
                    world = angles(
                        side * 3 + loose * (1.1 + pace) * sin(wind),
                        slope
                        + pace**2 * (2, 3.5, 4.2, -2)[j]
                        + wave
                        - (90 * lift if j == 3 else 0),
                        side * (1.5 + j) + loose * (1 + pace * 1.6) * sin(wind + 0.37),
                    )
                    # Dawn crosses the left panel. Let a gust travel down the
                    # unweighted right hem, fading with the gallop blend.
                    if name == "fast" and side < 0 and j >= 2:
                        gust = wind - 0.6
                        ripple = sin(gust) + 0.34 * sin(2 * gust + 0.7)
                        world = world * angles(
                            -4 * loose * ripple,
                            loose * (4 + 2.5 * ripple),
                            -loose * (2 + 3 * sin(gust - 0.6)),
                        )
                    q[15 + 4 * i + j] = (parent.inv() * world).as_quat()
                    parent = world
            for j in range(3):
                q[23 + j] = angles(
                    0, 1 + pace * 3 + 2 * cos(t - j), 3 * sin(t)
                ).as_quat()
            roots.append(hip)
            frames.append(q)
        roots, frames = np.array(roots), np.array(frames)
        yield "seat-" + name, roots, frames, stowed(roots, frames, "seat")


def check_drape(wool, ride):
    # Skin the actual two cloth panels at every authored key. These checks use
    # the cantle in district.tack and an ellipsoid over Rowan's back.
    points, _, _, weights, _ = wool
    panel = weights[:, 15:23].sum(1) > 0.98
    points, weights = points[panel], weights[panel]
    for name, roots, frames, (offset, rotation) in ride:
        grip, wrist = palm(roots, frames)
        sword = grip + wrist.apply(offset - GRIP)
        direction = (wrist * R.from_quat(rotation)).apply([0, 0, 1])
        for frame, q in enumerate(frames):
            joints = [roots[frame]]
            rotations = [R.from_quat(q[0])]
            for k, (_, parent, p) in enumerate(JOINTS[1:23], 1):
                local = np.subtract(p, JOINTS[parent][2])
                joints.append(joints[parent] + rotations[parent].apply(local))
                rotations.append(rotations[parent] * R.from_quat(q[k]))
            cloth = sum(
                (joints[k] + rotations[k].apply(points - JOINTS[k][2]))
                * weights[:, k, None]
                for k in range(15, 23)
            )
            v = direction[frame]
            delta = cloth - sword[frame]
            along = delta @ v
            across = np.cross(v, [0, 0, 1])
            blade = (
                (along > 0)
                & (along < TIP)
                & (abs(delta @ across) < 0.018 * np.linalg.norm(across))
            )
            clearance = delta[:, 2] - along * v[2]
            assert blade.any() and clearance[blade].min() > 0.01, (
                name,
                frame,
                "blade intersects cape",
            )
            world = cloth * 1.09 + [0, 0.8075, 0]
            assert world[:, 1].min() < 1.67, (
                name,
                frame,
                "hem lifted above the saddle",
            )
            for centre, radii in (
                (
                    np.array([0, 1.489, -0.294]) * 1.08,
                    np.array([1, 0.26, 0.31]) * 0.221 * 1.08,
                ),
                ([0, 1.19, -0.65], [0.40, 0.344, 0.49]),
            ):
                distance = np.linalg.norm((world - centre) / radii, axis=1)
                assert distance.min() > 1, (name, frame, "cloth inside seat")


def reduce_part(part, cell):
    p, n, c, w, tri = part
    # Weld within one material and one joint only. Keep the two sides of the mantle.
    joint = w.argmax(1)
    # Keep the outline of ears and open fingers legible across the street.
    fine = (
        np.isin(joint, [2, 8, 14]) if cell < 0.03 else np.zeros(len(joint), dtype=bool)
    )
    step = np.where(fine, 0.011, cell)
    group = np.column_stack((np.round(p / step[:, None]), joint))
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


def exchange(rest, kind):
    # The clavicle leads the elbow. Fingers turn out as the palm opens, then
    # settle last. Both ends are exactly the idle pose, including the boots.
    from motion import smooth

    roots, rotations = rest
    for name in ("speak", "reply", "listen"):
        q = rotations.copy()
        for tick, frame in enumerate(q):

            def pulse(start, peak, hold, end, tick=tick):
                return smooth((tick - start) / (peak - start)) * smooth(
                    (end - tick) / (end - hold)
                )

            def move(joint, yaw=0, pitch=0, roll=0, frame=frame):
                frame[joint] = (
                    R.from_quat(frame[joint]) * angles(yaw, pitch, roll)
                ).as_quat()

            if name == "listen":
                nod = pulse(88, 103, 105, 124) + 0.46 * pulse(122, 133, 135, 152)
                turn = pulse(38, 76, 121, 184)
                move(2, (-1) ** kind * turn * 5.8, 7.1 * nod, turn * 2.7)
                move(1, pitch=1.6 * turn)
                move(7, pitch=-4.5 * turn)
                continue
            hand = 1 if (kind % 2 == 0) == (name == "speak") else -1
            near, far = (12, 6) if hand > 0 else (6, 12)
            if name == "speak":
                phrase = pulse(13, 54, 104, 161)
                accent = pulse(38, 66, 72, 93) + 0.71 * pulse(90, 112, 119, 150)
                other = pulse(62, 95, 115, 149) * 0.32
            else:
                phrase = pulse(29, 73, 109, 144) + 0.31 * pulse(157, 181, 187, 214)
                accent = pulse(64, 88, 96, 123)
                other = pulse(49, 83, 98, 132) * 0.72
            move(1, hand * 4.6 * phrase, 1.3 * accent, -hand * 1.35 * phrase)
            move(
                2,
                -hand * 6.2 * phrase,
                4.2 * accent - 2.7 * phrase,
                hand * 3.1 * accent,
            )
            move(
                near,
                -hand * 9 * phrase,
                -11 * phrase - 4.9 * accent,
                hand * (5 * phrase + 4 * accent),
            )
            move(
                near + 1,
                -hand * 11 * phrase,
                -44 * phrase - 11 * accent,
                hand * 2.6 * accent,
            )
            move(
                near + 2,
                hand * 22 * phrase,
                -9 * phrase + 14 * accent,
                hand * 18 * accent,
            )
            move(far, hand * 11 * other, -11 * other, -hand * 5 * other)
            move(far + 1, hand * 7 * other, -48 * other, 0)
            move(far + 2, -hand * 25 * other, -11 * other, hand * 8 * other)
        assert np.allclose(q[[0, -1]], rotations[[0, -1]])
        assert np.allclose(
            q[:, [0, 3, 4, 5, 9, 10, 11]], rotations[:, [0, 3, 4, 5, 9, 10, 11]]
        )
        yield name, roots, q


def citizens(parts):
    small = {
        k: reduce_part(v, 0.025 if k == "Traveller" else 0.033)
        for k, v in parts.items()
        if k not in ("Dawn", "Gold", "Leather")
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
                c[cloth] = np.array(fabric) * (
                    0.32 + 3 * c[cloth].mean(1, keepdims=True)
                )
                if i % 2:
                    skirt = (y > 0.56) & (y < 0.93) & (abs(p[:, 0]) < 0.24)
                    p[skirt, 1] -= 0.16 * np.clip((0.93 - y[skirt]) / 0.36, 0, 1)
                c[(y > 1.39) | (w[:, 8] + w[:, 14] > 0.3)] *= [1, 0.77, 1.06, 0.65][i]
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
            [
                (f"{i}-{n}", r, q, None)
                for n, r, q in [*clips, *exchange(clips[0][1:], i)]
            ],
        )


if __name__ == "__main__":
    from itertools import chain

    from dawn import blade
    from rowan import alert
    from tailor import fit
    from traveller import finery

    source, elf, rime = map(Path, sys.argv[1:])
    sys.path.append(str(rime / "art"))
    parts = {
        "Traveller": fit(dict(np.load(elf)), source / "elf-rigged.glb"),
        **finery(),
    }
    citizens(
        {
            **parts,
            "Traveller": fit(
                dict(np.load(elf)), source / "elf-rigged.glb", gloves=False
            ),
        }
    )
    parts["Dawn"] = blade(
        source / "fantasy-sword.glb", source / "fantasy-sword.npz", len(JOINTS)
    )
    from mount import transitions

    ride = list(mounted())
    check_drape(parts["Wool"], ride)
    write(
        parts,
        "assets/traveller.glb",
        chain(takes(), ride, transitions(next(body_clips())[1:], ride[0][1:3])),
    )
    alert(rime / "assets/rowan.glb", Path("assets/rowan.glb"))
