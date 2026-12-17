"""Fit Rimewatch's Dawn to Rainharp's right wrist in the traveller's bind space."""

from hashlib import sha256

import numpy as np
from motion import JOINTS, SHIN, THIGH, angles, body_clips, rotate, smooth, solve
from scipy.interpolate import CubicSpline, PchipInterpolator
from scipy.spatial.transform import Rotation as R

GRIP = [0, -0.064, 0.012]
TIP = 1.14
TILT = {"gait": 11, "jog": 22, "run": 32}


def blade(source, reduced, joint):
    from tailor import sample_colour

    assert (
        sha256(source.read_bytes()).hexdigest()
        == "3ae27ab2d80800ee6c23630dba2d1814f56a8ef1db3c34be0bc52c5ccae8c613"
    )
    model = np.load(reduced)
    x, y, z = model["positions"].T
    # Keep the outline and blue inlay of the fitted Rimewatch mesh.
    shape = np.column_stack(
        (
            x * 0.78,
            0.043 - y,
            np.interp(
                z,
                [-0.551, 0.238, 0.32, 0.467, 0.551],
                [TIP, 0.119, 0.063, -0.151, -0.240],
            ),
        )
    )
    colours = np.clip(sample_colour(model, source) ** 1.45 * [1.24, 1.26, 1.34], 0, 1)
    weights = np.zeros((len(x), joint + 1))
    weights[:, joint] = 1
    return (
        shape + JOINTS[8][2] + np.array(GRIP),
        model["normals"] * [1, -1, -1],
        colours,
        weights,
        model["index"],
    )


def palm(roots, q, shoulder=6):
    rot = R.identity(len(q))
    point = roots.copy()
    for j in [0, 1, shoulder, shoulder + 1, shoulder + 2]:
        if j:
            point += rot.apply(np.subtract(JOINTS[j][2], JOINTS[JOINTS[j][1]][2]))
        rot = rot * R.from_quat(q[:, j])
    return point + rot.apply(GRIP), rot


def takes():
    strides = {}
    for name, roots, q in body_clips():
        if name.startswith("hero-"):
            # The harness weighs down the two folds below the yoke.
            for j in [16, 17, 20, 21]:
                q[:, j] = (angles(0, -6) * R.from_quat(q[:, j])).as_quat()
            strides[name[5:]] = (roots.copy(), q.copy())
        if name == "upwell":
            bare = roots.copy(), q.copy()
        yield name, roots, q, stowed(roots, q, name)
        if name == "rest":
            start = roots[0].copy(), q[0].copy()
        # The feet hold the same wide stance between gestures. Let the
        # elbows open out and the weight come forward over the lead boot.
        if not name.startswith("hero-"):
            for i, frame in enumerate(q):
                t = i / (len(q) - 1)
                w = 1 if name == "rest" else 1 - smooth(t * 4.8) * smooth((1 - t) * 3.1)
                hip = R.from_quat(frame[0])
                roots[i] += np.array([-0.019, -0.053, 0.026]) * w
                for side, j in ((-1, 3), (1, 9)):
                    if name == "sidestep" and w < 1:
                        # Keep the authored foot arc during the dodge.
                        foot = hip * R.from_quat(frame[j])
                        leg = foot * R.from_quat(frame[j + 1])
                        target = (
                            foot.apply(THIGH)
                            + leg.apply(SHIN)
                            + hip.apply([side * 0.117, -0.027, 0])
                            + roots[i]
                            - np.array([-0.019, -0.053, 0.026]) * w
                        )
                    else:
                        target = np.array([side * 0.066, 0.092, side * 0.045])
                    target += np.array([side * 0.074, 0, side * 0.108]) * (
                        w if name == "sidestep" else 1
                    )
                    delta = target - roots[i] - hip.apply([side * 0.117, -0.027, 0])
                    thigh, shin, _ = solve(THIGH, SHIN, delta, [side * 0.19, 0, 1.0])
                    frame[j : j + 3] = [
                        (hip.inv() * thigh).as_quat(),
                        (thigh.inv() * shin).as_quat(),
                        (shin.inv() * angles(side * 10, 0)).as_quat(),
                    ]
                for j, y, x, z in [
                    (1, -19, 10, 3),
                    (2, 19, -9, -3),
                    (6, -9, -8, -18),
                    (7, 0, -36, -2),
                    (12, -4, -13, 6),
                    (13, 0, -12, 2),
                    (15, 0, -6, 0),
                    (19, 0, -6, 0),
                ]:
                    frame[j] = (
                        angles(y * w, x * w, z * w) * R.from_quat(frame[j])
                    ).as_quat()
        # Dawn stays in the same fist. Aim the forearm, then set the
        # glove's roll about the hilt without changing the finger contact.
        if name == "rest":
            for i, frame in enumerate(q):
                guard(roots[i], frame, i / (len(q) - 1))
            end = roots[0].copy(), q[0].copy()
        else:
            for i, frame in enumerate(q):
                if name.startswith("hero-"):
                    frame[6:9] = end[1][6:9]
                    continue
                t = i / (len(q) - 1)
                w = smooth(t * 4.8) * smooth((1 - t) * 3.1)
                _, old = palm(roots[i : i + 1], q[i : i + 1])
                aim = angles(-36 - 20 * w, 12 - 73 * w if name == "upwell" else 12, 38)
                frame[8] = (R.from_quat(frame[8]) * old[0].inv() * aim).as_quat()
                for j in [6, 7, 8, 12, 13, 14]:
                    frame[j] = mix(
                        R.from_quat(end[1][j]), R.from_quat(frame[j]), w
                    ).as_quat()
        if name == "upwell":
            held = roots.copy(), q.copy()
        yield "dawn-" + name, roots, q, held_keys(len(q))
    # The free hand bears the Veil while the blade stays low.
    roots = np.tile(end[0], (25, 1))
    q = np.tile(end[1], (25, 1, 1))
    _, chest = chest_pose(*end)
    block = shield_arm(chest)
    for i, frame in enumerate(q):
        w = smooth(i / 11)
        frame[12:15] = mix(
            R.from_quat(end[1][12:15]), block, w
        ).as_quat()
    yield "brace", roots, q, held_keys(len(q))
    left = []
    for take in [shove(start, False), shove(end, True)]:
        left.append(palm(take[1], take[2], 12)[0])
        yield take
    np.vstack(left).astype("<f4").tofile("assets/veil.bin")
    at_rest = draw(start, end)
    yield at_rest
    yield from moving_draw(at_rest, strides)
    yield moving_cast(bare, held, at_rest[2], strides)
    yield cut(end, "sweep", side_keys)
    yield cut(end, "backhand", return_keys)
    yield cut(end, "finish", overhead_keys)
    yield cut(end, "spin", spin_keys)


