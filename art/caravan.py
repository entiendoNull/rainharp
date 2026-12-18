"""Fit the traveller to Rowan's stride and cut the market costumes from the same elf."""

import sys
from math import cos, sin, tau
from pathlib import Path

import hem
import numpy as np
from actor import write
from dawn import GRIP, TIP, arm, palm, stowed, takes
from motion import JOINTS, SHIN, THIGH, angles, body_clips, smooth, solve
from scipy.spatial.transform import Rotation as R


def mounted():
    from mount import HEIGHT, IRON
    from seat import pose
    from stride import bit_position

    for pace, name in enumerate(("rest", "trot", "fast")):
        gallop = name == "fast"
        roots, frames = [], []
        for phase in np.linspace(0, 1, 61):
            t = phase * tau
            tracks = pose(name, "", phase)
            hip = tracks[1, "translation"]
            q = np.tile([0.0, 0.0, 0.0, 1.0], (len(JOINTS), 1))
            q[1:3] = tracks[2, "rotation"], tracks[3, "rotation"]
            chest = R.from_quat(q[1])
            nod = sin((1 if gallop else 2) * t - 0.9)
            if pace:
                # Give at the elbow a couple of keys after the bit moves.
                # The horse's pitch already carries the hands through most of the arc.
                bit = bit_position(1, "gallop" if gallop else name, phase - 2 / 60)
                height = 0.992 + (0.22 if gallop else 0.30) * (bit[1] - 1.486)
                reach = 0.402 + 0.031 * sin(t - 1.22) if gallop else 0.32 + 0.017 * nod
            else:
                # Rest just above the pommel with a soft bend at the elbow.
                height = 0.865 + 0.004 * nod
                reach = 0.219 + 0.004 * nod
            for i, side in enumerate((-1, 1)):
                leg = 3 + 6 * i
                ankle = IRON * [side, 1, 1] - [0, HEIGHT, 0]
                thigh = hip + [side * 0.117, -0.027, 0]
                a, b, _ = solve(THIGH, SHIN, ankle - thigh, [side * 0.38, 0, 1])
                q[leg : leg + 3] = R.concatenate(
                    [a, a.inv() * b, b.inv() * angles(side * 9, -5)]
                ).as_quat()
                shoulder = hip + [0, 0.202, 0] + chest.apply([side * 0.195, 0.293, 0])
                grip = np.array([side * (0.117 + 0.005 * pace * sin(t)), height, reach])
                # Follow the forearm as the shoulder moves above the grip.
                pitch = (
                    -58 + 165 * (shoulder[1] - height - 0.38) if pace else -39 + 2 * nod
                )
                hand = angles(-side * 17, pitch, -side * 9)
                j = 6 + 6 * i
                chain = arm(
                    j,
                    chest,
                    grip - shoulder - hand.apply(GRIP),
                    hand,
                    [side * 0.25, -0.39, -1],
                )
                q[j : j + 3] = R.concatenate(chain).as_quat()
                # Set each panel's slope relative to gravity. The upper folds
                # hang against the back, the last two clear the cantle and rump.
                parent = chest
                lift = hip[1] - 0.85
                for j, slope in enumerate((3, 6, 28, 36)):
                    loose = (0.015, 0.04, 0.36, 1)[j]
                    wind = t - j * 0.79 + side * 0.33
                    free = side < 0
                    flap = sin(wind) + 0.37 * sin(2 * wind + 0.6)
                    if free:
                        flap += 0.39 * sin(3 * wind - 0.75) + 0.21 * cos(5 * wind)
                    else:
                        flap = 0.42 * sin(wind - 0.8) + 0.18 * cos(2 * wind + 1.5)
                    ripple = loose * (1.3 + pace * 2.25) * flap
                    drift = loose * (1.1 + pace) * sin(wind + side)
                    world = angles(
                        side * 3 + drift,
                        slope
                        + pace**2 * (2, 3.5, 4.2, -0.5)[j]
                        + ripple
                        - (90 * lift if j == 3 else 0),
                        side * (1.5 + j)
                        + loose * (1 + pace) * sin(wind + 0.37)
                        + 0.5 * drift,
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
    loose = hem.bind(points, weights)
    gusts = np.stack(list(hem.wind()), axis=1)
    panel = weights[:, 15:23].sum(1) > 0.98
    points, weights, loose = points[panel], weights[panel], loose[panel]
    for name, roots, frames, (offset, rotation) in ride:
        stride = np.stack(list(hem.wind(name)), axis=1) if name.startswith("seat-") else None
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

            check_clearance(name, frame, cloth, sword[frame], direction[frame])
            if stride is not None:
                # Check the moving hem at every stride key and the full
                # independent gust cycle over the gallop.
                samples = [stride[frame]]
                if name == "seat-fast":
                    samples.extend(gusts[frame:hem.PERIOD:60])
                for waves in samples:
                    moving = cloth.copy()
                    # A curled edge inherits the motion of the fold above it.
                    delta = {}
                    for i, (_, parent, pivot) in enumerate(hem.FOLDS):
                        node = hem.START + i
                        v = points - pivot
                        wave = R.from_quat(waves[i])
                        shift = wave.apply(v) - v
                        if parent >= hem.START:
                            fold = parent - hem.START
                            shift = R.from_quat(waves[fold]).apply(shift)
                            shift += delta[parent]
                            parent = hem.FOLDS[fold][1]
                        delta[node] = shift
                        moving += rotations[parent].apply(shift) * loose[:, node, None]
                    check_clearance(name, frame, moving, sword[frame], direction[frame])


def check_clearance(name, frame, cloth, sword, v):
    delta = cloth - sword
    along = delta @ v
    if name.startswith("mount-"):
        # In a transfer the back can face either flank. Measure
        # perpendicular distance to the blade in that moving frame.
        blade = (along > 0) & (along < TIP)
        clearance = np.linalg.norm(np.cross(delta[blade], v), axis=1)
        side = 1 if name == "mount-left" else -1
        step = 1 - smooth((frame - 29) / 43)
        lift = smooth((frame - 31) / 23)
        world = cloth * 1.09 + [
            side * 0.72 * step,
            0.8075 * lift,
            -0.10 * step,
        ]
    else:
        across = np.cross(v, [0, 0, 1])
        blade = (
            (along > 0)
            & (along < TIP)
            & (abs(delta @ across) < 0.018 * np.linalg.norm(across))
        )
        clearance = (delta[:, 2] - along * v[2])[blade]
        world = cloth * 1.09 + [0, 0.8075, 0]
        assert world[:, 1].min() < 1.67, (
            name,
            frame,
            "hem lifted above the saddle",
        )
    assert blade.any() and clearance.min() > 0.01, (
        name,
        frame,
        "blade intersects cape",
        clearance.min(),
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


def details(outfit, mat, joint, centre, radii, dye):
    # Small fitted pieces share the existing skin and material.
    p, n, c, w, tri = outfit[mat]
    unit = np.array(
        [
            [cos(u) * sin(v), cos(v), sin(u) * sin(v)]
            for v in np.linspace(0, tau / 2, 8)
            for u in np.arange(12) * tau / 12
        ]
    )
    faces = []
    for i in range(84):
        j = i + 1 if i % 12 != 11 else i - 11
        if i >= 12:
            faces.append([i, j, i + 12])
        if i < 72:
            faces.append([j, j + 12, i + 12])
    normal = unit / radii
    normal /= np.linalg.norm(normal, axis=1, keepdims=True)
    weights = np.zeros((len(unit), w.shape[1]))
    weights[:, joint] = 1
    outfit[mat] = (
        np.vstack((p, centre + unit * radii)),
        np.vstack((n, normal)),
        np.vstack((c, np.multiply(dye, 0.81 + 0.25 * unit[:, 1:2]))),
        np.vstack((w, weights)),
        np.vstack((tri.reshape(-1, 3), np.array(faces) + len(p))),
    )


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
            ((0.26, 0.052, 0.069), (0.46, 0.22, 0.071), (0.58, 0.33, 0.147)),
            ((0.043, 0.24, 0.28), (0.021, 0.015, 0.026), (0.43, 0.164, 0.102)),
            ((0.32, 0.19, 0.39), (0.46, 0.42, 0.36), (0.31, 0.41, 0.49)),
            ((0.133, 0.236, 0.091), (0.155, 0.053, 0.019), (0.39, 0.41, 0.18)),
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
                    p[skirt, 1] -= (0.12 + 0.016 * i) * np.clip(
                        (0.93 - y[skirt]) / 0.36, 0, 1
                    )
                c[(y > 1.39) | (w[:, 8] + w[:, 14] > 0.3)] *= [
                    1,
                    0.77,
                    1.06,
                    0.65,
                    0.9,
                    0.49,
                    0.74,
                    0.92,
                ][i]
                x, _, z = p.T
                locks = (y > 1.417) & (
                    (y > 1.648)
                    | (z < -0.024)
                    | ((abs(x) > 0.062) & (abs(x) < 0.092) & (y > 1.536))
                )
                c[locks] = np.array(hair) * (
                    0.54 + 1.6 * c[locks].mean(1, keepdims=True)
                )
                jaw = np.exp(-(((y - 1.511) / 0.045) ** 2)) * np.clip(z / 0.04, 0, 1)
                cheek = np.exp(-(((y - 1.559) / 0.045) ** 2)) * np.clip(z / 0.06, 0, 1)
                p[:, 0] *= (
                    1 + jaw * ((i % 4) - 1.5) * 0.12 + cheek * ((i * 3 % 5) - 2) * 0.04
                )
                p[:, 1] += jaw * ((i * 5 % 7) - 3) * 0.004
                p[:, 2] += (
                    cheek * np.exp(-((x / 0.018) ** 2)) * ((i * 3 % 7) - 3) * 0.003
                )
            elif mat == "Hair":
                c = np.array(hair) * (0.3 + 1.4 * c.mean(1, keepdims=True))
                if i in (1, 3, 5, 6):
                    tri = tri[(y[tri] > 1.535).all(1)]
                elif i in (2, 7):
                    tri = tri[(y[tri] > 1.355).all(1)]
            elif mat == "Wool":
                c = np.array(sash) * (0.5 + 2 * c.mean(1, keepdims=True))
                if i in (0, 3, 4, 6):
                    tri = tri[(y[tri] > 1.18).all(1)]
                else:
                    p[:, 1] += (0.05 + i * 0.06) * np.maximum(1.2 - y, 0)
            outfit[mat] = p, n, c, w, tri
        if i in (1, 5, 6):
            y = {1: 1.663, 5: 1.709, 6: 1.583}[i]
            z = -0.10 if i == 6 else -0.06
            details(outfit, "Hair", 2, [0, y, z], [0.067, 0.062, 0.065], hair)
            details(outfit, "Hair", 2, [0, y - 0.032, z], [0.069, 0.012, 0.066], sash)
        if i in (0, 2, 4, 7):
            details(
                outfit,
                "Wool",
                1,
                [0, 1.284, 0.165],
                [0.033, 0.042, 0.018],
                [0.99, 0.57, 0.15],
            )
        if i in (2, 3, 5):
            for side in (-1, 1):
                details(
                    outfit,
                    "Hair",
                    2,
                    [0.094 * side, 1.534, 0.013],
                    [0.011, 0.031, 0.01],
                    [0.82, 0.56, 0.21],
                )
        walk = clips[1][2].copy()
        for t, frame in enumerate(walk):
            phase = t * tau / 60
            frame[1] = (
                R.from_quat(frame[1]) * angles(1.7 * sin(phase + i), (i % 4 - 1) * 1.6)
            ).as_quat()
            frame[2] = (
                R.from_quat(frame[2]) * angles((i % 3 - 1) * 5, 2 * sin(phase + i))
            ).as_quat()
        write(
            outfit,
            f"assets/folk{i}.glb",
            [
                (f"{i}-{n}", r, q, None)
                for n, r, q in [
                    clips[0],
                    (*clips[1][:2], walk),
                    *exchange(clips[0][1:], i),
                ]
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
    from greeting import strokes
    from mount import pivots, transitions

    ride = list(mounted())
    mounts = list(transitions(next(body_clips())[1:], ride[0][1:3]))
    check_drape(parts["Wool"], ride + mounts)
    with open("assets/reins.bin", "wb") as file:
        for _, roots, frames, _ in ride[:3] + mounts:
            for j in (6, 12):
                palm(roots, frames, j)[0].astype("<f4").tofile(file)
        # Joint rotations put the palm on an arc during the idle/trot blend.
        # Sample its midpoint once per stride key. Breathing adds under 2 mm.
        rest, trot = ride[0][2][:1], ride[1][2]
        aligned = np.where(np.sum(rest * trot, axis=2, keepdims=True) < 0, -trot, trot)
        roots = np.zeros((len(trot), 3))
        for j in (6, 12):
            mid = palm(roots, (rest + aligned) / 2, j)[0]
            line = (palm(roots[:1], rest, j)[0] + palm(roots, trot, j)[0]) / 2
            (mid - line).astype("<f4").tofile(file)
    write(
        parts,
        "assets/traveller.glb",
        chain(takes(), ride, mounts, pivots(next(body_clips())[1:]), strokes()),
    )
    alert(rime / "assets/rowan.glb", Path("assets/rowan.glb"))