def moving_cast(bare, held, draw_keys, strides):
    # A cast can interrupt any frame of the draw. Ease out of that exact
    # shoulder pose and back into it, meeting the same release at frame 18.
    tracks = [palm(*take)[0] for take in (bare, held)]
    poses, offsets, rotations = [], [], []
    for key, draw_pose in enumerate(draw_keys):
        roots, cast = bare if key < 22 else held
        take = cast.copy()
        if 0 < key < len(draw_keys) - 1:
            start = R.from_quat(draw_pose[1:15])
            for i, frame in enumerate(take):
                w = smooth(i / 9) * smooth((38 - i) / 10)
                frame[1:15] = mix(start, R.from_quat(frame[1:15]), w).as_quat()
        grip, _ = palm(roots, take)
        tracks.append(R.from_quat(take[:, 0]).inv().apply(grip - roots))
        blade = stowed(roots, take, "hero-jog") if key < 22 else held_keys(len(take))
        poses.append(take)
        offsets.append(blade[0])
        rotations.append(blade[1])

    # The legs supply the pelvis. Keep its three basis vectors and origin
    # once per stride sample so ward::palm can follow both animation clocks.
    for pace in ("gait", "jog", "run"):
        travel, pose = strides[pace]
        basis = R.from_quat(pose[:, 0]).as_matrix().transpose(0, 2, 1)
        tracks.append(np.concatenate([basis, travel[:, None]], 1).reshape(-1, 3))
    np.vstack(tracks).astype("<f4").tofile("assets/hand.bin")
    blade = np.vstack(offsets), np.vstack(rotations)
    return "cast-moving", np.tile(roots, (len(poses), 1)), np.vstack(poses), blade


def moving_draw(still, strides):
    # The upper and lower clips own disjoint channels. Exact samples each
    # at its own clock, so the legs keep the player's actual stride phase.
    _, roots, q, blade = still
    for pace, (travel, pose) in strides.items():
        tilt = TILT[pace]
        pitch = np.array([tilt * (1 - smooth(i / 22)) for i in range(len(q))])
        moving = q.copy()
        for i in range(len(q)):
            settle = smooth(i / 22) * smooth((44 - i) / 16)
            moving[i, 15:23] = mix(
                R.from_quat(pose[0, 15:23]), R.from_quat(q[i, 15:23]), settle
            ).as_quat()
        rotation = (
            R.from_quat(blade[1])
            * CARRY.inv()
            * R.from_euler("X", pitch[:, None], degrees=True)
            * CARRY
        ).as_quat()
        yield f"unsling-{pace}", roots, moving, (blade[0], rotation)
        yield f"legs-{pace}", travel, pose, None
        yield f"stride-{pace}", travel, pose, None


def mix(a, b, u):
    return a * R.from_rotvec((a.inv() * b).as_rotvec() * u)


def held_keys(n):
    return np.tile(GRIP, (n, 1)), R.identity(n).as_quat()


def chest_pose(roots, q):
    hip = R.from_quat(q[..., 0, :])
    return roots + hip.apply([0, 0.202, 0]), hip * R.from_quat(q[..., 1, :])


ANCHOR = np.array([-0.236, 0.459, -0.187])
CARRY = R.from_euler("ZX", [32, 94], degrees=True) * angles(0, 0, 9)


def stowed(roots, q, name):
    # Counter the wrist exactly while Dawn rides on the mantle. Tilt the
    # lower catch out with the windblown cape at running speed.
    grip, wrist = palm(roots, q)
    centre, chest = chest_pose(roots, q)
    offset = wrist.inv().apply(centre + chest.apply(ANCHOR) - grip) + GRIP
    pitch = angles(0, TILT.get(name.removeprefix("hero-"), 0))
    if name in ("seat", "mount"):
        # The lower catch slides sideways as the rider lifts a leg.
        # Counter part of the torso lean to keep the blade on the wool.
        u = np.ones(len(q))
        if name == "mount":
            u = np.array([smooth((i - 22) / 47) for i in range(len(q))])
        lean = chest.as_euler("YXZ", degrees=True)[:, 1]
        if name == "mount":
            # The catch reaches its stop before the chest folds over the
            # saddle. Further counter-rotation would put Dawn through the hem.
            lean = np.minimum(lean, 19)
        pitch = R.from_euler(
            "XZ", np.column_stack((u * (8.5 - 0.52 * (lean - 4)), 8 * u)), degrees=True
        )
    if name in ("upwell", "sidestep"):
        weight = [
            smooth(t * 4.8) * smooth((1 - t) * 3.1) for t in np.linspace(0, 1, len(q))
        ]
        pitch = R.from_euler(
            "X",
            np.array(weight)[:, None] * (5 if name == "upwell" else 13),
            degrees=True,
        )
    return offset, (wrist.inv() * chest * pitch * CARRY).as_quat()


def arm(j, chest, goal, hand, pole):
    a, b = np.diff([JOINTS[k][2] for k in range(j, j + 3)], axis=0)
    upper, lower, reached = solve(a, b, goal, pole)
    assert np.linalg.norm(reached - goal) < 0.001, (j, goal, reached)

    def align(ref, bone, target):
        return rotate(ref.apply(bone), target.apply(bone)) * ref

    # Distribute twist through the sleeve as in Rimewatch's seated rig.
    upper = align(chest, a, upper)
    lower = align(upper, b, lower)
    if hand is None:
        return [chest.inv() * upper, upper.inv() * lower, R.identity()]
    forearm = align(hand, b, lower)
    roll = (lower.inv() * forearm).as_rotvec() @ (b / np.linalg.norm(b))
    upper = upper * R.from_rotvec(0.32 * roll * a / np.linalg.norm(a))
    lower = lower * R.from_rotvec(0.73 * roll * b / np.linalg.norm(b))
    return [chest.inv() * upper, upper.inv() * lower, lower.inv() * hand]


def guard(root, frame, phase):
    # Let the upper arm hang from the shoulder. A soft elbow carries the
    # hand clear of the coat, with the point breathing just above the paving.
    _, chest = chest_pose(root, frame)
    breath = np.sin(2 * np.pi * phase)
    hand = angles(-10 + 1.4 * breath, 22 - 1.8 * breath, 4)
    goal = [-0.063, -0.495 + 0.006 * breath, 0.124 + 0.009 * breath] - hand.apply(GRIP)
    frame[6:9] = R.concatenate(
        arm(6, chest, goal, hand, [-0.035, -0.05, -1.0])
    ).as_quat()


def shield_arm(chest, load=0, drive=0):
    # Keep a little flex at full reach. Turn the palm out, thumb inward.
    wrist = [
        -0.043 + 0.07 * load,
        0.056 - 0.17 * load - 0.012 * drive,
        0.476 - 0.24 * load + 0.015 * drive,
    ]
    palm = angles(4, -149 + 22 * load - 3 * drive, 10) * angles(-122 + 17 * load, 0)
    return R.concatenate(arm(12, chest, wrist, palm, [0.39, -1.0, -0.1]))


def shove(rest, armed):
    # The simulation moves half a metre. Subtract that travel from each
    # boot's ground track, so the rear heel stays planted until take-off.
    roots, frames = [], []
    for t in range(27):
        travel = smooth((t - 2) / 12)
        load = smooth(t / 4) * (1 - smooth((t - 4) / 5))
        drive = smooth((t - 3) / 7) * (1 - smooth((t - 11) / 13))
        root = rest[0] + np.array(
            [
                -0.054 * load + 0.051 * drive,
                -0.084 * load - 0.112 * drive,
                -0.035 * load + 0.02 * drive,
            ]
        )
        rot = R.from_quat(rest[1])
        hip = angles(9 * load - 12 * drive, 5 * drive)
        chest = angles(18 * load - 18 * drive, 8 * drive - 5 * load, 4 * drive)
        rot[0] = hip * rot[0]
        rot[1] = rot[0].inv() * chest * R.from_quat(rest[1][0]) * rot[1]
        rot[2] = rot[1].inv() * rot[0].inv() * angles(0, 3 * drive)
        legs = []
        for side, j in [(-1, 3), (1, 9)]:
            step = smooth((t - 1) / 9) if side > 0 else smooth((t - 7) / 12)
            lift = np.sin(np.pi * step)
            boot = angles(side * (10 if armed else 6), 7 * lift)
            foot = np.array(
                [
                    side * (0.14 if armed else 0.066),
                    0.092 + 0.085 * lift,
                    side * (0.153 if armed else 0.045) + (step - travel) * 0.5 / 1.09,
                ]
            )
            offset = foot - rot[0].apply([side * 0.117, -0.027, 0])
            dx, _, dz = offset - root
            root[1] = min(root[1], offset[1] + np.sqrt(0.7308**2 - dx * dx - dz * dz))
            legs.append((side, j, offset, boot))
        for side, j, offset, boot in legs:
            a, b, reached = solve(THIGH, SHIN, offset - root, [side * 0.19, 0, 1.0])
            assert np.linalg.norm(root + reached - offset) < 0.0001
            rot[j : j + 3] = R.concatenate(
                [rot[0].inv() * a, a.inv() * b, b.inv() * boot]
            )
        chest = rot[0] * rot[1]
        raised = smooth(t / 6) * (1 if armed else 1 - smooth((t - 13) / 13))
        rot[12:15] = mix(rot[12:15], shield_arm(chest, load, drive), raised)
        if armed:
            hand = angles(-10 - 13 * drive, 22 - 9 * drive, 4)
            goal = [-0.063, -0.495, 0.124 - 0.14 * drive] - hand.apply(GRIP)
            carry = arm(6, chest, goal, hand, [-0.29, -0.08, -1.0])
            rot[6:9] = mix(rot[6:9], R.concatenate(carry), drive)
        for j in (15, 19, 23):
            rot[j] = angles(11 * drive - 8 * load, 5 * load - 6 * drive) * rot[j]
        roots.append(root)
        frames.append(rot.as_quat())
    roots, q = map(np.array, (roots, frames))
    assert np.allclose(roots[[0, -1]], rest[0])
    name = "dawn-shove" if armed else "shove"
    return name, roots, q, held_keys(len(q)) if armed else stowed(roots, q, name)


def draw(start, end):
    # A pause at the catch, lift the pommel beyond the shoulder, then
    # clear the braid before allowing the point to swing forwards.
    # Shoulder, elbow and wrist rotation vectors in degrees. Fit these
    # together, keeping the elbow on the same side of the sleeve through
    # the lift. Key 22 must meet the back catch before the hand takes over.
    marks = [0, 10, 16, 22, 26, 32, 36, 43, 50, 59]
    reach_keys = [
        [
            [17.505, 29.341, -34.12],
            [-40.108, -10.764, -76.517],
            [-20.08, -6.406, 19.121],
        ],
        [
            [70.717, 4.703, -28.501],
            [-30.08, -29.767, -122.661],
            [-42.735, -8.883, 46.798],
        ],
        [
            [127.932, -39.232, 46.981],
            [-1.521, -28.977, -135.083],
            [-42.079, 7.363, 86.525],
        ],
        [
            [116.418, -40.911, -25.836],
            [-36.794, -27.858, -90.998],
            [-80.917, 16.771, 5.719],
        ],
        [
            [74.318, -32.104, -70.262],
            [-97.932, -78.325, -33.46],
            [-77.321, -24.115, 5.946],
        ],
        [
            [6.312, 5.158, -78.504],
            [-88.68, -83.541, -29.176],
            [-15.276, -53.613, -34.958],
        ],
        [
            [-25.077, -10.794, -41.919],
            [-78.798, -77.485, 16.511],
            [27.087, -58.605, -11.164],
        ],
        [
            [-18.041, -13.697, -37.362],
            [-55.798, -56.569, 39.223],
            [54.313, -25.801, 21.39],
        ],
    ]
    path = [
        R.from_quat(start[1][6:9]).as_rotvec(),
        *np.radians(reach_keys),
        R.from_quat(end[1][6:9]).as_rotvec(),
    ]
    curve = CubicSpline(marks, path, bc_type="clamped")
    roots = []
    q = []
    for i in range(60):
        reach = smooth(i / 22)
        stance = smooth((i - 12) / 46)
        root = start[0] + (end[0] - start[0]) * stance
        rot = mix(R.from_quat(start[1]), R.from_quat(end[1]), stance)
        turn = reach * (1 - smooth((i - 22) / 29))
        rot[1] = rot[1] * angles(14 * turn, -5 * turn)
        rot[2] = rot[2] * angles(-11 * turn, 4 * turn)
        rot[6:9] = R.from_rotvec(curve(i))
        roots.append(root)
        q.append(rot.as_quat())
    roots, q = map(np.array, (roots, q))
    for j in [6, 7, 8]:
        joint = R.from_quat(q[:, j])
        assert joint.magnitude().max() < np.radians(167)
        assert (joint[1:] * joint[:-1].inv()).magnitude().max() < np.radians(32)
    pos, rot = stowed(roots, q, "draw")
    assert (
        np.linalg.norm(pos[22] - GRIP) < 0.001
        and R.from_quat(rot[22]).magnitude() < 0.001
    )
    pos[22:], rot[22:] = held_keys(len(q) - 22)
    return "unsling", roots, q, (pos, rot)


# Model space, Y up. Pelvis translation and yaw, chest yaw, pitch and
# bank, then shared grip offset from the shoulders and its two angles.
rest = [-0.011, 0.789, 0.026, 3, -18, 11, 3, -0.21, -0.47, 0.134, -10, -22]
side_keys = {
    0: rest,
    4: [-0.047, 0.768, -0.02, 10, -31, 5, -6, -0.41, -0.19, 0.14, -66, 23],
    7: [-0.09, 0.735, -0.046, 17, -54, 7, -11, -0.55, 0.06, -0.065, -122, 34],
    9: [-0.038, 0.719, 0.031, -3, -37, 10, -7, -0.47, 0.04, 0.258, -84, 25],
    12: [0.043, 0.717, 0.156, -24, 21, 16, 5, -0.04, -0.068, 0.534, -1, 7],
    15: [0.091, 0.685, 0.182, -33, 54, 20, 12, 0.31, -0.18, 0.324, 76, -15],
    17: [0.087, 0.693, 0.161, -28, 61, 19, 10, 0.34, -0.246, 0.185, 106, -22],
    20: [0.04, 0.731, 0.082, -15, 31, 12, 5, 0.221, -0.302, 0.301, 65, -23],
    24: [-0.038, 0.766, 0.029, -3, -4, 8, -3, -0.098, -0.336, 0.327, 16, -18],
    28: rest,
}
return_keys = {
    0: rest,
    4: [0.023, 0.738, 0.048, -12, 23, 12, 5, 0.094, -0.276, 0.272, 51, -25],
    7: [0.075, 0.688, 0.074, -26, 56, 19, 9, 0.315, -0.213, 0.193, 109, -25],
    9: [0.069, 0.691, 0.102, -15, 47, 15, 6, 0.28, -0.142, 0.355, 82, -16],
    12: [0.024, 0.737, 0.168, -7, 10, 10, -2, -0.032, -0.059, 0.534, 1, 8],
    15: [-0.061, 0.753, 0.121, 12, -32, 6, -8, -0.48, 0.042, 0.29, -79, 24],
    17: [-0.085, 0.751, 0.059, 20, -51, 2, -11, -0.545, 0.10, 0.041, -117, 34],
    20: [-0.061, 0.749, 0.022, 16, -39, 5, -8, -0.466, -0.074, 0.175, -95, 29],
    24: [-0.025, 0.773, 0.015, 6, -27, 8, -1, -0.33, -0.243, 0.245, -46, 5],
    28: rest,
}
overhead_keys = {
    0: rest,
    2: [-0.035, 0.689, 0.048, -8, 18, 18, 4, 0.135, -0.19, 0.285, 43, 24],
    4: [-0.077, 0.729, 0.011, 6, 8, 3, -4, 0.065, 0.136, 0.303, 24, 93],
    5: [-0.064, 0.747, 0.018, 9, 3, -6, -6, -0.051, 0.393, 0.233, 23, 142],
    6: [-0.048, 0.766, 0.023, 7, -5, -11, -7, -0.091, 0.508, 0.097, 30, 187],
    7: [-0.024, 0.775, 0.043, 2, -10, -13, -6, -0.11, 0.526, 0.063, 36, 224],
    8: [0.005, 0.77, 0.061, -6, -8, -9, -5, -0.104, 0.524, 0.096, 33, 211],
    9: [0.022, 0.747, 0.081, -14, -3, -3, -1, -0.089, 0.469, 0.183, 15, 173],
    10: [0.044, 0.716, 0.129, -21, 3, 8, 2, -0.049, 0.272, 0.314, 12, 109],
    11: [0.064, 0.694, 0.161, -25, 7, 17, 5, -0.019, 0.158, 0.393, 7, 51],
    12: [0.082, 0.669, 0.188, -26, 12, 26, 6, 0.024, 0.004, 0.442, 2, 5],
    14: [0.103, 0.626, 0.229, -31, 32, 36, 11, 0.151, -0.177, 0.365, 26, -28],
    16: [0.102, 0.633, 0.215, -29, 42, 37, 13, 0.233, -0.228, 0.29, 56, -34],
    19: [0.052, 0.683, 0.14, -18, 34, 24, 8, 0.215, -0.256, 0.271, 68, -26],
    23: [-0.039, 0.763, 0.032, -5, 6, 9, -2, 0.019, -0.278, 0.26, 9, -11],
    28: rest,
}


# Unwrapped angles keep the whole turn in the exported keys. The grip offsets
# rotate with the arc, unlike the short cuts, which are in character space.
spin_keys = {
    0: rest[:7],
    6: [-0.06, 0.717, -0.02, -14, -34, 10, -5],
    11: [-0.09, 0.635, -0.071, -27, -58, 21, -12],
    16: [-0.054, 0.645, -0.091, 54, 18, 19, -11],
    19: [-0.024, 0.663, -0.058, 108, 72, 18, -10],
    22: [0.016, 0.666, -0.031, 161, 133, 16, -9],
    28: [0.038, 0.659, 0.065, 252, 235, 13, -7],
    32: [0.011, 0.62, 0.095, 323, 317, 14, -5],
    36: [0.038, 0.56, 0.144, 355, 374, 23, 8],
    41: [0.051, 0.46, 0.151, 370, 405, 33, 11],
    46: [0.04, 0.401, 0.111, 374, 417, 40, 13],
    51: [0.045, 0.41, 0.109, 372, 410, 38, 13],
    57: [0.086, 0.502, 0.183, 368, 395, 28, 8],
    64: [0.069, 0.674, 0.142, 359, 372, 18, 4],
    70: [0.014, 0.764, 0.04, 361, 349, 12, 2],
    76: rest[:3] + [363, 342] + rest[5:7],
}


# Local rotation vectors in degrees, shoulder through wrist. Solve for the
# blade arc with the hilt fixed in the glove. Roll through the sleeve on
# the way down and recover the same guard at both ends.
def spin_arm(guard):
    keys = np.array(
        [
            [4, -11.54, 1.94, -32.45, -27.93, -6.32, 40.53, 33.85, -15.53, 3.65],
            [7, -12.75, -9.96, -53.97, -30.38, -18.66, 63.58, 17.65, -35.79, 6.69],
            [11, -5.05, -30.72, -68.21, -38.26, -28.48, 78.7, 15.99, -50.67, 9.1],
            [14, -6.16, -47.4, -60.57, -54.24, -28.59, 83.68, 9.97, -46.86, 6.83],
            [17, -11.07, -59.09, -56.27, -69.24, -18.77, 84.71, 3.7, -34.34, 4.08],
            [19, -19.92, -60.46, -59.57, -72.19, -13.06, 83.12, 3.64, -27.39, 4.65],
            [21, -25.25, -56.23, -59.09, -56.69, -16.77, 80.07, 8.23, -36.3, 5.48],
            [24, -36.53, -47.54, -64.2, -28.53, -23.33, 73.7, 15.54, -48.57, 8.31],
            [28, -53.47, -37.44, -66.68, -0.33, -27.05, 69.02, 18.01, -53.95, 10.19],
            [32, -80.28, -23.27, -58.0, 13.47, -29.34, 65.3, 19.75, -48.29, 10.67],
            [34, -96.04, -12.84, -46.14, 17.89, -31.2, 62.44, 21.69, -45.05, 10.92],
            [36, -107.74, -0.62, -32.8, 22.02, -32.05, 58.96, 24.31, -41.05, 10.99],
            [39, -112.93, 15.23, -12.74, 29.18, -31.93, 48.76, 32.07, -36.09, 11.57],
            [42, -108.85, 27.94, 0.96, 35.96, -26.87, 38.25, 40.06, -27.86, 11.5],
            [46, -101.87, 42.4, 14.79, 40.17, -15.6, 20.56, 47.24, -22.08, 7.78],
            [51, -100.18, 43.38, 17.59, 45.61, 1.7, 0.22, 47.72, 3.27, -0.24],
            [55, -103.32, 41.76, 19.24, 50.7, 2.24, -0.18, 39.91, 0.73, -0.72],
            [59, -103.59, 35.0, 16.23, 52.11, -5.18, 11.59, 35.52, -12.55, 3.77],
            [64, -96.42, 22.14, -0.73, 50.55, -8.79, 28.62, 28.98, -16.2, 4.92],
            [69, -60.41, 11.98, -12.72, 29.16, -5.86, 32.81, 22.97, -13.77, 2.87],
            [72, -29.07, 7.42, -13.94, 0.02, -1.22, 24.01, 33.31, -8.71, 1.32],
        ]
    )
    rest = R.from_quat(guard[6:9]).as_rotvec().ravel()
    curve = CubicSpline(
        np.r_[0, keys[:, 0], 76],
        np.vstack([rest, np.deg2rad(keys[:, 1:]), rest]),
        bc_type="clamped",
    )
    arm = curve(np.arange(77))
    poses = R.from_rotvec(arm.reshape(-1, 3)).as_quat().reshape(-1, 3, 4)
    forearm = np.subtract(JOINTS[8][2], JOINTS[7][2])
    grip = R.from_quat(poses[6:71, 2]).apply(GRIP)
    assert (grip @ forearm).min() > 0.70 * np.linalg.norm(GRIP) * np.linalg.norm(
        forearm
    )
    assert abs((poses[1:] * poses[:-1]).sum(2)).min() > np.cos(np.deg2rad(10))
    return poses


def pivot(t, side):
    # Alternate the support. A grounded boot pivots and the
    # trailing heel lifts onto the toe as the back knee drops.
    if side < 0:
        marks = [
            (0, -0.14, -0.153, -10),
            (15, -0.14, -0.153, 32),
            (23, 0.204, 0.11, 159),
            (30, 0.204, 0.11, 244),
            (40, -0.155, -0.302, 345),
            (57, -0.155, -0.302, 345),
            (65, -0.14, -0.153, 350),
        ]
        heel = 59 * smooth((t - 36) / 10) * smooth((62 - t) / 9)
    else:
        marks = [
            (0, 0.14, 0.153, 10),
            (10, 0.14, 0.153, -8),
            (18, -0.016, -0.248, 103),
            (24, -0.016, -0.248, 182),
            (33, 0.178, 0.398, 360),
            (63, 0.178, 0.398, 370),
            (71, 0.14, 0.153, 370),
        ]
        heel = 0
    i = sum(t > row[0] for row in marks[1:-1])
    start, x0, z0, a0 = marks[i]
    stop, x1, z1, a1 = marks[i + 1]
    u = smooth((t - start) / (stop - start))
    x, z = x0 + u * (x1 - x0), z0 + u * (z1 - z0)
    lift = np.sin(u * np.pi) if i % 2 else 0
    if i == 1:
        if side > 0:
            x += 0.165 * lift
        else:
            z += 0.148 * lift
    elif i == 3:
        if side > 0:
            x -= 0.26 * lift
        else:
            z -= 0.104 * lift
    yaw = a0 + u * (a1 - a0)
    toe = [0, -0.092, 0.143]
    boot = angles(yaw, heel)
    ankle = [x, 0.092 + lift * 0.115, z] + angles(yaw, 0).apply(toe) - boot.apply(toe)
    return ankle, boot


def follow_through(q, track, spinning):
    # Each link samples the shoulders a little later. A braking impulse
    # swings the fabric back across the spine after the feet have stopped.
    turns = track[:, 4]
    lean = track[:, 5]
    for t, frame in enumerate(q):
        w = smooth(t / 7) * smooth((len(q) - 1 - t) / 11)
        for start, count in [(15, 4), (19, 4), (23, 3)]:
            hair = start == 23
            for j in range(count):
                i = max(0, t - j * 2 - int(hair))
                lag = turns[i] - turns[max(0, i - 4)]
                older = turns[max(0, i - 6)] - turns[max(0, i - 10)]
                tilt = lean[i] - lean[max(0, i - 5)]
                flare = (0.32 * abs(lag) + 0.48 * tilt) * (1 if j == 0 else 0.24)
                if spinning:
                    flare += (
                        (13 if j == 0 else 4)
                        * smooth((i - 26) / 15)
                        * smooth((65 - i) / 14)
                    )
                sweep = (0.35 * lag - 0.22 * older) * (1 if j == 0 else 0.4)
                rot = angles(-lag * 0.13, flare, sweep * (1.19 if hair else 1))
                k = start + j
                frame[k] = (mix(R.identity(), rot, w) * R.from_quat(frame[k])).as_quat()


def cut(end, name, keys):
    # Keep moving through contact. The game adds the short pause only on a hit.
    heavy = name == "finish"
    returning = name == "backhand"
    spin = name == "spin"
    timing = (
        ([0, 8, 16, 28, 34, 41, 47, 52, 67], [0, 2, 5, 7, 9, 12, 16, 19, 28])
        if heavy
        else ([0, 7, 14, 22, 34], [0, 7, 12, 17, 28])
    )
    values = PchipInterpolator(list(keys), list(keys.values()))
    roots = []
    q = []
    frames = np.arange(77) if spin else np.interp(np.arange(timing[0][-1] + 1), *timing)
    track = values(frames)
    if spin:
        sleeve = spin_arm(end[1])
    for t, f in enumerate(frames):
        x, y, z, twist, turn, bend, bank = track[t, :7]
        w = smooth(f / 4) * smooth((28 - f) / 5)
        if spin:
            w = smooth(t / 7) * smooth((76 - t) / 9)

        root = np.array([x, y, z])
        hip = angles(twist, bend * 0.27, bank * 0.32)
        chest = angles(turn, bend, bank)
        rot = R.from_quat(end[1])
        rot[0] = hip
        rot[1] = hip.inv() * chest
        rot[2] = chest.inv() * angles(turn * 0.18, bend * 0.21, bank * 0.24)
        if spin:
            head = turn + np.clip((twist - turn) * 0.79, -33, 38)
            rot[2] = chest.inv() * angles(head, bend * 0.38, bank * 0.23)
        step = smooth((f - 1) / 7) * smooth((28 - f) / 7)
        for side, j in [(-1, 3), (1, 9)]:
            foot = np.array([side * 0.14, 0.092, side * 0.153])
            if side > 0:
                foot += [0.068 * step, 0.06 * np.sin(np.pi * step), 0.206 * step]
            boot = angles(side * 10, 0)
            pole = np.array([side * 0.27, 0, 1.0])
            if spin:
                foot, boot = pivot(t, side)
                pole = angles(twist, 0).apply(pole)
            a, b, _ = solve(
                THIGH,
                SHIN,
                foot - root - hip.apply([side * 0.117, -0.027, 0]),
                pole,
            )
            rot[j : j + 3] = R.concatenate([hip.inv() * a, a.inv() * b, b.inv() * boot])
        for j in () if heavy or spin else (15, 19, 23):
            rot[j] = (
                angles(-0.56 * (turn + 18), w * (10 - bend * 0.42), -bank * 0.69)
                * rot[j]
            )
        if not spin:
            gx, gy, gz, az, el = track[t, 7:]
            prop = angles(az, -el)
            lift = smooth((gy - 0.03) / 0.41)
            arch = smooth((el - 123) / 90)
            centre = chest.apply([0, 0.293, 0]) + [gx, gy, gz]
        hands = []
        for side, j in [(-1, 6), (1, 12)]:
            if spin and side < 0:
                rot[6:9] = R.from_quat(sleeve[t])
                continue
            if spin:
                # Lead the turn with the elbow. As the chest rolls forward,
                # leave the hand high and behind until the front leg pushes up.
                high = smooth((t - 21) / 15) * smooth((71 - t) / 15)
                sweep = smooth((t - 11) / 14)
                plane = angles(turn + 0.44 * (twist - turn) + 10 * high, 0)
                balance = plane.apply(
                    [
                        0.32 - 0.111 * high,
                        -0.17 + 0.538 * high,
                        0.21 - 0.36 * sweep - 0.108 * high,
                    ]
                )
                elbow = plane.apply([0.58, -0.64, -0.83])
                chain = arm(12, chest, balance, None, elbow)
                chain[2] = angles(-8 - 7 * high, -9 * high, 6 + 5 * high)
                rot[12:15] = mix(rot[12:15], R.concatenate(chain), w)
                continue
            if side > 0 and not heavy:
                # The free arm counterbalances the turn and opens on the follow-through.
                reach = smooth((f - 6) / 9)
                if returning:
                    reach = 1 - reach
                rot[12] = mix(
                    rot[12], angles(-11, -32 + 69 * reach, 39 + 16 * reach), w
                )
                rot[13] = mix(rot[13], angles(0, -62 + 30 * reach, 5), w)
                continue
            shoulder = chest.apply([side * 0.195, 0.293, 0])
            hand = prop * angles(0, 0, -side * 44)
            offset = prop.apply([0, 0, -side * 0.051]) - hand.apply(GRIP)
            pole = chest.apply(
                [
                    side * (0.96 - 0.12 * lift),
                    -0.79 + 0.72 * lift,
                    -0.23 + 1.23 * lift - (0.61 * arch if side < 0 else 0),
                ]
            )
            hands.append((j, shoulder, hand, offset, pole))
        for _ in range(12 if heavy else 1):
            for _, shoulder, _, offset, _ in hands:
                d = centre + offset - shoulder
                centre -= d * max(0, 1 - 0.495 / np.linalg.norm(d))
        for j, shoulder, hand, offset, pole in hands:
            chain = arm(j, chest, centre + offset - shoulder, hand, pole)
            rot[j : j + 3] = mix(rot[j : j + 3], R.concatenate(chain), w)
        if spin or heavy:
            settle = smooth(t / 4) * smooth((len(track) - 1 - t) / 5)
            rot = mix(R.from_quat(end[1]), rot, settle)
            root = end[0] * (1 - settle) + root * settle
        roots.append(root)
        q.append(rot.as_quat())
    roots, q = map(np.array, (roots, q))
    if spin or heavy:
        follow_through(q, track, spin)
    grip, wrist = palm(roots, q)
    tip = grip + wrist.apply([0, 0, TIP])
    hit = 36 if spin else 41 if heavy else 14
    assert tip[hit, 2] > 1.69 and abs(tip[hit, 0]) < 0.16, tip[hit]
    if heavy or spin:
        assert tip[:, 1].min() > 0.08, tip[:, 1].min()
        assert np.allclose(roots[[0, -1]], end[0])
        assert np.allclose(np.abs((q[[0, -1]] * end[1]).sum(axis=2)), 1.0)
    if spin:
        # The free hand must clear the head and stay behind it from contact
        # through the low pose, even as the chest turns past the hips.
        hand, _ = palm(roots, q, 12)
        hip = R.from_quat(q[:, 0])
        chest = hip * R.from_quat(q[:, 1])
        neck = roots + hip.apply([0, 0.202, 0]) + chest.apply([0, 0.406, 0])
        reach = (hand - neck)[hit:57]
        assert reach[:, 1].min() > 0.28 and reach[:, 2].max() < -0.36, reach
        knees = []
        boots = []
        for side, j in [(-1, 3), (1, 9)]:
            thigh = hip * R.from_quat(q[:, j])
            shin = thigh * R.from_quat(q[:, j + 1])
            knee = roots + hip.apply([0.117 * side, -0.027, 0]) + thigh.apply(THIGH)
            foot = knee + shin.apply(SHIN)
            expected = [pivot(t, side)[0] for t in range(len(q))]
            assert np.max(np.linalg.norm(foot - expected, axis=1)) < 0.003
            knees.append(knee)
            boots.append(foot)
        assert np.linalg.norm(boots[0] - boots[1], axis=1).min() > 0.19
        assert 0.035 < knees[0][:, 1].min() < 0.075
        assert tip[46, 1] < 0.15
    path = "tip" if name == "sweep" else name
    tip.astype("<f4").tofile(f"assets/{path}.bin")
    return name, roots, q, held_keys(len(q))
